use crate::extract::{count_metrics, extract_file};
use crate::models::{ExtractionStatus, KbImportReport, KbItem, OpenAlexCandidate};
use crate::workspace::{atomic_write, now_iso, safe_join, sanitize_filename, workspace_root};
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

const KB_DIR_NAME: &str = "_kb";
const CATALOG_FILE: &str = "catalog.json";

pub fn kb_root() -> Result<PathBuf, String> {
    let root = workspace_root()?.join(KB_DIR_NAME);
    for sub in ["papers", "extracted"] {
        fs::create_dir_all(root.join(sub))
            .map_err(|e| format!("Errore creazione cartella KB {sub}: {e}"))?;
    }
    Ok(root)
}

fn catalog_path() -> Result<PathBuf, String> {
    Ok(kb_root()?.join(CATALOG_FILE))
}

pub fn load_kb() -> Result<Vec<KbItem>, String> {
    let path = catalog_path()?;
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(&path).map_err(|e| format!("Errore lettura KB: {e}"))?;
    let mut items: Vec<KbItem> = serde_json::from_str(&raw).unwrap_or_default();
    items.sort_by(|a, b| {
        b.year
            .unwrap_or(0)
            .cmp(&a.year.unwrap_or(0))
            .then_with(|| b.added_at.cmp(&a.added_at))
    });
    Ok(items)
}

fn save_kb(items: &[KbItem]) -> Result<(), String> {
    let path = catalog_path()?;
    let json = serde_json::to_string_pretty(items)
        .map_err(|e| format!("Errore serializzazione KB: {e}"))?;
    atomic_write(&path, &json)
}

