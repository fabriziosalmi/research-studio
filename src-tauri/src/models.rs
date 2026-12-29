use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ExtractionStatus {
    Ok,
    Partial,
    ManualRequired,
    Failed,
    Unsupported,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceFile {
    pub id: String,
    pub display_name: String,
    pub original_filename: String,
    pub source_origin_path: String,
    pub format: String,
    pub size_bytes: u64,
    pub extracted_rel_path: Option<String>,
    pub char_count: usize,
    pub word_count: usize,
    pub estimated_tokens: usize,
    pub status: ExtractionStatus,
    pub note: Option<String>,
    pub added_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewEntry {
    pub id: String,
    pub title: String,
    pub preset_id: String,
    pub preset_label: String,
    pub prompt_used: String,
    pub file_ids: Vec<String>,
    pub file_names: Vec<String>,
    pub rel_path: String,
    pub char_count: usize,
    pub created_at: String,
    pub is_latest_draft: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectMeta {
    pub id: String,
    pub name: String,
    pub description: String,
    pub folder_name: String,
    pub created_at: String,
    pub updated_at: String,
    pub files: Vec<SourceFile>,
    pub reviews: Vec<ReviewEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSummary {
    pub id: String,
    pub name: String,
    pub description: String,
    pub path: String,
    pub file_count: usize,
    pub review_count: usize,
    pub total_tokens: usize,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectDetails {
    pub meta: ProjectMeta,
    pub path: String,
    pub workspace_root: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextChunk {
    pub part_number: usize,
    pub total_parts: usize,
    pub content: String,
    pub char_count: usize,
    pub estimated_tokens: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextPack {
    pub content: String,
    pub char_count: usize,
    pub word_count: usize,
    pub estimated_tokens: usize,
    pub file_count: usize,
    pub skipped_files: Vec<String>,
    pub suggested_parts: usize,
    pub size_label: String,
    pub parts: Vec<ContextChunk>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportResult {
    pub path: String,
    pub char_count: usize,
    pub estimated_tokens: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportReport {
    pub imported: Vec<SourceFile>,
    pub duplicates: Vec<String>,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub wizard_completed: bool,
    pub gemini_verified: bool,
    pub preferred_mode: String,
    pub verified_at: Option<String>,
    pub last_project_id: Option<String>,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub default_author: String,
    #[serde(default)]
    pub default_affiliation: String,
    #[serde(default)]
    pub default_orcid: String,
    #[serde(default)]
    pub default_kb_query: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            wizard_completed: false,
            gemini_verified: false,
            preferred_mode: "clipboard".to_string(),
            verified_at: None,
            last_project_id: None,
            language: None,
            default_author: String::new(),
            default_affiliation: String::new(),
            default_orcid: String::new(),
            default_kb_query: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalEnvStatus {
    pub os_name: String,
    pub os_locale: String,
    pub gemini_cli_installed: bool,
    pub gemini_cli_path: Option<String>,
    pub antigravity_installed: bool,
    pub antigravity_path: Option<String>,
    pub libreoffice_installed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KbItem {
    pub id: String,
    pub title: String,
    pub authors: Vec<String>,
    pub year: Option<u32>,
    pub venue: Option<String>,
    pub doi: Option<String>,
    pub abstract_text: Option<String>,
    pub url: Option<String>,
    pub tags: Vec<String>,
    pub source: String,
    pub original_filename: Option<String>,
    pub extracted_rel_path: Option<String>,
    pub word_count: usize,
    pub estimated_tokens: usize,
    pub status: ExtractionStatus,
    pub note: Option<String>,
    pub added_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KbImportReport {
    pub added: Vec<KbItem>,
    pub duplicates: Vec<String>,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAlexCandidate {
    pub openalex_id: String,
    pub title: String,
    pub authors: Vec<String>,
    pub year: Option<u32>,
    pub venue: Option<String>,
    pub doi: Option<String>,
    pub abstract_text: Option<String>,
    pub url: Option<String>,
    pub open_access_pdf_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CheckStatus {
    Pass,
    Warning,
    Fail,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DoiCheckResult {
    pub doi: String,
    pub status: CheckStatus,
    pub resolved_title: Option<String>,
    pub resolved_year: Option<u32>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UrlCheckResult {
    pub url: String,
    pub http_status: Option<u16>,
    pub status: CheckStatus,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NumericProvenance {
    pub value: String,
    pub sources: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NumericCheckResult {
    pub total_numbers_checked: usize,
    pub grounded_count: usize,
    pub ungrounded_samples: Vec<String>,
    #[serde(default)]
    pub provenance: Vec<NumericProvenance>,
    pub status: CheckStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationReport {
    pub checked_at: String,
    pub overall_status: CheckStatus,
    pub doi_checks: Vec<DoiCheckResult>,
    pub url_checks: Vec<UrlCheckResult>,
    pub numeric_check: NumericCheckResult,
    pub reference_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicationInput {
    pub project_id: String,
    pub title: String,
    pub authors: String,
    pub affiliation: String,
    pub abstract_text: String,
    pub keywords: String,
    pub manuscript: String,
    pub kb_item_ids: Vec<String>,
    pub verify_online: bool,
    #[serde(default = "default_template")]
    pub template: String,
}

fn default_template() -> String {
    "arxiv".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicationVersion {
    pub version: String,
    pub title: String,
    pub template: String,
    pub created_at: String,
    pub overall_status: CheckStatus,
    pub html_path: String,
    pub pdf_path: Option<String>,
    pub typ_path: String,
    pub tex_path: String,
    pub markdown_path: String,
    pub bib_path: String,
    pub report_path: String,
    pub html_sha256: String,
    pub markdown_sha256: String,
}
