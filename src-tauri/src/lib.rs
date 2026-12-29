mod charts;
mod extract;
mod kb;
mod models;
mod publish;
mod workspace;

use models::{
    AppSettings, ContextPack, ExportResult, ImportReport, KbImportReport, KbItem, LocalEnvStatus,
    OpenAlexCandidate, ProjectDetails, ProjectSummary, PublicationInput, PublicationVersion,
    VerificationReport,
};

#[tauri::command]
fn get_workspace_root() -> Result<String, String> {
    Ok(workspace::workspace_root()?.to_string_lossy().to_string())
}

#[tauri::command]
fn load_settings() -> Result<AppSettings, String> {
    workspace::load_settings()
}

#[tauri::command]
fn save_settings(settings: AppSettings) -> Result<AppSettings, String> {
    workspace::save_settings(settings)
}

#[tauri::command]
fn detect_local_env() -> LocalEnvStatus {
    workspace::detect_local_env()
}

#[tauri::command]
fn list_projects() -> Result<Vec<ProjectSummary>, String> {
    workspace::list_projects()
}

#[tauri::command]
fn create_project(name: String, description: String) -> Result<ProjectDetails, String> {
    workspace::create_project(&name, &description)
}

#[tauri::command]
fn get_project(project_id: String) -> Result<ProjectDetails, String> {
    workspace::get_project(&project_id)
}

#[tauri::command]
fn delete_project(project_id: String) -> Result<(), String> {
    workspace::delete_project(&project_id)
}

#[tauri::command]
fn import_files(project_id: String, paths: Vec<String>) -> Result<ImportReport, String> {
    workspace::import_files(&project_id, paths)
}

#[tauri::command]
fn remove_file(project_id: String, file_id: String) -> Result<ProjectDetails, String> {
    workspace::remove_file(&project_id, &file_id)
}

#[tauri::command]
fn read_file_preview(project_id: String, file_id: String) -> Result<String, String> {
    workspace::read_file_preview(&project_id, &file_id)
}

#[tauri::command]
fn get_original_file_path(project_id: String, file_id: String) -> Result<String, String> {
    workspace::original_file_path(&project_id, &file_id)
}

#[tauri::command]
fn build_context_pack(
    project_id: String,
    file_ids: Vec<String>,
    kb_item_ids: Option<Vec<String>>,
    prompt_title: String,
    prompt_body: String,
    include_latest_draft: bool,
) -> Result<ContextPack, String> {
    workspace::build_context_pack(
        &project_id,
        &file_ids,
        &kb_item_ids.unwrap_or_default(),
        &prompt_title,
        &prompt_body,
        include_latest_draft,
    )
}

#[tauri::command]
fn export_context_pack(
    project_id: String,
    file_ids: Vec<String>,
    kb_item_ids: Option<Vec<String>>,
    prompt_title: String,
    prompt_body: String,
    include_latest_draft: bool,
) -> Result<ExportResult, String> {
    workspace::export_context_pack(
        &project_id,
        &file_ids,
        &kb_item_ids.unwrap_or_default(),
        &prompt_title,
        &prompt_body,
        include_latest_draft,
    )
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
fn save_review(
    project_id: String,
    title: String,
    preset_id: String,
    preset_label: String,
    prompt_used: String,
    file_ids: Vec<String>,
    content: String,
    mark_as_latest: bool,
) -> Result<ProjectDetails, String> {
    workspace::save_review(
        &project_id,
        &title,
        &preset_id,
        &preset_label,
        &prompt_used,
        file_ids,
        &content,
        mark_as_latest,
    )
}

#[tauri::command]
fn read_review(project_id: String, review_id: String) -> Result<String, String> {
    workspace::read_review(&project_id, &review_id)
}

#[tauri::command]
fn set_latest_draft(project_id: String, review_id: String) -> Result<ProjectDetails, String> {
    workspace::set_latest_draft(&project_id, &review_id)
}

#[tauri::command]
fn delete_review(project_id: String, review_id: String) -> Result<ProjectDetails, String> {
    workspace::delete_review(&project_id, &review_id)
}

// Knowledge Base commands
#[tauri::command]
fn list_kb_items() -> Result<Vec<KbItem>, String> {
    kb::load_kb()
}

#[tauri::command]
fn import_kb_bibliography(path: String) -> Result<KbImportReport, String> {
    kb::import_kb_bibliography(&path)
}

#[tauri::command]
fn import_kb_files(paths: Vec<String>) -> Result<KbImportReport, String> {
    kb::import_kb_files(paths)
}

#[tauri::command]
fn attach_kb_file(item_id: String, path: String) -> Result<KbItem, String> {
    kb::attach_kb_file(&item_id, &path)
}

#[tauri::command]
fn remove_kb_item(item_id: String) -> Result<Vec<KbItem>, String> {
    kb::remove_kb_item(&item_id)
}

#[tauri::command]
fn read_kb_item_content(item_id: String) -> Result<String, String> {
    kb::read_kb_item_content(&item_id)
}

#[tauri::command]
async fn search_openalex(query: String) -> Result<Vec<OpenAlexCandidate>, String> {
    tauri::async_runtime::spawn_blocking(move || kb::search_openalex(&query))
        .await
        .map_err(|e| format!("Errore thread ricerca OpenAlex: {e}"))?
}

#[tauri::command]
fn add_openalex_candidates(
    candidates: Vec<OpenAlexCandidate>,
) -> Result<KbImportReport, String> {
    kb::add_openalex_candidates(candidates)
}

// Publication & deterministic verification commands
#[tauri::command]
async fn verify_manuscript(input: PublicationInput) -> Result<VerificationReport, String> {
    tauri::async_runtime::spawn_blocking(move || publish::verify_manuscript(&input))
        .await
        .map_err(|e| format!("Errore thread verifica: {e}"))?
}

#[tauri::command]
async fn export_publication(
    input: PublicationInput,
) -> Result<(PublicationVersion, VerificationReport), String> {
    tauri::async_runtime::spawn_blocking(move || publish::export_publication(input))
        .await
        .map_err(|e| format!("Errore thread export pubblicazione: {e}"))?
}

#[tauri::command]
fn list_publications(project_id: String) -> Result<Vec<PublicationVersion>, String> {
    publish::list_publications(&project_id)
}

#[tauri::command]
fn export_project_zip(project_id: String) -> Result<String, String> {
    workspace::export_project_zip(&project_id)
}

#[tauri::command]
fn generate_chart_svg(title: String, md_table: String) -> Result<String, String> {
    charts::generate_svg_chart_from_markdown_table(&title, &md_table)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .invoke_handler(tauri::generate_handler![
            get_workspace_root,
            load_settings,
            save_settings,
            detect_local_env,
            list_projects,
            create_project,
            get_project,
            delete_project,
            import_files,
            remove_file,
            read_file_preview,
            get_original_file_path,
            build_context_pack,
            export_context_pack,
            save_review,
            read_review,
            set_latest_draft,
            delete_review,
            list_kb_items,
            import_kb_bibliography,
            import_kb_files,
            attach_kb_file,
            remove_kb_item,
            read_kb_item_content,
            search_openalex,
            add_openalex_candidates,
            verify_manuscript,
            export_publication,
            list_publications,
            export_project_zip,
            generate_chart_svg,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Research Studio");
}
