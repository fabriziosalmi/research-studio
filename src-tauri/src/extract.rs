use crate::models::ExtractionStatus;
use calamine::{open_workbook_auto, Data, Reader};
use quick_xml::events::Event;
use quick_xml::Reader as XmlReader;
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
use std::process::Command;
use zip::ZipArchive;

const MAX_TABLE_ROWS_PER_SHEET: usize = 500;
const MAX_TABLE_COLS: usize = 40;
const MAX_EXTRACTED_CHARS: usize = 500_000;
const MAX_DOCX_XML_BYTES: u64 = 20 * 1024 * 1024; // 20 MB cap against zip bombs

pub struct ExtractionResult {
    pub text: String,
    pub status: ExtractionStatus,
    pub note: Option<String>,
    pub format: String,
}

pub fn extract_file(path: &Path) -> ExtractionResult {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .unwrap_or_default();

    let mut result = match ext.as_str() {
        "txt" | "md" | "markdown" | "log" | "json" | "xml" | "html" | "htm" | "yaml" | "yml"
        | "toml" | "ini" => extract_plain_text(path, &ext),
        "csv" => extract_delimited(path, "csv", None),
        "tsv" => extract_delimited(path, "tsv", Some(b'\t')),
        "xlsx" | "xlsm" | "xls" | "xlsb" | "ods" => extract_spreadsheet(path, &ext),
        "docx" => extract_docx(path),
        "pdf" => extract_pdf(path),
        "doc" => extract_legacy_doc(path),
        "rtf" => extract_with_system_converter(path, "rtf"),
        _ => ExtractionResult {
            text: String::new(),
            status: ExtractionStatus::Unsupported,
            note: Some(format!(
                "Formato .{} non ancora estratto automaticamente: l'originale è al sicuro nella copia di lavoro e puoi allegarlo direttamente in Gemini.",
                if ext.is_empty() { "sconosciuto" } else { &ext }
            )),
            format: if ext.is_empty() {
                "file".to_string()
            } else {
                ext
            },
        },
    };

    if result.text.len() > MAX_EXTRACTED_CHARS {
        let mut cutoff = MAX_EXTRACTED_CHARS;
        while cutoff > 0 && !result.text.is_char_boundary(cutoff) {
            cutoff -= 1;
        }
        result.text.truncate(cutoff);
        result.text.push_str("\n\n[... contenuto troncato a 500.000 caratteri per mantenere l'app reattiva ...]\n");
        result.status = ExtractionStatus::Partial;
        result.note = Some(match result.note {
            Some(existing) => format!("{} Contenuto troncato a 500.000 caratteri.", existing),
            None => "File molto grande: estratto troncato a 500.000 caratteri.".to_string(),
        });
    }

    result
}

pub fn count_metrics(text: &str) -> (usize, usize, usize) {
    let char_count = text.chars().count();
    let word_count = text.split_whitespace().count();
    // Conservative token estimate (~4 chars per token for Italian/English mixed text)
    let estimated_tokens = (char_count + 3) / 4;
    (char_count, word_count, estimated_tokens)
}

fn extract_plain_text(path: &Path, ext: &str) -> ExtractionResult {
    match fs::read(path) {
        Ok(bytes) => {
            let text = String::from_utf8_lossy(&bytes).trim().to_string();
            let status = if text.is_empty() {
                ExtractionStatus::Partial
            } else {
                ExtractionStatus::Ok
            };
            ExtractionResult {
                text,
                status,
                note: None,
                format: ext.to_string(),
            }
        }
        Err(err) => ExtractionResult {
            text: String::new(),
            status: ExtractionStatus::Failed,
            note: Some(format!("Errore lettura file di testo: {err}")),
            format: ext.to_string(),
        },
    }
}

fn detect_csv_delimiter(sample: &str) -> u8 {
    let first_line = sample.lines().next().unwrap_or("");
    let semicolons = first_line.matches(';').count();
    let commas = first_line.matches(',').count();
    let tabs = first_line.matches('\t').count();

    if tabs > semicolons && tabs > commas {
        b'\t'
    } else if semicolons > commas {
        b';'
    } else {
        b','
    }
}

