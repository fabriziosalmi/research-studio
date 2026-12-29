import { invoke } from "@tauri-apps/api/core";
import type {
  AppSettings,
  ContextPack,
  ExportResult,
  ImportReport,
  KbImportReport,
  KbItem,
  LocalEnvStatus,
  OpenAlexCandidate,
  ProjectDetails,
  ProjectSummary,
  PublicationInput,
  PublicationVersion,
  VerificationReport,
} from "./types";

export const api = {
  getWorkspaceRoot: () => invoke<string>("get_workspace_root"),
  loadSettings: () => invoke<AppSettings>("load_settings"),
  saveSettings: (settings: AppSettings) =>
    invoke<AppSettings>("save_settings", { settings }),
  detectLocalEnv: () => invoke<LocalEnvStatus>("detect_local_env"),
  listProjects: () => invoke<ProjectSummary[]>("list_projects"),
  createProject: (name: string, description: string) =>
    invoke<ProjectDetails>("create_project", { name, description }),
  getProject: (projectId: string) =>
    invoke<ProjectDetails>("get_project", { projectId }),
  deleteProject: (projectId: string) =>
    invoke<void>("delete_project", { projectId }),
  importFiles: (projectId: string, paths: string[]) =>
    invoke<ImportReport>("import_files", { projectId, paths }),
  removeFile: (projectId: string, fileId: string) =>
    invoke<ProjectDetails>("remove_file", { projectId, fileId }),
  readFilePreview: (projectId: string, fileId: string) =>
    invoke<string>("read_file_preview", { projectId, fileId }),
  getOriginalFilePath: (projectId: string, fileId: string) =>
    invoke<string>("get_original_file_path", { projectId, fileId }),
  buildContextPack: (params: {
    projectId: string;
    fileIds: string[];
    kbItemIds?: string[];
    promptTitle: string;
    promptBody: string;
    includeLatestDraft: boolean;
  }) => invoke<ContextPack>("build_context_pack", params),
  exportContextPack: (params: {
    projectId: string;
    fileIds: string[];
    kbItemIds?: string[];
    promptTitle: string;
    promptBody: string;
    includeLatestDraft: boolean;
  }) => invoke<ExportResult>("export_context_pack", params),
  saveReview: (params: {
    projectId: string;
    title: string;
    presetId: string;
    presetLabel: string;
    promptUsed: string;
    fileIds: string[];
    content: string;
    markAsLatest: boolean;
  }) => invoke<ProjectDetails>("save_review", params),
  readReview: (projectId: string, reviewId: string) =>
    invoke<string>("read_review", { projectId, reviewId }),
  setLatestDraft: (projectId: string, reviewId: string) =>
    invoke<ProjectDetails>("set_latest_draft", { projectId, reviewId }),
  deleteReview: (projectId: string, reviewId: string) =>
    invoke<ProjectDetails>("delete_review", { projectId, reviewId }),
  // Knowledge Base
  listKbItems: () => invoke<KbItem[]>("list_kb_items"),
  importKbBibliography: (path: string) =>
    invoke<KbImportReport>("import_kb_bibliography", { path }),
  importKbFiles: (paths: string[]) =>
    invoke<KbImportReport>("import_kb_files", { paths }),
  attachKbFile: (itemId: string, path: string) =>
    invoke<KbItem>("attach_kb_file", { itemId, path }),
  removeKbItem: (itemId: string) => invoke<KbItem[]>("remove_kb_item", { itemId }),
  readKbItemContent: (itemId: string) =>
    invoke<string>("read_kb_item_content", { itemId }),
  searchOpenAlex: (query: string) =>
    invoke<OpenAlexCandidate[]>("search_openalex", { query }),
  addOpenAlexCandidates: (candidates: OpenAlexCandidate[]) =>
    invoke<KbImportReport>("add_openalex_candidates", { candidates }),
  // Publications & deterministic verification
  verifyManuscript: (input: PublicationInput) =>
    invoke<VerificationReport>("verify_manuscript", { input }),
  exportPublication: (input: PublicationInput) =>
    invoke<[PublicationVersion, VerificationReport]>("export_publication", {
      input,
    }),
  listPublications: (projectId: string) =>
    invoke<PublicationVersion[]>("list_publications", { projectId }),
  exportProjectZip: (projectId: string) =>
    invoke<string>("export_project_zip", { projectId }),
  generateChartSvg: (title: string, mdTable: string) =>
    invoke<string>("generate_chart_svg", { title, mdTable }),
};
