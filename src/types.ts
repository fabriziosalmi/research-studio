export type ExtractionStatus =
  | "ok"
  | "partial"
  | "manual_required"
  | "failed"
  | "unsupported";

export interface SourceFile {
  id: string;
  display_name: string;
  original_filename: string;
  source_origin_path: string;
  format: string;
  size_bytes: number;
  extracted_rel_path: string | null;
  char_count: number;
  word_count: number;
  estimated_tokens: number;
  status: ExtractionStatus;
  note: string | null;
  added_at: string;
}

export interface ReviewEntry {
  id: string;
  title: string;
  preset_id: string;
  preset_label: string;
  prompt_used: string;
  file_ids: string[];
  file_names: string[];
  rel_path: string;
  char_count: number;
  created_at: string;
  is_latest_draft: boolean;
}

export interface ProjectMeta {
  id: string;
  name: string;
  description: string;
  folder_name: string;
  created_at: string;
  updated_at: string;
  files: SourceFile[];
  reviews: ReviewEntry[];
}

export interface ProjectSummary {
  id: string;
  name: string;
  description: string;
  path: string;
  file_count: number;
  review_count: number;
  total_tokens: number;
  updated_at: string;
}

export interface ProjectDetails {
  meta: ProjectMeta;
  path: string;
  workspace_root: string;
}

export interface ContextChunk {
  part_number: number;
  total_parts: number;
  content: string;
  char_count: number;
  estimated_tokens: number;
}

export interface ContextPack {
  content: string;
  char_count: number;
  word_count: number;
  estimated_tokens: number;
  file_count: number;
  skipped_files: string[];
  suggested_parts: number;
  size_label: string;
  parts: ContextChunk[];
}

export interface ExportResult {
  path: string;
  char_count: number;
  estimated_tokens: number;
}

export interface ImportReport {
  imported: SourceFile[];
  duplicates: string[];
  errors: string[];
}

export interface AppSettings {
  wizard_completed: boolean;
  gemini_verified: boolean;
  preferred_mode: "clipboard" | "export_md" | "antigravity" | string;
  verified_at: string | null;
  last_project_id: string | null;
  language: "en" | "it" | null;
  default_author: string;
  default_affiliation: string;
  default_orcid: string;
  default_kb_query: string;
}

export interface LocalEnvStatus {
  os_name: string;
  os_locale: string;
  gemini_cli_installed: boolean;
  gemini_cli_path: string | null;
  antigravity_installed: boolean;
  antigravity_path: string | null;
  libreoffice_installed: boolean;
}

export interface PromptPreset {
  id: string;
  label: string;
  shortDesc: string;
  prompt: string;
}

export type ToastKind = "success" | "warning" | "error" | "info";

export interface KbItem {
  id: string;
  title: string;
  authors: string[];
  year: number | null;
  venue: string | null;
  doi: string | null;
  abstract_text: string | null;
  url: string | null;
  tags: string[];
  source: string;
  original_filename: string | null;
  extracted_rel_path: string | null;
  word_count: number;
  estimated_tokens: number;
  status: ExtractionStatus;
  note: string | null;
  added_at: string;
}

export interface KbImportReport {
  added: KbItem[];
  duplicates: string[];
  errors: string[];
}

export interface OpenAlexCandidate {
  openalex_id: string;
  title: string;
  authors: string[];
  year: number | null;
  venue: string | null;
  doi: string | null;
  abstract_text: string | null;
  url: string | null;
  open_access_pdf_url: string | null;
}

export type CheckStatus = "pass" | "warning" | "fail";

export interface DoiCheckResult {
  doi: string;
  status: CheckStatus;
  resolved_title: string | null;
  resolved_year: number | null;
  message: string;
}

export interface UrlCheckResult {
  url: string;
  http_status: number | null;
  status: CheckStatus;
  message: string;
}

export interface NumericProvenance {
  value: string;
  sources: string[];
}

export interface NumericCheckResult {
  total_numbers_checked: number;
  grounded_count: number;
  ungrounded_samples: string[];
  provenance: NumericProvenance[];
  status: CheckStatus;
}

export interface VerificationReport {
  checked_at: string;
  overall_status: CheckStatus;
  doi_checks: DoiCheckResult[];
  url_checks: UrlCheckResult[];
  numeric_check: NumericCheckResult;
  reference_count: number;
}

export interface PublicationInput {
  project_id: string;
  title: string;
  authors: string;
  affiliation: string;
  abstract_text: string;
  keywords: string;
  manuscript: string;
  kb_item_ids: string[];
  verify_online: boolean;
  template: "arxiv" | "ieee" | "researchgate";
}

export interface PublicationVersion {
  version: string;
  title: string;
  template: string;
  created_at: string;
  overall_status: CheckStatus;
  html_path: string;
  pdf_path: string | null;
  typ_path: string;
  tex_path: string;
  markdown_path: string;
  bib_path: string;
  report_path: string;
  html_sha256: string;
  markdown_sha256: string;
}
