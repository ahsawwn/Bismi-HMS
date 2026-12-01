//! The laboratory results table of the Rust lab report and the visit packet.

use rusqlite::Connection;

use crate::db::repositories::lab_repo;
use crate::errors::AppError;
use crate::models::lab::{LabOrder, LabOrderItem};
use crate::reports::pdf::PdfReport;
use crate::services::lab_results;

/// Needs the order's resolved ranges, so it fills them in first.
pub(super) fn write_lab_table(
    pdf: &mut PdfReport,
    connection: &Connection,
    order: &mut LabOrder,
) -> Result<(), AppError> {
    lab_results::enrich_order(connection, order)?;
    let mut rows = Vec::with_capacity(order.items.len());
    for item in &order.items {
        let result = match &item.refused_reason {
            Some(reason) => format!("REFUSED: {reason}"),
            None => item.result_value.clone().unwrap_or_else(|| "—".into()),
        };
        rows.push(vec![
            item.test_name.clone(),
            result,
            reference(connection, item)?,
            item.result_notes.clone().unwrap_or_else(|| "—".into()),
            item.completed_at.clone().unwrap_or_else(|| "—".into()),
        ]);
    }
    pdf.table_fitted(
        &["Test", "Result", "Reference", "Notes", "Completed"],
        &rows,
        &[36.0, 34.0, 40.0, 28.0, 36.0],
    );
    Ok(())
}

/// Same wording as `referenceOf` in the SPA's `lab-report-input.ts`. The unit
/// is added here because this table has no unit column.
fn reference(connection: &Connection, item: &LabOrderItem) -> Result<String, AppError> {
    match item.result_type.as_str() {
        // `text_range` lists the possible answers, not the expected one.
        "positive_negative" => return Ok("Expected: Negative".into()),
        "numeric" => {}
        _ => return Ok(String::new()),
    }
    let test = lab_repo::find_test(connection, item.lab_test_id)?;
    let range = item.reference_range.as_ref();
    let resolved = range.and_then(|range| match (range.min_value, range.max_value) {
        (Some(min), Some(max)) => Some(format!("{min} – {max}")),
        (None, Some(max)) => Some(format!("< {max}")),
        (Some(min), None) => Some(format!("> {min}")),
        (None, None) => range
            .text_range
            .as_ref()
            .map(|text| text.replace('|', " / ")),
    });
    let catalog = || test.as_ref().and_then(|test| test.reference_range.clone());
    let Some(text) = resolved.or_else(catalog) else {
        return Ok(String::new());
    };
    let unit = range
        .and_then(|range| range.unit.clone())
        .or_else(|| test.as_ref().and_then(|test| test.unit.clone()));
    Ok(match unit {
        Some(unit) => format!("{text} {unit}"),
        None => text,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::params;

    /// Seeded tests, as the lab has them.
    #[test]
    fn reference_follows_the_result_type() {
        let path = std::env::temp_dir().join(format!(
            "bismi-lab-reference-{}.db",
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default()
        ));
        crate::db::run_migrations(&path).expect("migrate");
        let conn = Connection::open(&path).expect("open");
        conn.execute_batch(
            "INSERT INTO patients (id, name, gender, age_years) VALUES (901, 'Ali', 'male', 30);
             INSERT INTO shifts (id, shift_type, business_date) VALUES (901, 'morning', '2026-12-01');
             INSERT INTO visits (id, shift_id, patient_id, patient_name)
               VALUES (901, 901, 901, 'Ali');
             INSERT INTO lab_orders (id, visit_id) VALUES (901, 901);",
        )
        .expect("order");
        for code in ["NS1", "BLOOD-GRP", "HGB", "URINE-PROT"] {
            conn.execute(
                "INSERT INTO lab_order_items (lab_order_id, lab_test_id,
                   result_value, completed_at)
                 SELECT 901, id, 'Reported', '2026-12-01 10:00:00' FROM lab_tests WHERE code = ?1",
                params![code],
            )
            .expect("item");
        }
        let mut order = lab_repo::find_order(&conn, 901)
            .expect("read")
            .expect("order");
        let mut pdf = PdfReport::new("Lab").expect("pdf");
        write_lab_table(&mut pdf, &conn, &mut order).expect("table");
        let of = |code: &str| {
            let item = order
                .items
                .iter()
                .find(|item| item.test_code.as_deref() == Some(code))
                .expect(code);
            reference(&conn, item).expect("reference")
        };
        assert_eq!(of("NS1"), "Expected: Negative");
        assert_eq!(of("BLOOD-GRP"), "");
        assert_eq!(of("URINE-PROT"), "");
        assert_eq!(of("HGB"), "13 – 17 g/dL");

        let printed = pdf.captured_text();
        for whole in ["Reference", "Expected: Negative", "13 – 17 g/dL"] {
            assert!(
                printed.iter().any(|text| text == whole),
                "{whole}: {printed:?}"
            );
        }
        assert!(
            !printed.iter().any(|text| text.contains("Positive")),
            "{printed:?}"
        );
        std::fs::remove_file(&path).ok();
    }
}
