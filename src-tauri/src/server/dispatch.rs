use std::net::IpAddr;

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::auth;
use crate::commands::users::ResetUserPassword;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::attendance::{CheckOut, CreateShiftCloseOtp};
use crate::models::pdf_template::CreatePdfTemplate;
use crate::models::qr_attendance::{IssueQrToken, ListOverrides};
use crate::models::role::Capability;
use crate::models::shift::{CloseShift, OpenShift};
use crate::models::payment::ReversePayment;
use crate::models::user::SessionUser;
use crate::services::{
    attendance_service, catalog_service as catalog, vial_service as vials, earnings_service as earnings, referral_service, qr_attendance_service, audit_service, backup_service, bloodbank_service as blood, ot_service as ot, gynec_service as gynec, consultation_service, daily_record_service,
    lan_guard,
    dashboard_service, doctor_service, expense_service, income_service, invoice_service,
    home_visit_service, ipd_service, iv_service, lab_intake_service, lab_service, notification_center_service,
    notification_service, nurse_duty_service, nursing_service, otp_service,
    owner_service, today_service, patient_lookup_service, patient_service, patient_summary_service, patient_billing_service, payment_service, pdf_save_service, pdf_template_service, pharmacy_service, trolley_service, night_pharmacy_service as night,
    prescription_service, print_request_service, queue_service, raast_qr, reception_service,
    report_service,
    roster_service,
    reports::pdf::{
        invoice_receipt as invoice_receipt_service, iv_slip, token_slip as token_slip_service,
    },
    permission_service, role_service, salary_service, search_service, seed_service, settings_service, shift_definition_service,
    shift_service, staff_service, task_service, chat_service, document_service, user_service, visit_service,
};

use super::error::ApiError;

