mod auth;
mod commands;
mod db;
mod desktop;
mod errors;
mod models;
mod native_notifications;
mod pdf_viewer;
mod reports;
mod server;
mod services;

use std::sync::{Arc, Mutex};

use tauri::Manager;

use crate::commands::roster::{
    bulk_assign_roster, delete_roster_entry, get_my_roster, get_today_roster, get_week_roster,
    list_roster, save_roster_entry,
};
use crate::commands::attendance::{
    attendance_roster, check_in, check_out, create_shift_close_otp, get_my_attendance,
    list_attendance,
};
use crate::commands::qr_attendance::{
    cancel_attendance_override, decide_attendance_override, get_attendance_qr_settings,
    get_my_attendance_state, issue_attendance_qr, list_attendance_overrides,
    request_attendance_override, scan_attendance_qr,
};
use crate::commands::audit::{list_audit_log, search_audit_log};
use crate::commands::auth::{
    change_password, get_auth_status, login, logout, restore_session, setup_admin,
};
use crate::commands::backup::{backup_database, restore_database};
use crate::commands::seed::{get_seed_status, is_bismi_seeded, seed_bismi_defaults};
use crate::commands::consultations::{get_consultation, get_print_readiness, save_consultation};
use crate::commands::vials::{
    cancel_external_dispatch, create_external_dispatch, get_lab_test_vials, get_vial_requirements,
    list_external_dispatches, list_order_vials, list_vial_types, list_vials_awaiting_dispatch,
    list_lab_external_costs, mark_dispatch_received, record_dispatch_payment, set_lab_test_external_cost, record_vial_collection, reject_vial, save_vial_type,
    set_lab_test_vials,
};
use crate::commands::catalog::{
    create_suggestion, get_suggestions, list_available_doctors, list_drug_alternatives, record_drug_pick,
    record_name_pick, record_suggestion_pick, review_lab_interpretation, search_drugs, search_name_suggestions,
};
use crate::commands::daily_records::{
    finalize_daily_record, get_daily_record, list_daily_records, reopen_daily_record,
    update_daily_record_notes,
};
use crate::commands::dashboard::get_dashboard_summary;
use crate::commands::doctors::{
    create_doctor, deactivate_doctor, list_doctors, list_on_duty_doctors, set_doctor_duty,
    update_doctor,
};
use crate::commands::expenses::{create_expense, delete_expense, list_expense_people, list_expenses};
use crate::commands::income::{create_income, delete_income, list_incomes};
use crate::commands::invoices::{
    generate_invoice_pdf, generate_invoice_receipt, get_invoice, list_invoices, print_packet,
};
use crate::commands::ipd::{
    admit_patient, create_bed, create_ward, discharge_patient, get_ipd_summary, list_admissions,
    list_bed_transfers, list_beds, list_wards, transfer_patient, update_bed, update_ward,
};
use crate::commands::iv::{
    convert_iv_to_ipd, create_iv_recording, generate_iv_slip_pdf, get_iv_slip_data,
    list_doctor_active_iv_orders, list_iv_additives, list_iv_fluids, list_patient_iv_recordings,
    list_pending_iv_recordings, list_visit_iv_recordings,
};
use crate::commands::labs::{
    bulk_update_lab_tests, clear_lab_result_override, delete_lab_test, seed_common_lab_tests,
    create_lab_intake, create_lab_order, create_lab_profile, create_lab_test,
    get_lab_history_for_report, get_lab_order, get_lab_profile, list_lab_orders, list_lab_profiles, list_lab_tests, list_patient_lab_orders,
    list_visit_lab_orders, record_lab_result, refuse_lab_item, set_lab_order_status,
    set_lab_test_price, update_lab_profile, update_lab_test,
};
use crate::commands::notifications::{
    call_role, call_staff, get_patient_lookup, list_call_targets, lookup_patients, list_doctor_notifications, list_notifications,
    mark_doctor_notification_read, mark_notification_read, notification_unread_count,
    set_notification_listener,
};
use crate::commands::gynec::{
    get_gynec_context, create_pregnancy, update_pregnancy, close_pregnancy, record_delivery, get_active_pregnancy, list_pregnancies, get_obstetric_record, get_admission_pregnancy, record_anc_visit, create_ultrasound_report, update_ultrasound_report, sign_ultrasound_report, reopen_ultrasound_report, add_ultrasound_images, remove_ultrasound_image, get_ultrasound_report, list_ultrasounds, get_ultrasound_image, generate_ultrasound_report, check_drug_pregnancy_safety, check_drugs_pregnancy_safety,
};
use crate::commands::bloodbank::{
    get_bloodbank_dashboard, get_bloodbank_settings, list_blood_units, blood_inventory_summary, blood_low_stock, blood_expiring_soon, receive_blood_units, discard_blood_unit, return_blood_unit, list_blood_requests, list_request_cross_matches, create_blood_request, cancel_blood_request, get_match_candidates, match_blood_units, verify_crossmatch, issue_blood_units, get_visit_blood, get_patient_blood, get_admission_blood, start_transfusion, end_transfusion, list_transfusions, review_transfusion_reaction, generate_crossmatch_report, generate_transfusion_record, generate_blood_issue_slip_pdf, print_blood_issue_slip, save_donor_screening, get_donor_screening, set_patient_hb,
};
use crate::commands::ot::{
    get_ot_settings, list_ot_rooms, list_ot_nurses, create_ot_room, update_ot_room, list_surgeries, get_surgery, get_ot_dashboard, ot_room_schedule, list_surgery_blood_requests, list_admission_surgeries, schedule_surgery, update_surgery, reschedule_surgery, postpone_surgery, cancel_surgery, set_surgery_charges, add_surgery_consumable, price_surgery_consumable, remove_surgery_consumable, update_surgical_checklist, start_surgery, save_operative_notes, complete_surgery, sign_surgery, reopen_surgery, add_post_op_round, upload_consent_scan, get_consent_scan, generate_operative_notes, generate_surgical_checklist, generate_ot_booking_slip, print_ot_booking_slip,
};
use crate::commands::nursing::{
    add_admission_note, add_iv_note, complete_home_visit_nurse, get_admission_detail,
    get_admission_orders, get_home_visit, get_iv_vitals, get_nurse_duty_status, list_active_iv_orders,
    list_admission_notes, list_iv_notes, list_my_home_visits, list_nurse_wards,
    list_on_duty_nurses, list_vitals, list_ward_admissions, list_ward_beds, list_ward_iv_orders,
    pause_iv_order, record_vitals, resume_iv_order, set_nurse_duty_status, start_home_visit_nurse,
    update_iv_status,
};
use crate::commands::opd_vitals::{
    get_opd_vitals_requirement, get_today_opd_vitals_queue, get_visit_vitals,
    get_vitals_thresholds, list_patient_vitals, record_opd_vitals,
};
use crate::commands::chat::{
    add_chat_member, chat_unread_counts, create_chat_group, delete_chat_message, edit_chat_message,
    list_chat_groups, list_chat_members, list_chat_messages, list_chat_users, mark_chat_read,
    remove_chat_member, send_chat_message,
};
use crate::commands::documents::{
    delete_document, get_document_path, list_patient_documents, list_recent_documents, list_visit_documents, save_generated_pdf,
    save_generated_pdf_file,
};
use crate::commands::tasks::{
    accept_task, cancel_task, complete_task, create_task, get_task, list_all_tasks,
    list_created_tasks, list_my_tasks, list_task_targets, reassign_task, start_task,
};
use crate::commands::owner::get_owner_ops;
use crate::commands::today::{get_admin_today_summary, get_appointments_for_date, list_frequent_lab_tests};
use crate::commands::patients::{
    check_patient_identity, create_patient, generate_patient_summary, get_patient,
    get_patient_history, get_patient_open_visit, import_patients, list_patients,
    list_recent_patients, search_patients, update_patient,
};
use crate::commands::patient_billing::{
    collect_bulk_payments, generate_patient_statement_pdf, get_patient_billing_summary,
    get_patient_statement_data,
    list_outstanding_patients, list_patient_charges, list_patient_payments,
};
use crate::commands::payments::{
    generate_raast_qr, get_charge_state, get_payment_preferences, get_payments_summary,
    get_shift_close_summary, list_charge_payments, list_payments, list_visit_payments,
    record_payment, reverse_payment, void_visit_charge,
};
use crate::commands::payroll::{create_salary_payment, delete_salary_payment, list_payroll};
use crate::commands::pdf::{
    create_template, delete_template, duplicate_template, export_template_json,
    get_active_template, get_template, import_template_json, list_templates,
    reload_builtin_templates, reset_template_to_builtin, save_pdf_and_open, save_pdf_bytes,
    set_active_template, update_template,
};
use crate::commands::pharmacy::{
    create_pharmacy_item, list_pharmacy_items, list_pharmacy_movements, pharmacy_low_stock_count,
    record_pharmacy_movement, update_pharmacy_item,
};
use crate::commands::night_pharmacy::{
    night_pharmacy_status, list_night_stock, list_night_items, list_night_candidates, create_night_item, update_night_item, import_night_items, open_night_cycle, close_night_cycle, force_open_night_cycle, force_close_night_cycle, dispense_night, discard_night_stock, list_night_cycles, get_night_cycle, night_pharmacy_discrepancies, generate_night_pharmacy_report,
};
use crate::commands::trolley::{
    list_trolley_items, get_trolley_item, create_trolley_item, update_trolley_item, deactivate_trolley_item, restock_trolley, consume_from_trolley, dispose_trolley_stock, trolley_low_stock, trolley_expiring_soon, trolley_status, trolley_activity, list_trolley_sources, list_trolley_visit_options, seed_trolley_items,
};
use crate::commands::prescriptions::{
    create_prescription, delete_prescription, get_prescription, get_prescription_print_data,
    list_patient_prescriptions,
    list_prescriptions, update_prescription,
};
use crate::commands::print_requests::{
    approve_print_request, generate_print_request_pdf, list_pending_print_requests,
    list_print_inbox, list_ready_prescriptions, mark_printed, poll_print_request, print_print_request_pdf,
    reject_print_request, request_print, save_print_request_pdf,
};
use crate::commands::printing::{
    generate_invoice_document, list_printers, open_windows_printer_settings, print_invoice_document,
    print_invoice_receipt, print_iv_slip, print_token_slip, test_print,
};
use crate::commands::queue::{
    call_next_token, get_queue_display, issue_token, list_queue, set_token_status,
};
use crate::commands::reception::{create_reception_visit, schedule_home_visit};
use crate::commands::desktop::{
    disable_autostart, dismiss_autostart_prompt, enable_autostart, get_desktop_prefs,
    is_autostart_enabled, set_minimize_to_tray,
};
use crate::commands::update::{apply_update, check_for_update, take_applied_update_version};
use crate::commands::referrals::{
    create_referral_order, get_referral_share, get_whatsapp_settings, mark_referral_shared,
    save_whatsapp_settings, search_referral_patients,
};
use crate::commands::earnings::{
    get_all_earnings_for_date, get_doctor_compensation, get_doctor_earnings_range,
    get_earnings_visits, get_my_earnings, get_my_earnings_visits, get_staff_compensation,
    save_doctor_compensation, save_staff_compensation,
};
use crate::commands::walkin_lab::{
    create_walkin_lab_visit, generate_walkin_lab_receipt_pdf, get_lab_turnaround_settings,
    get_walkin_lab_receipt_data, print_walkin_lab_receipt, save_lab_turnaround_settings,
};
use crate::commands::reports::{
    generate_daily_report, generate_day_book_report, generate_doctor_performance_report,
    generate_expense_report, generate_monthly_report, generate_payroll_summary_report,
    generate_shift_history_report,
    generate_payslip_report, generate_shift_report,
};
use crate::commands::permissions::{
    get_user_permissions, grant_permission, list_permission_audit, list_permissions,
    list_role_default_permissions, restore_role_default, revoke_role_default, revoke_user_grant,
};
use crate::commands::roles::{
    create_role, list_role_capability_changes, list_role_profiles, list_roles,
    undo_role_capability_change, update_role,
};
use crate::commands::search::global_search;
use crate::commands::settings::{
    get_home_visit_defaults, get_lan_info, get_local_ip, get_pdf_engine, get_print_preferences, list_pdf_engines,
    list_settings, set_pdf_engine, set_setting,
};
use crate::commands::shifts::{
    close_shift, create_shift_definition, delete_shift, delete_shift_definition, get_active_shift,
    get_current_shift, get_shift_state, list_shift_definitions, list_shift_work, list_shifts,
    open_shift, pause_shift, resume_shift, update_shift_definition, get_cashier_shift,
    list_active_shifts, list_shifts_range, force_pause_shift, force_resume_shift, force_close_shift,
    resume_orphaned_shift, close_orphaned_shift,
};
use crate::commands::staff::{
    create_staff, deactivate_staff, list_staff, reactivate_staff, update_staff,
};
use crate::commands::tokens::{
    cancel_token, generate_token_slip, get_queue_for_date, mark_thermal_printed, mark_token_done,
    recall_token, skip_token, unskip_token,
};
use crate::commands::users::{
    create_user, deactivate_user, list_users, reset_user_password, update_user,
};
use crate::commands::visits::{
    add_visit_charge, create_visit, delete_visit, delete_visit_charge, get_visit, list_visits,
    set_visit_status,
};
use crate::db::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    // Desktop: a second launch (shortcut while the tray copy runs) focuses the
    // running window instead of failing to bind port 3777. Must be first.
    #[cfg(desktop)]
    let builder = builder
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            desktop::window::show_main(app);
        }))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![desktop::MINIMIZED_ARG]),
        ))
        // Update checks/installs are a desktop-only, admin-triggered action
        // (no auto-check, no auto-install); mobile builds are pure LAN
        // clients of the desktop server and have no update path.
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init());
    builder
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(native_notifications::init())
        .plugin(pdf_viewer::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .setup(|app| {
            // Android/iOS builds are pure LAN clients of the desktop server:
            // no local SQLite, no embedded Axum. The SPA talks HTTP only.
            if cfg!(mobile) {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                }
                return Ok(());
            }
            let db_path = db::database_path()?;
            db::run_migrations(&db_path)?;
            services::lan_guard::init(&db_path);
            let state = AppState {
                db_path,
                session: Arc::new(Mutex::new(None)),
                events: services::events::EventBus::new(),
            };
            server::spawn(state.clone())?;
            // Startup sweep of abandoned shifts (a crash), then every 5 minutes.
            tauri::async_runtime::spawn(services::shift_service::worker::run(
                state.db_path.clone(),
            ));
            // Opens and closes the night pharmacy cycle on schedule, LAN server or not.
            tauri::async_runtime::spawn(services::night_pharmacy_service::worker::run(
                state.db_path.clone(),
                state.events.clone(),
            ));
            // Marks expired blood units hourly, LAN server or not.
            tauri::async_runtime::spawn(services::bloodbank_service::worker::run(
                state.db_path.clone(),
            ));
            // Expires overdue staff tasks every minute, LAN server or not.
            tauri::async_runtime::spawn(services::task_service::worker::run(
                state.db_path.clone(),
                state.events.clone(),
            ));
            #[cfg(desktop)]
            let server_running = server::server_config(&state.db_path)
                .map(|(enabled, _)| enabled)
                .unwrap_or(false);
            app.manage(state);
            // The window starts hidden (tauri.conf.json). Auto-start launches
            // with --minimized and stays in the tray; any other launch shows it.
            #[cfg(desktop)]
            {
                desktop::tray::build(app, server_running)?;
                if let Some(window) = app.get_webview_window(desktop::window::MAIN) {
                    desktop::window::install_close_handler(&window);
                }
                if !desktop::started_minimized() {
                    desktop::window::show_main(app.handle());
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_desktop_prefs,
            is_autostart_enabled,
            enable_autostart,
            disable_autostart,
            dismiss_autostart_prompt,
            set_minimize_to_tray,
            check_for_update,
            apply_update,
            take_applied_update_version,
            list_permissions,
            get_user_permissions,
            list_role_default_permissions,
            list_permission_audit,
            grant_permission,
            revoke_user_grant,
            revoke_role_default,
            restore_role_default,
            get_auth_status,
            restore_session,
            check_in,
            check_out,
            get_my_attendance,
            attendance_roster,
            list_attendance,
            create_shift_close_otp,
            issue_attendance_qr,
            scan_attendance_qr,
            get_my_attendance_state,
            get_attendance_qr_settings,
            request_attendance_override,
            cancel_attendance_override,
            list_attendance_overrides,
            decide_attendance_override,
            list_roster,
            get_week_roster,
            save_roster_entry,
            bulk_assign_roster,
            delete_roster_entry,
            get_my_roster,
            get_today_roster,
            list_settings,
            get_lan_info,
            get_local_ip,
            get_print_preferences,
            get_home_visit_defaults,
            get_pdf_engine,
            set_pdf_engine,
            list_pdf_engines,
            set_setting,
            list_templates,
            get_template,
            get_active_template,
            create_template,
            update_template,
            duplicate_template,
            delete_template,
            set_active_template,
            reset_template_to_builtin,
            import_template_json,
            export_template_json,
            reload_builtin_templates,
            save_pdf_bytes,
            save_pdf_and_open,
            list_audit_log,
            search_audit_log,
            backup_database,
            restore_database,
            seed_bismi_defaults,
            is_bismi_seeded,
            get_seed_status,
            global_search,
            get_dashboard_summary,
            get_owner_ops,
            get_admin_today_summary,
            get_appointments_for_date,
            list_frequent_lab_tests,
            setup_admin,
            login,
            logout,
            change_password,
            list_users,
            create_user,
            update_user,
            deactivate_user,
            reset_user_password,
            list_roles,
            list_role_profiles,
            create_role,
            update_role,
            list_role_capability_changes,
            undo_role_capability_change,
            list_expenses,
            create_expense,
            list_expense_people,
            delete_expense,
            list_incomes,
            create_income,
            delete_income,
            list_wards,
            create_ward,
            update_ward,
            list_beds,
            create_bed,
            update_bed,
            list_admissions,
            list_bed_transfers,
            get_ipd_summary,
            admit_patient,
            discharge_patient,
            transfer_patient,
            create_iv_recording,
            list_pending_iv_recordings,
            list_visit_iv_recordings,
            list_patient_iv_recordings,
            convert_iv_to_ipd,
            get_iv_slip_data,
            generate_iv_slip_pdf,
            list_iv_fluids,
            list_iv_additives,
            list_doctor_active_iv_orders,
            list_daily_records,
            get_daily_record,
            finalize_daily_record,
            reopen_daily_record,
            update_daily_record_notes,
            list_invoices,
            get_invoice,
            generate_invoice_pdf,
            generate_invoice_receipt,
            generate_invoice_document,
            print_invoice_receipt,
            print_invoice_document,
            print_token_slip,
            print_iv_slip,
            print_packet,
            list_printers,
            open_windows_printer_settings,
            test_print,
            list_pharmacy_items,
            pharmacy_low_stock_count,
            create_pharmacy_item,
            update_pharmacy_item,
            record_pharmacy_movement,
            list_pharmacy_movements,
            list_trolley_items,
            get_trolley_item,
            create_trolley_item,
            update_trolley_item,
            deactivate_trolley_item,
            restock_trolley,
            consume_from_trolley,
            dispose_trolley_stock,
            trolley_low_stock,
            trolley_expiring_soon,
            trolley_status,
            trolley_activity,
            list_trolley_sources,
            list_trolley_visit_options,
            seed_trolley_items,
            night_pharmacy_status,
            list_night_stock,
            list_night_items,
            list_night_candidates,
            create_night_item,
            update_night_item,
            import_night_items,
            open_night_cycle,
            close_night_cycle,
            force_open_night_cycle,
            force_close_night_cycle,
            dispense_night,
            discard_night_stock,
            list_night_cycles,
            get_night_cycle,
            night_pharmacy_discrepancies,
            generate_night_pharmacy_report,
            list_lab_tests,
            create_lab_test,
            update_lab_test,
            set_lab_test_price,
            delete_lab_test,
            bulk_update_lab_tests,
            seed_common_lab_tests,
            list_lab_profiles,
            get_lab_profile,
            create_lab_profile,
            update_lab_profile,
            list_lab_orders,
            list_visit_lab_orders,
            list_patient_lab_orders,
            get_lab_order,
            get_lab_history_for_report,
            create_lab_order,
            create_lab_intake,
            set_lab_order_status,
            record_lab_result,
            refuse_lab_item,
            clear_lab_result_override,
            request_print,
            list_pending_print_requests,
            approve_print_request,
            reject_print_request,
            poll_print_request,
            mark_printed,
            list_print_inbox,
            list_ready_prescriptions,
            generate_print_request_pdf,
            save_print_request_pdf,
            print_print_request_pdf,
            get_consultation,
            save_consultation,
            get_print_readiness,
            list_prescriptions,
            list_patient_prescriptions,
            get_prescription,
            get_prescription_print_data,
            create_prescription,
            update_prescription,
            delete_prescription,
            list_patients,
            search_patients,
            get_patient,
            create_patient,
            update_patient,
            check_patient_identity,
            list_recent_patients,
            get_patient_history,
            get_patient_open_visit,
            import_patients,
            generate_patient_summary,
            issue_token,
            create_reception_visit,
            schedule_home_visit,
            create_walkin_lab_visit,
            get_doctor_compensation,
            save_doctor_compensation,
            get_staff_compensation,
            save_staff_compensation,
            get_all_earnings_for_date,
            get_doctor_earnings_range,
            get_earnings_visits,
            get_my_earnings,
            get_my_earnings_visits,
            create_referral_order,
            search_referral_patients,
            get_referral_share,
            mark_referral_shared,
            get_whatsapp_settings,
            save_whatsapp_settings,
            get_walkin_lab_receipt_data,
            generate_walkin_lab_receipt_pdf,
            print_walkin_lab_receipt,
            get_lab_turnaround_settings,
            save_lab_turnaround_settings,
            list_queue,
            call_next_token,
            set_token_status,
            generate_token_slip,
            mark_thermal_printed,
            recall_token,
            mark_token_done,
            skip_token,
            unskip_token,
            cancel_token,
            get_queue_for_date,
            get_queue_display,
            list_doctors,
            create_doctor,
            update_doctor,
            deactivate_doctor,
            list_on_duty_doctors,
            list_available_doctors,
            review_lab_interpretation,
            get_suggestions,
            create_suggestion,
            record_suggestion_pick,
            search_drugs,
            list_drug_alternatives,
            record_drug_pick,
            record_name_pick,
            search_name_suggestions,
            list_vial_types,
            save_vial_type,
            get_lab_test_vials,
            set_lab_test_vials,
            get_vial_requirements,
            record_vial_collection,
            reject_vial,
            list_order_vials,
            list_vials_awaiting_dispatch,
            list_external_dispatches,
            create_external_dispatch,
            mark_dispatch_received,
            cancel_external_dispatch,
            record_dispatch_payment,
            list_lab_external_costs,
            set_lab_test_external_cost,
            set_doctor_duty,
            list_doctor_notifications,
            mark_doctor_notification_read,
            list_notifications,
            notification_unread_count,
            mark_notification_read,
            list_call_targets,
            call_staff,
            call_role,
            lookup_patients,
            get_patient_lookup,
            list_nurse_wards,
            list_ward_beds,
            list_ward_admissions,
            get_admission_detail,
            record_vitals,
            list_vitals,
            record_opd_vitals,
            get_visit_vitals,
            get_today_opd_vitals_queue,
            list_patient_vitals,
            get_vitals_thresholds,
            get_opd_vitals_requirement,
            list_active_iv_orders,
            get_admission_orders,
            update_iv_status,
            list_ward_iv_orders,
            pause_iv_order,
            resume_iv_order,
            add_iv_note,
            list_iv_notes,
            get_iv_vitals,
            create_task,
            list_task_targets,
            accept_task,
            start_task,
            complete_task,
            cancel_task,
            reassign_task,
            get_task,
            list_my_tasks,
            list_created_tasks,
            list_all_tasks,
            list_chat_groups,
            save_generated_pdf,
            save_generated_pdf_file,
            list_patient_documents,
            list_visit_documents,
            list_recent_documents,
            get_document_path,
            delete_document,
            list_chat_messages,
            send_chat_message,
            edit_chat_message,
            delete_chat_message,
            mark_chat_read,
            chat_unread_counts,
            list_chat_members,
            list_chat_users,
            create_chat_group,
            add_chat_member,
            remove_chat_member,
            list_admission_notes,
            add_admission_note,
            get_nurse_duty_status,
            set_nurse_duty_status,
            list_on_duty_nurses,
            start_home_visit_nurse,
            complete_home_visit_nurse,
            list_my_home_visits,
            get_home_visit,
            get_gynec_context,
            create_pregnancy,
            update_pregnancy,
            close_pregnancy,
            record_delivery,
            get_active_pregnancy,
            list_pregnancies,
            get_obstetric_record,
            get_admission_pregnancy,
            record_anc_visit,
            create_ultrasound_report,
            update_ultrasound_report,
            sign_ultrasound_report,
            reopen_ultrasound_report,
            add_ultrasound_images,
            remove_ultrasound_image,
            get_ultrasound_report,
            list_ultrasounds,
            get_ultrasound_image,
            generate_ultrasound_report,
            check_drug_pregnancy_safety,
            check_drugs_pregnancy_safety,
            get_bloodbank_dashboard,
            get_bloodbank_settings,
            list_blood_units,
            blood_inventory_summary,
            blood_low_stock,
            blood_expiring_soon,
            receive_blood_units,
            discard_blood_unit,
            return_blood_unit,
            list_blood_requests,
            list_request_cross_matches,
            create_blood_request,
            cancel_blood_request,
            get_match_candidates,
            match_blood_units,
            verify_crossmatch,
            issue_blood_units,
            get_visit_blood,
            get_patient_blood,
            get_admission_blood,
            start_transfusion,
            end_transfusion,
            list_transfusions,
            review_transfusion_reaction,
            generate_crossmatch_report,
            generate_transfusion_record,
            generate_blood_issue_slip_pdf,
            print_blood_issue_slip,
            save_donor_screening,
            get_donor_screening,
            set_patient_hb,
            get_ot_settings,
            list_ot_rooms,
            list_ot_nurses,
            create_ot_room,
            update_ot_room,
            list_surgeries,
            get_surgery,
            get_ot_dashboard,
            ot_room_schedule,
            list_surgery_blood_requests,
            list_admission_surgeries,
            schedule_surgery,
            update_surgery,
            reschedule_surgery,
            postpone_surgery,
            cancel_surgery,
            set_surgery_charges,
            add_surgery_consumable,
            price_surgery_consumable,
            remove_surgery_consumable,
            update_surgical_checklist,
            start_surgery,
            save_operative_notes,
            complete_surgery,
            sign_surgery,
            reopen_surgery,
            add_post_op_round,
            upload_consent_scan,
            get_consent_scan,
            generate_operative_notes,
            generate_surgical_checklist,
            generate_ot_booking_slip,
            print_ot_booking_slip,
            set_notification_listener,
            get_current_shift,
            get_active_shift,
            pause_shift,
            resume_shift,
            get_shift_state,
            list_shift_work,
            get_cashier_shift,
            list_active_shifts,
            list_shifts_range,
            force_pause_shift,
            force_resume_shift,
            force_close_shift,
            resume_orphaned_shift,
            close_orphaned_shift,
            open_shift,
            close_shift,
            list_shifts,
            list_shift_definitions,
            create_shift_definition,
            update_shift_definition,
            delete_shift_definition,
            delete_shift,
            list_staff,
            create_staff,
            update_staff,
            deactivate_staff,
            reactivate_staff,
            list_payroll,
            create_salary_payment,
            delete_salary_payment,
            list_visits,
            get_visit,
            create_visit,
            set_visit_status,
            add_visit_charge,
            delete_visit_charge,
            record_payment,
            collect_bulk_payments,
            get_patient_billing_summary,
            list_patient_charges,
            list_patient_payments,
            list_outstanding_patients,
            generate_patient_statement_pdf,
            get_patient_statement_data,
            reverse_payment,
            void_visit_charge,
            get_charge_state,
            list_charge_payments,
            list_visit_payments,
            list_payments,
            get_payments_summary,
            get_shift_close_summary,
            get_payment_preferences,
            generate_raast_qr,
            delete_visit,
            generate_shift_report,
            generate_daily_report,
            generate_monthly_report,
            generate_doctor_performance_report,
            generate_expense_report,
            generate_shift_history_report,
            generate_day_book_report,
            generate_payslip_report,
            generate_payroll_summary_report
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
