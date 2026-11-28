use rusqlite::{params, Connection, OptionalExtension};

use crate::errors::AppError;
use crate::models::pdf_template::PdfTemplate;

fn map_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<PdfTemplate> {
    Ok(PdfTemplate {
        id: row.get(0)?,
        kind: row.get(1)?,
        name: row.get(2)?,
        paper_width_mm: row.get(3)?,
        paper_height_mm: row.get(4)?,
        template_json: row.get(5)?,
        is_builtin: row.get::<_, i64>(6)? != 0,
        version: row.get(7)?,
        updated_at: row.get(8)?,
        updated_by: row.get(9)?,
    })
}

const COLUMNS: &str =
    "id, kind, name, paper_width_mm, paper_height_mm, template_json, is_builtin, version, updated_at, updated_by";

pub fn find(connection: &Connection, kind: &str) -> Result<Option<PdfTemplate>, AppError> {
    Ok(connection
        .query_row(
            &format!("SELECT {COLUMNS} FROM pdf_templates WHERE kind = ?1"),
            params![kind],
            map_row,
        )
        .optional()?)
}

pub fn all(connection: &Connection) -> Result<Vec<PdfTemplate>, AppError> {
    let mut statement = connection.prepare(&format!(
        "SELECT {COLUMNS} FROM pdf_templates ORDER BY kind"
    ))?;
    let rows = statement.query_map([], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

#[allow(clippy::too_many_arguments)]
pub fn save(
    connection: &Connection,
    kind: &str,
    name: &str,
    paper_width_mm: f64,
    paper_height_mm: f64,
    template_json: &str,
    version: i64,
    updated_by: Option<i64>,
) -> Result<(), AppError> {
    connection.execute(
        "INSERT INTO pdf_templates \
            (kind, name, paper_width_mm, paper_height_mm, template_json, is_builtin, version, updated_at, updated_by) \
         VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6, datetime('now'), ?7) \
         ON CONFLICT(kind) DO UPDATE SET \
            name = excluded.name, \
            paper_width_mm = excluded.paper_width_mm, \
            paper_height_mm = excluded.paper_height_mm, \
            template_json = excluded.template_json, \
            is_builtin = 0, \
            version = excluded.version, \
            updated_at = datetime('now'), \
            updated_by = excluded.updated_by",
        params![
            kind,
            name,
            paper_width_mm,
            paper_height_mm,
            template_json,
            version,
            updated_by
        ],
    )?;
    Ok(())
}

pub fn delete(connection: &Connection, kind: &str) -> Result<(), AppError> {
    connection.execute(
        "DELETE FROM pdf_templates WHERE kind = ?1",
        params![kind],
    )?;
    Ok(())
}