/// The single HTTP command bridge. Every arm calls exactly the same service
/// function as its Tauri command; only token auth and role checks happen here.
pub fn call(
    state: &AppState,
    user: &SessionUser,
    client_ip: IpAddr,
    command: &str,
    args: Value,
) -> Result<Value, ApiError> {
    let allowed = auth::capabilities_for(command).ok_or_else(ApiError::not_found)?;
    let permitted = allowed.iter().any(|capability| {
        user.permissions.contains(capability) && Capability::allowed_for(user.role, *capability)
    });
    if !permitted {
        let (message, data) =
            Capability::forbidden_detail(&user.role_label, &user.permissions, allowed);
        return Err(ApiError::forbidden_detail(message, data));
    }
    // Second gate: the same permission the Tauri command checks (auth::permissions).
    if let Some(permission) = auth::permissions::permission_for(command) {
        permission_service::require(&state.db_path, user, permission)?;
    }
    let args = with_aliases(args);
    let db = &state.db_path;

    match command {
        // Des administration / settings / audit.
        "list_roles" => ok(role_service::list(db)),
        "list_role_profiles" => Ok(serde_json::to_value(role_service::profiles())?),
        "create_role" => ok(role_service::create(db, parse(&args)?, &user.username)),
        "update_role" => {
            let code = arg_string(&args, "code")?;
            ok(role_service::update(
                db,
                &code,
                parse(&args)?,
                &user.username,
            ))
        }
        "list_role_capability_changes" => ok(role_service::list_capability_changes(db)),
        "undo_role_capability_change" => ok(role_service::undo_last_capability_change(db, &user.username)),
        // Permissions layer (admin-only changes; reads scoped in the service).
        "list_permissions" => ok(permission_service::list(db)),
        "get_user_permissions" => ok(permission_service::for_user(db, user, arg_i64(&args, "userId")?)),
        "list_role_default_permissions" => ok(permission_service::role_defaults(db)),
        "list_permission_audit" => ok(permission_service::audit(db, parse(&args)?)),
        "grant_permission" => ok(permission_service::grant(db, user, parse(&args)?)),
        "revoke_user_grant" => ok(permission_service::revoke_user_grant(db, user, parse(&args)?)),
        "revoke_role_default" => ok(permission_service::revoke_role_default(db, user, parse(&args)?)),
        "restore_role_default" => ok(permission_service::restore_role_default(db, user, parse(&args)?)),
        "list_audit_log" => ok(audit_service::list(db)),
        "search_audit_log" => ok(audit_service::search(db, parse(&args)?)),
        "list_settings" => ok(settings_service::all(db)),
        "get_lan_info" => ok(lan_guard::lan_info(db)),
        "list_templates" => ok(pdf_template_service::list(db)),
        "get_template" => ok(pdf_template_service::get_template(db, arg_i64(&args, "id")?)),
        "get_active_template" => ok(pdf_template_service::get_active_template(
            db,
            &arg_string(&args, "kind")?,
        )),
        "create_template" => ok(pdf_template_service::create_template(
            db,
            parse(&args)?,
            &user.username,
        )),
        "update_template" => ok(pdf_template_service::update_template(
            db,
            arg_i64(&args, "id")?,
            parse(&args)?,
            &user.username,
        )),
        "duplicate_template" => ok(pdf_template_service::duplicate_template(
            db,
            arg_i64(&args, "id")?,
            parse(&args)?,
            &user.username,
        )),
        "delete_template" => ok(pdf_template_service::delete_template(
            db,
            arg_i64(&args, "id")?,
            &user.username,
        )),
        "set_active_template" => ok(pdf_template_service::set_active_template(
            db,
            arg_i64(&args, "id")?,
            &user.username,
        )),
        "reset_template_to_builtin" => ok(pdf_template_service::reset_template_to_builtin(
            db,
            arg_i64(&args, "id")?,
            &user.username,
        )),
        "import_template_json" => {
            let input: CreatePdfTemplate = parse(&args)?;
            ok(pdf_template_service::import_template_json(
                db,
                &input.kind,
                &input.name,
                input.paper_width_mm,
                input.paper_height_mm,
                &input.template_json,
                &user.username,
            ))
        }
        "export_template_json" => ok(pdf_template_service::export_template_json(
            db,
            arg_i64(&args, "id")?,
        )),
        "reload_builtin_templates" => ok(pdf_template_service::reload_builtin_templates(
            db,
            &user.username,
        )),
        "save_pdf_bytes" => ok(pdf_save_service::save(
            &arg_bytes(&args, "bytes")?,
            &arg_string(&args, "defaultName")?,
        )),
        "get_print_preferences" => ok(settings_service::print_preferences(db)),
        "get_home_visit_defaults" => ok(settings_service::home_visit_defaults(db)),
        "get_pdf_engine" => ok(pdf_template_service::engine_for(
            db,
            arg_optional_string(&args, "kind")?.as_deref(),
        )),
        "set_pdf_engine" => ok(pdf_template_service::set_engine(
            db,
            &arg_string(&args, "kind")?,
            &arg_string(&args, "engine")?,
            &user.username,
        )),
        "list_pdf_engines" => ok(pdf_template_service::list_engines(db)),
        "set_setting" => {
            let key = arg_string(&args, "key")?;
            let value = arg_string(&args, "value")?;
            ok(backup_service::set_setting(
                db,
                &key,
                &value,
                Some(&user.username),
            ))
        }
        "seed_bismi_defaults" => ok(seed_service::seed_bismi_defaults(db, &user.username)),
        "is_bismi_seeded" => ok(seed_service::is_already_seeded(db)),
        "get_seed_status" => ok(seed_service::status(db)),
        "backup_database" => {
            let destination = arg_string(&args, "destination")?;
            ok(backup_service::backup(
                db,
                &std::path::PathBuf::from(destination),
                Some(&user.username),
            ))
        }
        "restore_database" => {
            let source = arg_string(&args, "source")?;
            ok(backup_service::restore(
                db,
                &std::path::PathBuf::from(source),
                Some(&user.username),
            ))
        }

        // Daily books and dashboard.
        "list_daily_records" => ok(daily_record_service::list(db)),
        "get_daily_record" => ok(daily_record_service::detail(
            db,
            &arg_string(&args, "date")?,
        )),
        "finalize_daily_record" => {
            let date = arg_string(&args, "date")?;
            let input = parse(&args)?;
            ok(daily_record_service::finalize(
                db,
                &date,
                input,
                &user.username,
            ))
        }
        "reopen_daily_record" => {
            let date = arg_string(&args, "date")?;
            let input = parse(&args)?;
            ok(daily_record_service::reopen(
                db,
                &date,
                input,
                &user.username,
            ))
        }
        "update_daily_record_notes" => {
            let date = arg_string(&args, "date")?;
            let notes = arg_optional_string(&args, "notes")?;
            ok(daily_record_service::update_notes(
                db,
                &date,
                notes,
                &user.username,
            ))
        }
        "get_dashboard_summary" => ok(dashboard_service::summary(db)),
        "get_owner_ops" => ok(owner_service::ops(db)),
        "get_admin_today_summary" => ok(today_service::admin_summary(db)),
        "get_appointments_for_date" => ok(today_service::appointments_for_date(
            db,
            arg_optional_string(&args, "date")?.as_deref(),
        )),
        "list_frequent_lab_tests" => ok(today_service::frequent_lab_tests(db)),

        // Doctors.
        "list_doctors" => ok(doctor_service::list(db)),
        "create_doctor" => ok(doctor_service::create(db, parse(&args)?)),
        "update_doctor" => ok(doctor_service::update(
            db,
            arg_i64(&args, "id")?,
            parse(&args)?,
        )),
        "deactivate_doctor" => ok(doctor_service::deactivate(db, arg_i64(&args, "id")?)),
        "list_on_duty_doctors" => ok(doctor_service::list_on_duty(db)),
        "list_available_doctors" => ok(doctor_service::list_available_doctors(db)),
        "set_doctor_duty" => ok(doctor_service::set_duty(
            db,
            &state.events,
            user,
            arg_i64(&args, "id")?,
            arg_bool(&args, "onDuty")?,
            arg_string(&args, "reason").ok(),
        )),

        // Income and expenses.
        "list_expenses" => ok(expense_service::list_filtered(
            db,
            crate::models::expense::ExpenseFilter {
                attributed_to_type: arg_string(&args, "attributedToType").ok(),
                attributed_to_id: arg_i64(&args, "attributedToId").ok(),
                expense_kind: arg_string(&args, "expenseKind").ok(),
                start_date: arg_string(&args, "startDate").ok(),
                end_date: arg_string(&args, "endDate").ok(),
            },
        )),
        "list_expense_people" => ok(expense_service::list_people(db)),
        "create_expense" => ok(expense_service::create(db, parse(&args)?, &user.username)),
        "delete_expense" => ok(expense_service::delete(
            db,
            arg_i64(&args, "id")?,
            &user.username,
        )),
        "list_incomes" => ok(income_service::list(db)),
        "create_income" => ok(income_service::create(db, parse(&args)?, &user.username)),
        "delete_income" => ok(income_service::delete(
            db,
            arg_i64(&args, "id")?,
            &user.username,
        )),

        // Inpatient wards, beds and admissions.
        "list_wards" => ok(ipd_service::list_wards(db)),
        "create_ward" => ok(ipd_service::create_ward(db, parse(&args)?, &user.username)),
        "update_ward" => ok(ipd_service::update_ward(
            db,
            arg_i64(&args, "id")?,
            parse(&args)?,
            &user.username,
        )),
        "list_beds" => ok(ipd_service::list_beds(db, user)),
        "create_bed" => ok(ipd_service::create_bed(db, parse(&args)?, &user.username)),
        "update_bed" => ok(ipd_service::update_bed(
            db,
            arg_i64(&args, "id")?,
            parse(&args)?,
            &user.username,
        )),
        "list_admissions" => ok(ipd_service::list_admissions(db, user)),
        "list_bed_transfers" => ok(ipd_service::list_transfers_for(db, user)),
        "get_ipd_summary" => ok(ipd_service::summary(db)),
        "list_iv_fluids" => ok(iv_service::list_fluids(db)),
        "list_iv_additives" => ok(iv_service::list_additives(db)),
        "list_doctor_active_iv_orders" => ok(iv_service::active_for_doctor(db, user)),
        "list_pending_iv_recordings" => ok(iv_service::pending(db)),
        "list_patient_iv_recordings" => ok(iv_service::for_patient(
            db,
            arg_i64(&args, "patient_id")?,
            user,
        )),
        "list_visit_iv_recordings" => ok(iv_service::for_visit(db, arg_i64(&args, "visitId")?)),
        "create_iv_recording" => ok(iv_service::create(db, user, parse(&args)?)),
        "convert_iv_to_ipd" => ok(iv_service::convert_to_ipd(db, user, parse(&args)?)),
        "get_iv_slip_data" => ok(iv_slip::data(db, user, arg_i64(&args, "visitId")?)),
        "generate_iv_slip_pdf" => ok(iv_slip::generate(db, arg_i64(&args, "visitId")?)
            .map(|path| path.to_string_lossy().into_owned())),
        "admit_patient" => ok(ipd_service::admit(db, parse(&args)?, &user.username)),
        "discharge_patient" => ok(ipd_service::discharge(
            db,
            arg_i64(&args, "id")?,
            parse(&args)?,
            &user.username,
        )),
        "transfer_patient" => ok(ipd_service::transfer(
            db,
            arg_i64(&args, "id")?,
            parse(&args)?,
            &user.username,
        )),

        // Invoices.
        "list_invoices" => ok(invoice_service::list(db)),
        "get_invoice" => ok(invoice_service::get(db, arg_i64(&args, "id")?)),
        "generate_invoice_pdf" => ok(invoice_service::pdf(db, arg_i64(&args, "visitId")?)),
        "generate_invoice_receipt" => ok(invoice_receipt_service::generate(
            db,
            arg_i64(&args, "visitId")?,
        )
        .map(|path| path.to_string_lossy().into_owned())),
        "generate_invoice_document" => ok(report_service::invoice_document(
            db,
            arg_i64(&args, "visitId")?,
            arg_optional_string(&args, "format")?.as_deref(),
        )
        .map(|path| path.to_string_lossy().into_owned())),
        "print_packet" => ok(report_service::print_packet(db, arg_i64(&args, "visitId")?)),

        // Lab.
        "list_lab_tests" => ok(lab_service::list_tests_for(db, false, user)),
        "create_lab_test" => ok(lab_service::create_test_for(db, parse(&args)?, user)),
        "update_lab_test" => ok(lab_service::update_test_for(
            db,
            arg_i64(&args, "id")?,
            parse(&args)?,
            user,
        )),
        "set_lab_test_price" => ok(lab_service::set_price(
            db,
            arg_i64(&args, "id")?,
            parse(&args)?,
        )),
        "delete_lab_test" => ok(lab_service::delete_test(db, arg_i64(&args, "id")?, user)),
        "bulk_update_lab_tests" => ok(lab_service::bulk_update_tests(db, parse(&args)?, user)),
        "seed_common_lab_tests" => ok(lab_service::seed_common(db, user)),
        "list_lab_profiles" => ok(lab_service::list_profiles_for(db, user)),
        "get_lab_profile" => ok(lab_service::get_profile_for(
            db,
            arg_i64(&args, "id")?,
            user,
        )),
        "create_lab_profile" => ok(lab_service::create_profile_for(db, parse(&args)?, user)),
        "update_lab_profile" => ok(lab_service::update_profile_for(
            db,
            arg_i64(&args, "id")?,
            parse(&args)?,
            user,
        )),
        "list_lab_orders" => ok(lab_service::list_orders_for(db, user)),
        "list_visit_lab_orders" => ok(lab_service::list_visit_orders_for(
            db,
            arg_i64(&args, "visitId")?,
            user,
        )),
        "list_patient_lab_orders" => ok(lab_service::list_patient_orders_for(
            db,
            arg_i64(&args, "patientId")?,
            user,
        )),
        "get_lab_order" => ok(lab_service::get_order_for(db, arg_i64(&args, "id")?, user)),
        "get_lab_history_for_report" => ok(lab_service::get_lab_history_for_report(
            db,
            arg_i64(&args, "labOrderId")?,
            user,
        )),
        "create_lab_order" => ok(lab_service::create_order_for(db, &state.events, parse(&args)?, user)),
        "create_lab_intake" => ok(lab_intake_service::create(db, &state.events, user, parse(&args)?)),
        "set_lab_order_status" => ok(lab_service::set_order_status_for(
            db,
            &state.events,
            arg_i64(&args, "id")?,
            parse(&args)?,
            user,
        )),
        "record_lab_result" => ok(lab_service::record_result_for(
            db,
            &state.events,
            arg_i64(&args, "id")?,
            parse(&args)?,
            user,
        )),
        "refuse_lab_item" => ok(lab_service::refuse_item_for(
            db,
            &state.events,
            arg_i64(&args, "id")?,
            parse(&args)?,
            user,
        )),
        "clear_lab_result_override" => ok(lab_service::clear_result_override_for(
            db,
            &state.events,
            arg_i64(&args, "id")?,
            user,
        )),
        "request_print" => ok(print_request_service::request(db, &state.events, parse(&args)?, user)),
        "list_pending_print_requests" => ok(print_request_service::list_pending(db)),
        "approve_print_request" => ok(print_request_service::approve(
            db,
            &state.events,
            arg_i64(&args, "id")?,
            user,
        )),
        "reject_print_request" => ok(print_request_service::reject(
            db,
            &state.events,
            arg_i64(&args, "id")?,
            parse(&args)?,
            user,
        )),
        "poll_print_request" => ok(print_request_service::get(db, arg_i64(&args, "id")?)),
        "mark_printed" => ok(print_request_service::mark_printed(
            db,
            arg_i64(&args, "id")?,
            user,
        )),
        "list_print_inbox" => ok(print_request_service::list_inbox(db)),
        "list_ready_prescriptions" => ok(print_request_service::list_ready_prescriptions(db)),
        "generate_print_request_pdf" => {
            ok(report_service::print_request_pdf(db, arg_i64(&args, "id")?)
                .map(|path| path.to_string_lossy().into_owned()))
        }

        // Doctor handoff notifications.
        "list_doctor_notifications" => ok(notification_service::list_for(db, user)),
        "mark_doctor_notification_read" => ok(notification_service::mark_read(
            db,
            user,
            arg_i64(&args, "id")?,
        )),

        // Notification center (own rows only) and doctor "Call Staff".
        "list_notifications" => ok(notification_center_service::list(db, user, parse(&args)?)),
        "notification_unread_count" => ok(notification_center_service::unread_count(db, user)),
        "mark_notification_read" => ok(notification_center_service::mark_read(
            db,
            user,
            arg_i64(&args, "id")?,
        )),
        "list_call_targets" => ok(notification_center_service::call_targets(db, user)),
        "call_staff" => ok(notification_center_service::call_staff(
            db,
            &state.events,
            user,
            parse(&args)?,
        )),
        "call_role" => ok(notification_center_service::call_role(
            db,
            &state.events,
            user,
            parse(&args)?,
        )),
        // Staff tasks (accept is one conditional UPDATE inside task_service).
        "create_task" => ok(task_service::create_task(db, &state.events, user, parse(&args)?)),
        "list_task_targets" => ok(task_service::target_options(db, user)),
        "accept_task" => ok(task_service::accept_task(db, &state.events, user, arg_i64(&args, "taskId")?)),
        "start_task" => ok(task_service::start_task(db, user, arg_i64(&args, "taskId")?)),
        "complete_task" => ok(task_service::complete_task(
            db,
            &state.events,
            user,
            arg_i64(&args, "taskId")?,
            arg_optional_string(&args, "notes")?,
        )),
        "cancel_task" => ok(task_service::cancel_task(
            db,
            &state.events,
            user,
            arg_i64(&args, "taskId")?,
            &arg_string(&args, "reason")?,
        )),
        "reassign_task" => ok(task_service::reassign_task(
            db,
            &state.events,
            user,
            arg_i64(&args, "taskId")?,
            arg_i64(&args, "newUserId")?,
        )),
        "get_task" => ok(task_service::get_task(db, user, arg_i64(&args, "taskId")?)),
        "list_my_tasks" => ok(task_service::list_my_tasks(db, user)),
        "list_created_tasks" => ok(task_service::list_created_tasks(db, user)),
        "list_all_tasks" => ok(task_service::list_all_tasks(db, user, optional_struct(&args, "filter")?)),
        // Chat (membership, sender and edit/delete windows inside chat_service).
        "save_generated_pdf" => ok(document_service::save_generated(db, user, &arg_bytes(&args, "bytes")?, &parse(&args)?)),
        "list_patient_documents" => ok(document_service::list_patient_documents(
            db, user, arg_i64(&args, "patientId")?, arg_optional_string(&args, "kind")?.as_deref(),
        )),
        "list_visit_documents" => ok(document_service::list_visit_documents(db, user, arg_i64(&args, "visitId")?)),
        "list_recent_documents" => ok(document_service::list_recent_documents(db, user, arg_optional_i64(&args, "limit")?)),
        "delete_document" => ok(document_service::delete_document(db, user, arg_i64(&args, "documentId")?)),
        "list_chat_groups" => ok(chat_service::list_my_groups(db, user)),
        "list_chat_messages" => ok(chat_service::list_messages(
            db,
            user,
            arg_i64(&args, "groupId")?,
            arg_optional_i64(&args, "beforeId")?,
            arg_optional_i64(&args, "limit")?,
        )),
        "send_chat_message" => ok(chat_service::send_message(
            db,
            &state.events,
            user,
            arg_i64(&args, "groupId")?,
            &arg_string(&args, "body")?,
            arg_optional_i64(&args, "replyToId")?,
        )),
        "edit_chat_message" => ok(chat_service::edit_message(
            db,
            &state.events,
            user,
            arg_i64(&args, "messageId")?,
            &arg_string(&args, "body")?,
        )),
        "delete_chat_message" => ok(chat_service::delete_message(db, &state.events, user, arg_i64(&args, "messageId")?)),
        "mark_chat_read" => ok(chat_service::mark_read(db, user, arg_i64(&args, "groupId")?, arg_i64(&args, "messageId")?)),
        "chat_unread_counts" => ok(chat_service::unread_counts(db, user)),
        "list_chat_members" => ok(chat_service::list_members(db, user, arg_i64(&args, "groupId")?)),
        "list_chat_users" => ok(chat_service::user_options(db)),
        "create_chat_group" => ok(chat_service::create_custom_group(db, user, parse(&args)?)),
        "add_chat_member" => ok(chat_service::add_member(db, user, arg_i64(&args, "groupId")?, arg_i64(&args, "userId")?)),
        "remove_chat_member" => ok(chat_service::remove_member(db, user, arg_i64(&args, "groupId")?, arg_i64(&args, "userId")?)),
        "lookup_patients" => ok(patient_lookup_service::lookup_patients(
            db,
            user,
            &arg_optional_string(&args, "query")?.unwrap_or_default(),
        )),
        "get_patient_lookup" => ok(patient_lookup_service::get_patient_lookup(
            db,
            user,
            arg_i64(&args, "patientId")?,
        )),

        // Ward nursing (ward scope is enforced inside nursing_service).
        "list_nurse_wards" => ok(nursing_service::list_wards(db, user)),
        "list_ward_beds" => ok(nursing_service::list_ward_beds(db, user, arg_i64(&args, "wardId")?)),
        "list_ward_admissions" => ok(nursing_service::list_ward_admissions(
            db,
            user,
            arg_i64(&args, "wardId")?,
        )),
        "get_admission_detail" => ok(nursing_service::get_admission_detail(
            db,
            user,
            arg_i64(&args, "admissionId")?,
        )),
        "record_vitals" => ok(nursing_service::record_vitals(
            db,
            user,
            arg_i64(&args, "admissionId")?,
            serde_json::from_value(with_aliases(arg(&args, "vitals")?))?,
        )),
        "record_opd_vitals" => ok(crate::services::opd_vitals_service::record(
            db,
            user,
            arg_i64(&args, "visitId")?,
            serde_json::from_value(with_aliases(arg(&args, "vitals")?))?,
        )),
        "get_visit_vitals" => ok(crate::services::opd_vitals_service::list_for_visit(
            db,
            user,
            arg_i64(&args, "visitId")?,
        )),
        "get_today_opd_vitals_queue" => ok(crate::services::opd_vitals_service::today_queue(db)),
        "list_patient_vitals" => ok(crate::services::opd_vitals_service::list_for_patient(
            db,
            user,
            arg_i64(&args, "patientId")?,
        )),
        "get_vitals_thresholds" => ok(crate::services::settings_service::vitals_thresholds(db)),
        "get_opd_vitals_requirement" => ok(crate::services::settings_service::opd_vitals_requirement(db)),
        "list_vitals" => ok(nursing_service::list_vitals(
            db,
            user,
            arg_i64(&args, "admissionId")?,
            arg_optional_i64(&args, "limit")?,
        )),
        "list_active_iv_orders" => ok(nursing_service::list_active_iv_orders(
            db,
            user,
            arg_i64(&args, "admissionId")?,
        )),
        "get_admission_orders" => ok(nursing_service::admission_orders(
            db,
            user,
            arg_i64(&args, "admissionId")?,
        )),
        "update_iv_status" => ok(nursing_service::update_iv_status(
            db,
            user,
            arg_i64(&args, "ivOrderId")?,
            &arg_string(&args, "status")?,
        )),
        "list_ward_iv_orders" => ok(nursing_service::list_ward_iv_orders(
            db,
            user,
            arg_i64(&args, "wardId")?,
        )),
        "pause_iv_order" => ok(nursing_service::pause_iv(
            db,
            user,
            arg_i64(&args, "ivOrderId")?,
            arg_optional_string(&args, "reason")?,
        )),
        "resume_iv_order" => ok(nursing_service::resume_iv(
            db,
            user,
            arg_i64(&args, "ivOrderId")?,
        )),
        "add_iv_note" => ok(nursing_service::add_iv_note(
            db,
            user,
            arg_i64(&args, "ivOrderId")?,
            &arg_string(&args, "note")?,
        )),
        "list_iv_notes" => ok(nursing_service::list_iv_notes(
            db,
            user,
            arg_i64(&args, "ivOrderId")?,
        )),
        "get_iv_vitals" => ok(nursing_service::iv_vitals(
            db,
            user,
            arg_i64(&args, "ivOrderId")?,
        )),
        "list_admission_notes" => ok(nursing_service::list_admission_notes(
            db,
            user,
            arg_i64(&args, "admissionId")?,
        )),
        "add_admission_note" => ok(nursing_service::add_admission_note(
            db,
            user,
            arg_i64(&args, "admissionId")?,
            &arg_string(&args, "note")?,
        )),
        "get_nurse_duty_status" => ok(nurse_duty_service::get_my_duty_status(db, user)),
        "set_nurse_duty_status" => ok(nurse_duty_service::set_my_duty_status(
            db,
            user,
            &arg_string(&args, "status")?,
            arg_optional_string(&args, "reason")?,
        )),
        "list_on_duty_nurses" => ok(nurse_duty_service::list_on_duty_nurses(db)),
        "list_my_home_visits" => ok(nurse_duty_service::list_my_home_visits(db, user)),
        "start_home_visit_nurse" => ok(nurse_duty_service::start_home_visit(
            db,
            user,
            arg_i64(&args, "visitId")?,
        )),
        "complete_home_visit_nurse" => ok(nurse_duty_service::complete_home_visit(
            db,
            user,
            arg_i64(&args, "visitId")?,
        )),
        "get_home_visit" => ok(nurse_duty_service::get_home_visit(db, user, arg_i64(&args, "visitId")?)),
        "schedule_home_visit" => ok(home_visit_service::schedule(db, &state.events, user, parse(&args)?)),

        // Blood bank (the service enforces compatibility, verification and expiry).
        // Surgery / OT (checklist gates, overlap and signature lock live in ot_service).
        "get_ot_settings" => ok(ot::get_settings(db)),
        "list_ot_rooms" => ok(ot::list_rooms(db, arg_optional_bool(&args, "includeInactive")?.unwrap_or(false))),
        "list_ot_nurses" => ok(ot::list_nurses(db)),
        "create_ot_room" => ok(ot::create_room(db, user, parse(&args)?)),
        "update_ot_room" => ok(ot::update_room(
            db,
            user,
            arg_i64(&args, "roomId")?,
            parse(&args)?,
            arg_bool(&args, "active")?,
        )),
        "list_surgeries" => ok(ot::list_surgeries(db, user, optional_struct(&args, "filter")?)),
        "get_surgery" => ok(ot::get_surgery(db, user, arg_i64(&args, "surgeryId")?)),
        "get_ot_dashboard" => ok(ot::dashboard(db, user)),
        "ot_room_schedule" => ok(ot::ot_room_schedule(db, user, arg_i64(&args, "roomId")?, &arg_string(&args, "date")?)),
        "list_surgery_blood_requests" => ok(ot::surgery_blood_requests(db, user, arg_i64(&args, "surgeryId")?)),
        "list_admission_surgeries" => ok(ot::admission_surgeries(db, user, arg_i64(&args, "admissionId")?)),
        "schedule_surgery" => ok(ot::schedule_surgery(db, &state.events, user, parse(&args)?)),
        "update_surgery" => ok(ot::update_surgery(
            db,
            user,
            arg_i64(&args, "surgeryId")?,
            serde_json::from_value(with_aliases(arg(&args, "plan")?))?,
        )),
        "reschedule_surgery" => ok(ot::reschedule_surgery(
            db,
            user,
            arg_i64(&args, "surgeryId")?,
            &arg_string(&args, "date")?,
            &arg_string(&args, "start")?,
            arg_optional_i64(&args, "roomId")?,
        )),
        "postpone_surgery" => ok(ot::postpone_surgery(
            db,
            user,
            arg_i64(&args, "surgeryId")?,
            &arg_string(&args, "date")?,
            arg_optional_string(&args, "start")?.as_deref(),
            &arg_string(&args, "reason")?,
        )),
        "cancel_surgery" => ok(ot::cancel_surgery(db, user, arg_i64(&args, "surgeryId")?, &arg_string(&args, "reason")?)),
        "set_surgery_charges" => ok(ot::set_charges(db, user, arg_i64(&args, "surgeryId")?, parse(&args)?)),
        "add_surgery_consumable" => ok(ot::add_consumable(db, user, arg_i64(&args, "surgeryId")?, parse(&args)?)),
        "price_surgery_consumable" => ok(ot::price_consumable(
            db,
            user,
            arg_i64(&args, "consumableId")?,
            arg_i64(&args, "unitPricePaise")?,
        )),
        "remove_surgery_consumable" => ok(ot::remove_consumable(db, user, arg_i64(&args, "consumableId")?)),
        "update_surgical_checklist" => ok(ot::update_checklist(
            db,
            user,
            arg_i64(&args, "surgeryId")?,
            &arg_string(&args, "phase")?,
            parse(&args)?,
        )),
        "start_surgery" => ok(ot::start_surgery(db, user, arg_i64(&args, "surgeryId")?)),
        "save_operative_notes" => ok(ot::save_operative_notes(db, user, arg_i64(&args, "surgeryId")?, parse(&args)?)),
        "complete_surgery" => ok(ot::complete_surgery(db, &state.events, user, arg_i64(&args, "surgeryId")?, parse(&args)?)),
        "sign_surgery" => ok(ot::sign_surgery(db, user, arg_i64(&args, "surgeryId")?)),
        "reopen_surgery" => ok(ot::reopen_surgery(db, user, arg_i64(&args, "surgeryId")?, &arg_string(&args, "reason")?)),
        "add_post_op_round" => ok(ot::add_post_op_round(db, user, arg_i64(&args, "surgeryId")?, parse(&args)?)),
        "upload_consent_scan" => ok(ot::upload_consent_scan(
            db,
            user,
            arg_i64(&args, "surgeryId")?,
            &arg_string(&args, "mime")?,
            &arg_string(&args, "data")?,
        )),
        "get_consent_scan" => ok(ot::consent_scan(db, user, arg_i64(&args, "surgeryId")?)),

        "get_bloodbank_dashboard" => ok(blood::dashboard(db, user)),
        "get_bloodbank_settings" => ok(blood::get_settings(db)),
        "list_blood_units" => ok(blood::list_units(db, user, optional_struct(&args, "filter")?)),
        "blood_inventory_summary" => ok(blood::inventory_summary(db)),
        "blood_low_stock" => ok(blood::low_stock_alerts(db)),
        "blood_expiring_soon" => ok(blood::expiring_soon(db, user)),
        "receive_blood_units" => ok(blood::receive_units(db, user, parse(&args)?)),
        "discard_blood_unit" => ok(blood::discard_unit(
            db,
            user,
            arg_i64(&args, "unitId")?,
            &arg_string(&args, "reason")?,
        )),
        "return_blood_unit" => ok(blood::return_unit(
            db,
            user,
            arg_i64(&args, "unitId")?,
            &arg_string(&args, "reason")?,
        )),
        "list_blood_requests" => ok(blood::list_requests(db, arg_optional_string(&args, "status")?.as_deref())),
        "list_request_cross_matches" => ok(blood::request_cross_matches(db, arg_i64(&args, "requestId")?)),
        "create_blood_request" => ok(blood::create_request(db, &state.events, user, parse(&args)?)),
        "cancel_blood_request" => ok(blood::cancel_request(
            db,
            user,
            arg_i64(&args, "requestId")?,
            &arg_string(&args, "reason")?,
        )),
        "get_match_candidates" => ok(blood::match_candidates(
            db,
            user,
            arg_i64(&args, "requestId")?,
            arg_optional_string(&args, "patientBloodGroup")?.as_deref(),
        )),
        "match_blood_units" => ok(blood::match_units(db, user, parse(&args)?)),
        "verify_crossmatch" => ok(blood::verify_crossmatch(db, user, arg_i64(&args, "crossMatchId")?)),
        "issue_blood_units" => {
            let unit_ids: Vec<i64> = serde_json::from_value(arg(&args, "unitIds")?)?;
            ok(blood::issue_units(db, user, arg_i64(&args, "requestId")?, &unit_ids))
        }
        "get_visit_blood" => ok(blood::visit_blood(db, user, arg_i64(&args, "visitId")?)),
        "get_patient_blood" => ok(blood::patient_blood(db, user, arg_i64(&args, "patientId")?)),
        "get_admission_blood" => ok(blood::admission_blood(db, user, arg_i64(&args, "admissionId")?)),
        "start_transfusion" => ok(blood::start_transfusion(
            db,
            user,
            arg_i64(&args, "crossMatchId")?,
            serde_json::from_value(with_aliases(arg(&args, "preVitals")?))?,
        )),
        "end_transfusion" => ok(blood::end_transfusion(
            db,
            &state.events,
            user,
            arg_i64(&args, "transfusionId")?,
            parse(&args)?,
        )),
        "list_transfusions" => ok(blood::list_transfusions(db, optional_struct(&args, "filter")?)),
        "review_transfusion_reaction" => ok(blood::review_reaction(
            db,
            user,
            arg_i64(&args, "transfusionId")?,
            arg_optional_string(&args, "notes")?.as_deref(),
        )),
        "save_donor_screening" => ok(blood::save_donor_screening(db, user, parse(&args)?)),
        "get_donor_screening" => ok(blood::get_donor_screening(db, arg_i64(&args, "unitId")?)),
        "set_patient_hb" => {
            let input: crate::models::bloodbank::SetPatientHbInput = parse(&args)?;
            ok(blood::set_patient_hb(db, user, input.request_id, input.hb).map(|_| true))
        }

        // Gynec / OB.
        "get_gynec_context" => ok(gynec::consult_context(db, user, arg_i64(&args, "visitId")?)),
        "create_pregnancy" => ok(gynec::create_pregnancy(db, user, parse(&args)?)),
        "update_pregnancy" => ok(gynec::update_pregnancy(db, user, arg_i64(&args, "pregnancyId")?, parse(&args)?)),
        "close_pregnancy" => ok(gynec::close_pregnancy(db, user, arg_i64(&args, "pregnancyId")?, parse(&args)?)),
        "record_delivery" => ok(gynec::record_delivery(db, user, arg_i64(&args, "pregnancyId")?, parse(&args)?)),
        "get_active_pregnancy" => ok(gynec::get_active_pregnancy(db, user, arg_i64(&args, "patientId")?)),
        "list_pregnancies" => ok(gynec::list_pregnancies(db, user, arg_i64(&args, "patientId")?)),
        "get_obstetric_record" => ok(gynec::obstetric_record(db, user, arg_i64(&args, "patientId")?)),
        "get_admission_pregnancy" => ok(gynec::admission_pregnancy(db, user, arg_i64(&args, "admissionId")?)),
        "record_anc_visit" => ok(gynec::record_anc_visit(
            db,
            user,
            arg_i64(&args, "pregnancyId")?,
            arg_i64(&args, "visitId")?,
            parse(&args)?,
        )),
        "create_ultrasound_report" => ok(gynec::create_ultrasound_report(db, user, parse(&args)?)),
        "update_ultrasound_report" => ok(gynec::update_ultrasound_report(db, user, arg_i64(&args, "reportId")?, parse(&args)?)),
        "sign_ultrasound_report" => ok(gynec::sign_ultrasound_report(db, user, arg_i64(&args, "reportId")?)),
        "reopen_ultrasound_report" => ok(gynec::reopen_ultrasound_report(
            db,
            user,
            arg_i64(&args, "reportId")?,
            &arg_string(&args, "reason")?,
        )),
        "add_ultrasound_images" => ok(gynec::add_ultrasound_images(
            db,
            user,
            arg_i64(&args, "reportId")?,
            serde_json::from_value(arg(&args, "images")?)?,
        )),
        "remove_ultrasound_image" => ok(gynec::remove_ultrasound_image(
            db,
            user,
            arg_i64(&args, "reportId")?,
            arg_i64(&args, "index")?.max(0) as usize,
        )),
        "get_ultrasound_report" => ok(gynec::get_ultrasound_report(db, user, arg_i64(&args, "reportId")?)),
        "list_ultrasounds" => ok(gynec::list_ultrasounds(db, user, arg_i64(&args, "patientId")?)),
        "get_ultrasound_image" => ok(gynec::ultrasound_image(
            db,
            user,
            arg_i64(&args, "reportId")?,
            arg_i64(&args, "index")?.max(0) as usize,
        )),
        "generate_ultrasound_report" => {
            let id = arg_i64(&args, "reportId")?;
            gynec::get_ultrasound_report(db, user, id)?;
            ok(gynec::ultrasound_report_pdf(db, id).map(|path| path.to_string_lossy().into_owned()))
        }
        "check_drug_pregnancy_safety" => ok(gynec::check_drug_pregnancy_safety(
            db,
            &arg_string(&args, "drugName")?,
            arg_optional_i64(&args, "pregnancyWeeks")?,
        )),
        "check_drugs_pregnancy_safety" => {
            let names: Vec<String> = serde_json::from_value(arg(&args, "drugNames")?)?;
            ok(gynec::check_drugs_pregnancy_safety(db, &names, arg_optional_i64(&args, "pregnancyWeeks")?))
        }

        // Duty rosters (notifications go through enqueue_and_broadcast).
        "list_roster" => ok(roster_service::list_range(
            db,
            &arg_string(&args, "from")?,
            &arg_string(&args, "to")?,
        )),
        "get_week_roster" => ok(roster_service::get_week_roster(db, &arg_string(&args, "from")?)),
        "get_my_roster" => ok(roster_service::get_my_roster(
            db,
            user,
            &arg_string(&args, "from")?,
            &arg_string(&args, "to")?,
        )),
        "get_today_roster" => ok(roster_service::get_today_for_user(db, user)),
        "save_roster_entry" => ok(roster_service::save(db, &state.events, user, parse(&args)?)),
        "bulk_assign_roster" => ok(roster_service::bulk_assign(
            db,
            &state.events,
            user,
            parse(&args)?,
        )),
        "delete_roster_entry" => ok(roster_service::delete(
            db,
            &state.events,
            user,
            arg_i64(&args, "id")?,
        )),

        // Patients.
        "list_patients" => ok(patient_service::list_for(db, user)),
        "search_patients" => ok(patient_service::search_for(
            db,
            &arg_string(&args, "query")?,
            user,
        )),
        "get_patient" => ok(patient_service::get_for(db, arg_i64(&args, "id")?, user)),
        "create_patient" => ok(patient_service::create_from_desk(db, user, parse(&args)?)),
        "update_patient" => ok(patient_service::update(
            db,
            user,
            arg_i64(&args, "id")?,
            parse(&args)?,
        )),

        "check_patient_identity" => ok(patient_service::check_identity(
            db,
            arg_optional_string(&args, "cnic")?.as_deref(),
            arg_optional_string(&args, "phone")?.as_deref(),
            arg_optional_i64(&args, "exclude_id")?,
        )),
        "list_recent_patients" => ok(patient_service::recent_for(
            db,
            user,
            arg_bool(&args, "today_only")?,
        )),
        "get_patient_history" => ok(patient_service::history_for(
            db,
            arg_i64(&args, "patient_id")?,
            user,
        )),
        "get_patient_open_visit" => {
            ok(patient_service::open_visit(db, arg_i64(&args, "patient_id")?))
        }
        "import_patients" => ok(patient_service::import(db, user, parse(&args)?)),
        // Browsers download it from `/patient-summary/{id}` instead.
        "generate_patient_summary" => ok(patient_summary_service::generate(
            db,
            arg_i64(&args, "patient_id")?,
        )),

        // Payroll.
        "list_payroll" => ok(salary_service::list(db, &arg_string(&args, "month")?)),
        "create_salary_payment" => ok(salary_service::create(db, parse(&args)?, &user.username)),
        "delete_salary_payment" => ok(salary_service::delete(
            db,
            arg_i64(&args, "id")?,
            &user.username,
        )),

        // Pharmacy.
        "list_pharmacy_items" => ok(pharmacy_service::list_items(db, true)),
        "pharmacy_low_stock_count" => ok(pharmacy_service::low_stock_count(db)),
        "create_pharmacy_item" => ok(pharmacy_service::create_item(db, parse(&args)?)),
        "update_pharmacy_item" => ok(pharmacy_service::update_item(
            db,
            arg_i64(&args, "id")?,
            parse(&args)?,
        )),
        "record_pharmacy_movement" => ok(pharmacy_service::record_movement(
            db,
            parse(&args)?,
            &user.username,
        )),
        "list_pharmacy_movements" => ok(pharmacy_service::list_movements(
            db,
            arg_optional_i64(&args, "itemId")?,
        )),

        // Emergency trolley.
        "list_trolley_items" => ok(trolley_service::list_items(db, true)),
        "get_trolley_item" => ok(trolley_service::get_item_with_batches(db, arg_i64(&args, "id")?)),
        "create_trolley_item" => ok(trolley_service::create_item(db, parse(&args)?, &user.username)),
        "update_trolley_item" => ok(trolley_service::update_item(
            db,
            arg_i64(&args, "id")?,
            parse(&args)?,
            &user.username,
        )),
        "deactivate_trolley_item" => ok(trolley_service::deactivate_item(
            db,
            arg_i64(&args, "id")?,
            &user.username,
        )),
        "restock_trolley" => ok(trolley_service::restock(db, parse(&args)?, trolley_actor(user))),
        "consume_from_trolley" => ok(trolley_service::consume(db, parse(&args)?, trolley_actor(user))),
        "dispose_trolley_stock" => ok(trolley_service::dispose_expired(
            db,
            parse(&args)?,
            trolley_actor(user),
        )),
        "trolley_low_stock" => ok(trolley_service::low_stock(db)),
        "trolley_expiring_soon" => ok(trolley_service::expiring_soon(db)),
        "trolley_status" => ok(trolley_service::status(db)),
        "trolley_activity" => ok(trolley_service::activity(
            db,
            arg_optional_string(&args, "dateFrom")?,
            arg_optional_string(&args, "dateTo")?,
            arg_optional_i64(&args, "limit")?,
        )),
        "list_trolley_sources" => ok(trolley_service::list_sources(db)),
        "list_trolley_visit_options" => ok(trolley_service::list_visit_options(db)),
        "seed_trolley_items" => ok(trolley_service::seed_common_items(db, &user.username)),

        // Night pharmacy cycle (23:00 -> 08:00).
        "night_pharmacy_status" => ok(night::status(db)),
        "list_night_stock" => ok(night::stock(db)),
        "list_night_items" => ok(night::list_items(db)),
        "list_night_candidates" => ok(night::list_candidates(db)),
        "create_night_item" => ok(night::create_item(db, parse(&args)?, &user.username)),
        "update_night_item" => ok(night::update_item(db, arg_i64(&args, "id")?, parse(&args)?, &user.username)),
        "import_night_items" => ok(night::import_items(
            db,
            serde_json::from_value(arg(&args, "pharmacyItemIds")?)?,
            &user.username,
        )),
        "open_night_cycle" => ok(night::open_cycle(db, night_actor(user), false, arg_optional_string(&args, "notes")?)),
        "close_night_cycle" => ok(night::close_cycle(db, night_actor(user), false, arg_optional_string(&args, "notes")?)),
        "force_open_night_cycle" => ok(night::open_cycle(db, night_actor(user), true, arg_optional_string(&args, "notes")?)),
        "force_close_night_cycle" => ok(night::close_cycle(db, night_actor(user), true, arg_optional_string(&args, "notes")?)),
        "dispense_night" => ok(night::dispense(db, parse(&args)?, night_actor(user))),
        "discard_night_stock" => ok(night::discard_expired(db, parse(&args)?, night_actor(user))),
        "list_night_cycles" => ok(night::list_cycles(db, &arg_string(&args, "from")?, &arg_string(&args, "to")?)),
        "get_night_cycle" => ok(night::cycle_detail(db, arg_i64(&args, "id")?)),
        "night_pharmacy_discrepancies" => ok(night::discrepancies(
            db,
            &arg_string(&args, "from")?,
            &arg_string(&args, "to")?,
        )),
        "generate_night_pharmacy_report" => ok(night::night_pharmacy_report(db, parse(&args)?)),

        // Prescriptions.
        "list_prescriptions" => ok(prescription_service::list_for_visit_for(
            db,
            arg_i64(&args, "visitId")?,
            user,
        )),
        "list_patient_prescriptions" => ok(prescription_service::list_for_patient_for(
            db,
            arg_i64(&args, "patientId")?,
            user,
        )),
        "get_prescription_print_data" => ok(crate::services::prescription_print::data(
            db,
            user,
            arg_i64(&args, "visitId")?,
        )),
        "get_prescription" => ok(prescription_service::get_for(
            db,
            arg_i64(&args, "id")?,
            user,
        )),
        "create_prescription" => ok(prescription_service::create(db, parse(&args)?, user)),
        "update_prescription" => ok(prescription_service::update(
            db,
            arg_i64(&args, "id")?,
            parse(&args)?,
            user,
        )),
        "delete_prescription" => ok(prescription_service::delete(
            db,
            arg_i64(&args, "id")?,
            user,
        )),

        // Queue / tokens. The same role bridge and service functions are used
        // by the Tauri commands; only transport differs.
        "issue_token" => ok(queue_service::issue(db, user, parse(&args)?)),
        "create_reception_visit" => ok(reception_service::create(db, user, parse(&args)?)),
        "create_walkin_lab_visit" => ok(crate::services::walkin_lab_service::create(db, &state.events, user, parse(&args)?)),
        "get_walkin_lab_receipt_data" => ok(crate::services::walkin_lab_service::receipt::data(db, arg_i64(&args, "visitId")?)),
        "generate_walkin_lab_receipt_pdf" => ok(crate::services::walkin_lab_service::receipt::generate(db, arg_i64(&args, "visitId")?)
            .map(|path| path.to_string_lossy().into_owned())),
        "get_lab_turnaround_settings" => ok(crate::services::walkin_lab_service::turnaround_settings(db)),
        "save_lab_turnaround_settings" => ok(crate::services::walkin_lab_service::save_turnaround_settings(db, user, parse(&args)?)),
        "list_queue" => ok(queue_service::list_for(db, user, parse(&args)?)),
        "call_next_token" => ok(queue_service::call_next(
            db,
            user,
            arg_i64(&args, "doctor_id")?,
            &arg_string(&args, "business_date")?,
        )),
        "set_token_status" => ok(queue_service::set_status(db, user, parse(&args)?)),
        "recall_token" => ok(queue_service::recall(db, user, arg_i64(&args, "id")?)),
        "mark_token_done" => ok(queue_service::mark_done(db, user, arg_i64(&args, "id")?)),
        "skip_token" => ok(queue_service::skip(db, user, arg_i64(&args, "id")?)),
        "unskip_token" => ok(queue_service::unskip(db, user, arg_i64(&args, "id")?)),
        "cancel_token" => ok(queue_service::cancel(db, user, parse(&args)?)),
        "get_queue_for_date" => ok(queue_service::grouped(
            db,
            user,
            &arg_string(&args, "business_date")?,
        )),
        "generate_token_slip" => ok(
            token_slip_service::generate(db, arg_i64(&args, "visit_id")?)
                .map(|path| path.to_string_lossy().into_owned()),
        ),
        "mark_thermal_printed" => ok(token_slip_service::mark_printed(
            db,
            arg_i64(&args, "visit_id")?,
            &arg_string(&args, "kind")?,
            user,
        )
        .map(|_| true)),

        // Consultations and print readiness use the same clinical services.
        "get_consultation" => ok(consultation_service::get_for(
            db,
            arg_i64(&args, "visitId")?,
            user,
        )),
        "save_consultation" => ok(consultation_service::save(db, user, parse(&args)?)),
        "get_print_readiness" => ok(consultation_service::readiness_for(
            db,
            arg_i64(&args, "visitId")?,
            user,
        )),
        "get_suggestions" => ok(catalog::suggestions::list(
            db,
            &arg_string(&args, "category")?,
            arg_string(&args, "specialty").ok(),
            arg_string(&args, "q").ok(),
            arg_i64(&args, "limit").ok(),
        )),
        "create_suggestion" => ok(catalog::suggestions::create(
            db,
            &arg_string(&args, "category")?,
            &arg_string(&args, "text")?,
            arg_string(&args, "specialty").ok(),
            user.id,
        )),
        "record_suggestion_pick" => ok(catalog::suggestions::record_pick(db, arg_i64(&args, "id")?)),
        "review_lab_interpretation" => {
            let id = arg_i64(&args, "id")?;
            let reviewer_doctor_id = arg_i64(&args, "reviewerDoctorId")?;
            ok(crate::db::open(db).and_then(|connection| {
                catalog::interpretations::review(&connection, id, reviewer_doctor_id, &user.username)
            }))
        }
        "search_drugs" => ok(catalog::drugs::search(
            db,
            arg_string(&args, "q").ok(),
            Some(user.id),
            arg_i64(&args, "limit").ok(),
        )),
        "list_drug_alternatives" => ok(catalog::drugs::alternatives(db, &arg_string(&args, "genericName")?)),
        "record_drug_pick" => ok(catalog::drugs::record_pick(
            db,
            arg_i64(&args, "id")?,
            Some(user.id),
            arg_string(&args, "query").ok(),
        )),
        "record_name_pick" => ok(catalog::history::record(
            db,
            user.id,
            "name",
            arg_i64(&args, "id")?,
            &arg_string(&args, "query").unwrap_or_default(),
        )),
        // Sample tubes and external dispatch.
        "list_vial_types" => ok(vials::list_types(db, arg_bool(&args, "includeInactive").unwrap_or(false))),
        "save_vial_type" => ok(vials::save_type(db, user, arg_i64(&args, "id").ok(), parse(&args)?)),
        "get_lab_test_vials" => ok(vials::test_vials(db, arg_i64(&args, "labTestId")?)),
        "set_lab_test_vials" => ok(vials::set_test_vials(
            db,
            user,
            arg_i64(&args, "labTestId")?,
            serde_json::from_value(arg(&args, "vials")?)?,
        )),
        "get_vial_requirements" => ok(vials::collection::requirements(db, arg_i64(&args, "visitId")?)),
        "record_vial_collection" => ok(vials::collection::record(db, user, parse(&args)?)),
        "reject_vial" => ok(vials::collection::reject(db, user, arg_i64(&args, "id")?, &arg_string(&args, "reason")?)),
        "list_order_vials" => ok(vials::collection::for_order(db, arg_i64(&args, "labOrderId")?)),
        "list_vials_awaiting_dispatch" => ok(vials::dispatch::awaiting(db)),
        "list_external_dispatches" => ok(vials::dispatch::list(db, user, arg_string(&args, "status").ok())),
        "create_external_dispatch" => ok(vials::dispatch::create(db, user, parse(&args)?)),
        "mark_dispatch_received" => ok(vials::dispatch::finish(db, user, arg_i64(&args, "id")?, "received")),
        "cancel_external_dispatch" => ok(vials::dispatch::finish(db, user, arg_i64(&args, "id")?, "cancelled")),
        "list_lab_external_costs" => ok(vials::costs::list(db)),
        "set_lab_test_external_cost" => ok(vials::costs::set(
            db,
            user,
            arg_i64(&args, "labTestId")?,
            arg_i64(&args, "externalCostPaise")?,
        )),
        "record_dispatch_payment" => ok(vials::dispatch::pay(db, user, arg_i64(&args, "id")?, parse(&args)?)),
        "search_name_suggestions" => ok(catalog::names::search(
            db,
            arg_string(&args, "q").ok(),
            arg_string(&args, "gender").ok(),
            Some(user.id),
            arg_i64(&args, "limit").ok(),
        )),

        // PDF reports.
        "generate_shift_report" => ok(report_service::shift_report(db, arg_i64(&args, "shiftId")?)),
        "generate_daily_report" => ok(report_service::daily_report(
            db,
            &arg_string(&args, "date")?,
        )),
        "generate_monthly_report" => ok(report_service::monthly_report(
            db,
            &arg_string(&args, "month")?,
        )),
        "generate_doctor_performance_report" => {
            ok(report_service::doctor_performance_report(db, parse(&args)?))
        }
        "generate_expense_report" => ok(report_service::expense_report(db, parse(&args)?)),
        "generate_shift_history_report" => {
            ok(report_service::shift_history_report(db, parse(&args)?, user))
        }
        "generate_day_book_report" => ok(report_service::day_book_report(
            db,
            &arg_string(&args, "date")?,
        )),
        "generate_payslip_report" => ok(report_service::payslip_report(db, parse(&args)?)),
        "generate_payroll_summary_report" => ok(report_service::payroll_summary_report(
            db,
            &arg_string(&args, "month")?,
        )),

        // Search and shifts.
        "global_search" => ok(search_service::search_for(
            db,
            &arg_string(&args, "query")?,
            user,
        )),
        "get_current_shift" => ok(shift_service::context_for(db, user)),
        "get_active_shift" => ok(shift_service::active_for(db, user)),
        "pause_shift" => ok(shift_service::pause_shift(db, parse(&args)?, user)),
        "resume_shift" => ok(shift_service::resume_shift(db, parse(&args)?, user)),
        "get_shift_state" => ok(shift_service::get_shift_state(db, arg_i64(&args, "shiftId")?, user)),
        "list_shift_work" => ok(shift_service::list_work(db, parse(&args)?, user)),
        "get_cashier_shift" => ok(shift_service::cashier_for(db, user)),
        "list_active_shifts" => ok(shift_service::list_active_shifts(db, user)),
        "list_shifts_range" => ok(shift_service::list_shifts_range(db, parse(&args)?, user)),
        "force_pause_shift" => ok(shift_service::force_pause_shift(db, parse(&args)?, user)),
        "force_resume_shift" => ok(shift_service::force_resume_shift(db, parse(&args)?, user)),
        "force_close_shift" => ok(shift_service::force_close_shift(db, parse(&args)?, user)),
        "open_shift" => {
            let mut input: OpenShift = parse(&args)?;
            input.opened_by = Some(user.username.clone());
            ok(shift_service::open_for_signed_in(db, input))
        }
        "close_shift" => {
            let input: CloseShift = parse(&args)?;
            ok(shift_service::close_notifying(db, Some(&state.events), input, user, client_ip))
        }
        "resume_orphaned_shift" => ok(shift_service::resume_orphaned_shift(
            db,
            &state.events,
            arg_i64(&args, "shiftId")?,
            user,
        )),
        "close_orphaned_shift" => ok(shift_service::close_orphaned_shift(
            db,
            &state.events,
            parse(&args)?,
            user,
            client_ip,
        )),

        // Attendance and shift-close OTPs.
        "check_in" => ok(attendance_service::check_in(db, user, client_ip)),
        "check_out" => {
            let input: CheckOut = parse(&args)?;
            ok(attendance_service::check_out(
                db,
                user,
                &input.otp_code,
                client_ip,
            ))
        }
        "get_my_attendance" => ok(attendance_service::get_today(db, user.id)),
        "attendance_roster" => ok(attendance_service::roster(db)),
        "list_attendance" => ok(attendance_service::list_for_date_range(db, parse(&args)?)),
        "create_shift_close_otp" => {
            let input: CreateShiftCloseOtp = parse(&args)?;
            ok(otp_service::create_shift_close_otp(db, user, input.user_id))
        }
        // QR attendance (station codes, scans, admin overrides).
        "issue_attendance_qr" => {
            let input: IssueQrToken = parse(&args)?;
            ok(qr_attendance_service::issue_qr_token(db, user, &input.device_id))
        }
        "scan_attendance_qr" => ok(qr_attendance_service::scan(db, Some(&state.events), user, parse(&args)?, client_ip)),
        "get_my_attendance_state" => ok(qr_attendance_service::attendance_state(db, user.id)),
        "get_attendance_qr_settings" => ok(qr_attendance_service::settings(db)),
        "request_attendance_override" => {
            ok(qr_attendance_service::request_override(db, &state.events, user, parse(&args)?))
        }
        "cancel_attendance_override" => {
            ok(qr_attendance_service::cancel_override(db, user, arg_i64(&args, "id")?))
        }
        "list_attendance_overrides" => {
            let query: ListOverrides = parse(&args).unwrap_or_default();
            ok(qr_attendance_service::list_overrides(db, query))
        }
        "decide_attendance_override" => {
            ok(qr_attendance_service::decide_override(db, &state.events, user, parse(&args)?, client_ip))
        }
        "list_shifts" => ok(shift_service::list(db)),
        "delete_shift" => ok(shift_service::delete(
            db,
            arg_i64(&args, "id")?,
            &user.username,
        )),
        "list_shift_definitions" => ok(shift_definition_service::list(db)),
        "create_shift_definition" => ok(shift_definition_service::create(
            db,
            parse(&args)?,
            &user.username,
        )),
        "update_shift_definition" => {
            let id = arg_i64(&args, "id")?;
            ok(shift_definition_service::update(
                db,
                id,
                parse(&args)?,
                &user.username,
            ))
        }
        "delete_shift_definition" => ok(shift_definition_service::delete(
            db,
            arg_i64(&args, "id")?,
            &user.username,
        )),

        // Staff.
        "list_staff" => ok(staff_service::list(db)),
        "create_staff" => ok(staff_service::create(db, parse(&args)?)),
        "update_staff" => ok(staff_service::update(
            db,
            arg_i64(&args, "id")?,
            parse(&args)?,
        )),
        "deactivate_staff" => ok(staff_service::deactivate(db, arg_i64(&args, "id")?)),
        "reactivate_staff" => ok(staff_service::reactivate(db, arg_i64(&args, "id")?)),

        // Users.
        "list_users" => ok(user_service::list(db)),
        "create_user" => ok(user_service::create(db, user.id, parse(&args)?)),
        "update_user" => ok(user_service::update(
            db,
            user.id,
            arg_i64(&args, "id")?,
            parse(&args)?,
        )),
        "deactivate_user" => ok(user_service::deactivate(db, user.id, arg_i64(&args, "id")?)),
        "reset_user_password" => {
            let input: ResetUserPassword = parse(&args)?;
            ok(
                user_service::reset_password(db, user.id, arg_i64(&args, "id")?, input.password)
                    .map(|_| true),
            )
        }

        // Visits and charges.
        "list_visits" => ok(visit_service::list_for(
            db,
            arg_optional_i64(&args, "shiftId")?,
            user,
        )),
        "get_visit" => ok(visit_service::get_for(db, arg_i64(&args, "id")?, user)),
        "create_visit" => ok(visit_service::create_as(db, parse(&args)?, &user.username)),
        "set_visit_status" => ok(visit_service::set_status(
            db,
            arg_i64(&args, "id")?,
            parse(&args)?,
            Some(&user.username),
        )),
        "add_visit_charge" => ok(visit_service::add_charge(db, parse(&args)?, &user.username)),
        "record_payment" => ok(payment_service::record_payment(
            db,
            parse(&args)?,
            &user.username,
        )),
        "reverse_payment" => {
            let input: ReversePayment = parse(&args)?;
            ok(payment_service::reverse_payment(
                db,
                arg_i64(&args, "id")?,
                &input.reason,
                &user.username,
            ))
        }
        "void_visit_charge" => ok(payment_service::void_charge(
            db,
            arg_i64(&args, "id")?,
            parse(&args)?,
            &user.username,
        )),
        "get_charge_state" => ok(payment_service::get_charge_state(db, arg_i64(&args, "id")?)),
        "collect_bulk_payments" => ok(patient_billing_service::collect_bulk_payments(
            db,
            parse(&args)?,
            &user.username,
        )),
        "get_patient_billing_summary" => ok(patient_billing_service::get_summary(
            db,
            arg_i64(&args, "patient_id")?,
        )),
        "list_patient_charges" => ok(patient_billing_service::list_charges(
            db,
            arg_i64(&args, "patient_id")?,
            parse(&args)?,
        )),
        "list_patient_payments" => ok(patient_billing_service::list_payments(
            db,
            arg_i64(&args, "patient_id")?,
        )),
        "list_outstanding_patients" => ok(patient_billing_service::list_outstanding_patients(
            db,
            arg_optional_string(&args, "since")?,
        )),
        // Browsers download it from `/patient-statement` instead.
        "get_patient_statement_data" => {
            let range: crate::models::patient_billing::StatementRange = parse(&args)?;
            ok(patient_billing_service::statement_data(db, &range))
        }
        "generate_patient_statement_pdf" => {
            ok(patient_billing_service::statement_pdf(db, parse(&args)?))
        }
        "list_charge_payments" => ok(payment_service::payments_for_charge_history(
            db,
            arg_i64(&args, "id")?,
        )),
        "list_visit_payments" => ok(payment_service::list_payments_for_visit(
            db,
            arg_i64(&args, "id")?,
        )),
        "list_payments" => ok(payment_service::list_payments(db, parse(&args)?)),
        "get_payments_summary" => ok(payment_service::payments_summary_for_date(
            db,
            &arg_string(&args, "date")?,
        )),
        "get_shift_close_summary" => ok(payment_service::shift_close_summary(
            db,
            arg_i64(&args, "shiftId")?,
        )),
        "get_payment_preferences" => ok(payment_service::preferences(db)),
        "generate_raast_qr" => ok(raast_qr::generate(db, parse(&args)?)),
        "delete_visit_charge" => ok(visit_service::delete_charge(
            db,
            arg_i64(&args, "id")?,
            &user.username,
        )),
        "delete_visit" => ok(visit_service::delete_visit_as_admin(
            db,
            arg_i64(&args, "id")?,
            &user.username,
        )),

        // Doctor/staff shares (accrual on the visit business day; earnings_service).
        "get_doctor_compensation" => ok(earnings::doctor_compensation(db, arg_i64(&args, "doctorId")?)),
        "save_doctor_compensation" => ok(earnings::save_doctor_compensation(
            db,
            arg_i64(&args, "doctorId")?,
            parse(&args)?,
            &user.username,
        )),
        "get_staff_compensation" => ok(earnings::staff_compensation(db, arg_i64(&args, "staffId")?)),
        "save_staff_compensation" => ok(earnings::save_staff_compensation(
            db,
            arg_i64(&args, "staffId")?,
            parse(&args)?,
            &user.username,
        )),
        "get_all_earnings_for_date" => ok(earnings::all_for_date(db, arg_optional_string(&args, "date")?.as_deref())),
        "get_doctor_earnings_range" => ok(earnings::doctor_range(
            db,
            arg_i64(&args, "doctorId")?,
            arg_optional_string(&args, "from")?.as_deref(),
            arg_optional_string(&args, "to")?.as_deref(),
        )),
        "get_earnings_visits" => ok(earnings::visits_for(
            db,
            &arg_string(&args, "subjectType")?,
            arg_i64(&args, "subjectId")?,
            &arg_string(&args, "date")?,
            false,
        )),
        "get_my_earnings" => ok(earnings::my_earnings(
            db,
            user,
            arg_optional_string(&args, "from")?.as_deref(),
            arg_optional_string(&args, "to")?.as_deref(),
        )),
        "get_my_earnings_visits" => ok(earnings::my_visits(db, user, &arg_string(&args, "date")?)),

        // External lab referrals (IDC) and the WhatsApp share link.
        "create_referral_order" => ok(referral_service::create(db, &state.events, user, parse(&args)?)),
        "search_referral_patients" => ok(referral_service::search_patients(db, user, &arg_string(&args, "query")?)),
        "get_referral_share" => ok(referral_service::share_for(db, arg_i64(&args, "labOrderId")?)),
        "mark_referral_shared" => ok(referral_service::mark_shared(db, user, arg_i64(&args, "labOrderId")?)),
        "get_whatsapp_settings" => ok(referral_service::whatsapp_settings(db)),
        "save_whatsapp_settings" => ok(referral_service::save_whatsapp_settings(db, parse(&args)?, &user.username)),

        _ => Err(ApiError::not_found()),
    }
}

