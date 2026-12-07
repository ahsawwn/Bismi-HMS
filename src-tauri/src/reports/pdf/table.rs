//! Tables: Semibold 8 pt uppercase gray header over a 0.5 pt rule, 5 mm rows,
//! #FAFAF9 on alternate rows from 4 rows up. Numeric columns (amounts, counts)
//! are right-aligned, kept on one line and widened if they need the room.

use super::draw::baseline;
use super::fonts::text_width_mm;
use super::style::*;
use super::text::wrap;
use super::typography::display;
use super::PdfReport;

const PAD: f32 = 1.5;

/// Amounts, counts, percentages: digits with `Rs.`, sign, grouping or `%`.
fn is_numeric(cell: &str) -> bool {
    let value = cell.trim();
    let value = value.strip_prefix('-').unwrap_or(value).trim_start();
    let value = value.strip_prefix("Rs.").unwrap_or(value).trim_start();
    !value.is_empty()
        && value.chars().any(|c| c.is_ascii_digit())
        && value.chars().all(|c| c.is_ascii_digit() || matches!(c, ',' | '.' | '-' | '+' | '%'))
}

/// With no rows to look at, money columns are known by their header.
fn is_money_header(header: &str) -> bool {
    ["AMOUNT", "TOTAL", "PAID", "BALANCE", "NET", "CASH", "REVENUE", "EXPENSES", "QTY"]
        .iter()
        .any(|word| header.contains(word))
}

struct Column {
    x: f32,
    width: f32,
    numeric: bool,
}

impl PdfReport {
    /// Columns are relative widths scaled to the content width. Text cells wrap
    /// within their column, so nothing is cut off; the header repeats on new pages.
    pub fn table(&mut self, headers: &[&str], rows: &[Vec<String>], widths: &[f32]) {
        let rows: Vec<Vec<String>> = rows.iter().map(|row| row.iter().map(|cell| display(cell)).collect()).collect();
        let headers: Vec<String> = headers.iter().map(|h| display(h).to_uppercase()).collect();
        let columns = self.columns(&headers, &rows, widths);
        let size = self.paper.table_size;
        self.ensure_space(HEADER_ROW + ROW * 2.0);
        self.table_header(&headers, &columns);
        if rows.is_empty() {
            let base = baseline(self.y.0 - 0.8, size);
            self.put("No entries.", Face::Regular, size, self.margin + PAD, base, GRAY, 0.0);
            self.y.0 -= ROW + 1.5;
            return;
        }
        let striped = rows.len() >= STRIPE_FROM_ROWS;
        for (index, row) in rows.iter().enumerate() {
            let cells: Vec<Vec<String>> = columns
                .iter()
                .enumerate()
                .map(|(i, column)| {
                    let cell = row.get(i).map(String::as_str).unwrap_or("");
                    if column.numeric { vec![cell.to_owned()] } else { wrap(cell, Face::Regular, size, column.width - 2.0 * PAD) }
                })
                .collect();
            let lines = cells.iter().map(Vec::len).max().unwrap_or(1);
            let height = ROW + (lines - 1) as f32 * ROW_LINE;
            if self.ensure_space(height) {
                self.table_header(&headers, &columns);
            }
            if striped && index % 2 == 1 {
                self.fill(self.margin, self.y.0 - height, self.content_width, height, STRIPE);
            }
            for (column, cell) in columns.iter().zip(&cells) {
                for (line, text) in cell.iter().enumerate() {
                    let base = baseline(self.y.0 - 0.8 - line as f32 * ROW_LINE, size);
                    if column.numeric {
                        let room = column.width - 2.0 * PAD;
                        let fitted = fit_size(text, size, room);
                        self.put_right(text, Face::Regular, fitted, column.x + column.width - PAD, base, INK, 0.0);
                    } else {
                        self.put(text, Face::Regular, size, column.x + PAD, base, INK, 0.0);
                    }
                }
            }
            self.y.0 -= height;
        }
        self.y.0 -= 1.5;
    }

    fn table_header(&mut self, headers: &[String], columns: &[Column]) {
        let base = baseline(self.y.0 - 1.4, SIZE_SMALL);
        for (column, header) in columns.iter().zip(headers) {
            if column.numeric {
                let right = column.x + column.width - PAD;
                self.put_right(header, Face::Semibold, SIZE_SMALL, right, base, GRAY, TRACKING);
            } else {
                self.put(header, Face::Semibold, SIZE_SMALL, column.x + PAD, base, GRAY, TRACKING);
            }
        }
        let rule_y = self.y.0 - HEADER_ROW;
        self.hairline(self.margin, self.margin + self.content_width, rule_y, RULE, HAIRLINE_PT);
        self.y.0 = rule_y;
    }

    /// Scaled columns; numeric ones borrow width from text columns to fit amounts.
    fn columns(&self, headers: &[String], rows: &[Vec<String>], widths: &[f32]) -> Vec<Column> {
        let total: f32 = widths.iter().sum::<f32>().max(f32::EPSILON);
        let mut scaled: Vec<f32> = widths.iter().map(|w| self.content_width * w / total).collect();
        let numeric: Vec<bool> = (0..widths.len())
            .map(|i| {
                let mut cells = rows.iter().filter_map(|row| row.get(i)).filter(|c| !c.trim().is_empty()).peekable();
                match cells.peek() {
                    Some(_) => cells.all(|c| is_numeric(c)),
                    None => headers.get(i).is_some_and(|h| is_money_header(h)),
                }
            })
            .collect();
        let size = self.paper.table_size;
        let needed: Vec<f32> = (0..widths.len())
            .map(|i| {
                let widest = rows.iter().filter_map(|row| row.get(i)).map(|c| text_width_mm(c, Face::Regular, size, 0.0)).fold(0.0, f32::max);
                let header = headers.get(i).map(|h| text_width_mm(h, Face::Semibold, SIZE_SMALL, TRACKING)).unwrap_or(0.0);
                widest.max(header) + 2.0 * PAD
            })
            .collect();
        let deficit: f32 = (0..widths.len()).filter(|i| numeric[*i]).map(|i| (needed[i] - scaled[i]).max(0.0)).sum();
        let spare: f32 = (0..widths.len()).filter(|i| !numeric[*i]).map(|i| scaled[i] * 0.4).sum();
        if deficit > 0.0 && spare > 0.0 {
            let take = deficit.min(spare) / spare;
            for i in 0..widths.len() {
                if numeric[i] {
                    let grow = (needed[i] - scaled[i]).max(0.0) * deficit.min(spare) / deficit;
                    scaled[i] += grow;
                } else {
                    scaled[i] -= scaled[i] * 0.4 * take;
                }
            }
        }
        let mut x = self.margin;
        scaled
            .into_iter()
            .zip(numeric)
            .map(|(width, numeric)| {
                let column = Column { x, width, numeric };
                x += width;
                column
            })
            .collect()
    }
}

/// The largest size (down to 6.5 pt) at which an amount fits on one line.
fn fit_size(text: &str, size: f32, room: f32) -> f32 {
    let width = text_width_mm(text, Face::Regular, size, 0.0);
    if width <= room {
        size
    } else {
        (size * room / width).max(6.5)
    }
}
