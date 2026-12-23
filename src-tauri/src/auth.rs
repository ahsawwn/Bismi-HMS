use crate::db::AppState;
use crate::errors::AppError;
use crate::models::role::Capability;
use crate::models::user::SessionUser;
use crate::services::{lan_guard, session_service};

pub mod permissions;
pub use permissions::require_with;

/// Capability groups mirror the editable permission sets in `role_permissions`.
/// A command maps to one group; a role's stored permissions decide membership.
pub const ALL_ROLES: [Capability; 1] = [Capability::Authenticated];
pub const ADMIN_ONLY: [Capability; 1] = [Capability::Admin];
pub const DESK_ROLES: [Capability; 1] = [Capability::Desk];
pub const QUEUE_ROLES: [Capability; 1] = [Capability::Queue];
pub const CONSULT_ROLES: [Capability; 1] = [Capability::Consult];
pub const FINANCE_ROLES: [Capability; 1] = [Capability::Finance];
pub const CLINICAL_READ_ROLES: [Capability; 1] = [Capability::ClinicalRead];
pub const PRESCRIBER_ROLES: [Capability; 1] = [Capability::Prescriber];
pub const LAB_ROLES: [Capability; 1] = [Capability::Lab];
pub const LAB_READ_ROLES: [Capability; 1] = [Capability::LabRead];
pub const PHARMACY_ROLES: [Capability; 1] = [Capability::Pharmacy];
/// Emergency trolley: pharmacy staff and the front desk (reception, admin).
pub const TROLLEY_ROLES: [Capability; 2] = [Capability::Pharmacy, Capability::Desk];
/// Night pharmacy: pharmacy staff and the front desk, who cover the night.
pub const NIGHT_PHARMACY_ROLES: [Capability; 2] = [Capability::Pharmacy, Capability::Desk];
/// Roles that work in shifts (hold a drawer or stock): open, pause, resume
/// and close their own shift.
pub const SHIFT_ROLES: [Capability; 3] = [Capability::Desk, Capability::Pharmacy, Capability::Finance];
pub const DUTY_ROLES: [Capability; 1] = [Capability::Duty];
pub const DOCTOR_READ_ROLES: [Capability; 1] = [Capability::DoctorRead];
pub const PRINT_REQUEST_ROLES: [Capability; 1] = [Capability::PrintRequest];
/// Ward nursing (nurse, admin). Nurse access is further ward-scoped in
/// `nursing_service::scope`.
pub const NURSING_ROLES: [Capability; 1] = [Capability::Nursing];
/// Vitals and nursing notes are also read on the desktop by clinical roles.
pub const NURSING_READ_ROLES: [Capability; 2] = [Capability::Nursing, Capability::ClinicalRead];
/// Nursing notes are written by the ward nurse or a doctor.
pub const NURSING_NOTE_ROLES: [Capability; 2] = [Capability::Nursing, Capability::Consult];
/// Recording OPD vitals: the ward nurse (and admin), union'd with the doctor
/// so a doctor can record them directly from the consult page. Never remove
/// Nursing here — nurses must keep recording vitals.
pub const OPD_VITALS_RECORD_ROLES: [Capability; 2] = [Capability::Nursing, Capability::Consult];
/// Staff calls: doctors and ward nurses.
pub const CALL_ROLES: [Capability; 2] = [Capability::Consult, Capability::Nursing];
/// Working a home visit: whichever of the assigned doctor or nurse actually
/// went (`nurse_duty_service::require_assigned` decides which, per visit).
pub const HOME_VISIT_ROLES: [Capability; 2] = [Capability::Nursing, Capability::Consult];
/// Blood bank page (inventory, requests, transfusions): lab and the desk.
pub const BLOODBANK_ROLES: [Capability; 2] = [Capability::Lab, Capability::Desk];
/// A visit's or patient's blood records; nurses are ward-scoped in the service.
pub const BLOOD_VISIT_READ_ROLES: [Capability; 4] =
    [Capability::Lab, Capability::Desk, Capability::ClinicalRead, Capability::Nursing];