fn trolley_actor(user: &SessionUser) -> trolley_service::Actor<'_> {
    trolley_service::Actor { id: Some(user.id), name: &user.username }
}

fn night_actor(user: &SessionUser) -> night::Actor<'_> {
    night::Actor { id: Some(user.id), name: &user.username }
}

fn ok<T: Serialize>(result: Result<T, AppError>) -> Result<Value, ApiError> {
    Ok(serde_json::to_value(result?)?)
}

fn parse<T: DeserializeOwned>(args: &Value) -> Result<T, ApiError> {
    // Feature APIs send `{ input: {...} }` for Tauri; accept the same shape on
    // HTTP so both transports carry byte-identical payloads.
    let source = args
        .get("input")
        .filter(|value| value.is_object())
        .unwrap_or(args);
    Ok(serde_json::from_value(with_aliases(source.clone()))?)
}

fn arg(args: &Value, name: &str) -> Result<Value, ApiError> {
    let object = args
        .as_object()
        .ok_or_else(|| ApiError::bad_request("INVALID_ARGUMENT", "Arguments must be an object"))?;
    let nested = object.get("input").and_then(Value::as_object);
    let camel = snake_to_camel(name);
    object
        .get(name)
        .or_else(|| nested.and_then(|input| input.get(name)))
        .or_else(|| object.get(&camel))
        .or_else(|| nested.and_then(|input| input.get(&camel)))
        .cloned()
        .ok_or_else(|| ApiError::bad_request("INVALID_ARGUMENT", format!("missing {name}")))
}

