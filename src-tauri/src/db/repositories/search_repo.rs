use rusqlite::{params, Connection, Row};

use crate::errors::AppError;
use crate::models::search::SearchResult;

/// Escape LIKE wildcards so a query containing `%` or `_` searches literally.
fn pattern(raw: &str) -> String {
    format!(
        "%{}%",
        raw.replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_")
    )
}

fn collect(
    connection: &Connection,
    sql: &str,
    pattern: &str,
    label: &str,
    route: &str,
    map: impl Fn(&Row<'_>) -> rusqlite::Result<(String, String, Option<String>)>,
) -> Result<Vec<SearchResult>, AppError> {
    let mut statement = connection.prepare(sql)?;
    let rows = statement.query_map(params![pattern], |row| {
        let (id, title, subtitle) = map(row)?;
        let target = if route.ends_with('/') {
            format!("{route}{id}")
        } else {
            route.to_owned()
        };
        Ok(SearchResult {
            id,
            kind: label.to_owned(),
            title,
            subtitle,
            route: target,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn search(connection: &Connection, raw: &str) -> Result<Vec<SearchResult>, AppError> {
    let pattern = pattern(raw.trim());
    let mut results = Vec::new();

    results.extend(collect(
        connection,
        "SELECT id, name, phone FROM patients \
         WHERE name LIKE ?1 ESCAPE '\\' OR COALESCE(phone, '') LIKE ?1 ESCAPE '\\' \
         ORDER BY name LIMIT 6",
        &pattern,
        "patient",
        "/patients/",
        |row| {
            let id: i64 = row.get(0)?;
            let name: String = row.get(1)?;
            let phone: Option<String> = row.get(2)?;
            Ok((id.to_string(), name, phone))
        },
    )?);

    results.extend(collect(
        connection,
        "SELECT id, patient_name, invoice_number FROM visits \
         WHERE patient_name LIKE ?1 ESCAPE '\\' OR COALESCE(invoice_number, '') LIKE ?1 ESCAPE '\\' \
         ORDER BY id DESC LIMIT 6",
        &pattern,
        "visit",
        "/visits/",
        |row| {
            let id: i64 = row.get(0)?;
            let subtitle: Option<String> = row.get(2)?;
            Ok((
                id.to_string(),
                row.get(1)?,
                subtitle.or_else(|| Some(format!("#{id}"))),
            ))
        },
    )?);

    results.extend(collect(
        connection,
        "SELECT id, name, specialty FROM doctors \
         WHERE active = 1 AND name LIKE ?1 ESCAPE '\\' ORDER BY name LIMIT 6",
        &pattern,
        "doctor",
        "/settings/doctors",
        |row| {
            let id: i64 = row.get(0)?;
            let name: String = row.get(1)?;
            let phone: Option<String> = row.get(2)?;
            Ok((id.to_string(), name, phone))
        },
    )?);

    results.extend(collect(
        connection,
        "SELECT id, name, category FROM lab_tests \
         WHERE active = 1 AND name LIKE ?1 ESCAPE '\\' ORDER BY name LIMIT 6",
        &pattern,
        "lab_test",
        "/labs",
        |row| {
            let id: i64 = row.get(0)?;
            let name: String = row.get(1)?;
            let phone: Option<String> = row.get(2)?;
            Ok((id.to_string(), name, phone))
        },
    )?);

    results.extend(collect(
        connection,
        "SELECT id, name, strength FROM pharmacy_items \
         WHERE active = 1 AND name LIKE ?1 ESCAPE '\\' ORDER BY name LIMIT 6",
        &pattern,
        "pharmacy_item",
        "/pharmacy",
        |row| {
            let id: i64 = row.get(0)?;
            let name: String = row.get(1)?;
            let phone: Option<String> = row.get(2)?;
            Ok((id.to_string(), name, phone))
        },
    )?);

    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    #[test]
    fn search_matches_patients_visits_and_catalogs() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("bismi-search-test-{nanos}.db"));
        db::run_migrations(&path).expect("migrations");
        {
            let connection = db::open(&path).expect("open");
            connection
                .execute_batch(
                    "INSERT INTO doctors (name, specialty) VALUES ('Dr Ali', 'Cardiology'); \
                     INSERT INTO shifts (shift_type, business_date) VALUES ('morning', '2026-11-26'); \
                     INSERT INTO patients (name, phone) VALUES ('Ali Khan', '03001234567'); \
                     INSERT INTO visits (shift_id, patient_name, patient_phone) \
                       VALUES (1, 'Ali Khan', '03001234567'); \
                     INSERT INTO lab_tests (name) VALUES ('Ali panel'); \
                     INSERT INTO pharmacy_items (name) VALUES ('Ali syrup');",
                )
                .expect("seed");
        }

        let connection = db::open(&path).expect("open");
        let results = search(&connection, "ali").expect("search");
        let kinds: Vec<&str> = results.iter().map(|result| result.kind.as_str()).collect();
        assert!(kinds.contains(&"patient"));
        assert!(kinds.contains(&"visit"));
        assert!(kinds.contains(&"doctor"));
        assert!(kinds.contains(&"lab_test"));
        assert!(kinds.contains(&"pharmacy_item"));
        let patient = results
            .iter()
            .find(|result| result.kind == "patient")
            .expect("patient");
        assert_eq!(patient.route, format!("/patients/{}", patient.id));
        drop(connection);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn wildcard_characters_are_literal() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("bismi-search-wild-test-{nanos}.db"));
        db::run_migrations(&path).expect("migrations");
        {
            let connection = db::open(&path).expect("open");
            connection
                .execute_batch("INSERT INTO patients (name) VALUES ('Ali Khan'), ('Ali_ Khan');")
                .expect("seed");
        }
        let connection = db::open(&path).expect("open");
        let results = search(&connection, "Ali_").expect("search");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].title, "Ali_ Khan");
        drop(connection);
        std::fs::remove_file(path).ok();
    }
}
