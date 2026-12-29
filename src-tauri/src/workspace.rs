use crate::extract::{count_metrics, extract_file};
use crate::models::{
    AppSettings, ContextChunk, ContextPack, ExportResult, ExtractionStatus, ImportReport,
    LocalEnvStatus, ProjectDetails, ProjectMeta, ProjectSummary, ReviewEntry, SourceFile,
};
use chrono::Local;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use uuid::Uuid;

const RECOMMENDED_CHUNK_TOKENS: usize = 30_000;
const RECOMMENDED_CHUNK_CHARS: usize = RECOMMENDED_CHUNK_TOKENS * 4;
const SETTINGS_FILENAME: &str = "_settings.json";

pub fn workspace_root() -> Result<PathBuf, String> {
    let base = dirs::document_dir()
        .or_else(dirs::home_dir)
        .ok_or_else(|| "Impossibile trovare la cartella Documenti.".to_string())?;
    let root = base.join("ResearchStudio");
    fs::create_dir_all(&root).map_err(|e| format!("Errore creazione workspace root: {e}"))?;
    Ok(root)
}

pub(crate) fn now_iso() -> String {
    Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

pub(crate) fn atomic_write(path: &Path, contents: &str) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| "Percorso di destinazione non valido.".to_string())?;
    fs::create_dir_all(parent).map_err(|e| format!("Errore creazione cartella: {e}"))?;

    let tmp_name = format!(
        ".{}.{}.tmp",
        path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("file"),
        Uuid::new_v4().simple()
    );
    let tmp_path = parent.join(tmp_name);

    {
        let mut f = File::create(&tmp_path)
            .map_err(|e| format!("Errore creazione file temporaneo: {e}"))?;
        f.write_all(contents.as_bytes())
            .map_err(|e| format!("Errore scrittura file temporaneo: {e}"))?;
        f.sync_all()
            .map_err(|e| format!("Errore sincronizzazione su disco: {e}"))?;
    }

    fs::rename(&tmp_path, path).map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        format!("Errore salvataggio atomico: {e}")
    })
}

pub(crate) fn safe_join(base: &Path, rel: &str) -> Result<PathBuf, String> {
    let rel_path = Path::new(rel);
    if rel_path.is_absolute() {
        return Err("Percorso assoluto non consentito nella copia di lavoro.".to_string());
    }
    for comp in rel_path.components() {
        match comp {
            Component::Normal(_) | Component::CurDir => {}
            _ => {
                return Err("Percorso non valido nella copia di lavoro.".to_string());
            }
        }
    }
    Ok(base.join(rel_path))
}

fn slugify(input: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in input.trim().to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "progetto".to_string()
    } else {
        trimmed.chars().take(48).collect()
    }
}

pub(crate) fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.trim_matches('_').is_empty() {
        "file".to_string()
    } else {
        cleaned
    }
}

fn files_identical(a: &Path, b: &Path, size_a: u64) -> bool {
    use std::io::Read;
    let Ok(meta_b) = fs::metadata(b) else {
        return false;
    };
    if meta_b.len() != size_a {
        return false;
    }
    let (Ok(mut fa), Ok(mut fb)) = (File::open(a), File::open(b)) else {
        return false;
    };
    let mut buf_a = [0u8; 64 * 1024];
    let mut buf_b = [0u8; 64 * 1024];
    loop {
        let (Ok(na), Ok(nb)) = (fa.read(&mut buf_a), fb.read(&mut buf_b)) else {
            return false;
        };
        if na != nb || buf_a[..na] != buf_b[..nb] {
            return false;
        }
        if na == 0 {
            return true;
        }
    }
}

pub fn load_settings() -> Result<AppSettings, String> {
    let root = workspace_root()?;
    let path = root.join(SETTINGS_FILENAME);
    if !path.is_file() {
        return Ok(AppSettings::default());
    }
    let raw = fs::read_to_string(&path).map_err(|e| format!("Errore lettura impostazioni: {e}"))?;
    serde_json::from_str(&raw).map_err(|_| "Impostazioni danneggiate: uso valori predefiniti.".to_string())
        .or_else(|_| Ok(AppSettings::default()))
}

