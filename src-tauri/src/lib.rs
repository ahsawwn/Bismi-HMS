mod commands;
mod db;
mod errors;
mod models;
mod services;

use tauri::Manager;

use crate::commands::doctors::{
    create_doctor, deactivate_doctor, list_doctors, update_doctor,
};
use crate::commands::expenses::{create_expense, delete_expense, list_expenses};
use crate::commands::shifts::{close_shift, get_active_shift, list_shifts, open_shift};
use crate::db::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let db_path = db::database_path()?;
            db::run_migrations(&db_path)?;
            app.manage(AppState { db_path });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_expenses,
            create_expense,
            delete_expense,
            list_doctors,
            create_doctor,
            update_doctor,
            deactivate_doctor,
            get_active_shift,
            open_shift,
            close_shift,
            list_shifts
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
