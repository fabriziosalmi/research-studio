use crate::kb;
use crate::models::{
    CheckStatus, DoiCheckResult, KbItem, NumericCheckResult, NumericProvenance, PublicationInput,
    PublicationVersion, UrlCheckResult, VerificationReport,
};
use crate::workspace::{atomic_write, now_iso, project_dir_by_id, safe_join};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::OnceLock;
use std::time::Duration;

fn sha256_hex(content: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(content.as_bytes());
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn escape_html(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn extract_dois(text: &str) -> Vec<String> {
    let mut found = BTreeSet::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i + 3 < bytes.len() {
        if bytes[i] == b'1' && bytes[i + 1] == b'0' && bytes[i + 2] == b'.' {
            let prev_ok = i == 0 || !bytes[i - 1].is_ascii_alphanumeric();
            if prev_ok {
                let start = i;
                let mut j = i + 3;
                let mut digits = 0;
                while j < bytes.len() && bytes[j].is_ascii_digit() {
                    digits += 1;
                    j += 1;
                }
                if (4..=9).contains(&digits) && j < bytes.len() && bytes[j] == b'/' {
                    j += 1;
                    while j < bytes.len() {
                        let b = bytes[j];
                        if b.is_ascii_whitespace()
                            || matches!(b, b')' | b']' | b'>' | b'"' | b'\'' | b',' | b';')
                        {
                            break;
                        }
                        j += 1;
                    }
                    let mut candidate = text[start..j].trim_end_matches('.').to_string();
                    if candidate.len() > 8 {
                        candidate = candidate.trim_end_matches(['.', ',', ';', ')']).to_string();
                        found.insert(candidate);
                    }
                    i = j;
                    continue;
                }
            }
        }
        i += 1;
    }
    found.into_iter().collect()
}

fn extract_urls(text: &str) -> Vec<String> {
    let mut found = BTreeSet::new();
    for token in text.split_whitespace() {
        let cleaned = token
            .trim_start_matches(['(', '[', '<', '"', '\''])
            .trim_end_matches([')', ']', '>', '"', '\'', '.', ',', ';']);
        if cleaned.starts_with("https://") || cleaned.starts_with("http://") {
            if !cleaned.contains("doi.org/") {
                found.insert(cleaned.to_string());
            }
        }
    }
    found.into_iter().take(40).collect()
}

fn extract_significant_numbers(text: &str) -> Vec<String> {
    let mut set = BTreeSet::new();
    for raw in text.split(|c: char| !c.is_ascii_digit() && c != '.' && c != ',' && c != '%') {
        let cleaned = raw.trim_matches(['.', ',']);
        if cleaned.is_empty() {
            continue;
        }
        let digit_count = cleaned.chars().filter(|c| c.is_ascii_digit()).count();
        // Skip trivial single digits (section numbers, list bullets 1..9)
        if digit_count >= 2 && digit_count <= 12 {
            // Skip common markdown heading/list markers like "10."
            if cleaned.len() == 2 && cleaned.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            set.insert(cleaned.to_string());
        }
    }
    set.into_iter().take(80).collect()
}

fn verify_doi_online(doi: &str, manuscript_text: &str) -> DoiCheckResult {
    let endpoint = format!("https://api.openalex.org/works/https://doi.org/{doi}");
    let resp = ureq::get(&endpoint)
        .set("User-Agent", "ResearchStudio/0.1 (deterministic verifier)")
        .timeout(Duration::from_secs(8))
        .call();

    match resp {
        Ok(r) => match r.into_json::<serde_json::Value>() {
            Ok(json) => {
                let title = json
                    .get("title")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());
                let year = json
                    .get("publication_year")
                    .and_then(|v| v.as_u64())
                    .map(|y| y as u32);
                // Deterministic year-consistency check near the DOI mention
                if let Some(y) = year {
                    let y_str = y.to_string();
                    if let Some(pos) = manuscript_text.find(doi) {
                        let start = pos.saturating_sub(140);
                        let end = (pos + doi.len() + 140).min(manuscript_text.len());
                        let window = &manuscript_text[start..end];
                        let has_other_year = window
                            .split(|c: char| !c.is_ascii_digit())
                            .any(|tok| {
                                tok.len() == 4
                                    && (tok.starts_with("19") || tok.starts_with("20"))
                                    && tok != y_str
                            });
                        if has_other_year && !window.contains(&y_str) {
                            return DoiCheckResult {
                                doi: doi.to_string(),
                                status: CheckStatus::Warning,
                                resolved_title: title,
                                resolved_year: year,
                                message: format!(
                                    "DOI resolved (year {y}), but nearby text mentions a different year."
                                ),
                            };
                        }
                    }
                }
                DoiCheckResult {
                    doi: doi.to_string(),
                    status: CheckStatus::Pass,
                    resolved_title: title,
                    resolved_year: year,
                    message: "DOI resolved on OpenAlex.".to_string(),
                }
            }
            Err(_) => DoiCheckResult {
                doi: doi.to_string(),
                status: CheckStatus::Warning,
                resolved_title: None,
                resolved_year: None,
                message: "DOI responded but metadata JSON could not be parsed.".to_string(),
            },
        },
        Err(ureq::Error::Status(code, _)) => DoiCheckResult {
            doi: doi.to_string(),
            status: CheckStatus::Fail,
            resolved_title: None,
            resolved_year: None,
            message: format!("DOI failed to resolve (HTTP {code})."),
        },
        Err(err) => DoiCheckResult {
            doi: doi.to_string(),
            status: CheckStatus::Warning,
            resolved_title: None,
            resolved_year: None,
            message: format!("Network error checking DOI: {err}"),
        },
    }
}

fn verify_url_online(url: &str) -> UrlCheckResult {
    let head = ureq::head(url)
        .set("User-Agent", "ResearchStudio/0.1 (link verifier)")
        .timeout(Duration::from_secs(6))
        .call();

    let res = match head {
        Err(ureq::Error::Status(405, _)) | Err(ureq::Error::Status(403, _)) => ureq::get(url)
            .set("User-Agent", "ResearchStudio/0.1 (link verifier)")
            .timeout(Duration::from_secs(6))
            .call(),
        other => other,
    };

    match res {
        Ok(r) => {
            let code = r.status();
            UrlCheckResult {
                url: url.to_string(),
                http_status: Some(code),
                status: CheckStatus::Pass,
                message: format!("Reachable (HTTP {code})."),
            }
        }
        Err(ureq::Error::Status(code, _)) => UrlCheckResult {
            url: url.to_string(),
            http_status: Some(code),
            status: if code == 404 || code >= 500 {
                CheckStatus::Fail
            } else {
                CheckStatus::Warning
            },
            message: format!("Returned HTTP {code}."),
        },
        Err(err) => UrlCheckResult {
            url: url.to_string(),
            http_status: None,
            status: CheckStatus::Warning,
            message: format!("Unreachable: {err}"),
        },
    }
}

fn collect_source_entries(dir: &Path, kb_items: &[KbItem]) -> Vec<(String, String)> {
    let mut entries_out = Vec::new();
    let extracted_dir = dir.join("extracted");
    if let Ok(entries) = fs::read_dir(&extracted_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if let Ok(content) = fs::read_to_string(entry.path()) {
                entries_out.push((name, content));
            }
        }
    }
    for item in kb_items {
        let mut text = String::new();
        if let Some(y) = item.year {
            text.push_str(&format!("{y}\n"));
        }
        if let Some(abs) = &item.abstract_text {
            text.push_str(abs);
            text.push('\n');
        }
        if !text.is_empty() {
            entries_out.push((format!("KB: {}", item.title), text));
        }
    }
    entries_out
}