fn escape_md_cell(s: &str) -> String {
    s.replace('\r', " ")
        .replace('\n', " ")
        .replace('|', "\\|")
        .trim()
        .to_string()
}

fn extract_delimited(path: &Path, format: &str, forced_delim: Option<u8>) -> ExtractionResult {
    let bytes = match fs::read(path) {
        Ok(b) => b,
        Err(err) => {
            return ExtractionResult {
                text: String::new(),
                status: ExtractionStatus::Failed,
                note: Some(format!("Errore lettura tabella: {err}")),
                format: format.to_string(),
            };
        }
    };

    let text_raw = String::from_utf8_lossy(&bytes).to_string();
    let delimiter = forced_delim.unwrap_or_else(|| detect_csv_delimiter(&text_raw));

    let mut reader = csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .flexible(true)
        .has_headers(false)
        .from_reader(text_raw.as_bytes());

    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut truncated = false;

    for result in reader.records() {
        match result {
            Ok(record) => {
                if rows.len() >= MAX_TABLE_ROWS_PER_SHEET {
                    truncated = true;
                    break;
                }
                let row: Vec<String> = record
                    .iter()
                    .take(MAX_TABLE_COLS)
                    .map(escape_md_cell)
                    .collect();
                if row.iter().any(|c| !c.is_empty()) {
                    rows.push(row);
                }
            }
            Err(_) => {
                truncated = true;
            }
        }
    }

    if rows.is_empty() {
        return ExtractionResult {
            text: text_raw.trim().to_string(),
            status: ExtractionStatus::Partial,
            note: Some("Tabella vuota o non strutturata: mostrato testo grezzo.".to_string()),
            format: format.to_string(),
        };
    }

    let max_cols = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    let mut out = String::new();
    for (idx, row) in rows.iter().enumerate() {
        let mut padded = row.clone();
        padded.resize(max_cols, String::new());
        out.push('|');
        for cell in &padded {
            out.push(' ');
            out.push_str(cell);
            out.push_str(" |");
        }
        out.push('\n');
        if idx == 0 {
            out.push('|');
            for _ in 0..max_cols {
                out.push_str(" --- |");
            }
            out.push('\n');
        }
    }

    let mut note = None;
    let status = if truncated {
        out.push_str(&format!(
            "\n*[Tabella troncata alle prime {} righe per la copia di lavoro]*\n",
            MAX_TABLE_ROWS_PER_SHEET
        ));
        note = Some(format!(
            "Tabella ampia: incluse le prime {} righe.",
            MAX_TABLE_ROWS_PER_SHEET
        ));
        ExtractionStatus::Partial
    } else {
        ExtractionStatus::Ok
    };

    ExtractionResult {
        text: out.trim().to_string(),
        status,
        note,
        format: format.to_string(),
    }
}

fn cell_to_string(cell: &Data) -> String {
    match cell {
        Data::Empty => String::new(),
        Data::String(s) => escape_md_cell(s),
        Data::Float(f) => {
            if f.fract() == 0.0 && f.abs() < 1e15 {
                format!("{:.0}", f)
            } else {
                format!("{}", f)
            }
        }
        Data::Int(i) => i.to_string(),
        Data::Bool(b) => if *b { "SI" } else { "NO" }.to_string(),
        Data::DateTime(dt) => dt.to_string(),
        Data::DateTimeIso(s) | Data::DurationIso(s) => escape_md_cell(s),
        Data::Error(e) => format!("#ERR({e:?})"),
    }
}