fn as_i64(value: Value, name: &str) -> Result<i64, ApiError> {
    value
        .as_i64()
        .or_else(|| value.as_str().and_then(|text| text.trim().parse().ok()))
        .ok_or_else(|| {
            ApiError::bad_request("INVALID_ARGUMENT", format!("{name} must be an integer"))
        })
}

fn as_string(value: Value, name: &str) -> Result<String, ApiError> {
    if let Some(text) = value.as_str() {
        return Ok(text.to_owned());
    }
    if value.is_number() || value.is_boolean() {
        return Ok(value.to_string());
    }
    Err(ApiError::bad_request(
        "INVALID_ARGUMENT",
        format!("{name} must be a string"),
    ))
}

fn arg_i64(args: &Value, name: &str) -> Result<i64, ApiError> {
    as_i64(arg(args, name)?, name)
}

fn arg_bytes(args: &Value, name: &str) -> Result<Vec<u8>, ApiError> {
    let values = arg(args, name)?.as_array().cloned().ok_or_else(|| {
        ApiError::bad_request("INVALID_ARGUMENT", format!("{name} must be an array"))
    })?;
    values
        .into_iter()
        .map(|value| {
            value
                .as_u64()
                .and_then(|number| u8::try_from(number).ok())
                .ok_or_else(|| {
                    ApiError::bad_request(
                        "INVALID_ARGUMENT",
                        format!("{name} must contain byte values 0-255"),
                    )
                })
        })
        .collect()
}