fn check_numeric_parity_with_provenance(
    manuscript: &str,
    sources: &[(String, String)],
) -> NumericCheckResult {
    let numbers = extract_significant_numbers(manuscript);
    if numbers.is_empty() {
        return NumericCheckResult {
            total_numbers_checked: 0,
            grounded_count: 0,
            ungrounded_samples: Vec::new(),
            provenance: Vec::new(),
            status: CheckStatus::Pass,
        };
    }

    let mut grounded = 0usize;
    let mut ungrounded = Vec::new();
    let mut provenance = Vec::new();
    for num in &numbers {
        let bare = num.trim_end_matches('%');
        let matched: Vec<String> = sources
            .iter()
            .filter(|(_, content)| content.contains(num) || content.contains(bare))
            .map(|(name, _)| name.clone())
            .take(4)
            .collect();
        if !matched.is_empty() {
            grounded += 1;
            if provenance.len() < 24 {
                provenance.push(NumericProvenance {
                    value: num.clone(),
                    sources: matched,
                });
            }
        } else if ungrounded.len() < 12 {
            ungrounded.push(num.clone());
        }
    }

    let status = if ungrounded.is_empty() {
        CheckStatus::Pass
    } else {
        CheckStatus::Warning
    };

    NumericCheckResult {
        total_numbers_checked: numbers.len(),
        grounded_count: grounded,
        ungrounded_samples: ungrounded,
        provenance,
        status,
    }
}