fn extract_spreadsheet(path: &Path, ext: &str) -> ExtractionResult {
    let mut workbook = match open_workbook_auto(path) {
        Ok(wb) => wb,
        Err(err) => {
            return ExtractionResult {
                text: String::new(),
                status: ExtractionStatus::Failed,
                note: Some(format!("Impossibile leggere il foglio di calcolo: {err}")),
                format: ext.to_string(),
            };
        }
    };

    let sheet_names = workbook.sheet_names().to_owned();
    if sheet_names.is_empty() {
        return ExtractionResult {
            text: String::new(),
            status: ExtractionStatus::Partial,
            note: Some("Il file Excel non contiene fogli leggibili.".to_string()),
            format: ext.to_string(),
        };
    }

    let mut out = String::new();
    let mut truncated_any = false;

    for sheet_name in sheet_names {
        let Ok(range) = workbook.worksheet_range(&sheet_name) else {
            continue;
        };
        let rows: Vec<Vec<String>> = range
            .rows()
            .take(MAX_TABLE_ROWS_PER_SHEET + 1)
            .map(|r| r.iter().take(MAX_TABLE_COLS).map(cell_to_string).collect())
            .filter(|r: &Vec<String>| r.iter().any(|c| !c.is_empty()))
            .collect();

        if rows.is_empty() {
            continue;
        }

        out.push_str(&format!("## Foglio: {sheet_name}\n\n"));

        let is_truncated = rows.len() > MAX_TABLE_ROWS_PER_SHEET;
        if is_truncated {
            truncated_any = true;
        }
        let slice = if is_truncated {
            &rows[..MAX_TABLE_ROWS_PER_SHEET]
        } else {
            &rows[..]
        };

        let max_cols = slice.iter().map(|r| r.len()).max().unwrap_or(0);
        for (idx, row) in slice.iter().enumerate() {
            let mut padded = row.clone();
            padded.resize(max_cols, String::new());
            out.push('|');
            for cell in &padded {
                out.push(' ');
                out.push_str(cell);
                out.push_str(" |");
            }
            out.push('\n');
            if idx == 0 {
                out.push('|');
                for _ in 0..max_cols {
                    out.push_str(" --- |");
                }
                out.push('\n');
            }
        }
        if is_truncated {
            out.push_str(&format!(
                "\n*[Foglio troncato alle prime {} righe]*\n",
                MAX_TABLE_ROWS_PER_SHEET
            ));
        }
        out.push('\n');
    }

    let trimmed = out.trim().to_string();
    let status = if trimmed.is_empty() {
        ExtractionStatus::Partial
    } else if truncated_any {
        ExtractionStatus::Partial
    } else {
        ExtractionStatus::Ok
    };
    let note = if truncated_any {
        Some(format!(
            "Foglio molto grande: estratte le prime {} righe per foglio.",
            MAX_TABLE_ROWS_PER_SHEET
        ))
    } else if trimmed.is_empty() {
        Some("Nessun dato trovato nei fogli di calcolo.".to_string())
    } else {
        None
    };

    ExtractionResult {
        text: trimmed,
        status,
        note,
        format: ext.to_string(),
    }
}

