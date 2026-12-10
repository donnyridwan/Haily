//! Small helper for server-generated `.xlsx` files.

use axum::body::Body;
use axum::http::{HeaderValue, header};
use axum::response::Response;
use rust_xlsxwriter::{Format, Workbook};

use crate::error::ApiError;

pub enum Cell {
    T(String),
    N(i64),
}

/// One sheet: a bold header row, then the data. Numbers stay numbers so
/// they can be summed in the spreadsheet.
pub fn build(sheet: &str, headers: &[&str], rows: &[Vec<Cell>]) -> Result<Vec<u8>, ApiError> {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name(sheet).map_err(|_| ApiError::internal())?;
    let bold = Format::new().set_bold();
    let money = Format::new().set_num_format("#,##0");
    for (c, h) in headers.iter().enumerate() {
        ws.write_string_with_format(0, c as u16, *h, &bold)
            .map_err(|_| ApiError::internal())?;
        ws.set_column_width(c as u16, if c == 0 { 28 } else { 14 })
            .map_err(|_| ApiError::internal())?;
    }
    for (r, row) in rows.iter().enumerate() {
        let r = r as u32 + 1;
        for (c, cell) in row.iter().enumerate() {
            let c = c as u16;
            match cell {
                Cell::T(s) => ws.write_string(r, c, s),
                Cell::N(n) => ws.write_number_with_format(r, c, *n as f64, &money),
            }
            .map_err(|_| ApiError::internal())?;
        }
    }
    ws.set_freeze_panes(1, 0)
        .map_err(|_| ApiError::internal())?;
    wb.save_to_buffer().map_err(|_| ApiError::internal())
}

pub fn response(bytes: Vec<u8>, file_name: &str) -> Response {
    let mut res = Response::new(Body::from(bytes));
    let h = res.headers_mut();
    h.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static(
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        ),
    );
    if let Ok(v) = HeaderValue::from_str(&format!("attachment; filename=\"{file_name}\"")) {
        h.insert(header::CONTENT_DISPOSITION, v);
    }
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    res
}
