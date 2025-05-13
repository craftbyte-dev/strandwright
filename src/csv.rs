//! Writing tables as CSV for a spreadsheet: a header, one row a line, cells quoted only when
//! they hold a comma, a quote or a line break.

use crate::error::{Error, Result};

/// One cell, quoted if it needs to be.
pub fn cell(text: &str) -> String {
    if text.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_string()
    }
}

/// A whole table as CSV text, each row as long as the header.
pub fn table(head: &[&str], rows: &[Vec<String>]) -> Result<String> {
    let mut out = head.iter().map(|h| cell(h)).collect::<Vec<_>>().join(",");
    out.push('\n');
    for (i, r) in rows.iter().enumerate() {
        if r.len() != head.len() {
            return Err(Error::spec(format!(
                "row {} has {} cells for {} columns",
                i + 1,
                r.len(),
                head.len()
            )));
        }
        out.push_str(&r.iter().map(|c| cell(c)).collect::<Vec<_>>().join(","));
        out.push('\n');
    }
    Ok(out)
}

/// Write a table to a file, naming the file in any error.
pub fn save(path: &std::path::Path, head: &[&str], rows: &[Vec<String>]) -> Result<()> {
    std::fs::write(path, table(head, rows)?).map_err(|e| Error::io(path, e))
}
