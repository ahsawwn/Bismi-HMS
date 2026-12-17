//! Second gate on top of the capability (role) check. Both must pass: never
//! replace a `require_any` with a permission check.

use crate::db::AppState;
use crate::errors::AppError;
use crate::models::role::Capability;
use crate::models::user::SessionUser;
use crate::services::permission_service;

/// The permission a command needs in addition to its capability group. The
/// HTTP dispatcher reads this table; Tauri commands name the same permission
/// through `require_with`. Commands not listed need only their role.
pub fn permission_for(command: &str) -> Option<&'static str> {
    Some(match command {
        "record_payment" | "collect_bulk_payments" => "record_payment",
        "void_visit_charge" => "void_charge",
        "reverse_payment" => "reverse_payment",
        "finalize_daily_record" | "reopen_daily_record" => "finalize_day",
        "match_blood_units" => "cross_match",
        "verify_crossmatch" => "verify_crossmatch",
        "create_user" | "update_user" | "deactivate_user" | "reset_user_password" => "manage_users",
        "set_setting" | "save_whatsapp_settings" | "set_pdf_engine"
        | "create_template" | "update_template" | "duplicate_template" | "delete_template"
        | "set_active_template" | "reset_template_to_builtin" | "import_template_json"
        | "reload_builtin_templates" => "manage_settings",
        "grant_permission" | "revoke_user_grant" | "revoke_role_default" | "restore_role_default" => {
            "manage_permissions"
        }
        "backup_database" | "restore_database" => "backup_restore",
        "generate_shift_report" | "generate_daily_report" | "generate_monthly_report"
        | "generate_doctor_performance_report" | "generate_expense_report" | "generate_day_book_report"
        | "generate_payroll_summary_report" | "generate_shift_history_report" => "export_data",
        "update_patient" | "create_patient" => "edit_patients",
        "get_all_earnings_for_date" | "get_doctor_earnings_range" | "get_earnings_visits" => {
            "view_reports_financial"
        }
        _ => return None,
    })
}

/// Role check, then permission check. Used by the Tauri commands listed in
/// `permission_for`; the dispatcher does the same per HTTP call.
pub fn require_with(
    state: &AppState,
    allowed: &[Capability],
    permission: &str,
) -> Result<SessionUser, AppError> {
    let user = super::require_any(state, allowed)?;
    permission_service::require(&state.db_path, &user, permission)?;
    Ok(user)
}
