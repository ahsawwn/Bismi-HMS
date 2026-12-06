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

#[test]
fn packet_table_prints_prior_results_and_their_dates() {
    let path = std::env::temp_dir().join(format!(
        "bismi-lab-trend-{}.db",
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default()
    ));
    crate::db::run_migrations(&path).expect("migrate");
    let conn = Connection::open(&path).expect("open");
    conn.execute_batch(
        "INSERT INTO patients (id, name, gender, age_years) VALUES (901, 'Ali', 'male', 30);
         INSERT INTO shifts (id, shift_type, business_date) VALUES (901, 'morning', '2025-12-01');",
    )
    .expect("seed");
    let orders = [
        (1, "2025-09-01 10:00:00", "10.2", "Negative"),
        (2, "2025-11-15 10:00:00", "9.8", "Negative"),
        (3, "2025-12-01 10:00:00", "12.4", "Positive"),
    ];
    for (id, at, hgb, ns1) in orders {
        conn.execute(
            "INSERT INTO visits (id, shift_id, patient_id, patient_name) VALUES (?1, 901, 901, 'Ali')",
            params![id],
        )
        .expect("visit");
        conn.execute(
            "INSERT INTO lab_orders (id, visit_id, status, completed_at) VALUES (?1, ?1, 'completed', ?2)",
            params![id, at],
        )
        .expect("order");
        for (code, value) in [("HGB", hgb), ("NS1", ns1)] {
            conn.execute(
                "INSERT INTO lab_order_items (lab_order_id, lab_test_id, result_value, completed_at)
                 SELECT ?1, id, ?2, ?3 FROM lab_tests WHERE code = ?4",
                params![id, value, at, code],
            )
            .expect("item");
        }
    }
    let mut order = lab_repo::find_order(&conn, 3)
        .expect("read")
        .expect("order");
    let mut pdf = PdfReport::new("Lab").expect("pdf");
    write_lab_table(&mut pdf, &conn, &mut order).expect("table");
    let printed = pdf.captured_text().join(" ");
    for expected in [
        "Trend",
        "13 – 17 g/dL",
        "10.2 → 9.8 → 12.4",
        "Previous: Negative",
        "Prior results shown from: 01-Sep-2025, 15-Nov-2025",
    ] {
        assert!(printed.contains(expected), "{expected}: {printed}");
    }

    crate::db::repositories::settings_repo::set(&conn, "lab.show_prior_results", "false")
        .expect("off");
    let mut pdf = PdfReport::new("Lab").expect("pdf");
    write_lab_table(&mut pdf, &conn, &mut order).expect("table");
    let printed = pdf.captured_text().join(" ");
    assert!(
        !printed.contains("Trend") && !printed.contains("Prior results"),
        "{printed}"
    );
    std::fs::remove_file(&path).ok();
}

#[test]
fn numeric_results_outside_the_range_are_flagged() {
    let range: LabReferenceRange =
        serde_json::from_value(serde_json::json!({ "minValue": 13.0, "maxValue": 17.0 })).expect("range");
    assert_eq!(flag_of(Some(&range), "12.4"), Some("LOW"));
    assert_eq!(flag_of(Some(&range), "18"), Some("HIGH"));
    assert_eq!(flag_of(Some(&range), "15"), None);
    assert_eq!(flag_of(Some(&range), "Positive"), None);
    assert_eq!(flag_of(None, "12.4"), None);
}