pub fn verify_manuscript(input: &PublicationInput) -> Result<VerificationReport, String> {
    let (dir, _) = project_dir_by_id(&input.project_id)?;
    let all_kb = kb::load_kb().unwrap_or_default();
    let selected_kb: Vec<KbItem> = all_kb
        .into_iter()
        .filter(|i| input.kb_item_ids.contains(&i.id))
        .collect();

    let combined = format!("{}\n{}", input.abstract_text, input.manuscript);
    let mut dois = extract_dois(&combined);
    for item in &selected_kb {
        if let Some(d) = &item.doi {
            if !dois.contains(d) {
                dois.push(d.clone());
            }
        }
    }
    let urls = extract_urls(&combined);

    let doi_checks: Vec<DoiCheckResult> = if input.verify_online {
        dois.iter().map(|d| verify_doi_online(d, &combined)).collect()
    } else {
        dois.iter()
            .map(|d| DoiCheckResult {
                doi: d.clone(),
                status: CheckStatus::Warning,
                resolved_title: None,
                resolved_year: None,
                message: "Offline mode: enable online check to verify DOI.".to_string(),
            })
            .collect()
    };

    let url_checks: Vec<UrlCheckResult> = if input.verify_online {
        urls.iter().map(|u| verify_url_online(u)).collect()
    } else {
        urls.iter()
            .map(|u| UrlCheckResult {
                url: u.clone(),
                http_status: None,
                status: CheckStatus::Warning,
                message: "Offline mode: enable online check to verify URL.".to_string(),
            })
            .collect()
    };

    let sources = collect_source_entries(&dir, &selected_kb);
    let numeric_check = check_numeric_parity_with_provenance(&combined, &sources);

    let has_fail = doi_checks
        .iter()
        .any(|c| matches!(c.status, CheckStatus::Fail))
        || url_checks
            .iter()
            .any(|c| matches!(c.status, CheckStatus::Fail));
    let has_warn = doi_checks
        .iter()
        .any(|c| matches!(c.status, CheckStatus::Warning))
        || url_checks
            .iter()
            .any(|c| matches!(c.status, CheckStatus::Warning))
        || matches!(numeric_check.status, CheckStatus::Warning);

    let overall_status = if has_fail {
        CheckStatus::Fail
    } else if has_warn {
        CheckStatus::Warning
    } else {
        CheckStatus::Pass
    };

    Ok(VerificationReport {
        checked_at: now_iso(),
        overall_status,
        doi_checks,
        url_checks,
        numeric_check,
        reference_count: selected_kb.len(),
    })
}

fn markdown_to_html_body(md: &str) -> String {
    let mut out = String::new();
    let mut in_list = false;
    let mut in_table = false;
    let mut table_header_done = false;

    for raw_line in md.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            if in_list {
                out.push_str("</ul>\n");
                in_list = false;
            }
            if in_table {
                out.push_str("</tbody></table>\n");
                in_table = false;
                table_header_done = false;
            }
            continue;
        }

        if line.starts_with('|') && line.ends_with('|') {
            let cells: Vec<&str> = line
                .trim_matches('|')
                .split('|')
                .map(|c| c.trim())
                .collect();
            if cells.iter().all(|c| c.chars().all(|ch| ch == '-' || ch == ':' || ch == ' ')) {
                continue;
            }
            if !in_table {
                out.push_str("<table><thead><tr>");
                for c in &cells {
                    out.push_str(&format!("<th>{}</th>", escape_html(c)));
                }
                out.push_str("</tr></thead><tbody>\n");
                in_table = true;
                table_header_done = true;
            } else if table_header_done {
                out.push_str("<tr>");
                for c in &cells {
                    out.push_str(&format!("<td>{}</td>", escape_html(c)));
                }
                out.push_str("</tr>\n");
            }
            continue;
        }

        if in_table {
            out.push_str("</tbody></table>\n");
            in_table = false;
            table_header_done = false;
        }

        if let Some(h) = line.strip_prefix("### ") {
            out.push_str(&format!("<h3>{}</h3>\n", escape_html(h)));
        } else if let Some(h) = line.strip_prefix("## ") {
            out.push_str(&format!("<h2>{}</h2>\n", escape_html(h)));
        } else if let Some(h) = line.strip_prefix("# ") {
            out.push_str(&format!("<h1>{}</h1>\n", escape_html(h)));
        } else if let Some(item) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            if !in_list {
                out.push_str("<ul>\n");
                in_list = true;
            }
            out.push_str(&format!("<li>{}</li>\n", escape_html(item)));
        } else {
            if in_list {
                out.push_str("</ul>\n");
                in_list = false;
            }
            out.push_str(&format!("<p>{}</p>\n", escape_html(line)));
        }
    }

    if in_list {
        out.push_str("</ul>\n");
    }
    if in_table {
        out.push_str("</tbody></table>\n");
    }
    out
}

