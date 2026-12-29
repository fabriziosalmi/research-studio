/// Deterministic, zero-dependency SVG bar chart generator from Markdown tables.
/// Extracts the first numeric column from a Markdown table and renders a clean,
/// print-ready vector chart suitable for HTML reports and Typst/arXiv papers.
fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn parse_number(cell: &str) -> Option<f64> {
    let cleaned = cell
        .trim()
        .replace('%', "")
        .replace('€', "")
        .replace('$', "")
        .replace(' ', "");
    if cleaned.is_empty() {
        return None;
    }
    // Support both 1,234.56 and 1.234,56 European notation
    let normalized = if cleaned.contains(',') && cleaned.contains('.') {
        if cleaned.rfind(',') > cleaned.rfind('.') {
            cleaned.replace('.', "").replace(',', ".")
        } else {
            cleaned.replace(',', "")
        }
    } else if cleaned.contains(',') {
        cleaned.replace(',', ".")
    } else {
        cleaned
    };
    normalized.parse::<f64>().ok().filter(|v| v.is_finite())
}

pub fn generate_svg_chart_from_markdown_table(title: &str, md_table: &str) -> Result<String, String> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    for raw in md_table.lines() {
        let line = raw.trim();
        if !(line.starts_with('|') && line.ends_with('|')) {
            continue;
        }
        let cells: Vec<String> = line
            .trim_matches('|')
            .split('|')
            .map(|c| c.trim().to_string())
            .collect();
        if cells.is_empty()
            || cells
                .iter()
                .all(|c| c.chars().all(|ch| ch == '-' || ch == ':' || ch == ' '))
        {
            continue;
        }
        rows.push(cells);
    }

    if rows.len() < 2 {
        return Err("Nessuna tabella con almeno una riga di dati trovata.".to_string());
    }

    let header = &rows[0];
    let data_rows = &rows[1..];
    let max_cols = header.len();

    // Find the first column >= 1 with at least one numeric value
    let mut val_col: Option<usize> = None;
    for col in 1..max_cols {
        if data_rows
            .iter()
            .any(|r| r.get(col).and_then(|c| parse_number(c)).is_some())
        {
            val_col = Some(col);
            break;
        }
    }
    let Some(vcol) = val_col else {
        return Err("Nessuna colonna numerica trovata nella tabella.".to_string());
    };

    let points: Vec<(String, f64)> = data_rows
        .iter()
        .take(16)
        .filter_map(|r| {
            let label = r.first()?.clone();
            let val = r.get(vcol).and_then(|c| parse_number(c))?;
            Some((label, val))
        })
        .collect();

    if points.is_empty() {
        return Err("Impossibile estrarre coppie etichetta/valore.".to_string());
    }

    let max_val = points
        .iter()
        .map(|(_, v)| v.abs())
        .fold(0.0_f64, f64::max)
        .max(1.0);

    let width = 680usize;
    let pad_left = 56usize;
    let pad_right = 24usize;
    let pad_top = 48usize;
    let pad_bottom = 64usize;
    let plot_h = 220usize;
    let plot_w = width - pad_left - pad_right;
    let height = pad_top + plot_h + pad_bottom;

    let step = plot_w as f64 / points.len() as f64;
    let bar_w = (step * 0.62).max(10.0).min(54.0);

    let metric_name = header.get(vcol).map(|s| s.as_str()).unwrap_or("Value");
    let mut svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}" font-family="-apple-system, BlinkMacSystemFont, Segoe UI, sans-serif">
  <rect width="{width}" height="{height}" fill="#ffffff" rx="8"/>
  <text x="{pad_left}" y="26" font-size="14" font-weight="700" fill="#182230">{}</text>
  <text x="{}" y="26" font-size="11" fill="#64748b" text-anchor="end">{}</text>
  <line x1="{pad_left}" y1="{}" x2="{}" y2="{}" stroke="#cbd5e1" stroke-width="1"/>
"##,
        escape_xml(title),
        width - pad_right,
        escape_xml(metric_name),
        pad_top + plot_h,
        width - pad_right,
        pad_top + plot_h
    );

    for (idx, (label, val)) in points.iter().enumerate() {
        let ratio = (val.abs() / max_val).min(1.0);
        let h = (ratio * plot_h as f64).max(2.0);
        let x = pad_left as f64 + idx as f64 * step + (step - bar_w) / 2.0;
        let y = (pad_top + plot_h) as f64 - h;
        let short_label: String = label.chars().take(14).collect();
        let val_text = if val.fract() == 0.0 {
            format!("{val:.0}")
        } else {
            format!("{val:.2}")
        };
        svg.push_str(&format!(
            r##"  <rect x="{x:.1}" y="{y:.1}" width="{bar_w:.1}" height="{h:.1}" fill="#1f4ed8" rx="3"/>
  <text x="{:.1}" y="{:.1}" font-size="10" fill="#1e293b" text-anchor="middle">{}</text>
  <text x="{:.1}" y="{}" font-size="10" fill="#475569" text-anchor="middle">{}</text>
"##,
            x + bar_w / 2.0,
            (y - 5.0).max(12.0),
            escape_xml(&val_text),
            x + bar_w / 2.0,
            pad_top + plot_h + 18,
            escape_xml(&short_label)
        ));
    }

    svg.push_str("</svg>\n");
    Ok(svg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_svg_from_markdown_table() {
        let md = "| Year | Revenue |\n| --- | --- |\n| 2023 | 1200 |\n| 2024 | 1850,5 |\n";
        let svg = generate_svg_chart_from_markdown_table("Annual Output", md).unwrap();
        assert!(svg.starts_with("<svg"));
        assert!(svg.contains("Annual Output"));
        assert!(svg.contains("1850.50"));
        assert!(svg.contains("2024"));
    }
}
