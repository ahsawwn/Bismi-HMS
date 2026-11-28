use crate::db::AppState;
use crate::errors::AppError;
use crate::models::user::{Role, SessionUser};
use crate::services::session_service;

/// The role matrix lives once in docs/architecture.md. These are its Rust
/// spellings; every command picks the narrowest list that applies.
pub const ALL_ROLES: [Role; 6] = [
    Role::Admin,
    Role::Reception,
    Role::Doctor,
    Role::Lab,
    Role::Pharmacy,
    Role::Accountant,
];
pub const ADMIN_ONLY: [Role; 1] = [Role::Admin];
pub const DESK_ROLES: [Role; 2] = [Role::Admin, Role::Reception];
pub const QUEUE_ROLES: [Role; 3] = [Role::Admin, Role::Reception, Role::Doctor];
pub const CONSULT_ROLES: [Role; 2] = [Role::Admin, Role::Doctor];
pub const FINANCE_ROLES: [Role; 3] = [Role::Admin, Role::Reception, Role::Accountant];
pub const CLINICAL_READ_ROLES: [Role; 3] = [Role::Admin, Role::Reception, Role::Doctor];
pub const PRESCRIBER_ROLES: [Role; 3] = [Role::Admin, Role::Reception, Role::Doctor];
pub const LAB_ROLES: [Role; 2] = [Role::Admin, Role::Lab];
pub const LAB_READ_ROLES: [Role; 4] = [Role::Admin, Role::Reception, Role::Doctor, Role::Lab];
pub const PHARMACY_ROLES: [Role; 2] = [Role::Admin, Role::Pharmacy];
pub const DUTY_ROLES: [Role; 2] = [Role::Admin, Role::Doctor];
pub const DOCTOR_READ_ROLES: [Role; 2] = [Role::Admin, Role::Doctor];
/// Clinical roles submit work to the reception print inbox; the service
/// restricts which kind each role may submit.
pub const PRINT_REQUEST_ROLES: [Role; 4] = [Role::Admin, Role::Reception, Role::Doctor, Role::Lab];

/// HTTP command names resolve to the same role lists used by Tauri commands.
/// Unknown names are rejected by the dispatcher rather than defaulting open.
pub fn roles_for(command: &str) -> Option<&'static [Role]> {
    let roles: &'static [Role] = match command {
        "list_audit_log" | "search_audit_log" | "list_settings" | "set_setting" | "backup_database"
        | "restore_database" | "finalize_daily_record" | "reopen_daily_record"
        | "update_daily_record_notes" | "create_doctor" | "update_doctor"
        | "deactivate_doctor" | "set_lab_test_price" | "list_staff"
        | "create_staff" | "update_staff" | "deactivate_staff" | "reactivate_staff"
        | "list_users" | "create_user" | "update_user" | "deactivate_user"
        | "reset_user_password" | "close_shift" | "get_owner_ops"
        | "create_shift_definition" | "update_shift_definition" => &ADMIN_ONLY,

        "create_patient" | "update_patient" | "create_visit" | "set_visit_status"
        | "add_visit_charge" | "delete_visit_charge" | "delete_visit" | "open_shift"
        | "create_ward" | "update_ward" | "create_bed" | "update_bed" | "admit_patient"
        | "discharge_patient" | "transfer_patient" | "get_print_preferences" => &DESK_ROLES,

        "list_daily_records" | "get_daily_record" | "get_dashboard_summary" | "list_expenses"
        | "create_expense" | "delete_expense" | "list_incomes" | "create_income"
        | "delete_income" | "list_invoices" | "get_invoice" | "generate_invoice_pdf"
        | "generate_invoice_receipt"
        | "list_payroll" | "create_salary_payment" | "delete_salary_payment"
        | "generate_shift_report" | "generate_daily_report" | "generate_monthly_report"
        | "generate_doctor_performance_report" | "generate_expense_report"
        | "generate_day_book_report" | "generate_payslip_report"
        | "generate_payroll_summary_report" | "global_search" | "get_active_shift"
        | "list_shifts" => &FINANCE_ROLES,
        "get_current_shift" | "list_shift_definitions" => &ALL_ROLES,

        "list_patients" | "search_patients" | "get_patient" | "list_visits" | "get_visit"
        | "get_consultation" | "get_print_readiness" | "list_wards" | "list_beds"
        | "list_admissions" | "list_bed_transfers" | "get_ipd_summary" => &CLINICAL_READ_ROLES,

        "create_lab_order" | "list_prescriptions" | "list_patient_prescriptions"
        | "get_prescription" | "create_prescription" | "update_prescription"
        | "delete_prescription" => &PRESCRIBER_ROLES,

        "create_lab_test" | "update_lab_test" | "create_lab_profile" | "update_lab_profile"
        | "set_lab_order_status" | "record_lab_result" | "refuse_lab_item" => &LAB_ROLES,
        "request_print" => &PRINT_REQUEST_ROLES,
        "poll_print_request" | "mark_printed" | "list_print_inbox" | "generate_print_request_pdf" => {
            &DESK_ROLES
        }
        "list_pending_print_requests" | "approve_print_request" | "reject_print_request" => &LAB_ROLES,

        "list_lab_tests" | "list_lab_profiles" | "get_lab_profile" | "list_lab_orders"
        | "list_visit_lab_orders" | "list_patient_lab_orders" | "get_lab_order" => {
            &LAB_READ_ROLES
        }

        "list_pharmacy_items" | "pharmacy_low_stock_count" | "create_pharmacy_item"
        | "update_pharmacy_item" | "record_pharmacy_movement" | "list_pharmacy_movements" => {
            &PHARMACY_ROLES
        }

        "save_consultation" => &CONSULT_ROLES,
        "print_packet" => &DESK_ROLES,
        "issue_token" | "create_reception_visit" => &DESK_ROLES,
        "list_queue" | "set_token_status" => &QUEUE_ROLES,
        "call_next_token" | "recall_token" | "mark_token_done" => &CONSULT_ROLES,
        "skip_token" | "unskip_token" | "cancel_token" | "generate_token_slip"
        | "mark_thermal_printed" => &DESK_ROLES,
        "get_queue_for_date" => &QUEUE_ROLES,

        "list_doctors" | "change_password" => &ALL_ROLES,
        "list_on_duty_doctors" => &DESK_ROLES,
        "set_doctor_duty" => &DUTY_ROLES,
        "list_doctor_notifications" | "mark_doctor_notification_read" => &DOCTOR_READ_ROLES,
        _ => return None,
    };
    Some(roles)
}

pub fn require_any(state: &AppState, allowed: &[Role]) -> Result<SessionUser, AppError> {
    session_service::authenticate(&state.db_path, &state.session, allowed)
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