fn arg_bool(args: &Value, name: &str) -> Result<bool, ApiError> {
    match arg(args, name)? {
        Value::Bool(value) => Ok(value),
        Value::Number(value) => match value.as_i64() {
            Some(0) => Ok(false),
            Some(1) => Ok(true),
            _ => Err(ApiError::bad_request(
                "INVALID_ARGUMENT",
                format!("{name} must be a boolean"),
            )),
        },
        Value::String(value) if value.eq_ignore_ascii_case("true") => Ok(true),
        Value::String(value) if value.eq_ignore_ascii_case("false") => Ok(false),
        _ => Err(ApiError::bad_request(
            "INVALID_ARGUMENT",
            format!("{name} must be a boolean"),
        )),
    }
}

fn arg_string(args: &Value, name: &str) -> Result<String, ApiError> {
    as_string(arg(args, name)?, name)
}

fn arg_optional_i64(args: &Value, name: &str) -> Result<Option<i64>, ApiError> {
    match arg(args, name) {
        Ok(value) if !value.is_null() => Ok(Some(as_i64(value, name)?)),
        _ => Ok(None),
    }
}

fn arg_optional_bool(args: &Value, name: &str) -> Result<Option<bool>, ApiError> {
    match arg(args, name) {
        Ok(value) if !value.is_null() => Ok(Some(value.as_bool().ok_or_else(|| {
            ApiError::bad_request("INVALID_ARGUMENT", format!("{name} must be true or false"))
        })?)),
        _ => Ok(None),
    }
}