fn generate_bibtex(items: &[KbItem]) -> String {
    let mut bib = String::new();
    for (idx, item) in items.iter().enumerate() {
        let key = format!(
            "ref{}_{}",
            idx + 1,
            item.year.map(|y| y.to_string()).unwrap_or_else(|| "nd".to_string())
        );
        bib.push_str(&format!("@article{{{key},\n"));
        bib.push_str(&format!("  title = {{{}}},\n", item.title));
        if !item.authors.is_empty() {
            bib.push_str(&format!("  author = {{{}}},\n", item.authors.join(" and ")));
        }
        if let Some(y) = item.year {
            bib.push_str(&format!("  year = {{{y}}},\n"));
        }
        if let Some(v) = &item.venue {
            bib.push_str(&format!("  journal = {{{v}}},\n"));
        }
        if let Some(d) = &item.doi {
            bib.push_str(&format!("  doi = {{{d}}},\n"));
        }
        bib.push_str("}\n\n");
    }
    bib
}

fn render_academic_html(
    input: &PublicationInput,
    version: &str,
    refs: &[KbItem],
    report: &VerificationReport,
    manuscript_sha: &str,
) -> String {
    let mut refs_html = String::new();
    if !refs.is_empty() {
        refs_html.push_str("<section class=\"refs\"><h2>References</h2><ol>");
        for item in refs {
            let authors = if item.authors.is_empty() {
                String::new()
            } else {
                format!("{}. ", escape_html(&item.authors.join(", ")))
            };
            let year = item
                .year
                .map(|y| format!("({y}). "))
                .unwrap_or_default();
            let venue = item
                .venue
                .as_deref()
                .map(|v| format!(" <em>{}</em>.", escape_html(v)))
                .unwrap_or_default();
            let doi = item
                .doi
                .as_deref()
                .map(|d| format!(" DOI: {}", escape_html(d)))
                .unwrap_or_default();
            refs_html.push_str(&format!(
                "<li>{authors}{year}{}{venue}{doi}</li>",
                escape_html(&item.title)
            ));
        }
        refs_html.push_str("</ol></section>");
    }

    let badge = match report.overall_status {
        CheckStatus::Pass => "VERIFIED",
        CheckStatus::Warning => "WARNINGS",
        CheckStatus::Fail => "ACTION REQUIRED",
    };

    format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>{title}</title>
<style>
  @page {{ size: A4; margin: 22mm 20mm; }}
  body {{ font-family: Georgia, "Times New Roman", serif; color: #1b2230; max-width: 780px; margin: 0 auto; padding: 36px 28px; line-height: 1.62; font-size: 11pt; }}
  header {{ text-align: center; border-bottom: 1px solid #d0d7e2; padding-bottom: 18px; margin-bottom: 24px; }}
  h1.paper-title {{ font-size: 20pt; line-height: 1.25; margin: 0 0 10px; }}
  .authors {{ font-size: 11.5pt; font-weight: bold; margin: 4px 0; }}
  .affiliation {{ font-size: 10pt; color: #4b5563; margin: 2px 0; }}
  .meta {{ font-size: 9pt; color: #64748b; margin-top: 8px; font-family: -apple-system, sans-serif; }}
  .abstract {{ background: #f8fafc; border-left: 3px solid #1f4ed8; padding: 14px 18px; margin: 0 0 24px; }}
  .abstract h2 {{ font-size: 10pt; text-transform: uppercase; letter-spacing: 0.06em; margin: 0 0 6px; font-family: -apple-system, sans-serif; color: #1f4ed8; }}
  .keywords {{ font-size: 9.5pt; color: #475569; margin-top: 8px; }}
  h2 {{ font-size: 13.5pt; margin-top: 24px; margin-bottom: 8px; }}
  h3 {{ font-size: 11.5pt; margin-top: 18px; margin-bottom: 6px; }}
  table {{ border-collapse: collapse; width: 100%; margin: 16px 0; font-size: 10pt; }}
  th, td {{ border: 1px solid #cbd5e1; padding: 6px 9px; text-align: left; }}
  th {{ background: #f1f5f9; }}
  .refs {{ border-top: 1px solid #d0d7e2; margin-top: 32px; padding-top: 12px; font-size: 9.5pt; }}
  .refs ol {{ padding-left: 20px; }}
  footer {{ margin-top: 36px; border-top: 1px solid #e2e8f0; padding-top: 10px; font-size: 8.5pt; color: #64748b; font-family: -apple-system, sans-serif; }}
  @media print {{ body {{ padding: 0; max-width: none; }} .no-print {{ display: none; }} }}
</style>
</head>
<body>
<header>
  <h1 class="paper-title">{title}</h1>
  <div class="authors">{authors}</div>
  <div class="affiliation">{affiliation}</div>
  <div class="meta">Version {version} &middot; {date} &middot; Verification: {badge}</div>
</header>
{abstract_block}
<main>
{body}
</main>
{refs_html}
<footer>
  Generated by Research Studio ({version}) &middot; DOIs checked: {doi_count} &middot; URLs checked: {url_count} &middot; SHA-256: {sha}
</footer>
</body>
</html>
"#,
        title = escape_html(if input.title.trim().is_empty() {
            "Untitled Research Paper"
        } else {
            input.title.trim()
        }),
        authors = escape_html(input.authors.trim()),
        affiliation = escape_html(input.affiliation.trim()),
        version = escape_html(version),
        date = escape_html(&report.checked_at),
        badge = badge,
        abstract_block = if input.abstract_text.trim().is_empty() {
            String::new()
        } else {
            format!(
                "<section class=\"abstract\"><h2>Abstract</h2><p>{}</p>{}</section>",
                escape_html(input.abstract_text.trim()),
                if input.keywords.trim().is_empty() {
                    String::new()
                } else {
                    format!(
                        "<div class=\"keywords\"><strong>Keywords:</strong> {}</div>",
                        escape_html(input.keywords.trim())
                    )
                }
            )
        },
        body = markdown_to_html_body(&input.manuscript),
        refs_html = refs_html,
        doi_count = report.doi_checks.len(),
        url_count = report.url_checks.len(),
        sha = &manuscript_sha[..16],
    )
}

pub fn list_publications(project_id: &str) -> Result<Vec<PublicationVersion>, String> {
    let (dir, _) = project_dir_by_id(project_id)?;
    let pub_dir = dir.join("publications");
    if !pub_dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut versions = Vec::new();
    for entry in fs::read_dir(&pub_dir).map_err(|e| e.to_string())?.flatten() {
        let meta_path = entry.path().join("version.json");
        if meta_path.is_file() {
            if let Ok(raw) = fs::read_to_string(&meta_path) {
                if let Ok(v) = serde_json::from_str::<PublicationVersion>(&raw) {
                    versions.push(v);
                }
            }
        }
    }
    versions.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    Ok(versions)
}

fn escape_typst(input: &str) -> String {
    input
        .replace('\\', "\\\\")
        .replace('#', "\\#")
        .replace('$', "\\$")
        .replace('@', "\\@")
        .replace('<', "\\<")
        .replace('>', "\\>")
}

fn escape_latex(input: &str) -> String {
    input
        .replace('\\', "\\textbackslash{}")
        .replace('&', "\\&")
        .replace('%', "\\%")
        .replace('$', "\\$")
        .replace('#', "\\#")
        .replace('_', "\\_")
        .replace('{', "\\{")
        .replace('}', "\\}")
}

fn markdown_to_typst_body(md: &str) -> String {
    let mut out = String::new();
    let mut table_rows: Vec<Vec<String>> = Vec::new();

    let flush_table = |rows: &mut Vec<Vec<String>>, out: &mut String| {
        if rows.is_empty() {
            return;
        }
        let cols = rows.iter().map(|r| r.len()).max().unwrap_or(1);
        out.push_str(&format!("#table(\n  columns: {cols},\n  stroke: 0.5pt + rgb(\"#cbd5e1\"),\n  inset: 5pt,\n"));
        for (r_idx, row) in rows.iter().enumerate() {
            for c_idx in 0..cols {
                let cell = row.get(c_idx).map(|s| escape_typst(s)).unwrap_or_default();
                if r_idx == 0 {
                    out.push_str(&format!("  [*{cell}*],\n"));
                } else {
                    out.push_str(&format!("  [{cell}],\n"));
                }
            }
        }
        out.push_str(")\n\n");
        rows.clear();
    };

    for raw in md.lines() {
        let line = raw.trim();
        if line.starts_with('|') && line.ends_with('|') {
            let cells: Vec<String> = line
                .trim_matches('|')
                .split('|')
                .map(|c| c.trim().to_string())
                .collect();
            if cells
                .iter()
                .all(|c| c.chars().all(|ch| ch == '-' || ch == ':' || ch == ' '))
            {
                continue;
            }
            table_rows.push(cells);
            continue;
        }
        flush_table(&mut table_rows, &mut out);

        if line.is_empty() {
            out.push('\n');
        } else if let Some(h) = line.strip_prefix("### ") {
            out.push_str(&format!("=== {}\n\n", escape_typst(h)));
        } else if let Some(h) = line.strip_prefix("## ") {
            out.push_str(&format!("== {}\n\n", escape_typst(h)));
        } else if let Some(h) = line.strip_prefix("# ") {
            out.push_str(&format!("= {}\n\n", escape_typst(h)));
        } else if let Some(item) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            out.push_str(&format!("- {}\n", escape_typst(item)));
        } else {
            out.push_str(&format!("{}\n\n", escape_typst(line)));
        }
    }
    flush_table(&mut table_rows, &mut out);
    out
}

fn render_typst_source(
    input: &PublicationInput,
    version: &str,
    date: &str,
    has_bib: bool,
) -> String {
    let columns = if input.template == "ieee" { "2" } else { "1" };
    let font = if input.template == "ieee" {
        "Times New Roman"
    } else {
        "New Computer Modern"
    };
    let margin = if input.template == "ieee" {
        "(x: 1.6cm, y: 2cm)"
    } else {
        "(x: 2.3cm, y: 2.2cm)"
    };
    let title = escape_typst(if input.title.trim().is_empty() {
        "Untitled Research Paper"
    } else {
        input.title.trim()
    });
    let authors = escape_typst(input.authors.trim());
    let affil = escape_typst(input.affiliation.trim());
    let abs = escape_typst(input.abstract_text.trim());
    let kw = escape_typst(input.keywords.trim());
    let body = markdown_to_typst_body(&input.manuscript);
    let bib_block = if has_bib {
        "\n#bibliography(\"references.bib\", style: \"ieee\")\n"
    } else {
        ""
    };

    format!(
        r##"#set document(title: "{title}", author: "{authors}")
#set page(paper: "a4", margin: {margin}, numbering: "1", columns: 1)
#set text(font: ("{font}", "Georgia", "Helvetica"), size: 10pt, lang: "en")
#set heading(numbering: "1.1.")
#set par(justify: true, leading: 0.62em)

#align(center)[
  #text(size: 17pt, weight: "bold")[{title}]
  #v(6pt)
  #text(size: 11pt, weight: "medium")[{authors}]
  #linebreak()
  #text(size: 9.5pt, fill: rgb("#475569"))[{affil}]
  #linebreak()
  #text(size: 8.5pt, fill: rgb("#64748b"))[Version {version} · {date}]
]

#v(10pt)
{abstract_section}

#line(length: 100%, stroke: 0.5pt + rgb("#cbd5e1"))
#v(8pt)

#show: rest => columns({columns}, gutter: 14pt, rest)

{body}
{bib_block}
"##,
        title = title,
        authors = authors,
        affil = affil,
        version = escape_typst(version),
        date = escape_typst(date),
        margin = margin,
        font = font,
        columns = columns,
        abstract_section = if abs.is_empty() {
            String::new()
        } else {
            format!(
                "#block(fill: rgb(\"#f8fafc\"), inset: 10pt, radius: 4pt, width: 100%)[\n  *Abstract.* {abs}{}\n]",
                if kw.is_empty() {
                    String::new()
                } else {
                    format!(" \\\n  #text(size: 9pt)[*Keywords:* {kw}]")
                }
            )
        },
        body = body,
        bib_block = bib_block,
    )
}

fn render_latex_source(input: &PublicationInput, version: &str, date: &str, has_bib: bool) -> String {
    let doc_class = if input.template == "ieee" {
        "\\documentclass[conference]{IEEEtran}"
    } else {
        "\\documentclass[11pt,a4paper]{article}"
    };
    let mut body = String::new();
    let mut table_rows: Vec<Vec<String>> = Vec::new();
    let flush_tex_table = |rows: &mut Vec<Vec<String>>, out: &mut String| {
        if rows.is_empty() {
            return;
        }
        let cols = rows.iter().map(|r| r.len()).max().unwrap_or(1);
        let spec = std::iter::repeat("l").take(cols).collect::<Vec<_>>().join(" | ");
        out.push_str(&format!("\\begin{{tabular}}{{| {spec} |}}\n\\hline\n"));
        for (idx, row) in rows.iter().enumerate() {
            let line: Vec<String> = (0..cols)
                .map(|c| {
                    let v = row.get(c).map(|s| escape_latex(s)).unwrap_or_default();
                    if idx == 0 {
                        format!("\\textbf{{{v}}}")
                    } else {
                        v
                    }
                })
                .collect();
            out.push_str(&format!("{} \\\\\n\\hline\n", line.join(" & ")));
        }
        out.push_str("\\end{tabular}\n\n");
        rows.clear();
    };
    for raw in input.manuscript.lines() {
        let line = raw.trim();
        if line.starts_with('|') && line.ends_with('|') {
            let cells: Vec<String> = line
                .trim_matches('|')
                .split('|')
                .map(|c| c.trim().to_string())
                .collect();
            if cells
                .iter()
                .all(|c| c.chars().all(|ch| ch == '-' || ch == ':' || ch == ' '))
            {
                continue;
            }
            table_rows.push(cells);
            continue;
        }
        flush_tex_table(&mut table_rows, &mut body);
        if line.is_empty() {
            body.push('\n');
        } else if let Some(h) = line.strip_prefix("### ") {
            body.push_str(&format!("\\subsubsection{{{}}}\n\n", escape_latex(h)));
        } else if let Some(h) = line.strip_prefix("## ") {
            body.push_str(&format!("\\subsection{{{}}}\n\n", escape_latex(h)));
        } else if let Some(h) = line.strip_prefix("# ") {
            body.push_str(&format!("\\section{{{}}}\n\n", escape_latex(h)));
        } else {
            body.push_str(&format!("{}\n\n", escape_latex(line)));
        }
    }
    flush_tex_table(&mut table_rows, &mut body);
    let bib_block = if has_bib {
        "\\bibliographystyle{IEEEtran}\n\\bibliography{references}\n"
    } else {
        ""
    };
    format!(
        r#"{doc_class}
\usepackage[utf8]{{inputenc}}
\usepackage[T1]{{fontenc}}
\usepackage{{hyperref}}
\title{{{title}}}
\author{{{authors} \\ {affil}}}
\date{{{date} ({version})}}
\begin{{document}}
\maketitle
{abs}
{body}
{bib_block}
\end{{document}}
"#,
        doc_class = doc_class,
        title = escape_latex(if input.title.trim().is_empty() {
            "Untitled Research Paper"
        } else {
            input.title.trim()
        }),
        authors = escape_latex(input.authors.trim()),
        affil = escape_latex(input.affiliation.trim()),
        date = escape_latex(date),
        version = escape_latex(version),
        abs = if input.abstract_text.trim().is_empty() {
            String::new()
        } else {
            format!(
                "\\begin{{abstract}}\n{}\n\\end{{abstract}}\n",
                escape_latex(input.abstract_text.trim())
            )
        },
        body = body,
        bib_block = bib_block,
    )
}

fn find_typst_bin() -> Option<String> {
    static TYPST_BIN: OnceLock<Option<String>> = OnceLock::new();
    TYPST_BIN
        .get_or_init(|| {
            let checker = if cfg!(target_os = "windows") {
                "where"
            } else {
                "which"
            };
            if let Ok(out) = Command::new(checker).arg("typst").output() {
                if out.status.success() {
                    let first = String::from_utf8_lossy(&out.stdout)
                        .lines()
                        .next()
                        .map(|s| s.trim().to_string())
                        .unwrap_or_default();
                    if !first.is_empty() {
                        return Some(first);
                    }
                }
            }
            None
        })
        .clone()
}

fn compile_typst_pdf(typ_path: &Path, pdf_path: &Path) -> bool {
    let Some(bin) = find_typst_bin() else {
        return false;
    };
    Command::new(bin)
        .arg("compile")
        .arg(typ_path)
        .arg(pdf_path)
        .output()
        .map(|o| o.status.success() && pdf_path.is_file())
        .unwrap_or(false)
}

pub fn export_publication(input: PublicationInput) -> Result<(PublicationVersion, VerificationReport), String> {
    let (dir, _) = project_dir_by_id(&input.project_id)?;
    let report = verify_manuscript(&input)?;

    let pub_root = dir.join("publications");
    fs::create_dir_all(&pub_root).map_err(|e| format!("Errore creazione cartella publications: {e}"))?;

    let mut next_num = 1usize;
    while pub_root.join(format!("v{next_num}")).exists() {
        next_num += 1;
    }
    let version = format!("v{next_num}");
    let version_dir = safe_join(&pub_root, &version)?;
    fs::create_dir_all(&version_dir).map_err(|e| format!("Errore creazione versione {version}: {e}"))?;

    let all_kb = kb::load_kb().unwrap_or_default();
    let selected_kb: Vec<KbItem> = all_kb
        .into_iter()
        .filter(|i| input.kb_item_ids.contains(&i.id))
        .collect();

    let md_content = format!(
        "# {}\n\n**Authors:** {}\n**Affiliation:** {}\n**Template:** {}\n**Version:** {}\n**Date:** {}\n\n## Abstract\n\n{}\n\n---\n\n{}\n",
        input.title.trim(),
        input.authors.trim(),
        input.affiliation.trim(),
        input.template,
        version,
        report.checked_at,
        input.abstract_text.trim(),
        input.manuscript.trim()
    );
    let md_sha = sha256_hex(&md_content);
    let bib_content = generate_bibtex(&selected_kb);
    let has_bib = !selected_kb.is_empty();
    let html_content = render_academic_html(&input, &version, &selected_kb, &report, &md_sha);
    let typ_content = render_typst_source(&input, &version, &report.checked_at, has_bib);
    let tex_content = render_latex_source(&input, &version, &report.checked_at, has_bib);
    let html_sha = sha256_hex(&html_content);

    let md_path = version_dir.join("manuscript.md");
    let html_path = version_dir.join("paper.html");
    let typ_path = version_dir.join("paper.typ");
    let tex_path = version_dir.join("paper.tex");
    let pdf_file = version_dir.join("paper.pdf");
    let bib_path = version_dir.join("references.bib");
    let report_path = version_dir.join("verification-report.json");

    atomic_write(&md_path, &md_content)?;
    atomic_write(&html_path, &html_content)?;
    atomic_write(&typ_path, &typ_content)?;
    atomic_write(&tex_path, &tex_content)?;
    atomic_write(&bib_path, &bib_content)?;
    atomic_write(
        &report_path,
        &serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?,
    )?;

    let pdf_path = if compile_typst_pdf(&typ_path, &pdf_file) {
        Some(pdf_file.to_string_lossy().to_string())
    } else {
        None
    };

    let meta = PublicationVersion {
        version: version.clone(),
        title: if input.title.trim().is_empty() {
            "Untitled Research Paper".to_string()
        } else {
            input.title.trim().to_string()
        },
        template: input.template,
        created_at: report.checked_at.clone(),
        overall_status: report.overall_status.clone(),
        html_path: html_path.to_string_lossy().to_string(),
        pdf_path,
        typ_path: typ_path.to_string_lossy().to_string(),
        tex_path: tex_path.to_string_lossy().to_string(),
        markdown_path: md_path.to_string_lossy().to_string(),
        bib_path: bib_path.to_string_lossy().to_string(),
        report_path: report_path.to_string_lossy().to_string(),
        html_sha256: html_sha,
        markdown_sha256: md_sha,
    };

    atomic_write(
        &version_dir.join("version.json"),
        &serde_json::to_string_pretty(&meta).map_err(|e| e.to_string())?,
    )?;

    Ok((meta, report))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_dois_and_urls_cleanly() {
        let txt = "See https://doi.org/10.1000/xyz.123 and 10.5555/demo.2024, plus https://example.org/paper.";
        let dois = extract_dois(txt);
        assert!(dois.contains(&"10.1000/xyz.123".to_string()));
        assert!(dois.contains(&"10.5555/demo.2024".to_string()));
        let urls = extract_urls(txt);
        assert_eq!(urls, vec!["https://example.org/paper".to_string()]);
    }

    #[test]
    fn numeric_parity_flags_ungrounded_values() {
        let sources = vec![(
            "extracted/budget.md".to_string(),
            "Revenue reached 12500 EUR in 2024 (growth 12.5%).".to_string(),
        )];
        let res = check_numeric_parity_with_provenance(
            "In 2024 growth was 12.5%, target was 99999.",
            &sources,
        );
        assert_eq!(res.status, CheckStatus::Warning);
        assert!(res.ungrounded_samples.contains(&"99999".to_string()));
        assert_eq!(res.grounded_count, 2);
        assert!(!res.provenance.is_empty());
        assert_eq!(res.provenance[0].sources[0], "extracted/budget.md");
    }

    #[test]
    fn escapes_html_in_paper_body() {
        let html = markdown_to_html_body("<script>alert(1)</script>");
        assert!(!html.contains("<script>"));
        assert!(html.contains("&lt;script&gt;"));
    }

    #[test]
    fn computes_real_sha256() {
        let digest = sha256_hex("hello");
        assert_eq!(
            digest,
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
    }

    #[test]
    fn renders_ieee_typst_and_compiles_pdf_when_typst_available() {
        let input = PublicationInput {
            project_id: "test".to_string(),
            title: "Neutron Flux Stability".to_string(),
            authors: "Jane Doe".to_string(),
            affiliation: "Independent Researcher".to_string(),
            abstract_text: "A short test abstract.".to_string(),
            keywords: "nuclear, stability".to_string(),
            manuscript: "## Introduction\n\nTest paragraph with results.".to_string(),
            kb_item_ids: Vec::new(),
            verify_online: false,
            template: "ieee".to_string(),
        };
        let typ = render_typst_source(&input, "v1", "2026-12-29", false);
        assert!(typ.contains("columns(2"));
        let tex = render_latex_source(&input, "v1", "2026-12-29", false);
        assert!(tex.contains("IEEEtran"));

        if find_typst_bin().is_some() {
            let tmp = std::env::temp_dir().join(format!("rs-typst-{}", uuid::Uuid::new_v4()));
            fs::create_dir_all(&tmp).unwrap();
            let typ_path = tmp.join("paper.typ");
            let pdf_path = tmp.join("paper.pdf");
            fs::write(&typ_path, &typ).unwrap();
            let ok = compile_typst_pdf(&typ_path, &pdf_path);
            assert!(ok, "typst failed to compile generated IEEE source");
            let bytes = fs::read(&pdf_path).unwrap();
            assert!(bytes.starts_with(b"%PDF-"));
            let _ = fs::remove_dir_all(&tmp);
        }
    }
}