/// Raising a cross-match request: a doctor or the desk.
pub const BLOOD_REQUEST_ROLES: [Capability; 2] = [Capability::Prescriber, Capability::Desk];
/// Cancelling one: the requesters or the lab.
pub const BLOOD_CANCEL_ROLES: [Capability; 3] = [Capability::Prescriber, Capability::Desk, Capability::Lab];
/// Starting/ending a transfusion at the bedside: ward nurse or doctor.
pub const TRANSFUSION_ROLES: [Capability; 2] = [Capability::Nursing, Capability::Consult];
/// Surgery / OT reads: doctors, the desk, admin (clinical read) and nurses
/// (OT nurses or the patient's ward, scoped in ot_service).
pub const OT_READ_ROLES: [Capability; 2] = [Capability::ClinicalRead, Capability::Nursing];
/// Booking, editing, postponing, cancelling, consumables: doctors and the desk.
pub const OT_SCHEDULE_ROLES: [Capability; 2] = [Capability::Consult, Capability::Desk];
/// In theatre (start, operative notes, complete, sign, reopen): doctors (and admin).
pub const OT_SURGEON_ROLES: [Capability; 1] = [Capability::Consult];
/// Safety checklist phases: doctors and nurses.
pub const OT_CHECKLIST_ROLES: [Capability; 2] = [Capability::Consult, Capability::Nursing];
/// Post-op rounds: ward nurses (and admin).
pub const OT_ROUND_ROLES: [Capability; 1] = [Capability::Nursing];
/// Obstetric / gynec reads: clinical readers and ward nurses (ward-scoped in gynec_service).
pub const GYNEC_READ_ROLES: [Capability; 2] = [Capability::ClinicalRead, Capability::Nursing];
/// Obstetric writes: doctors (gynec specialty enforced in gynec_service::access) and admin.
pub const GYNEC_WRITE_ROLES: [Capability; 1] = [Capability::Consult];
/// Pregnancy drug advice: anyone who writes or reads prescriptions.
pub const GYNEC_DRUG_ROLES: [Capability; 3] = [Capability::Consult, Capability::Prescriber, Capability::ClinicalRead];

/// Creating staff tasks: doctors and the desk (admin has both).
/// Patient document library: anyone who generates or reads patient paper.
/// Patient scope and money kinds are checked in `document_service`.
pub const DOCUMENT_ROLES: [Capability; 5] =
    [Capability::Desk, Capability::Finance, Capability::ClinicalRead, Capability::LabRead, Capability::Nursing];
/// Referral WhatsApp link: the lab that ordered it, or the desk that collects.
pub const REFERRAL_SHARE_ROLES: [Capability; 2] = [Capability::Lab, Capability::Desk];
pub const TASK_CREATE_ROLES: [Capability; 2] = [Capability::Consult, Capability::Desk];
/// Consult text library and drug catalogue reads: anyone who writes consults
/// or prescriptions. Picks and new phrases are the doctor's (CONSULT_ROLES).
pub const CONSULT_LIBRARY_ROLES: [Capability; 2] = [Capability::Consult, Capability::Prescriber];
/// Drawing and dispatching sample tubes: the lab bench and the desk.
pub const VIAL_ROLES: [Capability; 2] = [Capability::Lab, Capability::Desk];
/// A lab order's tubes are also shown to lab readers (doctors' result view).
pub const VIAL_READ_ROLES: [Capability; 2] = [Capability::LabRead, Capability::Desk];