fn normalize_key(s: &str) -> String {
    s.trim()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

fn is_duplicate_item(existing: &[KbItem], title: &str, doi: Option<&str>) -> bool {
    let norm_title = normalize_key(title);
    let norm_doi = doi
        .map(|d| {
            d.trim()
                .to_lowercase()
                .replace("https://doi.org/", "")
                .replace("http://doi.org/", "")
        })
        .filter(|d| !d.is_empty());

    existing.iter().any(|item| {
        if let (Some(nd), Some(ed)) = (&norm_doi, &item.doi) {
            let e_norm = ed
                .trim()
                .to_lowercase()
                .replace("https://doi.org/", "")
                .replace("http://doi.org/", "");
            if !e_norm.is_empty() && e_norm == *nd {
                return true;
            }
        }
        !norm_title.is_empty() && normalize_key(&item.title) == norm_title
    })
}

fn clean_latex(s: &str) -> String {
    s.replace('{', "")
        .replace('}', "")
        .replace("\\&", "&")
        .replace("---", "—")
        .replace("--", "–")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn parse_bibtex(raw: &str) -> Vec<KbItem> {
    let mut items = Vec::new();
    let mut pos = 0;
    let bytes = raw.as_bytes();

    while pos < bytes.len() {
        let Some(at_rel) = raw[pos..].find('@') else {
            break;
        };
        let at_idx = pos + at_rel;
        let Some(open_rel) = raw[at_idx..].find('{') else {
            break;
        };
        let entry_start = at_idx + open_rel + 1;

        // Match balanced braces for the entry body
        let mut depth = 1usize;
        let mut cursor = entry_start;
        while cursor < bytes.len() && depth > 0 {
            match bytes[cursor] {
                b'{' => depth += 1,
                b'}' => depth -= 1,
                _ => {}
            }
            cursor += 1;
        }
        if depth != 0 {
            break;
        }
        let body = &raw[entry_start..cursor - 1];
        pos = cursor;

        let entry_type = raw[at_idx + 1..at_idx + open_rel].trim().to_lowercase();
        if entry_type == "string" || entry_type == "preamble" || entry_type == "comment" {
            continue;
        }

        // Skip citation key up to first comma
        let Some(first_comma) = body.find(',') else {
            continue;
        };
        let fields_str = &body[first_comma + 1..];

        let mut fields: HashMap<String, String> = HashMap::new();
        let fbytes = fields_str.as_bytes();
        let mut i = 0;
        while i < fbytes.len() {
            while i < fbytes.len() && (fbytes[i].is_ascii_whitespace() || fbytes[i] == b',') {
                i += 1;
            }
            let key_start = i;
            while i < fbytes.len() && (fbytes[i].is_ascii_alphanumeric() || fbytes[i] == b'_' || fbytes[i] == b'-') {
                i += 1;
            }
            let key = fields_str[key_start..i].trim().to_lowercase();
            while i < fbytes.len() && fbytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if key.is_empty() || i >= fbytes.len() || fbytes[i] != b'=' {
                while i < fbytes.len() && fbytes[i] != b',' {
                    i += 1;
                }
                continue;
            }
            i += 1; // skip '='
            while i < fbytes.len() && fbytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if i >= fbytes.len() {
                break;
            }

            let val = if fbytes[i] == b'{' {
                i += 1;
                let vs = i;
                let mut d = 1usize;
                while i < fbytes.len() && d > 0 {
                    if fbytes[i] == b'{' {
                        d += 1;
                    } else if fbytes[i] == b'}' {
                        d -= 1;
                    }
                    i += 1;
                }
                fields_str[vs..i.saturating_sub(1)].to_string()
            } else if fbytes[i] == b'"' {
                i += 1;
                let vs = i;
                while i < fbytes.len() && fbytes[i] != b'"' {
                    i += 1;
                }
                let out = fields_str[vs..i].to_string();
                if i < fbytes.len() {
                    i += 1;
                }
                out
            } else {
                let vs = i;
                while i < fbytes.len() && fbytes[i] != b',' && fbytes[i] != b'\n' {
                    i += 1;
                }
                fields_str[vs..i].trim().to_string()
            };

            fields.insert(key, clean_latex(&val));
        }

        let Some(title) = fields.get("title").filter(|t| !t.trim().is_empty()).cloned() else {
            continue;
        };
        let authors: Vec<String> = fields
            .get("author")
            .map(|a| {
                a.split(" and ")
                    .map(|p| p.trim().to_string())
                    .filter(|p| !p.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        let year = fields
            .get("year")
            .and_then(|y| y.chars().filter(|c| c.is_ascii_digit()).collect::<String>().parse::<u32>().ok());
        let venue = fields
            .get("journal")
            .or_else(|| fields.get("booktitle"))
            .or_else(|| fields.get("publisher"))
            .cloned();
        let doi = fields.get("doi").filter(|d| !d.is_empty()).cloned();
        let abstract_text = fields.get("abstract").filter(|a| !a.is_empty()).cloned();
        let url = fields.get("url").filter(|u| !u.is_empty()).cloned();

        let (word_count, estimated_tokens) = abstract_text
            .as_deref()
            .map(|t| {
                let (_, w, tok) = count_metrics(t);
                (w, tok)
            })
            .unwrap_or((0, 0));

        items.push(KbItem {
            id: Uuid::new_v4().to_string(),
            title,
            authors,
            year,
            venue,
            doi,
            abstract_text,
            url,
            tags: Vec::new(),
            source: "bibtex".to_string(),
            original_filename: None,
            extracted_rel_path: None,
            word_count,
            estimated_tokens,
            status: ExtractionStatus::Ok,
            note: None,
            added_at: now_iso(),
        });
    }

    items
}

fn parse_ris(raw: &str) -> Vec<KbItem> {
    let mut items = Vec::new();
    let mut title = String::new();
    let mut authors: Vec<String> = Vec::new();
    let mut year: Option<u32> = None;
    let mut venue: Option<String> = None;
    let mut doi: Option<String> = None;
    let mut abstract_text: Option<String> = None;
    let mut url: Option<String> = None;

    let flush = |items: &mut Vec<KbItem>,
                 title: &mut String,
                 authors: &mut Vec<String>,
                 year: &mut Option<u32>,
                 venue: &mut Option<String>,
                 doi: &mut Option<String>,
                 abstract_text: &mut Option<String>,
                 url: &mut Option<String>| {
        if !title.trim().is_empty() {
            let (word_count, estimated_tokens) = abstract_text
                .as_deref()
                .map(|t| {
                    let (_, w, tok) = count_metrics(t);
                    (w, tok)
                })
                .unwrap_or((0, 0));
            items.push(KbItem {
                id: Uuid::new_v4().to_string(),
                title: std::mem::take(title),
                authors: std::mem::take(authors),
                year: year.take(),
                venue: venue.take(),
                doi: doi.take(),
                abstract_text: abstract_text.take(),
                url: url.take(),
                tags: Vec::new(),
                source: "ris".to_string(),
                original_filename: None,
                extracted_rel_path: None,
                word_count,
                estimated_tokens,
                status: ExtractionStatus::Ok,
                note: None,
                added_at: now_iso(),
            });
        } else {
            title.clear();
            authors.clear();
            *year = None;
            *venue = None;
            *doi = None;
            *abstract_text = None;
            *url = None;
        }
    };

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("ER  -") {
            flush(
                &mut items,
                &mut title,
                &mut authors,
                &mut year,
                &mut venue,
                &mut doi,
                &mut abstract_text,
                &mut url,
            );
            continue;
        }
        if trimmed.len() >= 6 && &trimmed[2..6] == "  - " {
            let tag = &trimmed[0..2];
            let val = trimmed[6..].trim();
            match tag {
                "TI" | "T1" => {
                    if title.is_empty() {
                        title = val.to_string();
                    }
                }
                "AU" | "A1" => {
                    if !val.is_empty() {
                        authors.push(val.to_string());
                    }
                }
                "PY" | "Y1" => {
                    let digits: String = val.chars().take(4).filter(|c| c.is_ascii_digit()).collect();
                    if let Ok(y) = digits.parse::<u32>() {
                        year = Some(y);
                    }
                }
                "JO" | "JF" | "T2" => {
                    if venue.is_none() && !val.is_empty() {
                        venue = Some(val.to_string());
                    }
                }
                "DO" => {
                    if !val.is_empty() {
                        doi = Some(val.to_string());
                    }
                }
                "AB" | "N2" => {
                    if !val.is_empty() {
                        abstract_text = Some(val.to_string());
                    }
                }
                "UR" => {
                    if url.is_none() && !val.is_empty() {
                        url = Some(val.to_string());
                    }
                }
                _ => {}
            }
        }
    }
    flush(
        &mut items,
        &mut title,
        &mut authors,
        &mut year,
        &mut venue,
        &mut doi,
        &mut abstract_text,
        &mut url,
    );

    items
}

pub fn import_kb_bibliography(path_str: &str) -> Result<KbImportReport, String> {
    let path = Path::new(path_str);
    let raw = fs::read_to_string(path)
        .map_err(|e| format!("Errore lettura file bibliografia: {e}"))?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default();

    let parsed = match ext.as_str() {
        "bib" | "bibtex" => parse_bibtex(&raw),
        "ris" => parse_ris(&raw),
        "csv" => parse_csv_bib(&raw),
        _ => {
            if raw.contains("@article") || raw.contains("@inproceedings") || raw.contains("@book") {
                parse_bibtex(&raw)
            } else if raw.contains("TY  - ") {
                parse_ris(&raw)
            } else {
                return Err("Formato non riconosciuto: usa .bib, .ris o .csv.".to_string());
            }
        }
    };

    let mut existing = load_kb()?;
    let mut added = Vec::new();
    let mut duplicates = Vec::new();
    let errors = Vec::new();

    for item in parsed {
        if is_duplicate_item(&existing, &item.title, item.doi.as_deref()) {
            duplicates.push(item.title);
            continue;
        }
        existing.push(item.clone());
        added.push(item);
    }

    if !added.is_empty() {
        save_kb(&existing)?;
    }

    Ok(KbImportReport {
        added,
        duplicates,
        errors,
    })
}

fn parse_csv_bib(raw: &str) -> Vec<KbItem> {
    let first = raw.lines().next().unwrap_or("");
    let delim = if first.matches(';').count() > first.matches(',').count() {
        b';'
    } else {
        b','
    };

    let mut rdr = csv::ReaderBuilder::new()
        .delimiter(delim)
        .flexible(true)
        .from_reader(raw.as_bytes());
    let Ok(headers) = rdr.headers().cloned() else {
        return Vec::new();
    };
    let hmap: Vec<String> = headers.iter().map(|h| h.trim().to_lowercase()).collect();
    let col = |names: &[&str]| -> Option<usize> {
        hmap.iter().position(|h| names.iter().any(|n| h.contains(n)))
    };
    let title_idx = col(&["title", "titolo"]);
    let author_idx = col(&["author", "autor"]);
    let year_idx = col(&["year", "anno", "date"]);
    let venue_idx = col(&["publication", "journal", "venue", "rivista"]);
    let doi_idx = col(&["doi"]);
    let abs_idx = col(&["abstract", "summary"]);
    let url_idx = col(&["url", "link"]);

    let Some(t_idx) = title_idx else {
        return Vec::new();
    };

    let mut items = Vec::new();
    for rec in rdr.records().flatten() {
        let title = rec.get(t_idx).unwrap_or("").trim().to_string();
        if title.is_empty() {
            continue;
        }
        let authors = author_idx
            .and_then(|i| rec.get(i))
            .map(|s| {
                s.split([',', ';'])
                    .map(|p| p.trim().to_string())
                    .filter(|p| !p.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        let year = year_idx
            .and_then(|i| rec.get(i))
            .and_then(|s| s.chars().filter(|c| c.is_ascii_digit()).take(4).collect::<String>().parse::<u32>().ok());
        let venue = venue_idx
            .and_then(|i| rec.get(i))
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let doi = doi_idx
            .and_then(|i| rec.get(i))
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let abstract_text = abs_idx
            .and_then(|i| rec.get(i))
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let url = url_idx
            .and_then(|i| rec.get(i))
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        let (word_count, estimated_tokens) = abstract_text
            .as_deref()
            .map(|t| {
                let (_, w, tok) = count_metrics(t);
                (w, tok)
            })
            .unwrap_or((0, 0));

        items.push(KbItem {
            id: Uuid::new_v4().to_string(),
            title,
            authors,
            year,
            venue,
            doi,
            abstract_text,
            url,
            tags: Vec::new(),
            source: "csv".to_string(),
            original_filename: None,
            extracted_rel_path: None,
            word_count,
            estimated_tokens,
            status: ExtractionStatus::Ok,
            note: None,
            added_at: now_iso(),
        });
    }
    items
}

pub fn import_kb_files(paths: Vec<String>) -> Result<KbImportReport, String> {
    let root = kb_root()?;
    let papers_dir = root.join("papers");
    let extracted_dir = root.join("extracted");
    let mut existing = load_kb()?;
    let mut added = Vec::new();
    let mut duplicates = Vec::new();
    let mut errors = Vec::new();

    for raw_path in paths {
        let src = PathBuf::from(&raw_path);
        if !src.is_file() {
            errors.push(format!("File non trovato: {raw_path}"));
            continue;
        }
        let stem_title = src
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("documento")
            .replace('_', " ")
            .replace('-', " ");
        let file_name = src
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("documento")
            .to_string();

        if is_duplicate_item(&existing, &stem_title, None) {
            duplicates.push(file_name);
            continue;
        }

        let item_id = Uuid::new_v4().to_string();
        let short = &item_id[..8];
        let safe_name = sanitize_filename(&file_name);
        let stored_name = format!("{short}__{safe_name}");
        let dst = papers_dir.join(&stored_name);

        if let Err(err) = fs::copy(&src, &dst) {
            errors.push(format!("Errore copia '{file_name}': {err}"));
            continue;
        }

        let ext_res = extract_file(&dst);
        let (_, word_count, estimated_tokens) = count_metrics(&ext_res.text);
        let extracted_rel_path = if !ext_res.text.trim().is_empty() {
            let ext_file = format!("{short}.md");
            let header = format!("# {stem_title}\n\n> File KB: `papers/{stored_name}`\n\n---\n\n");
            let full_md = format!("{header}{}\n", ext_res.text);
            if atomic_write(&extracted_dir.join(&ext_file), &full_md).is_ok() {
                Some(format!("extracted/{ext_file}"))
            } else {
                None
            }
        } else {
            None
        };

        let item = KbItem {
            id: item_id,
            title: stem_title,
            authors: Vec::new(),
            year: None,
            venue: None,
            doi: None,
            abstract_text: None,
            url: None,
            tags: Vec::new(),
            source: "file".to_string(),
            original_filename: Some(stored_name),
            extracted_rel_path,
            word_count,
            estimated_tokens,
            status: ext_res.status,
            note: ext_res.note,
            added_at: now_iso(),
        };

        existing.push(item.clone());
        added.push(item);
    }

    if !added.is_empty() {
        save_kb(&existing)?;
    }

    Ok(KbImportReport {
        added,
        duplicates,
        errors,
    })
}

pub fn attach_kb_file(item_id: &str, raw_path: &str) -> Result<KbItem, String> {
    let root = kb_root()?;
    let src = PathBuf::from(raw_path);
    if !src.is_file() {
        return Err("File selezionato non trovato.".to_string());
    }
    let mut items = load_kb()?;
    let Some(item) = items.iter_mut().find(|i| i.id == item_id) else {
        return Err("Scheda KB non trovata.".to_string());
    };

    let short = &item.id[..8];
    let file_name = src
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("paper.pdf");
    let stored_name = format!("{short}__{}", sanitize_filename(file_name));
    let dst = root.join("papers").join(&stored_name);
    fs::copy(&src, &dst).map_err(|e| format!("Errore copia file nella KB: {e}"))?;

    let ext_res = extract_file(&dst);
    let (_, word_count, estimated_tokens) = count_metrics(&ext_res.text);
    let extracted_rel_path = if !ext_res.text.trim().is_empty() {
        let ext_file = format!("{short}.md");
        let header = format!(
            "# {}\n\n> File KB: `papers/{stored_name}`\n\n---\n\n",
            item.title
        );
        let full_md = format!("{header}{}\n", ext_res.text);
        if atomic_write(&root.join("extracted").join(&ext_file), &full_md).is_ok() {
            Some(format!("extracted/{ext_file}"))
        } else {
            None
        }
    } else {
        None
    };

    item.original_filename = Some(stored_name);
    item.extracted_rel_path = extracted_rel_path;
    item.word_count = word_count;
    item.estimated_tokens = estimated_tokens;
    item.status = ext_res.status;
    item.note = ext_res.note;

    let updated = item.clone();
    save_kb(&items)?;
    Ok(updated)
}

pub fn remove_kb_item(item_id: &str) -> Result<Vec<KbItem>, String> {
    let root = kb_root()?;
    let mut items = load_kb()?;
    if let Some(pos) = items.iter().position(|i| i.id == item_id) {
        let removed = items.remove(pos);
        if let Some(orig) = removed.original_filename {
            if let Ok(p) = safe_join(&root, &format!("papers/{orig}")) {
                let _ = fs::remove_file(p);
            }
        }
        if let Some(rel) = removed.extracted_rel_path {
            if let Ok(p) = safe_join(&root, &rel) {
                let _ = fs::remove_file(p);
            }
        }
        save_kb(&items)?;
    }
    Ok(items)
}

pub fn read_kb_item_content(item_id: &str) -> Result<String, String> {
    let root = kb_root()?;
    let items = load_kb()?;
    let Some(item) = items.iter().find(|i| i.id == item_id) else {
        return Err("Scheda KB non trovata.".to_string());
    };
    if let Some(rel) = &item.extracted_rel_path {
        let p = safe_join(&root, rel)?;
        return fs::read_to_string(p).map_err(|e| format!("Errore lettura testo KB: {e}"));
    }
    let mut md = format!("# {}\n\n", item.title);
    if !item.authors.is_empty() {
        md.push_str(&format!("**Autori:** {}\n", item.authors.join(", ")));
    }
    if let Some(year) = item.year {
        md.push_str(&format!("**Anno:** {year}\n"));
    }
    if let Some(venue) = &item.venue {
        md.push_str(&format!("**Pubblicazione:** {venue}\n"));
    }
    if let Some(doi) = &item.doi {
        md.push_str(&format!("**DOI:** {doi}\n"));
    }
    if let Some(abs) = &item.abstract_text {
        md.push_str(&format!("\n## Abstract\n\n{abs}\n"));
    }
    Ok(md)
}

pub fn add_openalex_candidates(candidates: Vec<OpenAlexCandidate>) -> Result<KbImportReport, String> {
    let mut existing = load_kb()?;
    let mut added = Vec::new();
    let mut duplicates = Vec::new();

    for c in candidates {
        if is_duplicate_item(&existing, &c.title, c.doi.as_deref()) {
            duplicates.push(c.title);
            continue;
        }
        let (word_count, estimated_tokens) = c
            .abstract_text
            .as_deref()
            .map(|t| {
                let (_, w, tok) = count_metrics(t);
                (w, tok)
            })
            .unwrap_or((0, 0));

        let item = KbItem {
            id: Uuid::new_v4().to_string(),
            title: c.title,
            authors: c.authors,
            year: c.year,
            venue: c.venue,
            doi: c.doi,
            abstract_text: c.abstract_text,
            url: c.open_access_pdf_url.or(c.url),
            tags: Vec::new(),
            source: "openalex".to_string(),
            original_filename: None,
            extracted_rel_path: None,
            word_count,
            estimated_tokens,
            status: ExtractionStatus::Ok,
            note: None,
            added_at: now_iso(),
        };
        existing.push(item.clone());
        added.push(item);
    }

    if !added.is_empty() {
        save_kb(&existing)?;
    }

    Ok(KbImportReport {
        added,
        duplicates,
        errors: Vec::new(),
    })
}

fn reconstruct_abstract(inv: &Value) -> Option<String> {
    let map = inv.as_object()?;
    let mut max_pos = 0usize;
    for positions in map.values() {
        if let Some(arr) = positions.as_array() {
            for p in arr {
                if let Some(idx) = p.as_u64() {
                    max_pos = max_pos.max(idx as usize);
                }
            }
        }
    }
    let mut words = vec![""; max_pos + 1];
    for (word, positions) in map {
        if let Some(arr) = positions.as_array() {
            for p in arr {
                if let Some(idx) = p.as_u64() {
                    if (idx as usize) < words.len() {
                        words[idx as usize] = word.as_str();
                    }
                }
            }
        }
    }
    let joined = words
        .into_iter()
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if joined.is_empty() {
        None
    } else {
        Some(joined)
    }
}

fn parse_openalex_work(work: &Value) -> Option<OpenAlexCandidate> {
    let title = work.get("title")?.as_str()?.trim().to_string();
    if title.is_empty() {
        return None;
    }
    let openalex_id = work
        .get("id")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let year = work
        .get("publication_year")
        .and_then(|v| v.as_u64())
        .map(|y| y as u32);
    let doi = work
        .get("doi")
        .and_then(|v| v.as_str())
        .map(|d| d.replace("https://doi.org/", "").to_string());
    let authors: Vec<String> = work
        .get("authorships")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|a| {
                    a.get("author")
                        .and_then(|au| au.get("display_name"))
                        .and_then(|n| n.as_str())
                        .map(|s| s.to_string())
                })
                .collect()
        })
        .unwrap_or_default();
    let venue = work
        .get("primary_location")
        .and_then(|l| l.get("source"))
        .and_then(|s| s.get("display_name"))
        .and_then(|n| n.as_str())
        .map(|s| s.to_string());
    let abstract_text = work
        .get("abstract_inverted_index")
        .and_then(reconstruct_abstract);
    let open_access_pdf_url = work
        .get("open_access")
        .and_then(|oa| oa.get("oa_url"))
        .and_then(|u| u.as_str())
        .map(|s| s.to_string());
    let url = work
        .get("primary_location")
        .and_then(|l| l.get("landing_page_url"))
        .and_then(|u| u.as_str())
        .map(|s| s.to_string())
        .or_else(|| work.get("doi").and_then(|u| u.as_str()).map(|s| s.to_string()));

    Some(OpenAlexCandidate {
        openalex_id,
        title,
        authors,
        year,
        venue,
        doi,
        abstract_text,
        url,
        open_access_pdf_url,
    })
}

fn url_encode_simple(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.' || b == b'~' {
            out.push(b as char);
        } else if b == b' ' {
            out.push_str("%20");
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub fn search_openalex(query: &str) -> Result<Vec<OpenAlexCandidate>, String> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Err("Inserisci un nome autore, titolo o DOI.".to_string());
    }

    let endpoint = if trimmed.starts_with("10.") || trimmed.contains("doi.org/") {
        let clean_doi = trimmed
            .replace("https://doi.org/", "")
            .replace("http://doi.org/", "");
        format!("https://api.openalex.org/works/https://doi.org/{}", url_encode_simple(&clean_doi))
    } else {
        format!(
            "https://api.openalex.org/works?search={}&per-page=25&sort=publication_year:desc",
            url_encode_simple(trimmed)
        )
    };

    let response = ureq::get(&endpoint)
        .set("User-Agent", "ResearchStudio/0.1 (local research helper)")
        .timeout(std::time::Duration::from_secs(12))
        .call()
        .map_err(|e| format!("Impossibile contattare OpenAlex: {e}"))?;

    let json: Value = response
        .into_json()
        .map_err(|e| format!("Risposta OpenAlex non valida: {e}"))?;

    if let Some(results) = json.get("results").and_then(|r| r.as_array()) {
        Ok(results.iter().filter_map(parse_openalex_work).collect())
    } else if let Some(single) = parse_openalex_work(&json) {
        Ok(vec![single])
    } else {
        Ok(Vec::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bibtex_entry() {
        let bib = r#"
@article{salmi2024demo,
  title = {Distributed {TLS} Monitoring in Practice},
  author = {Salmi, Fabrizio and Rossi, Mario},
  journal = {Journal of Systems},
  year = {2024},
  doi = {10.1000/test.2024},
  abstract = {A short abstract for testing.}
}
"#;
        let items = parse_bibtex(bib);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "Distributed TLS Monitoring in Practice");
        assert_eq!(items[0].authors.len(), 2);
        assert_eq!(items[0].year, Some(2024));
        assert_eq!(items[0].doi.as_deref(), Some("10.1000/test.2024"));
    }

    #[test]
    fn parses_ris_entry() {
        let ris = "TY  - JOUR\nTI  - Sample Italian Research\nAU  - Rossi, Mario\nPY  - 2021\nJO  - Rivista Scientifica\nDO  - 10.5555/ris.2021\nER  - \n";
        let items = parse_ris(ris);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "Sample Italian Research");
        assert_eq!(items[0].year, Some(2021));
        assert_eq!(items[0].authors, vec!["Rossi, Mario"]);
    }

    #[test]
    fn reconstructs_openalex_abstract() {
        let inv: Value = serde_json::json!({
            "Hello": [0],
            "research": [1],
            "world": [2]
        });
        assert_eq!(
            reconstruct_abstract(&inv).as_deref(),
            Some("Hello research world")
        );
    }
}
