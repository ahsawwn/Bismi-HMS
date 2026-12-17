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
        is_active: row.get::<_, i64>(7)? != 0,
        version: row.get(8)?,
        updated_at: row.get(9)?,
        updated_by: row.get(10)?,
        credit: None,
    })
}

const COLUMNS: &str = "id, kind, name, paper_width_mm, paper_height_mm, template_json, \
    is_builtin, is_active, version, updated_at, updated_by";

pub fn find_by_id(connection: &Connection, id: i64) -> Result<Option<PdfTemplate>, AppError> {
    Ok(connection
        .query_row(
            &format!("SELECT {COLUMNS} FROM pdf_templates WHERE id = ?1"),
            params![id],
            map_row,
        )
        .optional()?)
}

pub fn find_active(connection: &Connection, kind: &str) -> Result<Option<PdfTemplate>, AppError> {
    Ok(connection
        .query_row(
            &format!("SELECT {COLUMNS} FROM pdf_templates WHERE kind = ?1 AND is_active = 1"),
            params![kind],
            map_row,
        )
        .optional()?)
}

pub fn all(connection: &Connection) -> Result<Vec<PdfTemplate>, AppError> {
    let mut statement = connection.prepare(&format!(
        "SELECT {COLUMNS} FROM pdf_templates ORDER BY kind, is_active DESC, name"
    ))?;
    let rows = statement.query_map([], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn any_for_kind(connection: &Connection, kind: &str) -> Result<bool, AppError> {
    Ok(connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM pdf_templates WHERE kind = ?1)",
        params![kind],
        |row| row.get::<_, i64>(0),
    )? != 0)
}

#[allow(clippy::too_many_arguments)]
pub fn insert(
    connection: &Connection,
    kind: &str,
    name: &str,
    paper_width_mm: f64,
    paper_height_mm: f64,
    template_json: &str,
    is_builtin: bool,
    is_active: bool,
    version: i64,
    updated_by: Option<i64>,
) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO pdf_templates \
            (kind, name, paper_width_mm, paper_height_mm, template_json, \
             is_builtin, is_active, version, updated_at, updated_by) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, datetime('now'), ?9)",
        params![
            kind,
            name,
            paper_width_mm,
            paper_height_mm,
            template_json,
            is_builtin as i64,
            is_active as i64,
            version,
            updated_by
        ],
    )?;
    Ok(connection.last_insert_rowid())
}

#[allow(clippy::too_many_arguments)]
pub fn update_content(
    connection: &Connection,
    id: i64,
    name: &str,
    paper_width_mm: f64,
    paper_height_mm: f64,
    template_json: &str,
    version: i64,
    updated_by: Option<i64>,
) -> Result<(), AppError> {
    connection.execute(
        "UPDATE pdf_templates SET \
            name = ?2, \
            paper_width_mm = ?3, \
            paper_height_mm = ?4, \
            template_json = ?5, \
            version = ?6, \
            updated_at = datetime('now'), \
            updated_by = ?7 \
         WHERE id = ?1",
        params![id, name, paper_width_mm, paper_height_mm, template_json, version, updated_by],
    )?;
    Ok(())
}

/// Activates `id` as the one active template for `kind`, clearing every
/// sibling first so the partial unique index (`idx_pdf_templates_active_kind`)
/// is never violated even momentarily. Errors (instead of committing a
/// zero-active-row state) if `id` no longer exists for `kind` by the time the
/// second UPDATE runs — e.g. a concurrent delete of that row.
pub fn set_active(connection: &Connection, id: i64, kind: &str) -> Result<(), AppError> {
    connection.execute(
        "UPDATE pdf_templates SET is_active = 0 WHERE kind = ?1",
        params![kind],
    )?;
    let affected = match connection.execute(
        "UPDATE pdf_templates SET is_active = 1 WHERE id = ?1",
        params![id],
    ) {
        Ok(rows) => rows,
        Err(rusqlite::Error::SqliteFailure(error, _))
            if error.code == rusqlite::ErrorCode::ConstraintViolation =>
        {
            return Err(AppError::Domain {
                code: "TEMPLATE_ACTIVATION_CONFLICT",
                message: "Another template of this kind is already active".into(),
            });
        }
        Err(error) => return Err(error.into()),
    };
    if affected != 1 {
        return Err(AppError::Domain {
            code: "TEMPLATE_NOT_FOUND",
            message: "That template no longer exists".into(),
        });
    }
    Ok(())
}

pub fn delete(connection: &Connection, id: i64) -> Result<(), AppError> {
    connection.execute("DELETE FROM pdf_templates WHERE id = ?1", params![id])?;
    Ok(())
}