/// HTTP command names resolve to the same capability groups used by Tauri
/// commands. Unknown names are rejected by the dispatcher rather than opening
/// access to everyone.
pub fn capabilities_for(command: &str) -> Option<&'static [Capability]> {
    let capabilities: &'static [Capability] = match command {
        // Payroll and generated reports are administrative only; finance staff
        // still handle invoices, income, expenses and the day book.
        "list_payroll" | "create_salary_payment" | "delete_salary_payment"
        | "generate_shift_report" | "generate_daily_report" | "generate_monthly_report"
        | "generate_doctor_performance_report" | "generate_expense_report"
        | "generate_day_book_report" | "generate_payslip_report"
        | "generate_payroll_summary_report" | "generate_shift_history_report" | "list_audit_log" | "search_audit_log"
        | "list_settings" | "import_patients" | "get_lan_info" | "set_setting" | "backup_database" | "restore_database"
        | "list_printers" | "open_windows_printer_settings" | "test_print"
        | "seed_bismi_defaults" | "is_bismi_seeded" | "get_seed_status"
        | "finalize_daily_record" | "reopen_daily_record"
        | "update_daily_record_notes" | "create_doctor" | "update_doctor"
        | "deactivate_doctor" | "set_lab_test_price" | "list_staff"
        | "create_staff" | "update_staff" | "deactivate_staff" | "reactivate_staff"
        | "list_users" | "create_user" | "update_user" | "deactivate_user"
        | "reset_user_password" | "get_owner_ops" | "list_attendance"
        | "create_shift_definition" | "update_shift_definition" | "delete_shift_definition"
        | "delete_shift" | "delete_visit_charge" | "delete_visit" | "delete_expense"
        | "delete_income" | "list_roles" | "list_role_profiles" | "create_role"
        | "update_role" | "list_role_capability_changes" | "undo_role_capability_change"
        | "create_template" | "update_template" | "duplicate_template" | "delete_template"
        | "set_active_template" | "reset_template_to_builtin" | "import_template_json"
        | "export_template_json" | "reload_builtin_templates"
        | "set_pdf_engine" | "list_pdf_engines"
        // Deletes are admin-only; reception sets a day to "off" instead.
        | "delete_roster_entry"
        | "seed_trolley_items"
        // Night pharmacy escape hatches and its PDF.
        | "force_open_night_cycle" | "force_close_night_cycle"
        | "generate_night_pharmacy_report"
        // Doctor/staff shares: config and the end-of-day ledger.
        | "get_doctor_compensation" | "save_doctor_compensation" | "get_staff_compensation"
        | "save_staff_compensation" | "get_all_earnings_for_date" | "get_doctor_earnings_range"
        | "get_earnings_visits" => &ADMIN_ONLY,
        // Everyone reads only their own earnings (resolved from the session).
        "get_my_earnings" | "get_my_earnings_visits" => &ALL_ROLES,
        // External lab referrals (lab_only tests are refused on every other order path).
        "create_referral_order" | "search_referral_patients" => &LAB_ROLES,
        // Consult typing helpers (no patient data, no money).
        "get_suggestions" | "search_drugs" | "list_drug_alternatives" => &CONSULT_LIBRARY_ROLES,
        "create_suggestion" | "record_suggestion_pick" | "record_drug_pick" => &CONSULT_ROLES,
        "search_name_suggestions" | "record_name_pick" => &ALL_ROLES,
        "list_available_doctors" => &DESK_ROLES,
        // Sample tubes (vial_service). Dispatch cost is booked by the desk only.
        "list_vial_types" | "get_lab_test_vials" => &ALL_ROLES,
        "save_vial_type" | "set_lab_test_vials" | "reject_vial" => &LAB_ROLES,
        "get_vial_requirements" | "record_vial_collection" | "list_vials_awaiting_dispatch"
        | "list_external_dispatches" | "create_external_dispatch" | "mark_dispatch_received"
        | "cancel_external_dispatch" => &VIAL_ROLES,
        "list_order_vials" => &VIAL_READ_ROLES,
        "record_dispatch_payment" => &DESK_ROLES,
        "list_lab_external_costs" | "set_lab_test_external_cost" => &ADMIN_ONLY,
        "get_referral_share" | "mark_referral_shared" => &REFERRAL_SHARE_ROLES,
        "get_whatsapp_settings" | "save_whatsapp_settings" => &ADMIN_ONLY,

        "create_patient" | "update_patient" | "check_patient_identity"
        | "get_patient_open_visit" | "generate_patient_summary" | "create_visit" | "set_visit_status"
        | "add_visit_charge" | "record_payment" | "collect_bulk_payments" | "reverse_payment" | "void_visit_charge"
        | "get_payment_preferences" | "generate_raast_qr" | "create_ward" | "update_ward"
        | "create_bed" | "update_bed" | "admit_patient" | "discharge_patient"
        | "transfer_patient" | "get_print_preferences" | "get_home_visit_defaults"
        | "get_admin_today_summary" | "get_appointments_for_date" | "list_pending_iv_recordings"
        | "convert_iv_to_ipd" | "get_iv_slip_data" | "generate_iv_slip_pdf" | "print_iv_slip"
        | "attendance_roster" | "create_shift_close_otp"
        | "list_roster" | "get_week_roster" | "save_roster_entry" | "bulk_assign_roster" => &DESK_ROLES,

        "list_daily_records" | "get_daily_record" | "get_dashboard_summary" | "list_expenses" | "list_expense_people"
        | "create_expense" | "list_incomes" | "create_income"
        | "list_invoices" | "get_invoice" | "generate_invoice_pdf"
        | "generate_invoice_receipt" | "generate_invoice_document"
        // Desktop-only print commands have no HTTP dispatcher arm.
        | "print_invoice_receipt" | "print_invoice_document" | "global_search"
        | "get_active_shift" | "list_shifts" | "get_charge_state" | "list_charge_payments"
        | "list_visit_payments" | "list_payments" | "get_payments_summary"
        | "get_patient_billing_summary" | "list_patient_charges" | "list_patient_payments"
        | "list_outstanding_patients" | "generate_patient_statement_pdf"
        | "get_patient_statement_data"
        | "get_shift_close_summary" => &FINANCE_ROLES,
        // Non-admins need the attendance station's QR (or an OTP fallback); enforced in shift_service.
        "open_shift" | "close_shift" | "pause_shift" | "resume_shift" | "get_cashier_shift"
        | "resume_orphaned_shift" | "close_orphaned_shift" => &SHIFT_ROLES,
        "list_active_shifts" | "list_shifts_range" | "force_pause_shift" | "force_resume_shift"
        | "force_close_shift" => &ADMIN_ONLY,
        "get_current_shift" | "get_shift_state" | "list_shift_work" | "list_shift_definitions"
        | "list_templates" | "get_template" | "get_active_template"
        | "get_pdf_engine" | "save_pdf_bytes" => &ALL_ROLES,

        "list_patients" | "search_patients" | "get_patient" | "list_recent_patients"
        | "get_patient_history" | "list_patient_iv_recordings" | "list_visits" | "get_visit"
        | "get_consultation" | "get_print_readiness" | "list_wards" | "list_beds"
        | "list_admissions" | "list_bed_transfers" | "get_ipd_summary"
        | "list_visit_iv_recordings" | "get_prescription_print_data" => &CLINICAL_READ_ROLES,

        "create_lab_order" | "list_prescriptions" | "list_patient_prescriptions"
        | "get_prescription" | "create_prescription" | "update_prescription"
        | "delete_prescription" | "create_iv_recording" | "list_iv_fluids" | "list_iv_additives"
        | "list_doctor_active_iv_orders" => &PRESCRIBER_ROLES,

        "delete_lab_test" | "seed_common_lab_tests" | "review_lab_interpretation" => &ADMIN_ONLY,
        "create_lab_test" | "update_lab_test" | "create_lab_profile" | "update_lab_profile"
        | "bulk_update_lab_tests"
        | "create_lab_intake" | "set_lab_order_status" | "record_lab_result" | "refuse_lab_item"
        | "clear_lab_result_override" => {
            &LAB_ROLES
        }
        "request_print" => &PRINT_REQUEST_ROLES,
        "poll_print_request" | "mark_printed" | "list_print_inbox" | "list_ready_prescriptions"
        | "generate_print_request_pdf"
        // These two are desktop-only Tauri commands. They have no HTTP dispatcher
        // arm, so a LAN phone can download a PDF but cannot drive the host printer.
        | "save_print_request_pdf" | "print_print_request_pdf" => &DESK_ROLES,
        "list_pending_print_requests" | "approve_print_request" | "reject_print_request" => {
            &LAB_ROLES
        }

        "list_lab_tests" | "list_lab_profiles" | "get_lab_profile" | "list_lab_orders"
        | "list_visit_lab_orders" | "list_patient_lab_orders" | "get_lab_order" | "get_lab_history_for_report"
        | "list_frequent_lab_tests" => {
            &LAB_READ_ROLES
        }

        "list_pharmacy_items" | "pharmacy_low_stock_count" | "create_pharmacy_item"
        | "update_pharmacy_item" | "record_pharmacy_movement" | "list_pharmacy_movements" => {
            &PHARMACY_ROLES
        }

        "list_trolley_items" | "get_trolley_item" | "create_trolley_item"
        | "update_trolley_item" | "deactivate_trolley_item" | "restock_trolley"
        | "consume_from_trolley" | "dispose_trolley_stock" | "trolley_low_stock"
        | "trolley_expiring_soon" | "trolley_status" | "trolley_activity"
        | "list_trolley_sources" | "list_trolley_visit_options" => &TROLLEY_ROLES,

        "night_pharmacy_status" | "list_night_stock" | "list_night_items"
        | "open_night_cycle" | "close_night_cycle" | "dispense_night" | "discard_night_stock"
        | "list_night_cycles" | "get_night_cycle" | "night_pharmacy_discrepancies" => {
            &NIGHT_PHARMACY_ROLES
        }
        "list_night_candidates" | "create_night_item" | "update_night_item"
        | "import_night_items" => &PHARMACY_ROLES,

        "save_consultation" => &CONSULT_ROLES,
        "print_packet" | "issue_token" | "create_reception_visit" | "create_walkin_lab_visit"
        | "get_walkin_lab_receipt_data" | "generate_walkin_lab_receipt_pdf"
        // Desktop-only print command; no HTTP dispatcher arm.
        | "print_walkin_lab_receipt" => &DESK_ROLES,
        "get_lab_turnaround_settings" | "save_lab_turnaround_settings" => &ADMIN_ONLY,
        "list_queue" | "set_token_status" | "get_queue_for_date" => &QUEUE_ROLES,
        "call_next_token" | "recall_token" | "mark_token_done" => &CONSULT_ROLES,
        "skip_token" | "unskip_token" | "cancel_token" | "generate_token_slip"
        | "mark_thermal_printed" | "print_token_slip" => &DESK_ROLES,

        "list_doctors" | "change_password" | "check_in" | "check_out"
        | "get_my_attendance" | "get_my_roster" | "get_today_roster" => &ALL_ROLES,
        // QR attendance: anyone scans; the station issues codes; admins decide overrides.
        "scan_attendance_qr" | "get_my_attendance_state" | "get_attendance_qr_settings"
        | "request_attendance_override" | "cancel_attendance_override" => &ALL_ROLES,
        "issue_attendance_qr" => &DESK_ROLES,
        "list_attendance_overrides" | "decide_attendance_override" => &ADMIN_ONLY,
        "list_on_duty_doctors" => &DESK_ROLES,
        "set_doctor_duty" => &DUTY_ROLES,
        "list_doctor_notifications" | "mark_doctor_notification_read" => &DOCTOR_READ_ROLES,
        // Every signed-in user reads only their own notification center.
        "list_notifications" | "mark_notification_read" | "notification_unread_count" => {
            &ALL_ROLES
        }
        "call_staff" | "call_role" | "list_call_targets" => &CALL_ROLES,
        // Ward nursing (phone-only nurse role).
        "list_nurse_wards" | "list_ward_beds" | "list_ward_admissions" | "record_vitals"
        | "list_active_iv_orders" | "get_admission_orders" | "update_iv_status"
        | "list_ward_iv_orders" | "pause_iv_order" | "resume_iv_order" => &NURSING_ROLES,
        "get_admission_detail" | "list_vitals" | "list_admission_notes" | "list_iv_notes"
        | "get_iv_vitals" => &NURSING_READ_ROLES,
        // Nurse duty pause/resume and home-visit start/complete: the nurse's
        // own screen. Reception's on-duty picker is a desk read.
        "get_nurse_duty_status" | "set_nurse_duty_status" | "list_my_home_visits" => &NURSING_ROLES,
        "start_home_visit_nurse" | "complete_home_visit_nurse" | "get_home_visit" => &HOME_VISIT_ROLES,
        "list_on_duty_nurses" => &DESK_ROLES,
        "schedule_home_visit" => &DESK_ROLES,
        // OPD vitals: nurses (and admin) record, or a doctor records directly;
        // clinical readers see this visit's and the mandatory-vitals setting.
        "record_opd_vitals" => &OPD_VITALS_RECORD_ROLES,
        "get_today_opd_vitals_queue" => &NURSING_ROLES,
        "get_visit_vitals" | "list_patient_vitals" | "get_vitals_thresholds"
        | "get_opd_vitals_requirement" => &NURSING_READ_ROLES,
        "add_admission_note" | "add_iv_note" => &NURSING_NOTE_ROLES,
        // Blood bank (compatibility, verification and expiry enforced in bloodbank_service).
        "get_bloodbank_dashboard" | "list_blood_units" | "list_blood_requests"
        | "list_request_cross_matches" | "list_transfusions" | "blood_inventory_summary"
        | "blood_low_stock" | "blood_expiring_soon" | "generate_crossmatch_report"
        | "generate_transfusion_record" | "generate_blood_issue_slip_pdf"
        | "print_blood_issue_slip" => &BLOODBANK_ROLES,
        "get_bloodbank_settings" => &ALL_ROLES,
        "get_visit_blood" | "get_patient_blood" => &BLOOD_VISIT_READ_ROLES,
        "create_blood_request" => &BLOOD_REQUEST_ROLES,
        "cancel_blood_request" => &BLOOD_CANCEL_ROLES,
        "receive_blood_units" | "get_match_candidates" | "match_blood_units" | "verify_crossmatch"
        | "issue_blood_units" | "discard_blood_unit" | "return_blood_unit"
        | "save_donor_screening" | "set_patient_hb" => &LAB_ROLES,
        "get_donor_screening" => &BLOODBANK_ROLES,
        "get_admission_blood" => &NURSING_ROLES,
        "start_transfusion" | "end_transfusion" => &TRANSFUSION_ROLES,
        "review_transfusion_reaction" => &ADMIN_ONLY,
        // Surgery / OT (checklist gates, overlap and signature lock enforced in ot_service).
        "get_ot_settings" => &ALL_ROLES,
        "list_ot_rooms" | "list_ot_nurses" | "list_surgeries" | "get_surgery" | "get_ot_dashboard"
        | "ot_room_schedule" | "list_surgery_blood_requests" | "get_consent_scan"
        | "generate_operative_notes" | "generate_surgical_checklist" | "generate_ot_booking_slip" => &OT_READ_ROLES,
        "create_ot_room" | "update_ot_room" | "remove_surgery_consumable" => &ADMIN_ONLY,
        "schedule_surgery" | "update_surgery" | "reschedule_surgery" | "postpone_surgery" | "cancel_surgery"
        | "add_surgery_consumable" | "upload_consent_scan" => &OT_SCHEDULE_ROLES,
        "set_surgery_charges" | "price_surgery_consumable" | "print_ot_booking_slip" => &DESK_ROLES,
        "start_surgery" | "save_operative_notes" | "complete_surgery" | "sign_surgery" | "reopen_surgery" => &OT_SURGEON_ROLES,
        "update_surgical_checklist" => &OT_CHECKLIST_ROLES,
        "add_post_op_round" | "list_admission_surgeries" => &OT_ROUND_ROLES,
        // Gynec / OB (specialty gate, signed-report lock and nurse ward scope in gynec_service).
        "get_gynec_context" | "get_active_pregnancy" | "list_pregnancies" | "get_obstetric_record"
        | "get_ultrasound_report" | "list_ultrasounds" | "get_ultrasound_image"
        | "generate_ultrasound_report" => &GYNEC_READ_ROLES,
        "create_pregnancy" | "update_pregnancy" | "close_pregnancy" | "record_delivery" | "record_anc_visit"
        | "create_ultrasound_report" | "update_ultrasound_report" | "sign_ultrasound_report"
        | "reopen_ultrasound_report" | "add_ultrasound_images" | "remove_ultrasound_image" => &GYNEC_WRITE_ROLES,
        "get_admission_pregnancy" => &NURSING_ROLES,
        "check_drug_pregnancy_safety" | "check_drugs_pregnancy_safety" => &GYNEC_DRUG_ROLES,
        // Staff tasks: anyone signed in works the tasks offered to them (eligibility,
        // creator/admin cancel and admin reassign are checked in task_service).
        "list_my_tasks" | "list_created_tasks" | "get_task" | "accept_task" | "start_task"
        | "complete_task" | "cancel_task" => &ALL_ROLES,
        "create_task" | "list_task_targets" => &TASK_CREATE_ROLES,
        "reassign_task" | "list_all_tasks" => &ADMIN_ONLY,
        // Chat: every signed-in role; membership, sender and windows are
        // checked in chat_service.
        "list_chat_groups" | "list_chat_messages" | "send_chat_message" | "edit_chat_message"
        | "delete_chat_message" | "mark_chat_read" | "chat_unread_counts" | "list_chat_members"
        | "list_chat_users" | "create_chat_group" | "add_chat_member" | "remove_chat_member" => &ALL_ROLES,
        // Patient document library (get_document_path and save_generated_pdf_file
        // are desktop-host only and have no HTTP route).
        "save_generated_pdf" | "list_patient_documents" | "list_visit_documents" | "list_recent_documents" => {
            &DOCUMENT_ROLES
        }
        "delete_document" => &ADMIN_ONLY,
        // The doctor's phone patient lookup (reads follow doctor_scope::read_scope).
        "lookup_patients" | "get_patient_lookup" => &CLINICAL_READ_ROLES,
        // Permissions layer: anyone reads the catalogue and their own set
        // (others' only for admins, in permission_service); changes are admin-only.
        "list_permissions" | "get_user_permissions" => &ALL_ROLES,
        "list_role_default_permissions" | "list_permission_audit" | "grant_permission"
        | "revoke_user_grant" | "revoke_role_default" | "restore_role_default" => &ADMIN_ONLY,
        _ => return None,
    };
    Some(capabilities)
}