/// An optional nested struct argument (`filter`), defaulting when absent.
fn optional_struct<T: DeserializeOwned + Default>(args: &Value, name: &str) -> Result<T, ApiError> {
    match arg(args, name) {
        Ok(value) if !value.is_null() => Ok(serde_json::from_value(with_aliases(value))?),
        _ => Ok(T::default()),
    }
}

fn arg_optional_string(args: &Value, name: &str) -> Result<Option<String>, ApiError> {
    match arg(args, name) {
        Ok(value) if !value.is_null() => Ok(Some(as_string(value, name)?)),
        _ => Ok(None),
    }
}

/// Accept both Tauri-style camelCase keys and snake_case command parameters,
/// so the same feature API payload works through either transport.
fn with_aliases(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut out = Map::new();
            for (key, value) in map {
                let value = with_aliases(value);
                out.insert(key.clone(), value.clone());
                let snake = camel_to_snake(&key);
                if snake != key && !out.contains_key(&snake) {
                    out.insert(snake, value.clone());
                }
                let camel = snake_to_camel(&key);
                if camel != key && !out.contains_key(&camel) {
                    out.insert(camel, value);
                }
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(items.into_iter().map(with_aliases).collect()),
        other => other,
    }
}

fn camel_to_snake(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 4);
    for (index, character) in value.chars().enumerate() {
        if character.is_uppercase() {
            if index > 0 {
                out.push('_');
            }
            out.extend(character.to_lowercase());
        } else {
            out.push(character);
        }
    }
    out
}

