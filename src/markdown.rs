//! Markdown rendering of a parsed [`SpatialDocument`] (issue #17).
//!
//! Text blocks become paragraphs in reading order and detected tables
//! become GitHub-flavored Markdown tables, so the output can be read in
//! a terminal, piped into other tools, or fed straight to an LLM.

use crate::types::{RawSpatialDocument, SpatialDocument, SpatialTable};

/// Escapes a table cell so pipes and newlines cannot break the matrix.
fn escape_cell(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('|', "\\|")
        .replace(['\n', '\r'], " ")
        .trim()
        .to_string()
}

/// Renders one detected table as a GitHub-flavored Markdown table.
///
/// Uses `headers` as the header row when present; otherwise the first
/// data row becomes the header (Markdown tables require one). Returns
/// an empty string for a table with no rows and no headers.
pub fn table_to_markdown(table: &SpatialTable) -> String {
    let mut matrix: Vec<Vec<String>> = Vec::new();
    if !table.headers.is_empty() {
        matrix.push(table.headers.iter().map(|h| escape_cell(h)).collect());
    }
    for row in &table.rows {
        matrix.push(row.iter().map(|c| escape_cell(c)).collect());
    }
    if matrix.is_empty() {
        return String::new();
    }
    let cols = matrix.iter().map(|r| r.len()).max().unwrap_or(0);
    if cols == 0 {
        return String::new();
    }
    for row in &mut matrix {
        row.resize(cols, String::new());
    }
    let mut out = String::new();
    out.push_str(&format!("| {} |\n", matrix[0].join(" | ")));
    out.push_str(&format!("| {} |\n", vec!["---"; cols].join(" | ")));
    for row in &matrix[1..] {
        out.push_str(&format!("| {} |\n", row.join(" | ")));
    }
    out.trim_end().to_string()
}

/// Renders a structured document as Markdown: one section per page,
/// text blocks as paragraphs, tables as Markdown matrices.
///
/// Blocks and tables are interleaved by their vertical position
/// (`bbox.y0`) so a table appears where it sits on the page instead of
/// being dumped after all the text.
pub fn document_to_markdown(doc: &SpatialDocument) -> String {
    let mut out = String::new();
    for page in &doc.pages {
        out.push_str(&format!("## Page {}\n\n", page.page_number));
        // (y0, rendered) pairs, sorted into reading position.
        let mut parts: Vec<(f32, String)> = Vec::new();
        for block in &page.text_blocks {
            let text = block
                .lines
                .iter()
                .map(|l| l.text.trim())
                .filter(|t| !t.is_empty())
                .collect::<Vec<_>>()
                .join("\n");
            if !text.is_empty() {
                parts.push((block.bbox.y0, text));
            }
        }
        for table in &page.tables {
            let md = table_to_markdown(table);
            if !md.is_empty() {
                parts.push((table.bbox.y0, md));
            }
        }
        parts.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        for (_, part) in parts {
            out.push_str(&part);
            out.push_str("\n\n");
        }
    }
    out.trim_end().to_string() + "\n"
}

/// Renders a raw span dump as Markdown: one section per page with the
/// spans grouped into lines by vertical proximity, in reading order.
pub fn raw_document_to_markdown(doc: &RawSpatialDocument) -> String {
    let mut out = String::new();
    let mut current_page = 0usize;
    let mut line_y: Option<f32> = None;
    let mut line: Vec<&str> = Vec::new();
    let flush = |out: &mut String, line: &mut Vec<&str>| {
        if !line.is_empty() {
            out.push_str(&line.join(" "));
            out.push('\n');
            line.clear();
        }
    };
    for span in &doc.spans {
        if span.page != current_page {
            flush(&mut out, &mut line);
            current_page = span.page;
            line_y = None;
            out.push_str(&format!("\n## Page {}\n\n", span.page));
        }
        match line_y {
            Some(y) if (span.y0 - y).abs() <= 3.0 => line.push(span.text.trim()),
            _ => {
                flush(&mut out, &mut line);
                line_y = Some(span.y0);
                line.push(span.text.trim());
            }
        }
    }
    flush(&mut out, &mut line);
    out.trim_start().trim_end().to_string() + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::*;

    fn bbox(y0: f32) -> BoundingBox {
        BoundingBox::new(0.0, y0, 100.0, y0 + 10.0)
    }

    #[test]
    fn test_table_to_markdown_escapes_cells() {
        let table = SpatialTable {
            table_id: 0,
            bbox: bbox(0.0),
            col_count: 2,
            row_count: 1,
            headers: vec!["Name".into(), "Value | unit".into()],
            rows: vec![vec!["alpha".into(), "1\n2".into()]],
            cells: vec![],
        };
        assert_eq!(
            table_to_markdown(&table),
            "| Name | Value \\| unit |\n| --- | --- |\n| alpha | 1 2 |"
        );
    }

    #[test]
    fn test_document_to_markdown_interleaves_by_position() {
        let page = SpatialPage {
            page_number: 1,
            width: 612.0,
            height: 792.0,
            rotation: 0,
            initial_rotation: 0,
            coordinate_system: "source".to_string(),
            text_blocks: vec![
                SpatialBlock {
                    block_id: 1,
                    block_type: "text".into(),
                    bbox: bbox(200.0),
                    lines: vec![SpatialLine {
                        text: "After the table".into(),
                        bbox: bbox(200.0),
                        spans: vec![],
                    }],
                    is_complex_layout: false,
                    complexity_score: None,
                },
                SpatialBlock {
                    block_id: 0,
                    block_type: "text".into(),
                    bbox: bbox(50.0),
                    lines: vec![SpatialLine {
                        text: "Before the table".into(),
                        bbox: bbox(50.0),
                        spans: vec![],
                    }],
                    is_complex_layout: false,
                    complexity_score: None,
                },
            ],
            tables: vec![SpatialTable {
                table_id: 0,
                bbox: bbox(100.0),
                col_count: 2,
                row_count: 1,
                headers: vec!["A".into(), "B".into()],
                rows: vec![vec!["1".into(), "2".into()]],
                cells: vec![],
            }],
            raw_span_count: 2,
            images: vec![],
            drawings: vec![],
            media_box: None,
            crop_box: None,
            is_complex_layout: false,
        };
        let doc = SpatialDocument {
            file_name: "x.pdf".into(),
            total_pages: 1,
            parse_time_ms: 1.0,
            pages: vec![page],
        };
        let md = document_to_markdown(&doc);
        let before = md.find("Before the table").unwrap();
        let table = md.find("| A | B |").unwrap();
        let after = md.find("After the table").unwrap();
        assert!(before < table && table < after, "markdown:\n{md}");
        assert!(md.starts_with("## Page 1\n"));
    }
}