fn extract_docx(path: &Path) -> ExtractionResult {
    let file = match File::open(path) {
        Ok(f) => f,
        Err(err) => {
            return ExtractionResult {
                text: String::new(),
                status: ExtractionStatus::Failed,
                note: Some(format!("Errore apertura .docx: {err}")),
                format: "docx".to_string(),
            };
        }
    };

    let mut archive = match ZipArchive::new(file) {
        Ok(a) => a,
        Err(err) => {
            return ExtractionResult {
                text: String::new(),
                status: ExtractionStatus::Failed,
                note: Some(format!("Archivio .docx non valido: {err}")),
                format: "docx".to_string(),
            };
        }
    };

    let mut xml_content = String::new();
    match archive.by_name("word/document.xml") {
        Ok(entry) => {
            if let Err(err) = entry.take(MAX_DOCX_XML_BYTES).read_to_string(&mut xml_content) {
                return ExtractionResult {
                    text: String::new(),
                    status: ExtractionStatus::Failed,
                    note: Some(format!("Errore lettura testo .docx: {err}")),
                    format: "docx".to_string(),
                };
            }
        }
        Err(_) => {
            return ExtractionResult {
                text: String::new(),
                status: ExtractionStatus::Failed,
                note: Some("Il file .docx non contiene word/document.xml.".to_string()),
                format: "docx".to_string(),
            };
        }
    }

    let mut reader = XmlReader::from_str(&xml_content);
    reader.config_mut().trim_text(false);

    let mut out = String::new();
    let mut in_text = false;
    let mut in_table_cell = false;
    let mut current_para = String::new();
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => match e.name().as_ref() {
                "w:t" => in_text = true,
                "w:tc" => in_table_cell = true,
                _ => {}
            },
            Ok(Event::Empty(e)) => match e.name().as_ref() {
                "w:tab" => current_para.push('\t'),
                "w:br" | "w:cr" => current_para.push('\n'),
                _ => {}
            },
            Ok(Event::Text(e)) => {
                if in_text {
                    current_para.push_str(&e.xml_content(quick_xml::XmlVersion::Implicit1_0));
                }
            }
            Ok(Event::End(e)) => match e.name().as_ref() {
                "w:t" => in_text = false,
                "w:p" => {
                    let line = current_para.trim_end();
                    if !line.is_empty() {
                        out.push_str(line);
                        if in_table_cell {
                            out.push_str(" | ");
                        } else {
                            out.push_str("\n\n");
                        }
                    }
                    current_para.clear();
                }
                "w:tc" => {
                    in_table_cell = false;
                }
                "w:tr" => {
                    out.push('\n');
                }
                _ => {}
            },
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
        buf.clear();
    }

    let cleaned = out.trim().to_string();
    let status = if cleaned.is_empty() {
        ExtractionStatus::Partial
    } else {
        ExtractionStatus::Ok
    };

    ExtractionResult {
        text: cleaned,
        status,
        note: None,
        format: "docx".to_string(),
    }
}

fn extract_pdf(path: &Path) -> ExtractionResult {
    let path_owned = path.to_path_buf();
    let outcome = std::panic::catch_unwind(move || pdf_extract::extract_text(&path_owned));

    match outcome {
        Ok(Ok(raw)) => {
            let cleaned = raw
                .lines()
                .map(|l| l.trim_end())
                .collect::<Vec<_>>()
                .join("\n")
                .trim()
                .to_string();
            if cleaned.is_empty() {
                ExtractionResult {
                    text: String::new(),
                    status: ExtractionStatus::ManualRequired,
                    note: Some(
                        "PDF senza testo estraibile (probabilmente scansionato). L'originale è salvato e puoi allegarlo direttamente in Gemini."
                            .to_string(),
                    ),
                    format: "pdf".to_string(),
                }
            } else {
                ExtractionResult {
                    text: cleaned,
                    status: ExtractionStatus::Ok,
                    note: None,
                    format: "pdf".to_string(),
                }
            }
        }
        Ok(Err(err)) => ExtractionResult {
            text: String::new(),
            status: ExtractionStatus::ManualRequired,
            note: Some(format!(
                "Estrazione PDF non riuscita ({err}). L'originale è nella copia di lavoro: puoi allegarlo direttamente in Gemini."
            )),
            format: "pdf".to_string(),
        },
        Err(_) => ExtractionResult {
            text: String::new(),
            status: ExtractionStatus::ManualRequired,
            note: Some(
                "PDF complesso o protetto: l'originale è nella copia di lavoro e puoi allegarlo direttamente in Gemini."
                    .to_string(),
            ),
            format: "pdf".to_string(),
        },
    }
}

fn extract_legacy_doc(path: &Path) -> ExtractionResult {
    extract_with_system_converter(path, "doc")
}

