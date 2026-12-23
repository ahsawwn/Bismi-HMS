//! Calculated lab tests. A formula references other tests by code, e.g.
//! `({{HCT}} / {{RBC}}) * 10`. After every result write the order's
//! calculated items are recomputed until nothing changes, so chains like
//! VLDL → LDL resolve in one pass of `compute_calculated_results`.
use std::collections::HashMap;

use rusqlite::{params, Connection};

use crate::errors::AppError;

/// Codes referenced by `{{CODE}}` tokens, in order, without duplicates.
pub fn parse_dependencies(formula: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut rest = formula;
    while let Some(start) = rest.find("{{") {
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else { break };
        let code = after[..end].trim().to_uppercase();
        if !code.is_empty() && !out.contains(&code) {
            out.push(code);
        }
        rest = &after[end + 2..];
    }
    out
}

/// Substitutes values and evaluates as floating point.
pub fn evaluate(formula: &str, values: &HashMap<String, f64>) -> Result<f64, AppError> {
    let mut expr = String::with_capacity(formula.len());
    let mut rest = formula;
    while let Some(start) = rest.find("{{") {
        expr.push_str(&floatify(&rest[..start]));
        let after = &rest[start + 2..];
        let end = after
            .find("}}")
            .ok_or_else(|| AppError::Validation("Unclosed {{ in formula".into()))?;
        let code = after[..end].trim().to_uppercase();
        let value = values
            .get(&code)
            .ok_or_else(|| AppError::Validation(format!("Unknown dependency: {code}")))?;
        expr.push_str(&format!("({value:?})"));
        rest = &after[end + 2..];
    }
    expr.push_str(&floatify(rest));
    let result = evalexpr::eval_float(&expr)
        .map_err(|error| AppError::Validation(format!("Invalid formula: {error}")))?;
    if !result.is_finite() {
        return Err(AppError::Validation(
            "Formula result is not a number".into(),
        ));
    }
    Ok(result)
}

/// Turns integer literals into float literals so `10 / 4` is 2.5, not 2.
fn floatify(fragment: &str) -> String {
    let chars: Vec<char> = fragment.chars().collect();
    let mut out = String::with_capacity(fragment.len() + 4);
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let starts_number = c.is_ascii_digit()
            && (i == 0 || !(chars[i - 1].is_alphanumeric() || chars[i - 1] == '.'));
        if !starts_number {
            out.push(c);
            i += 1;
            continue;
        }
        let mut has_dot = false;
        while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
            has_dot |= chars[i] == '.';
            out.push(chars[i]);
            i += 1;
        }
        if !has_dot {
            out.push_str(".0");
        }
    }
    out
}

type FormulaRow = (i64, Option<String>, Option<String>, Option<String>, bool);

/// Recomputes every calculated item on the order whose inputs are all numeric.
/// Skips writing to any item with a manual override in place; the typed
/// value is still used as an input for other items' formulas.
pub fn compute_calculated_results(order_id: i64, conn: &Connection) -> Result<(), AppError> {
    let mut statement = conn.prepare(
        "SELECT i.id, UPPER(t.code), t.formula, i.result_value, i.manual_override_reason IS NOT NULL
         FROM lab_order_items i JOIN lab_tests t ON t.id = i.lab_test_id
         WHERE i.lab_order_id = ?1 AND i.refused_at IS NULL",
    )?;
    let mut rows: Vec<FormulaRow> = statement
        .query_map(params![order_id], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ))
        })?
        .collect::<Result<_, _>>()?;
    let now = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    for _ in 0..=rows.len() {
        let values: HashMap<String, f64> = rows
            .iter()
            .filter_map(|(_, code, _, value, _)| {
                let number = value.as_deref()?.trim().parse::<f64>().ok()?;
                Some((code.clone()?, number))
            })
            .collect();
        let mut changed = false;
        for row in rows.iter_mut() {
            if row.4 {
                continue;
            }
            let Some(formula) = row.2.as_deref().filter(|f| !f.trim().is_empty()) else {
                continue;
            };
            if !parse_dependencies(formula)
                .iter()
                .all(|d| values.contains_key(d))
            {
                continue;
            }
            let Ok(result) = evaluate(formula, &values) else {
                continue;
            };
            let text = format!("{:.1}", (result * 10.0).round() / 10.0);
            if row.3.as_deref() == Some(text.as_str()) {
                continue;
            }
            conn.execute(
                "UPDATE lab_order_items SET result_value = ?1, auto_computed = 1,
                 completed_at = ?2 WHERE id = ?3",
                params![text, now, row.0],
            )?;
            row.3 = Some(text);
            changed = true;
        }
        if !changed {
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values() -> HashMap<String, f64> {
        HashMap::from([
            ("HGB".into(), 10.0),
            ("RBC".into(), 4.0),
            ("HCT".into(), 30.0),
        ])
    }

    #[test]
    fn parses_dependencies_once_each() {
        let deps = parse_dependencies("{{CHOL}} - {{hdl}} - ({{TG}} / 5) + {{TG}}");
        assert_eq!(deps, vec!["CHOL", "HDL", "TG"]);
    }

    #[test]
    fn evaluates_red_cell_indices() {
        let v = values();
        assert_eq!(evaluate("({{HCT}} / {{RBC}}) * 10", &v).unwrap(), 75.0);
        assert_eq!(evaluate("({{HGB}} / {{RBC}}) * 10", &v).unwrap(), 25.0);
        let mchc = evaluate("({{HGB}} / {{HCT}}) * 100", &v).unwrap();
        assert_eq!(format!("{mchc:.1}"), "33.3");
    }

    #[test]
    fn integer_literals_divide_as_floats() {
        let v = HashMap::from([("TG".into(), 7.0)]);
        assert_eq!(evaluate("{{TG}} / 5", &v).unwrap(), 1.4);
        assert_eq!(evaluate("10 / 4", &HashMap::new()).unwrap(), 2.5);
    }

    #[test]
    fn unknown_dependency_is_rejected() {
        let error = evaluate("{{XYZ}} * 2", &values()).unwrap_err();
        assert!(error.to_string().contains("Unknown dependency: XYZ"));
    }
}