fn snake_to_camel(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut upper = false;
    for character in value.chars() {
        if character == '_' {
            upper = true;
        } else if upper {
            out.extend(character.to_uppercase());
            upper = false;
        } else {
            out.push(character);
        }
    }
    out
}

#[cfg(test)]
mod permission_tests;

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use crate::db::{self, AppState};
    use crate::models::patient::CreatePatient;
    use crate::models::role::{Capability, RoleProfile};
    use crate::models::shift::OpenShift;
    use crate::models::user::Role;
    use crate::services::{patient_service, shift_service, visit_service};

    use super::*;

    /// `with_aliases` sends both spellings of a key, so a serde alias on the
    /// field makes it a duplicate and every HTTP call fails.
    #[test]
    fn one_time_code_inputs_parse_from_http_payloads() {
        let envelope = |input: Value| serde_json::json!({ "input": input });
        let otp: CreateShiftCloseOtp =
            parse(&envelope(serde_json::json!({ "userId": 7 }))).expect("otp");
        assert_eq!(otp.user_id, 7);
        let out: CheckOut =
            parse(&envelope(serde_json::json!({ "otpCode": "123456" }))).expect("check out");
        assert_eq!(out.otp_code, "123456");
        let close: CloseShift = parse(&envelope(serde_json::json!({
            "shiftId": 1, "actualCashPaise": 0, "notes": null, "otpCode": "123456"
        })))
        .expect("close shift");
        assert_eq!(close.otp_code.as_deref(), Some("123456"));
    }

    /// Matrix tests run as a local (loopback) client.
    fn call(
        state: &AppState,
        user: &SessionUser,
        command: &str,
        args: Value,
    ) -> Result<Value, ApiError> {
        super::call(
            state,
            user,
            crate::services::lan_guard::loopback(),
            command,
            args,
        )
    }

    fn user(role: Role) -> SessionUser {
        SessionUser {
            id: 1,
            username: "tester".into(),
            full_name: "Tester".into(),
            role: RoleProfile::parse(role.as_str()).expect("profile"),
            role_code: role.as_str().into(),
            role_label: role.label().into(),
            permissions: Capability::ceiling(RoleProfile::parse(role.as_str()).expect("profile"))
                .to_vec(),
            staff_id: None,
            doctor_id: None,
        }
    }

    fn state() -> AppState {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        AppState {
            db_path: std::env::temp_dir().join(format!("bismi-dispatch-{unique}.db")),
            session: Arc::new(Mutex::new(None)),
            events: crate::services::events::EventBus::new(),
        }
    }

    #[test]
    fn doctor_and_lab_roles_are_forbidden_on_desk_and_finance_commands() {
        let state = state();
        let doctor = call(&state, &user(Role::Doctor), "list_expenses", Value::Null);
        assert_eq!(doctor.err().map(|error| error.status.as_u16()), Some(403));

        let lab = call(&state, &user(Role::Lab), "create_visit", Value::Null);
        assert_eq!(lab.err().map(|error| error.status.as_u16()), Some(403));

        let reception = call(&state, &user(Role::Reception), "list_expenses", Value::Null);
        assert_ne!(
            reception.err().map(|error| error.status.as_u16()),
            Some(403)
        );

        for command in [
            "issue_token",
            "list_queue",
            "call_next_token",
            "set_token_status",
        ] {
            let lab = call(&state, &user(Role::Lab), command, Value::Null);
            assert_eq!(lab.err().map(|error| error.status.as_u16()), Some(403));
        }
        let doctor_issue = call(&state, &user(Role::Doctor), "issue_token", Value::Null);
        assert_eq!(
            doctor_issue.err().map(|error| error.status.as_u16()),
            Some(403)
        );
        let reception_call = call(
            &state,
            &user(Role::Reception),
            "call_next_token",
            Value::Null,
        );
        assert_eq!(
            reception_call.err().map(|error| error.status.as_u16()),
            Some(403)
        );

        for role in [Role::Doctor, Role::Lab] {
            let packet = call(&state, &user(role), "print_packet", Value::Null);
            assert_eq!(packet.err().map(|error| error.status.as_u16()), Some(403));
        }
        let lab_consult = call(&state, &user(Role::Lab), "save_consultation", Value::Null);
        assert_eq!(
            lab_consult.err().map(|error| error.status.as_u16()),
            Some(403)
        );
        let doctor_refusal = call(&state, &user(Role::Doctor), "refuse_lab_item", Value::Null);
        assert_eq!(
            doctor_refusal.err().map(|error| error.status.as_u16()),
            Some(403)
        );
        for (role, cmd) in [
            (Role::Reception, "approve_print_request"),
            (Role::Doctor, "reject_print_request"),
            (Role::Doctor, "list_print_inbox"),
            (Role::Doctor, "list_ready_prescriptions"),
            (Role::Lab, "mark_printed"),
            (Role::Doctor, "generate_print_request_pdf"),
        ] {
            let denied = call(&state, &user(role), cmd, Value::Null);
            assert_eq!(
                denied.err().map(|error| error.status.as_u16()),
                Some(403),
                "{cmd}"
            );
        }
        // Clinical roles may submit their own documents; the service limits the kind.
        for (role, kind) in [(Role::Doctor, "prescription"), (Role::Lab, "lab_report")] {
            let payload = serde_json::json!({ "visitId": 1, "labOrderId": null, "kind": kind });
            let allowed = call(&state, &user(role), "request_print", payload);
            assert_ne!(
                allowed.err().map(|error| error.status.as_u16()),
                Some(403),
                "{kind}"
            );
        }
    }

    #[test]
    fn duty_and_notification_commands_are_role_gated() {
        let state = state();
        for command in ["list_on_duty_doctors"] {
            for role in [Role::Doctor, Role::Lab, Role::Pharmacy, Role::Accountant] {
                let denied = call(&state, &user(role), command, Value::Null);
                assert_eq!(
                    denied.err().map(|error| error.status.as_u16()),
                    Some(403),
                    "{command}"
                );
            }
            let desk = call(&state, &user(Role::Reception), command, Value::Null);
            assert_ne!(desk.err().map(|error| error.status.as_u16()), Some(403));
        }
        for command in ["list_doctor_notifications", "mark_doctor_notification_read"] {
            for role in [Role::Reception, Role::Lab, Role::Pharmacy, Role::Accountant] {
                let denied = call(&state, &user(role), command, Value::Null);
                assert_eq!(
                    denied.err().map(|error| error.status.as_u16()),
                    Some(403),
                    "{command}"
                );
            }
        }
        for role in [Role::Reception, Role::Lab, Role::Pharmacy, Role::Accountant] {
            let denied = call(&state, &user(role), "set_doctor_duty", Value::Null);
            assert_eq!(denied.err().map(|error| error.status.as_u16()), Some(403));
        }
    }

    #[test]
    fn lab_catalog_is_editable_by_lab_but_prices_remain_admin_only() {
        let state = state();
        for command in [
            "create_lab_test",
            "update_lab_test",
            "create_lab_profile",
            "update_lab_profile",
        ] {
            let doctor = call(&state, &user(Role::Doctor), command, Value::Null);
            assert_eq!(doctor.err().map(|error| error.status.as_u16()), Some(403));
            let lab = call(&state, &user(Role::Lab), command, Value::Null);
            assert_ne!(lab.err().map(|error| error.status.as_u16()), Some(403));
        }
        for role in [Role::Doctor, Role::Lab, Role::Reception] {
            let result = call(&state, &user(role), "set_lab_test_price", Value::Null);
            assert_eq!(result.err().map(|error| error.status.as_u16()), Some(403));
        }
        let admin = call(
            &state,
            &user(Role::Admin),
            "set_lab_test_price",
            Value::Null,
        );
        assert_ne!(admin.err().map(|error| error.status.as_u16()), Some(403));
    }

    #[test]
    fn nurse_cannot_reach_money_or_patient_search() {
        let state = state();
        db::run_migrations(&state.db_path).expect("migrations");
        for command in [
            "list_patient_charges",
            "get_patient_billing_summary",
            "list_invoices",
            "search_patients",
            "list_patients",
            "create_prescription",
            "record_lab_result",
            "record_pharmacy_movement",
            "create_reception_visit",
        ] {
            let result = call(&state, &user(Role::Nurse), command, Value::Null);
            assert_eq!(result.err().map(|error| error.status.as_u16()), Some(403), "{command}");
        }
        let wards = call(&state, &user(Role::Nurse), "list_nurse_wards", Value::Null);
        // Allowed command; the test nurse has no staff link, so the ward scope fails closed.
        assert_eq!(wards.err().map(|error| error.status.as_u16()), Some(403));
    }

    #[test]
    fn create_visit_accepts_the_web_input_envelope() {
        let state = state();
        db::run_migrations(&state.db_path).expect("migrations");
        let shift = shift_service::open(
            &state.db_path,
            OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-28".into(),
                opened_by: None,
                opening_cash_paise: 100_000,
            },
        )
        .expect("shift");
        let patient = patient_service::create_or_find(
            &state.db_path,
            CreatePatient {
                name: "Envelope Patient".into(),
                phone: None,
                alt_phone: None,
                cnic: None,
                cnic_reason: None,
                gender: None,
                date_of_birth: None,
                age_years: None,
                address: None,
                blood_group: None,
                allergies: None,
                chronic_conditions: None,
                notes: None,
            },
        )
        .expect("patient");

        let payload = serde_json::json!({
            "input": {
                "shiftId": shift.id,
                "patientId": patient.id,
                "doctorId": null,
                "notes": null
            }
        });
        let result = call(&state, &user(Role::Reception), "create_visit", payload);
        assert!(result.is_ok(), "{result:?}");
        let visits = visit_service::list(&state.db_path, Some(shift.id)).expect("visits");
        assert_eq!(visits.len(), 1);
        assert_eq!(visits[0].patient_id, Some(patient.id));
        assert_eq!(visits[0].shift_id, shift.id);
        std::fs::remove_file(&state.db_path).ok();
    }

    #[test]
    fn aliases_allow_camel_case_and_snake_case_payloads() {
        let payload = serde_json::json!({ "businessDate": "2026-11-27" });
        let aliased = with_aliases(payload);
        assert_eq!(aliased["businessDate"], "2026-11-27");
        assert_eq!(aliased["business_date"], "2026-11-27");
        assert_eq!(arg_string(&aliased, "business_date").unwrap(), "2026-11-27");
        assert_eq!(arg_string(&aliased, "businessDate").unwrap(), "2026-11-27");
    }

    #[test]
    fn unknown_commands_are_not_found() {
        let result = call(&state(), &user(Role::Admin), "drop_database", Value::Null);
        assert_eq!(result.err().map(|error| error.status.as_u16()), Some(404));
    }
}