fn extract_with_system_converter(path: &Path, ext: &str) -> ExtractionResult {
    // On macOS, `textutil` is built-in and converts .doc / .rtf cleanly with zero setup.
    #[cfg(target_os = "macos")]
    {
        if let Ok(output) = Command::new("textutil")
            .arg("-convert")
            .arg("txt")
            .arg("-stdout")
            .arg(path)
            .output()
        {
            if output.status.success() {
                let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
                if !text.is_empty() {
                    return ExtractionResult {
                        text,
                        status: ExtractionStatus::Ok,
                        note: Some("Convertito localmente tramite textutil (macOS).".to_string()),
                        format: ext.to_string(),
                    };
                }
            }
        }
    }

    // Fallback: resolve LibreOffice binary once instead of probing/spawning in a loop
    static LIBREOFFICE_BIN: std::sync::OnceLock<Option<&'static str>> = std::sync::OnceLock::new();
    let office_bin = *LIBREOFFICE_BIN.get_or_init(|| {
        ["soffice", "libreoffice"].into_iter().find(|bin| {
            let checker = if cfg!(target_os = "windows") { "where" } else { "which" };
            Command::new(checker)
                .arg(bin)
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
        })
    });

    if let Some(bin) = office_bin {
        if let Ok(tmp) = std::env::temp_dir().canonicalize() {
            let out_dir = tmp.join(format!("research-studio-{}", uuid::Uuid::new_v4()));
            if fs::create_dir_all(&out_dir).is_ok() {
                let status = Command::new(bin)
                    .arg("--headless")
                    .arg("--convert-to")
                    .arg("txt:Text")
                    .arg("--outdir")
                    .arg(&out_dir)
                    .arg(path)
                    .output();

                if let Ok(res) = status {
                    if res.status.success() {
                        if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                            let converted = out_dir.join(format!("{stem}.txt"));
                            if let Ok(text) = fs::read_to_string(&converted) {
                                let _ = fs::remove_dir_all(&out_dir);
                                let trimmed = text.trim().to_string();
                                if !trimmed.is_empty() {
                                    return ExtractionResult {
                                        text: trimmed,
                                        status: ExtractionStatus::Ok,
                                        note: Some(format!("Convertito localmente tramite {bin}.")),
                                        format: ext.to_string(),
                                    };
                                }
                            }
                        }
                    }
                }
                let _ = fs::remove_dir_all(&out_dir);
            }
        }
    }

    ExtractionResult {
        text: String::new(),
        status: ExtractionStatus::ManualRequired,
        note: Some(format!(
            "File .{ext} binario: copia originale salvata. Su Windows salva come .docx (o installa LibreOffice), oppure allega l'originale direttamente in Gemini."
        )),
        format: ext.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn extracts_italian_semicolon_csv() {
        let dir = std::env::temp_dir().join(format!("rs-test-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("dati.csv");
        let mut f = File::create(&file).unwrap();
        writeln!(f, "Anno;Voce;Valore").unwrap();
        writeln!(f, "2024;Ricavi;12500").unwrap();
        writeln!(f, "2025;Costi;8300").unwrap();

        let res = extract_file(&file);
        assert_eq!(res.status, ExtractionStatus::Ok);
        assert!(res.text.contains("| Anno | Voce | Valore |"));
        assert!(res.text.contains("| 2024 | Ricavi | 12500 |"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn extracts_docx_paragraphs() {
        let dir = std::env::temp_dir().join(format!("rs-test-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("nota.docx");
        let f = File::create(&file).unwrap();
        let mut writer = zip::ZipWriter::new(f);
        writer
            .start_file("word/document.xml", zip::write::SimpleFileOptions::default())
            .unwrap();
        writer
            .write_all(
                br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    <w:p><w:r><w:t>Titolo ricerca</w:t></w:r></w:p>
    <w:p><w:r><w:t>Secondo paragrafo di prova.</w:t></w:r></w:p>
  </w:body>
</w:document>"#,
            )
            .unwrap();
        writer.finish().unwrap();

        let res = extract_file(&file);
        assert_eq!(res.status, ExtractionStatus::Ok);
        assert!(res.text.contains("Titolo ricerca"));
        assert!(res.text.contains("Secondo paragrafo di prova."));
        let _ = fs::remove_dir_all(&dir);
    }
}