pub fn save_settings(mut settings: AppSettings) -> Result<AppSettings, String> {
    let root = workspace_root()?;
    if settings.gemini_verified && settings.verified_at.is_none() {
        settings.verified_at = Some(now_iso());
    }
    let json = serde_json::to_string_pretty(&settings)
        .map_err(|e| format!("Errore serializzazione impostazioni: {e}"))?;
    atomic_write(&root.join(SETTINGS_FILENAME), &json)?;
    Ok(settings)
}

fn find_binary(name: &str) -> Option<String> {
    let checker = if cfg!(target_os = "windows") {
        "where"
    } else {
        "which"
    };
    let output = Command::new(checker).arg(name).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let first = String::from_utf8_lossy(&output.stdout)
        .lines()
        .next()?
        .trim()
        .to_string();
    if first.is_empty() {
        None
    } else {
        Some(first)
    }
}

fn detect_os_locale() -> String {
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(val) = std::env::var(var) {
            let trimmed = val.trim();
            if !trimmed.is_empty() && trimmed != "C" && trimmed != "POSIX" {
                return trimmed.to_string();
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Ok(out) = Command::new("defaults")
            .args(["read", "-g", "AppleLocale"])
            .output()
        {
            if out.status.success() {
                let val = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !val.is_empty() {
                    return val;
                }
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        if let Ok(out) = Command::new("powershell")
            .args(["-NoProfile", "-Command", "(Get-Culture).Name"])
            .output()
        {
            if out.status.success() {
                let val = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !val.is_empty() {
                    return val;
                }
            }
        }
    }

    "en-US".to_string()
}

pub fn detect_local_env() -> LocalEnvStatus {
    let gemini_cli_path = find_binary("gemini");
    let mut antigravity_path = find_binary("antigravity").or_else(|| find_binary("agy"));

    #[cfg(target_os = "macos")]
    {
        if antigravity_path.is_none() && Path::new("/Applications/Antigravity.app").exists() {
            antigravity_path = Some("/Applications/Antigravity.app".to_string());
        }
    }

    let libreoffice_installed =
        find_binary("soffice").is_some() || find_binary("libreoffice").is_some();

    LocalEnvStatus {
        os_name: std::env::consts::OS.to_string(),
        os_locale: detect_os_locale(),
        gemini_cli_installed: gemini_cli_path.is_some(),
        gemini_cli_path,
        antigravity_installed: antigravity_path.is_some(),
        antigravity_path,
        libreoffice_installed,
    }
}

pub(crate) fn project_dir_by_id(project_id: &str) -> Result<(PathBuf, ProjectMeta), String> {
    let root = workspace_root()?;
    let entries = fs::read_dir(&root).map_err(|e| format!("Errore lettura progetti: {e}"))?;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || name.starts_with('_') {
            continue;
        }
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let meta_path = path.join("project.json");
        if !meta_path.is_file() {
            continue;
        }
        if let Ok(raw) = fs::read_to_string(&meta_path) {
            if let Ok(meta) = serde_json::from_str::<ProjectMeta>(&raw) {
                if meta.id == project_id {
                    return Ok((path, meta));
                }
            }
        }
    }
    Err("Progetto non trovato nella cartella ResearchStudio.".to_string())
}

fn save_meta(dir: &Path, meta: &ProjectMeta) -> Result<(), String> {
    let meta_path = dir.join("project.json");
    let json = serde_json::to_string_pretty(meta)
        .map_err(|e| format!("Errore serializzazione progetto: {e}"))?;
    atomic_write(&meta_path, &json)?;
    write_agents_guide(dir, meta)?;
    Ok(())
}

fn write_agents_guide(dir: &Path, meta: &ProjectMeta) -> Result<(), String> {
    let mut md = String::new();
    md.push_str(&format!("# {} — Copia di lavoro\n\n", meta.name));
    if !meta.description.trim().is_empty() {
        md.push_str(&format!("{}\n\n", meta.description.trim()));
    }
    md.push_str("## Struttura cartella\n");
    md.push_str("- `originals/`: copie intatte dei file originali (non modificare mai).\n");
    md.push_str("- `extracted/`: testo normalizzato in Markdown pronto per analisi e review.\n");
    md.push_str("- `reviews/`: output delle review/refinement salvate da Gemini o Antigravity.\n");
    md.push_str("- `exports/`: pacchetti completi esportati per allegarli in chat.\n");
    md.push_str("- `../_kb/`: Knowledge Base personale condivisa (`catalog.json`, `papers/`, `extracted/`).\n\n");
    md.push_str("## Regole di lavoro per Gemini / Antigravity\n");
    md.push_str("1. Rispondi in italiano chiaro, rigoroso e strutturato.\n");
    md.push_str("2. Non inventare dati, fonti o numeri: cita sempre il file di origine (`extracted/...`).\n");
    md.push_str("3. Separa chiaramente i fatti presenti nei documenti dalle ipotesi o suggerimenti.\n");
    md.push_str("4. Non modificare i file dentro `originals/`.\n\n");

    md.push_str("## Documenti nel progetto\n");
    if meta.files.is_empty() {
        md.push_str("_Nessun documento ancora importato._\n");
    } else {
        for f in &meta.files {
            let extracted_info = f
                .extracted_rel_path
                .as_deref()
                .map(|p| format!("`{p}` (~{} token)", f.estimated_tokens))
                .unwrap_or_else(|| "solo originale (estrazione manuale)".to_string());
            md.push_str(&format!(
                "- **{}** ({}) — {}\n",
                f.display_name, f.format, extracted_info
            ));
        }
    }

    if !meta.reviews.is_empty() {
        md.push_str("\n## Review e refinement salvate\n");
        for r in &meta.reviews {
            let badge = if r.is_latest_draft {
                " [BOZZA ATTUALE]"
            } else {
                ""
            };
            md.push_str(&format!(
                "- **{}**{} — {} (`{}`)\n",
                r.title, badge, r.created_at, r.rel_path
            ));
        }
    }

    atomic_write(&dir.join("AGENTS.md"), &md)
}

pub fn list_projects() -> Result<Vec<ProjectSummary>, String> {
    let root = workspace_root()?;
    let mut projects = Vec::new();
    let entries = fs::read_dir(&root).map_err(|e| format!("Errore lettura workspace: {e}"))?;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || name.starts_with('_') {
            continue;
        }
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let meta_path = path.join("project.json");
        if !meta_path.is_file() {
            continue;
        }
        if let Ok(raw) = fs::read_to_string(&meta_path) {
            if let Ok(meta) = serde_json::from_str::<ProjectMeta>(&raw) {
                let total_tokens = meta.files.iter().map(|f| f.estimated_tokens).sum();
                projects.push(ProjectSummary {
                    id: meta.id,
                    name: meta.name,
                    description: meta.description,
                    path: path.to_string_lossy().to_string(),
                    file_count: meta.files.len(),
                    review_count: meta.reviews.len(),
                    total_tokens,
                    updated_at: meta.updated_at,
                });
            }
        }
    }
    projects.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    Ok(projects)
}

pub fn create_project(name: &str, description: &str) -> Result<ProjectDetails, String> {
    let clean_name = name.trim();
    if clean_name.is_empty() {
        return Err("Inserisci un nome per la ricerca/progetto.".to_string());
    }

    let root = workspace_root()?;
    let base_slug = slugify(clean_name);
    let mut folder_name = base_slug.clone();
    let mut counter = 2;
    while root.join(&folder_name).exists() {
        folder_name = format!("{base_slug}-{counter}");
        counter += 1;
    }

    let dir = root.join(&folder_name);
    for sub in ["originals", "extracted", "reviews", "exports"] {
        fs::create_dir_all(dir.join(sub))
            .map_err(|e| format!("Errore creazione sottocartella {sub}: {e}"))?;
    }

    let now = now_iso();
    let meta = ProjectMeta {
        id: Uuid::new_v4().to_string(),
        name: clean_name.to_string(),
        description: description.trim().to_string(),
        folder_name,
        created_at: now.clone(),
        updated_at: now,
        files: Vec::new(),
        reviews: Vec::new(),
    };

    save_meta(&dir, &meta)?;

    Ok(ProjectDetails {
        meta,
        path: dir.to_string_lossy().to_string(),
        workspace_root: root.to_string_lossy().to_string(),
    })
}

pub fn get_project(project_id: &str) -> Result<ProjectDetails, String> {
    let root = workspace_root()?;
    let (dir, meta) = project_dir_by_id(project_id)?;
    Ok(ProjectDetails {
        meta,
        path: dir.to_string_lossy().to_string(),
        workspace_root: root.to_string_lossy().to_string(),
    })
}

pub fn delete_project(project_id: &str) -> Result<(), String> {
    let (dir, _) = project_dir_by_id(project_id)?;
    fs::remove_dir_all(&dir).map_err(|e| format!("Errore rimozione progetto: {e}"))?;
    Ok(())
}

pub fn import_files(project_id: &str, source_paths: Vec<String>) -> Result<ImportReport, String> {
    let (dir, mut meta) = project_dir_by_id(project_id)?;
    let originals_dir = dir.join("originals");
    let extracted_dir = dir.join("extracted");
    fs::create_dir_all(&originals_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&extracted_dir).map_err(|e| e.to_string())?;

    let mut imported = Vec::new();
    let mut duplicates = Vec::new();
    let mut errors = Vec::new();

    for raw_path in source_paths {
        let src = PathBuf::from(&raw_path);
        if !src.is_file() {
            errors.push(format!("File non trovato: {raw_path}"));
            continue;
        }

        let display_name = src
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("documento")
            .to_string();

        let src_size = fs::metadata(&src).map(|m| m.len()).unwrap_or(0);

        // Exact content duplicate check (zero external crates, zero collisions)
        let is_duplicate = meta.files.iter().any(|existing| {
            existing.size_bytes == src_size
                && files_identical(
                    &src,
                    &originals_dir.join(&existing.original_filename),
                    src_size,
                )
        });
        if is_duplicate {
            duplicates.push(display_name);
            continue;
        }

        let safe_name = sanitize_filename(&display_name);
        let file_id = Uuid::new_v4().to_string();
        let short_id = &file_id[..8];
        let stored_original_name = format!("{short_id}__{safe_name}");
        let dst_original = originals_dir.join(&stored_original_name);

        if let Err(err) = fs::copy(&src, &dst_original) {
            errors.push(format!("Errore copia di '{display_name}': {err}"));
            continue;
        }

        let extraction = extract_file(&dst_original);
        let (char_count, word_count, estimated_tokens) = count_metrics(&extraction.text);

        let extracted_rel_path = if !extraction.text.trim().is_empty() {
            let stem = Path::new(&safe_name)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("doc");
            let ext_filename = format!("{short_id}__{stem}.md");
            let ext_path = extracted_dir.join(&ext_filename);
            let header = format!(
                "# {}\n\n> File originale: `originals/{}`  \n> Formato: `{}` | Parole: {} | Token stimati: ~{}\n\n---\n\n",
                display_name, stored_original_name, extraction.format, word_count, estimated_tokens
            );
            let full_md = format!("{header}{}\n", extraction.text);
            if atomic_write(&ext_path, &full_md).is_ok() {
                Some(format!("extracted/{ext_filename}"))
            } else {
                None
            }
        } else {
            None
        };

        let status = if extracted_rel_path.is_none() && extraction.status == ExtractionStatus::Ok {
            ExtractionStatus::Failed
        } else {
            extraction.status
        };

        let record = SourceFile {
            id: file_id,
            display_name,
            original_filename: stored_original_name,
            source_origin_path: raw_path,
            format: extraction.format,
            size_bytes: src_size,
            extracted_rel_path,
            char_count,
            word_count,
            estimated_tokens,
            status,
            note: extraction.note,
            added_at: now_iso(),
        };

        meta.files.push(record.clone());
        imported.push(record);
    }

    if !imported.is_empty() {
        meta.updated_at = now_iso();
        save_meta(&dir, &meta)?;
    }

    Ok(ImportReport {
        imported,
        duplicates,
        errors,
    })
}

pub fn remove_file(project_id: &str, file_id: &str) -> Result<ProjectDetails, String> {
    let root = workspace_root()?;
    let (dir, mut meta) = project_dir_by_id(project_id)?;

    if let Some(pos) = meta.files.iter().position(|f| f.id == file_id) {
        let removed = meta.files.remove(pos);
        if let Ok(orig_path) = safe_join(&dir, &format!("originals/{}", removed.original_filename))
        {
            let _ = fs::remove_file(orig_path);
        }
        if let Some(rel) = removed.extracted_rel_path {
            if let Ok(ext_path) = safe_join(&dir, &rel) {
                let _ = fs::remove_file(ext_path);
            }
        }
        meta.updated_at = now_iso();
        save_meta(&dir, &meta)?;
    }

    Ok(ProjectDetails {
        meta,
        path: dir.to_string_lossy().to_string(),
        workspace_root: root.to_string_lossy().to_string(),
    })
}

pub fn read_file_preview(project_id: &str, file_id: &str) -> Result<String, String> {
    let (dir, meta) = project_dir_by_id(project_id)?;
    let file = meta
        .files
        .iter()
        .find(|f| f.id == file_id)
        .ok_or_else(|| "File non trovato.".to_string())?;

    if let Some(rel) = &file.extracted_rel_path {
        let full = safe_join(&dir, rel)?;
        return fs::read_to_string(&full).map_err(|e| format!("Errore lettura anteprima: {e}"));
    }

    Ok(file
        .note
        .clone()
        .unwrap_or_else(|| "Nessun testo estratto per questo file.".to_string()))
}

fn build_chunks(header: &str, doc_blocks: &[String]) -> Vec<ContextChunk> {
    if doc_blocks.is_empty() {
        let (char_count, _, estimated_tokens) = count_metrics(header);
        return vec![ContextChunk {
            part_number: 1,
            total_parts: 1,
            content: header.to_string(),
            char_count,
            estimated_tokens,
        }];
    }

    let mut groups: Vec<String> = Vec::new();
    let mut current = String::new();

    for block in doc_blocks {
        if !current.is_empty() && current.len() + block.len() > RECOMMENDED_CHUNK_CHARS {
            groups.push(current.trim().to_string());
            current.clear();
        }
        if block.len() > RECOMMENDED_CHUNK_CHARS {
            // Split an oversized single document cleanly at line boundaries
            let mut sub = String::new();
            for line in block.lines() {
                if !sub.is_empty() && sub.len() + line.len() + 1 > RECOMMENDED_CHUNK_CHARS {
                    groups.push(sub.trim().to_string());
                    sub.clear();
                }
                sub.push_str(line);
                sub.push('\n');
            }
            if !sub.trim().is_empty() {
                groups.push(sub.trim().to_string());
            }
        } else {
            current.push_str(block);
            current.push_str("\n\n---\n\n");
        }
    }
    if !current.trim().is_empty() {
        groups.push(current.trim().to_string());
    }

    let total = groups.len().max(1);
    groups
        .into_iter()
        .enumerate()
        .map(|(idx, body)| {
            let part_num = idx + 1;
            let content = if total == 1 {
                format!("{header}# Documenti di contesto\n\n{body}\n")
            } else {
                format!(
                    "> **PARTE {part_num} di {total}** — Attendi le parti successive prima di dare la risposta finale.\n\n{header}# Documenti di contesto (Parte {part_num}/{total})\n\n{body}\n"
                )
            };
            let (char_count, _, estimated_tokens) = count_metrics(&content);
            ContextChunk {
                part_number: part_num,
                total_parts: total,
                content,
                char_count,
                estimated_tokens,
            }
        })
        .collect()
}

pub fn build_context_pack(
    project_id: &str,
    file_ids: &[String],
    kb_item_ids: &[String],
    prompt_title: &str,
    prompt_body: &str,
    include_latest_draft: bool,
) -> Result<ContextPack, String> {
    let (dir, meta) = project_dir_by_id(project_id)?;

    let mut header = String::new();
    header.push_str("# Istruzioni\n\n");
    if !prompt_title.trim().is_empty() {
        header.push_str(&format!("**Modalità:** {}\n\n", prompt_title.trim()));
    }
    header.push_str(prompt_body.trim());
    header.push_str("\n\n---\n\n");
    header.push_str(&format!("# Progetto: {}\n", meta.name));
    if !meta.description.trim().is_empty() {
        header.push_str(&format!("\n{}\n", meta.description.trim()));
    }
    header.push('\n');

    if include_latest_draft {
        if let Some(draft) = meta.reviews.iter().find(|r| r.is_latest_draft) {
            if let Ok(path) = safe_join(&dir, &draft.rel_path) {
                if let Ok(content) = fs::read_to_string(path) {
                    header.push_str(&format!(
                        "## Bozza / Revisione precedente di riferimento: {}\n\n{}\n\n---\n\n",
                        draft.title,
                        content.trim()
                    ));
                }
            }
        }
    }

    let mut doc_blocks = Vec::new();
    let mut skipped_files = Vec::new();

    for file in &meta.files {
        if !file_ids.is_empty() && !file_ids.contains(&file.id) {
            continue;
        }
        if let Some(rel) = &file.extracted_rel_path {
            if let Ok(path) = safe_join(&dir, rel) {
                if let Ok(content) = fs::read_to_string(path) {
                    doc_blocks.push(format!(
                        "## FILE {}: {}\n\n{}",
                        doc_blocks.len() + 1,
                        file.display_name,
                        content.trim()
                    ));
                } else {
                    skipped_files.push(file.display_name.clone());
                }
            } else {
                skipped_files.push(file.display_name.clone());
            }
        } else {
            skipped_files.push(file.display_name.clone());
        }
    }

    let mut full_out = header.clone();
    full_out.push_str("# Documenti di contesto\n\n");
    for block in &doc_blocks {
        full_out.push_str(block);
        full_out.push_str("\n\n---\n\n");
    }

    if !skipped_files.is_empty() {
        full_out.push_str("## File non inclusi come testo (allegare gli originali se necessari)\n");
        for name in &skipped_files {
            full_out.push_str(&format!("- {}\n", name));
        }
        full_out.push('\n');
    }

    for kb_id in kb_item_ids {
        if let Ok(kb_text) = crate::kb::read_kb_item_content(kb_id) {
            let block = format!(
                "## RIFERIMENTO KB: {}\n\n{}",
                doc_blocks.len() + 1,
                kb_text.trim()
            );
            full_out.push_str(&block);
            full_out.push_str("\n\n---\n\n");
            doc_blocks.push(block);
        }
    }

    let (char_count, word_count, estimated_tokens) = count_metrics(&full_out);
    let parts = build_chunks(&header, &doc_blocks);
    let suggested_parts = parts.len();
    let size_label = if estimated_tokens <= 12_000 {
        "Piccolo — sta tutto in un messaggio".to_string()
    } else if estimated_tokens <= RECOMMENDED_CHUNK_TOKENS {
        "Medio — gestibile in un messaggio".to_string()
    } else {
        format!("Grande — consigliato dividere in {suggested_parts} parti o esportare .md")
    };

    Ok(ContextPack {
        content: full_out,
        char_count,
        word_count,
        estimated_tokens,
        file_count: doc_blocks.len(),
        skipped_files,
        suggested_parts,
        size_label,
        parts,
    })
}

pub fn export_context_pack(
    project_id: &str,
    file_ids: &[String],
    kb_item_ids: &[String],
    prompt_title: &str,
    prompt_body: &str,
    include_latest_draft: bool,
) -> Result<ExportResult, String> {
    let (dir, _) = project_dir_by_id(project_id)?;
    let pack = build_context_pack(
        project_id,
        file_ids,
        kb_item_ids,
        prompt_title,
        prompt_body,
        include_latest_draft,
    )?;

    let exports_dir = dir.join("exports");
    fs::create_dir_all(&exports_dir).map_err(|e| e.to_string())?;
    let stamp = Local::now().format("%Y%m%d_%H%M%S");
    let slug = slugify(prompt_title);
    let filename = format!("{stamp}_{slug}.md");
    let full_path = exports_dir.join(filename);
    atomic_write(&full_path, &pack.content)?;

    Ok(ExportResult {
        path: full_path.to_string_lossy().to_string(),
        char_count: pack.char_count,
        estimated_tokens: pack.estimated_tokens,
    })
}

pub fn save_review(
    project_id: &str,
    title: &str,
    preset_id: &str,
    preset_label: &str,
    prompt_used: &str,
    file_ids: Vec<String>,
    content: &str,
    mark_as_latest: bool,
) -> Result<ProjectDetails, String> {
    let clean_content = content.trim();
    if clean_content.is_empty() {
        return Err("Incolla prima la risposta da salvare.".to_string());
    }

    let root = workspace_root()?;
    let (dir, mut meta) = project_dir_by_id(project_id)?;
    let reviews_dir = dir.join("reviews");
    fs::create_dir_all(&reviews_dir).map_err(|e| e.to_string())?;

    let final_title = if title.trim().is_empty() {
        format!("{} ({})", preset_label, Local::now().format("%d/%m %H:%M"))
    } else {
        title.trim().to_string()
    };

    let stamp = Local::now().format("%Y%m%d_%H%M%S");
    let filename = format!("{stamp}_{}.md", slugify(&final_title));
    let rel_path = format!("reviews/{filename}");

    let file_names: Vec<String> = meta
        .files
        .iter()
        .filter(|f| file_ids.contains(&f.id))
        .map(|f| f.display_name.clone())
        .collect();

    let header = format!(
        "# {}\n\n> Tipo: {}  \n> Data: {}  \n> File usati: {}\n\n---\n\n{}\n",
        final_title,
        preset_label,
        now_iso(),
        if file_names.is_empty() {
            "tutti / nessuno specificato".to_string()
        } else {
            file_names.join(", ")
        },
        clean_content
    );

    atomic_write(&dir.join(&rel_path), &header)?;

    if mark_as_latest {
        for r in &mut meta.reviews {
            r.is_latest_draft = false;
        }
    }

    let entry = ReviewEntry {
        id: Uuid::new_v4().to_string(),
        title: final_title,
        preset_id: preset_id.to_string(),
        preset_label: preset_label.to_string(),
        prompt_used: prompt_used.to_string(),
        file_ids,
        file_names,
        rel_path,
        char_count: clean_content.chars().count(),
        created_at: now_iso(),
        is_latest_draft: mark_as_latest,
    };

    meta.reviews.insert(0, entry);
    meta.updated_at = now_iso();
    save_meta(&dir, &meta)?;

    Ok(ProjectDetails {
        meta,
        path: dir.to_string_lossy().to_string(),
        workspace_root: root.to_string_lossy().to_string(),
    })
}

pub fn read_review(project_id: &str, review_id: &str) -> Result<String, String> {
    let (dir, meta) = project_dir_by_id(project_id)?;
    let entry = meta
        .reviews
        .iter()
        .find(|r| r.id == review_id)
        .ok_or_else(|| "Review non trovata.".to_string())?;
    let path = safe_join(&dir, &entry.rel_path)?;
    fs::read_to_string(path).map_err(|e| format!("Errore lettura review: {e}"))
}

pub fn set_latest_draft(project_id: &str, review_id: &str) -> Result<ProjectDetails, String> {
    let root = workspace_root()?;
    let (dir, mut meta) = project_dir_by_id(project_id)?;
    for r in &mut meta.reviews {
        r.is_latest_draft = r.id == review_id;
    }
    meta.updated_at = now_iso();
    save_meta(&dir, &meta)?;
    Ok(ProjectDetails {
        meta,
        path: dir.to_string_lossy().to_string(),
        workspace_root: root.to_string_lossy().to_string(),
    })
}

pub fn delete_review(project_id: &str, review_id: &str) -> Result<ProjectDetails, String> {
    let root = workspace_root()?;
    let (dir, mut meta) = project_dir_by_id(project_id)?;
    if let Some(pos) = meta.reviews.iter().position(|r| r.id == review_id) {
        let removed = meta.reviews.remove(pos);
        if let Ok(path) = safe_join(&dir, &removed.rel_path) {
            let _ = fs::remove_file(path);
        }
        meta.updated_at = now_iso();
        save_meta(&dir, &meta)?;
    }
    Ok(ProjectDetails {
        meta,
        path: dir.to_string_lossy().to_string(),
        workspace_root: root.to_string_lossy().to_string(),
    })
}

pub fn original_file_path(project_id: &str, file_id: &str) -> Result<String, String> {
    let (dir, meta) = project_dir_by_id(project_id)?;
    let file = meta
        .files
        .iter()
        .find(|f| f.id == file_id)
        .ok_or_else(|| "File non trovato.".to_string())?;
    let path = safe_join(&dir, &format!("originals/{}", file.original_filename))?;
    Ok(path.to_string_lossy().to_string())
}

pub fn export_project_zip(project_id: &str) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    use std::io::Write as _;
    use zip::write::SimpleFileOptions;

    let (dir, meta) = project_dir_by_id(project_id)?;
    let root = workspace_root()?;
    let backup_dir = root.join("_backups");
    fs::create_dir_all(&backup_dir).map_err(|e| format!("Errore creazione cartella backup: {e}"))?;

    let stamp = Local::now().format("%Y%m%d_%H%M%S");
    let zip_name = format!("{}_{stamp}.zip", slugify(&meta.name));
    let zip_path = backup_dir.join(zip_name);

    let file = File::create(&zip_path).map_err(|e| format!("Errore creazione ZIP: {e}"))?;
    let mut writer = zip::ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let mut manifest = String::new();

    fn walk(
        base: &Path,
        current: &Path,
        writer: &mut zip::ZipWriter<File>,
        options: SimpleFileOptions,
        manifest: &mut String,
    ) -> Result<(), String> {
        let entries = fs::read_dir(current).map_err(|e| e.to_string())?;
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                walk(base, &p, writer, options, manifest)?;
            } else if p.is_file() {
                let rel = p
                    .strip_prefix(base)
                    .map_err(|e| e.to_string())?
                    .to_string_lossy()
                    .replace('\\', "/");
                if rel.ends_with(".tmp") {
                    continue;
                }
                let bytes = fs::read(&p).map_err(|e| e.to_string())?;
                let mut hasher = Sha256::new();
                hasher.update(&bytes);
                let hash_hex: String = hasher
                    .finalize()
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect();
                manifest.push_str(&format!("{hash_hex}  {rel}\n"));

                writer.start_file(&rel, options).map_err(|e| e.to_string())?;
                writer.write_all(&bytes).map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    }

    walk(&dir, &dir, &mut writer, options, &mut manifest)?;
    writer
        .start_file("SHA256SUMS.txt", options)
        .map_err(|e| e.to_string())?;
    writer
        .write_all(manifest.as_bytes())
        .map_err(|e| e.to_string())?;
    writer.finish().map_err(|e| e.to_string())?;

    Ok(zip_path.to_string_lossy().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_join_rejects_traversal() {
        let base = PathBuf::from("/tmp/rs-safe-base");
        assert!(safe_join(&base, "extracted/doc.md").is_ok());
        assert!(safe_join(&base, "../etc/passwd").is_err());
        assert!(safe_join(&base, "/etc/passwd").is_err());
    }

    #[test]
    fn build_chunks_splits_large_blocks() {
        let header = "# Istruzioni\nAnalizza.\n\n";
        let big_block = "riga di prova con contenuti numerici.\n".repeat(4000);
        let chunks = build_chunks(header, &[big_block]);
        assert!(chunks.len() >= 2);
        assert!(chunks[0].content.contains("PARTE 1 di"));
        assert_eq!(chunks[0].total_parts, chunks.len());
    }

    #[test]
    fn atomic_write_persists_content() {
        let dir = std::env::temp_dir().join(format!("rs-atomic-{}", Uuid::new_v4()));
        let target = dir.join("project.json");
        atomic_write(&target, "{\"ok\":true}").unwrap();
        assert_eq!(fs::read_to_string(&target).unwrap(), "{\"ok\":true}");
        let _ = fs::remove_dir_all(&dir);
    }
}