/// Tauri front door. The session's stored client address must pass the same
/// LAN check the Axum middleware applies per request (desktop IPC = loopback).
pub fn require_any(state: &AppState, allowed: &[Capability]) -> Result<SessionUser, AppError> {
    let user = session_service::authenticate(&state.db_path, &state.session, allowed)?;
    lan_guard::ensure_lan(session_service::client_ip(state)?)?;
    Ok(user)
}

pub fn require_authenticated(state: &AppState) -> Result<SessionUser, AppError> {
    require_any(state, &ALL_ROLES)
}

pub fn clear_session(state: &AppState) -> Result<(), AppError> {
    session_service::clear(state)
}

pub fn current_session(state: &AppState) -> Result<Option<SessionUser>, AppError> {
    session_service::current(&state.db_path, &state.session)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::role::RoleProfile;

    #[test]
    fn command_matrix_is_explicit() {
        assert_eq!(capabilities_for("list_roles"), Some(&ADMIN_ONLY[..]));
        assert_eq!(
            capabilities_for("save_consultation"),
            Some(&CONSULT_ROLES[..])
        );
        assert_eq!(capabilities_for("create_visit"), Some(&DESK_ROLES[..]));
        assert_eq!(capabilities_for("set_visit_status"), Some(&DESK_ROLES[..]));
        assert_eq!(capabilities_for("delete_visit"), Some(&ADMIN_ONLY[..]));
        assert_eq!(
            capabilities_for("delete_visit_charge"),
            Some(&ADMIN_ONLY[..])
        );
        assert_eq!(capabilities_for("delete_shift"), Some(&ADMIN_ONLY[..]));
        assert_eq!(capabilities_for("close_shift"), Some(&SHIFT_ROLES[..]));
        assert_eq!(
            capabilities_for("create_shift_close_otp"),
            Some(&DESK_ROLES[..])
        );
        assert_eq!(capabilities_for("check_in"), Some(&ALL_ROLES[..]));
        assert_eq!(capabilities_for("list_attendance"), Some(&ADMIN_ONLY[..]));
        assert_eq!(
            capabilities_for("delete_shift_definition"),
            Some(&ADMIN_ONLY[..])
        );
        assert_eq!(capabilities_for("delete_expense"), Some(&ADMIN_ONLY[..]));
        assert_eq!(capabilities_for("delete_income"), Some(&ADMIN_ONLY[..]));
        assert_eq!(
            capabilities_for("list_templates"),
            Some(&ALL_ROLES[..])
        );
        assert_eq!(
            capabilities_for("create_template"),
            Some(&ADMIN_ONLY[..])
        );
        assert_eq!(capabilities_for("save_pdf_bytes"), Some(&ALL_ROLES[..]));
        assert_eq!(capabilities_for("delete_document"), Some(&ADMIN_ONLY[..]));
        assert_eq!(capabilities_for("get_document_path"), None);
        assert_eq!(capabilities_for("create_lab_intake"), Some(&LAB_ROLES[..]));
        assert_eq!(capabilities_for("record_lab_result"), Some(&LAB_ROLES[..]));
        assert_eq!(capabilities_for("set_lab_order_status"), Some(&LAB_ROLES[..]));
        assert_eq!(capabilities_for("refuse_lab_item"), Some(&LAB_ROLES[..]));
        assert_eq!(
            capabilities_for("clear_lab_result_override"),
            Some(&LAB_ROLES[..])
        );
        assert_eq!(
            capabilities_for("approve_print_request"),
            Some(&LAB_ROLES[..])
        );
        // Reviewing lab-test interpretation text is the gate itself: only an
        // admin may stamp reviewed_at, never lab/doctor roles.
        assert_eq!(
            capabilities_for("review_lab_interpretation"),
            Some(&ADMIN_ONLY[..])
        );
        // Reception and doctors collect vials / print / view labs, but never
        // enter or approve results (Part C): this is the real gate the
        // dispatcher and every Tauri command check before calling the
        // service, for the four commands the lab lockdown is about.
        for command in [
            "record_lab_result",
            "set_lab_order_status",
            "refuse_lab_item",
            "clear_lab_result_override",
            "approve_print_request",
        ] {
            let allowed = capabilities_for(command).expect("mapped");
            let passes = |profile: RoleProfile| {
                allowed.iter().any(|capability| Capability::allowed_for(profile, *capability))
            };
            assert!(passes(RoleProfile::Lab), "{command} should allow lab");
            assert!(passes(RoleProfile::Admin), "{command} should allow admin");
            assert!(!passes(RoleProfile::Reception), "{command} must refuse reception");
            assert!(!passes(RoleProfile::Doctor), "{command} must refuse doctor");
        }
        // The exceptions the brief calls out stay open to reception.
        assert_eq!(capabilities_for("create_walkin_lab_visit"), Some(&DESK_ROLES[..]));
        // "Mark completed"/"Cancel"/"Reopen" on VisitDetailPage call
        // set_visit_status, a desk/billing action (it can trigger invoice
        // numbering). A doctor's ceiling never includes Desk, no matter what
        // role_permissions holds for their role_code, so this gate refuses
        // every doctor deterministically. The frontend must hide the button
        // from doctors (VisitDetailPage's canChangeStatus) instead of
        // letting them hit a 403 — this proves the gate side of that fix.
        assert!(!Capability::allowed_for(RoleProfile::Doctor, Capability::Desk));
        assert!(Capability::allowed_for(RoleProfile::Reception, Capability::Desk));
        assert!(Capability::allowed_for(RoleProfile::Admin, Capability::Desk));
        assert_eq!(capabilities_for("record_vial_collection"), Some(&VIAL_ROLES[..]));
        assert!(VIAL_ROLES.contains(&Capability::Desk));
        assert_eq!(capabilities_for("request_print"), Some(&PRINT_REQUEST_ROLES[..]));
        assert_eq!(
            capabilities_for("get_lab_history_for_report"),
            Some(&LAB_READ_ROLES[..])
        );
        assert_eq!(capabilities_for("restock_trolley"), Some(&TROLLEY_ROLES[..]));
        assert_eq!(capabilities_for("seed_trolley_items"), Some(&ADMIN_ONLY[..]));
        assert_eq!(capabilities_for("dispense_night"), Some(&NIGHT_PHARMACY_ROLES[..]));
        assert_eq!(capabilities_for("force_close_night_cycle"), Some(&ADMIN_ONLY[..]));
        assert_eq!(capabilities_for("update_night_item"), Some(&PHARMACY_ROLES[..]));
        assert_eq!(capabilities_for("list_expenses"), Some(&FINANCE_ROLES[..]));
        assert_eq!(capabilities_for("list_invoices"), Some(&FINANCE_ROLES[..]));
        assert_eq!(capabilities_for("list_payroll"), Some(&ADMIN_ONLY[..]));
        assert_eq!(
            capabilities_for("generate_day_book_report"),
            Some(&ADMIN_ONLY[..])
        );
        assert_eq!(
            capabilities_for("print_print_request_pdf"),
            Some(&DESK_ROLES[..])
        );
        assert_eq!(capabilities_for("import_patients"), Some(&ADMIN_ONLY[..]));
        assert_eq!(capabilities_for("check_patient_identity"), Some(&DESK_ROLES[..]));
        assert_eq!(capabilities_for("call_staff"), Some(&CALL_ROLES[..]));
        assert_eq!(capabilities_for("record_vitals"), Some(&NURSING_ROLES[..]));
        assert_eq!(capabilities_for("list_vitals"), Some(&NURSING_READ_ROLES[..]));
        // OPD vitals: a union, not a replacement — nurses keep recording
        // (previously the only allowed role), and a doctor now also can.
        // Reception must still be refused.
        assert_eq!(
            capabilities_for("record_opd_vitals"),
            Some(&OPD_VITALS_RECORD_ROLES[..])
        );
        {
            let allowed = capabilities_for("record_opd_vitals").expect("mapped");
            let passes = |profile: RoleProfile| {
                allowed.iter().any(|capability| Capability::allowed_for(profile, *capability))
            };
            assert!(passes(RoleProfile::Nurse), "nurse must keep recording OPD vitals");
            assert!(passes(RoleProfile::Admin), "admin must keep recording OPD vitals");
            assert!(passes(RoleProfile::Doctor), "doctor CAN call record_opd_vitals (was refused before this change)");
            assert!(!passes(RoleProfile::Reception), "reception must still be refused record_opd_vitals");
        }
        assert_eq!(
            capabilities_for("get_opd_vitals_requirement"),
            Some(&NURSING_READ_ROLES[..])
        );
        assert_eq!(capabilities_for("add_admission_note"), Some(&NURSING_NOTE_ROLES[..]));
        assert_eq!(capabilities_for("list_notifications"), Some(&ALL_ROLES[..]));
        assert_eq!(capabilities_for("save_roster_entry"), Some(&DESK_ROLES[..]));
        assert_eq!(capabilities_for("bulk_assign_roster"), Some(&DESK_ROLES[..]));
        assert_eq!(capabilities_for("delete_roster_entry"), Some(&ADMIN_ONLY[..]));
        assert_eq!(capabilities_for("get_my_roster"), Some(&ALL_ROLES[..]));
        assert_eq!(capabilities_for("accept_task"), Some(&ALL_ROLES[..]));
        assert_eq!(capabilities_for("create_task"), Some(&TASK_CREATE_ROLES[..]));
        assert_eq!(capabilities_for("reassign_task"), Some(&ADMIN_ONLY[..]));
        assert_eq!(capabilities_for("send_chat_message"), Some(&ALL_ROLES[..]));
        assert_eq!(capabilities_for("drop_database"), None);
    }

    #[test]
    fn capability_ceilings_keep_clinical_roles_out_of_billing() {
        assert!(!Capability::allowed_for(
            crate::models::role::RoleProfile::Doctor,
            Capability::Finance
        ));
        assert!(!Capability::allowed_for(
            crate::models::role::RoleProfile::Lab,
            Capability::Desk
        ));
        assert!(Capability::allowed_for(
            crate::models::role::RoleProfile::Reception,
            Capability::Finance
        ));
    }
}
