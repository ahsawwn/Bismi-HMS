//! Structured reference ranges. A test can carry several ranges keyed by
//! gender and age band; the resolver picks the most specific match.
use rusqlite::{params, Connection, Row};

use crate::errors::AppError;
use crate::models::lab::LabReferenceRange;

const COLUMNS: &str = "id, lab_test_id, gender, age_min_months, age_max_months, min_value,
    max_value, text_range, unit, notes, sort_order, critical_low, critical_high";

fn map_range(row: &Row<'_>) -> rusqlite::Result<LabReferenceRange> {
    Ok(LabReferenceRange {
        id: row.get(0)?,
        lab_test_id: row.get(1)?,
        gender: row.get(2)?,
        age_min_months: row.get(3)?,
        age_max_months: row.get(4)?,
        min_value: row.get(5)?,
        max_value: row.get(6)?,
        text_range: row.get(7)?,
        unit: row.get(8)?,
        notes: row.get(9)?,
        sort_order: row.get(10)?,
        critical_low: row.get(11)?,
        critical_high: row.get(12)?,
    })
}

pub fn list_ranges(conn: &Connection, test_id: i64) -> Result<Vec<LabReferenceRange>, AppError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM lab_reference_ranges WHERE lab_test_id = ?1 ORDER BY sort_order, id"
    );
    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map(params![test_id], map_range)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Replaces every range of a test (editor saves the whole sub-table).
pub fn replace_ranges(
    conn: &Connection,
    test_id: i64,
    ranges: &[LabReferenceRange],
) -> Result<(), AppError> {
    conn.execute(
        "DELETE FROM lab_reference_ranges WHERE lab_test_id = ?1",
        params![test_id],
    )?;
    for (index, r) in ranges.iter().enumerate() {
        if let (Some(min), Some(max)) = (r.age_min_months, r.age_max_months) {
            if min > max {
                return Err(AppError::Validation(
                    "Age range minimum exceeds maximum".into(),
                ));
            }
        }
        conn.execute(
            "INSERT INTO lab_reference_ranges (lab_test_id, gender, age_min_months,
             age_max_months, min_value, max_value, text_range, unit, notes, sort_order,
             critical_low, critical_high)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                test_id,
                r.gender.as_deref().filter(|g| !g.is_empty()),
                r.age_min_months,
                r.age_max_months,
                r.min_value,
                r.max_value,
                r.text_range.as_deref().filter(|t| !t.trim().is_empty()),
                r.unit.as_deref().filter(|u| !u.trim().is_empty()),
                r.notes.as_deref().filter(|n| !n.trim().is_empty()),
                index as i64,
                r.critical_low,
                r.critical_high,
            ],
        )?;
    }
    Ok(())
}

/// Gender must be null or equal; age bounds must be null or contain the age.
/// Most specific wins: gender match first, then the narrowest age band.
pub fn resolve_reference_range(
    conn: &Connection,
    test_id: i64,
    gender: Option<&str>,
    age_months: Option<i64>,
) -> Result<Option<LabReferenceRange>, AppError> {
    let gender = gender.map(str::to_lowercase);
    let best = list_ranges(conn, test_id)?
        .into_iter()
        .filter(|r| match (&r.gender, &gender) {
            (None, _) => true,
            (Some(rg), Some(g)) => rg == g,
            (Some(_), None) => false,
        })
        .filter(|r| match age_months {
            Some(age) => {
                r.age_min_months.is_none_or(|min| age >= min)
                    && r.age_max_months.is_none_or(|max| age <= max)
            }
            None => r.age_min_months.is_none() && r.age_max_months.is_none(),
        })
        .min_by_key(|r| {
            let gender_rank = if r.gender.is_some() { 0 } else { 1 };
            let span = match (r.age_min_months, r.age_max_months) {
                (Some(min), Some(max)) => max - min,
                (Some(_), None) | (None, Some(_)) => i64::MAX / 2,
                (None, None) => i64::MAX,
            };
            (gender_rank, span, r.sort_order)
        });
    Ok(best)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range(
        gender: Option<&str>,
        min: Option<i64>,
        max: Option<i64>,
        lo: f64,
    ) -> LabReferenceRange {
        LabReferenceRange {
            id: 0,
            lab_test_id: 0,
            gender: gender.map(Into::into),
            age_min_months: min,
            age_max_months: max,
            min_value: Some(lo),
            max_value: None,
            critical_low: None,
            critical_high: None,
            text_range: None,
            unit: None,
            notes: None,
            sort_order: 0,
        }
    }

    fn setup() -> (Connection, i64) {
        let path = std::env::temp_dir().join(format!(
            "bismi-ranges-{}.db",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        crate::db::run_migrations(&path).expect("migrate");
        let conn = Connection::open(&path).expect("open");
        conn.execute(
            "INSERT INTO lab_tests (name, category, price_paise) VALUES ('ALP', 'LFT', 0)",
            [],
        )
        .expect("insert test");
        let id = conn.last_insert_rowid();
        let ranges = vec![
            range(None, None, None, 40.0),
            range(None, Some(0), Some(144), 100.0),
            range(Some("female"), None, None, 35.0),
        ];
        replace_ranges(&conn, id, &ranges).expect("ranges");
        (conn, id)
    }

    #[test]
    fn gender_match_beats_generic() {
        let (conn, id) = setup();
        let r = resolve_reference_range(&conn, id, Some("Female"), Some(400))
            .unwrap()
            .unwrap();
        assert_eq!(r.min_value, Some(35.0));
    }

    #[test]
    fn narrow_age_band_beats_open_range() {
        let (conn, id) = setup();
        let r = resolve_reference_range(&conn, id, Some("male"), Some(60))
            .unwrap()
            .unwrap();
        assert_eq!(r.min_value, Some(100.0));
        let adult = resolve_reference_range(&conn, id, Some("male"), Some(400))
            .unwrap()
            .unwrap();
        assert_eq!(adult.min_value, Some(40.0));
    }

    #[test]
    fn unknown_age_uses_ageless_range() {
        let (conn, id) = setup();
        let r = resolve_reference_range(&conn, id, None, None)
            .unwrap()
            .unwrap();
        assert_eq!(r.min_value, Some(40.0));
    }
}
