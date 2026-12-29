import { useEffect, useMemo, useRef, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { openPath, openUrl, revealItemInDir } from "@tauri-apps/plugin-opener";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import {
  AlertTriangle,
  Archive,
  BookOpen,
  Check,
  CheckCircle2,
  ChevronDown,
  ChevronUp,
  Copy,
  Download,
  ExternalLink,
  Eye,
  FileCheck2,
  FilePlus2,
  FileText,
  FolderOpen,
  GitCompareArrows,
  Globe,
  History,
  Library,
  Plus,
  Settings,
  ShieldCheck,
  Sparkles,
  Star,
  Trash2,
  Upload,
  X,
} from "lucide-react";
import { api } from "./api";
import { ConfirmModal } from "./ConfirmModal";
import { GeminiWizard } from "./GeminiWizard";
import { KbView } from "./KbView";
import { PublishView } from "./PublishView";
import { SettingsView } from "./SettingsView";
import { diffReviews, type ReviewDiffSummary } from "./reviewDiff";
import { suggestRelevantKbIds } from "./kbRank";
import { dictionaries, fmt, resolveLocale, type Locale } from "./i18n";
import type {
  AppSettings,
  ContextPack,
  ExtractionStatus,
  KbItem,
  LocalEnvStatus,
  ProjectDetails,
  ProjectSummary,
  SourceFile,
  ToastKind,
} from "./types";

type TabKey = "files" | "gemini" | "reviews" | "publish";
type PresetKey =
  | "adversarial_review"
  | "refinement"
  | "data_check"
  | "executive_summary"
  | "critical_questions"
  | "ablation"
  | "custom";

type RoleKey =
  | "general"
  | "safety_engineer"
  | "journal_referee"
  | "statistical_auditor"
  | "concise_editor";

const PRESET_KEYS: PresetKey[] = [
  "adversarial_review",
  "refinement",
  "data_check",
  "executive_summary",
  "critical_questions",
  "ablation",
  "custom",
];

const ROLE_KEYS: RoleKey[] = [
  "general",
  "safety_engineer",
  "journal_referee",
  "statistical_auditor",
  "concise_editor",
];

const DEFAULT_SETTINGS: AppSettings = {
  wizard_completed: false,
  gemini_verified: false,
  preferred_mode: "clipboard",
  verified_at: null,
  last_project_id: null,
  language: null,
  default_author: "",
  default_affiliation: "",
  default_orcid: "",
  default_kb_query: "",
};

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

export default function App() {
  const [workspaceRoot, setWorkspaceRoot] = useState<string>("");
  const [settings, setSettings] = useState<AppSettings>(DEFAULT_SETTINGS);
  const [envStatus, setEnvStatus] = useState<LocalEnvStatus | null>(null);
  const [showWizard, setShowWizard] = useState(false);

  const locale: Locale = useMemo(
    () => resolveLocale(settings.language, envStatus?.os_locale),
    [settings.language, envStatus?.os_locale]
  );
  const t = dictionaries[locale];
  const numberLocale = locale === "it" ? "it-IT" : "en-US";

  const [projects, setProjects] = useState<ProjectSummary[]>([]);
  const [activeProject, setActiveProject] = useState<ProjectDetails | null>(null);
  const [activeTab, setActiveTab] = useState<TabKey>("files");
  const [showKbView, setShowKbView] = useState(false);
  const [showSettingsView, setShowSettingsView] = useState(false);
  const [kbItems, setKbItems] = useState<KbItem[]>([]);
  const [selectedKbIds, setSelectedKbIds] = useState<string[]>([]);

  const [showNewModal, setShowNewModal] = useState(false);
  const [newName, setNewName] = useState("");
  const [newDesc, setNewDesc] = useState("");

  const [selectedFileIds, setSelectedFileIds] = useState<string[]>([]);
  const [previewFile, setPreviewFile] = useState<SourceFile | null>(null);
  const [previewText, setPreviewText] = useState<string>("");

  const [selectedPresetId, setSelectedPresetId] =
    useState<PresetKey>("adversarial_review");
  const [selectedRole, setSelectedRole] = useState<RoleKey>("general");
  const [customPromptOverride, setCustomPromptOverride] = useState<string | null>(
    null
  );
  const [reviewDiff, setReviewDiff] = useState<ReviewDiffSummary | null>(null);
  const [showPromptEditor, setShowPromptEditor] = useState(false);
  const [includeLatestDraft, setIncludeLatestDraft] = useState<boolean>(true);
  const [contextPack, setContextPack] = useState<ContextPack | null>(null);
  const [copiedPart, setCopiedPart] = useState<number | null>(null);

  const [reviewTitle, setReviewTitle] = useState("");
  const [reviewPaste, setReviewPaste] = useState("");
  const [markAsLatest, setMarkAsLatest] = useState(true);

  const [activeReviewId, setActiveReviewId] = useState<string | null>(null);
  const [activeReviewText, setActiveReviewText] = useState<string>("");

  const [isDragging, setIsDragging] = useState(false);
  const [confirmState, setConfirmState] = useState<{
    title: string;
    message: string;
    onConfirm: () => Promise<void>;
    withBackup?: boolean;
  } | null>(null);
  const [toast, setToast] = useState<{ msg: string; kind: ToastKind } | null>(null);
  const toastTimerRef = useRef<number | null>(null);
  const [busy, setBusy] = useState(false);

  const activeProjectRef = useRef<ProjectDetails | null>(null);
  activeProjectRef.current = activeProject;

  const tRef = useRef(t);
  tRef.current = t;

  const activePreset = t.presets[selectedPresetId];
  const rolePrefix =
    selectedRole === "general"
      ? ""
      : `Role: ${t.gemini.roles[selectedRole]}.\n\n`;
  const promptText = customPromptOverride ?? `${rolePrefix}${activePreset.prompt}`;

  useEffect(() => {
    document.documentElement.lang = locale;
  }, [locale]);

  const notify = (msg: string, kind: ToastKind = "info") => {
    if (toastTimerRef.current) window.clearTimeout(toastTimerRef.current);
    setToast({ msg, kind });
    const ms = kind === "error" ? 6000 : 3800;
    toastTimerRef.current = window.setTimeout(() => setToast(null), ms);
  };

  const persistSettings = async (next: AppSettings) => {
    const saved = await api.saveSettings(next);
    setSettings(saved);
  };

  const handleLanguageChange = async (lang: Locale) => {
    try {
      await persistSettings({ ...settings, language: lang });
    } catch (e) {
      notify(fmt(t.errors.save, { error: String(e) }), "error");
    }
  };

  const refreshProjects = async (keepId?: string) => {
    const list = await api.listProjects();
    setProjects(list);
    if (keepId && list.some((p) => p.id === keepId)) {
      const details = await api.getProject(keepId);
      setActiveProject(details);
      return;
    }
    if (list.length === 0) {
      setActiveProject(null);
    }
  };

  const importPathsIntoActive = async (paths: string[]) => {
    const current = activeProjectRef.current;
    const dict = tRef.current;
    if (!current || paths.length === 0) return;
    setBusy(true);
    try {
      const report = await api.importFiles(current.meta.id, paths);
      const details = await api.getProject(current.meta.id);
      setActiveProject(details);
      if (report.imported.length > 0) {
        setSelectedFileIds((prev) => [
          ...new Set([...prev, ...report.imported.map((f) => f.id)]),
        ]);
      }
      await refreshProjects(current.meta.id);
      setActiveTab("files");

      if (report.imported.length > 0 && report.duplicates.length === 0) {
        notify(
          fmt(dict.files.importedSuccess, { count: report.imported.length }),
          "success"
        );
      } else if (report.imported.length > 0 && report.duplicates.length > 0) {
        notify(
          fmt(dict.files.importedWithDupes, {
            imported: report.imported.length,
            duplicates: report.duplicates.length,
          }),
          "warning"
        );
      } else if (report.duplicates.length > 0) {
        notify(
          fmt(dict.files.onlyDupes, { names: report.duplicates.join(", ") }),
          "warning"
        );
      }
      if (report.errors.length > 0) {
        notify(fmt(dict.errors.import, { error: report.errors[0] }), "error");
      }
    } catch (e) {
      notify(fmt(dict.errors.import, { error: String(e) }), "error");
    } finally {
      setBusy(false);
    }
  };

  const refreshKb = async () => {
    const items = await api.listKbItems();
    setKbItems(items);
    setSelectedKbIds((prev) => prev.filter((id) => items.some((i) => i.id === id)));
  };

  useEffect(() => {
    (async () => {
      try {
        const [root, loadedSettings, env, list, kb] = await Promise.all([
          api.getWorkspaceRoot(),
          api.loadSettings(),
          api.detectLocalEnv(),
          api.listProjects(),
          api.listKbItems(),
        ]);
        setWorkspaceRoot(root);
        setSettings(loadedSettings);
        setEnvStatus(env);
        setProjects(list);
        setKbItems(kb);

        if (list.length > 0) {
          const targetId =
            loadedSettings.last_project_id &&
            list.some((p) => p.id === loadedSettings.last_project_id)
              ? loadedSettings.last_project_id
              : list[0].id;
          const details = await api.getProject(targetId);
          setActiveProject(details);
          setSelectedFileIds(details.meta.files.map((f) => f.id));
        }
      } catch (e) {
        notify(fmt(tRef.current.errors.init, { error: String(e) }), "error");
      }
    })();
  }, []);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    getCurrentWebview()
      .onDragDropEvent((event) => {
        if (event.payload.type === "over" || event.payload.type === "enter") {
          setIsDragging(true);
        } else if (event.payload.type === "leave") {
          setIsDragging(false);
        } else if (event.payload.type === "drop") {
          setIsDragging(false);
          if (!activeProjectRef.current) {
            notify(tRef.current.drag.noProjectWarning, "warning");
            return;
          }
          if (event.payload.paths.length > 0) {
            importPathsIntoActive(event.payload.paths);
          }
        }
      })
      .then((fn) => {
        unlisten = fn;
      })
      .catch((err) => {
        console.warn("Drag-and-drop listener unavailable:", err);
      });
    return () => {
      if (unlisten) unlisten();
    };
  }, []);

  const selectProject = async (id: string) => {
    try {
      const details = await api.getProject(id);
      setShowKbView(false);
      setShowSettingsView(false);
      setActiveProject(details);
      setSelectedFileIds(details.meta.files.map((f) => f.id));
      setPreviewFile(null);
      setPreviewText("");
      setActiveReviewId(null);
      setActiveReviewText("");
      setContextPack(null);
      setCopiedPart(null);
      await persistSettings({ ...settings, last_project_id: id });
    } catch (e) {
      notify(fmt(t.errors.openProject, { error: String(e) }), "error");
    }
  };

  const handleCreateProject = async () => {
    if (!newName.trim()) {
      notify(t.newProject.nameRequired, "warning");
      return;
    }
    setBusy(true);
    try {
      const details = await api.createProject(newName, newDesc);
      setNewName("");
      setNewDesc("");
      setShowNewModal(false);
      setActiveProject(details);
      setSelectedFileIds([]);
      setPreviewFile(null);
      setPreviewText("");
      setActiveTab("files");
      await persistSettings({ ...settings, last_project_id: details.meta.id });
      await refreshProjects(details.meta.id);
      notify(t.newProject.createdToast, "success");
    } catch (e) {
      notify(fmt(t.errors.generic, { error: String(e) }), "error");
    } finally {
      setBusy(false);
    }
  };

  const handleDeleteProject = () => {
    if (!activeProject) return;
    const projectToDelete = activeProject;
    setConfirmState({
      title: t.app.deleteProjectTooltip,
      message: fmt(t.newProject.confirmDelete, { name: projectToDelete.meta.name }),
      withBackup: true,
      onConfirm: async () => {
        setConfirmState(null);
        try {
          await api.deleteProject(projectToDelete.meta.id);
          setActiveProject(null);
          setSelectedFileIds([]);
          setPreviewFile(null);
          setPreviewText("");
          await refreshProjects();
          notify(t.newProject.deletedToast, "success");
        } catch (e) {
          notify(fmt(t.errors.delete, { error: String(e) }), "error");
        }
      },
    });
  };

  const handleImportFiles = async () => {
    if (!activeProject) return;
    try {
      const picked = await open({
        multiple: true,
        directory: false,
        title: t.files.dialogTitle,
        filters: [
          {
            name: t.files.dialogFilterDocs,
            extensions: [
              "pdf",
              "doc",
              "docx",
              "xls",
              "xlsx",
              "xlsm",
              "ods",
              "csv",
              "tsv",
              "txt",
              "md",
              "rtf",
              "json",
            ],
          },
          { name: t.files.dialogFilterAll, extensions: ["*"] },
        ],
      });
      if (!picked) return;
      const paths = Array.isArray(picked) ? picked : [picked];
      await importPathsIntoActive(paths);
    } catch (e) {
      notify(fmt(t.errors.import, { error: String(e) }), "error");
    }
  };

  const handlePreviewFile = async (file: SourceFile) => {
    if (!activeProject) return;
    setPreviewFile(file);
    try {
      const text = await api.readFilePreview(activeProject.meta.id, file.id);
      setPreviewText(text);
    } catch (e) {
      setPreviewText(fmt(t.files.previewError, { error: String(e) }));
    }
  };

  const handleOpenOriginal = async (file: SourceFile) => {
    if (!activeProject) return;
    try {
      const originalPath = await api.getOriginalFilePath(activeProject.meta.id, file.id);
      await openPath(originalPath);
    } catch (e) {
      notify(fmt(t.errors.openFile, { error: String(e) }), "error");
    }
  };

  const handleRemoveFile = (file: SourceFile) => {
    if (!activeProject) return;
    const projectId = activeProject.meta.id;
    setConfirmState({
      title: t.files.removeTitle,
      message: fmt(t.files.confirmRemove, { name: file.display_name }),
      onConfirm: async () => {
        setConfirmState(null);
        try {
          const details = await api.removeFile(projectId, file.id);
          setActiveProject(details);
          setSelectedFileIds((prev) => prev.filter((id) => id !== file.id));
          if (previewFile?.id === file.id) {
            setPreviewFile(null);
            setPreviewText("");
          }
          await refreshProjects(projectId);
          notify(t.files.removedToast, "info");
        } catch (e) {
          notify(fmt(t.errors.remove, { error: String(e) }), "error");
        }
      },
    });
  };

  const hasLatestDraft = useMemo(
    () => activeProject?.meta.reviews.some((r) => r.is_latest_draft) ?? false,
    [activeProject]
  );

  const hasSelectedDocs =
    activeProject !== null &&
    activeProject.meta.files.length > 0 &&
    selectedFileIds.length > 0;

  useEffect(() => {
    if (!activeProject || activeTab !== "gemini" || !hasSelectedDocs) {
      setContextPack(null);
      return;
    }
    api
      .buildContextPack({
        projectId: activeProject.meta.id,
        fileIds: selectedFileIds,
        kbItemIds: selectedKbIds,
        promptTitle: activePreset.label,
        promptBody: promptText,
        includeLatestDraft: includeLatestDraft && hasLatestDraft,
      })
      .then(setContextPack)
      .catch(() => setContextPack(null));
  }, [
    activeProject,
    activeTab,
    selectedFileIds,
    selectedKbIds,
    activePreset.label,
    promptText,
    includeLatestDraft,
    hasLatestDraft,
    hasSelectedDocs,
  ]);

  const localizedSizeLabel = (pack: ContextPack) => {
    if (pack.estimated_tokens <= 12_000) return t.gemini.sizeSmall;
    if (pack.estimated_tokens <= 30_000) return t.gemini.sizeMedium;
    return fmt(t.gemini.sizeLarge, { parts: pack.suggested_parts });
  };

  const statusBadge = (status: ExtractionStatus) => {
    const label = t.files.status[status];
    const cls =
      status === "ok"
        ? "badge-ok"
        : status === "failed"
        ? "badge-failed"
        : "badge-manual";
    return <span className={`badge ${cls}`}>{label}</span>;
  };

  const handlePresetChange = (presetId: PresetKey) => {
    setSelectedPresetId(presetId);
    setCustomPromptOverride(null);
    if (presetId === "custom") setShowPromptEditor(true);
    setCopiedPart(null);
  };

  const handleCopyForGemini = async () => {
    if (!activeProject || !hasSelectedDocs) return;
    try {
      const pack = await api.buildContextPack({
        projectId: activeProject.meta.id,
        fileIds: selectedFileIds,
        kbItemIds: selectedKbIds,
        promptTitle: activePreset.label,
        promptBody: promptText,
        includeLatestDraft: includeLatestDraft && hasLatestDraft,
      });
      await writeText(pack.content);
      setContextPack(pack);
      setCopiedPart(null);
      notify(fmt(t.gemini.copiedAllToast, { count: pack.file_count }), "success");
    } catch (e) {
      notify(fmt(t.errors.copy, { error: String(e) }), "error");
    }
  };

  const handleCopyChunk = async (partNumber: number) => {
    const chunk = contextPack?.parts.find((p) => p.part_number === partNumber);
    if (!chunk) return;
    try {
      await writeText(chunk.content);
      setCopiedPart(partNumber);
      notify(
        fmt(t.gemini.copiedPartToast, {
          part: chunk.part_number,
          total: chunk.total_parts,
        }),
        "success"
      );
    } catch (e) {
      notify(fmt(t.errors.copy, { error: String(e) }), "error");
    }
  };

  const handleExportPack = async () => {
    if (!activeProject || !hasSelectedDocs) return;
    try {
      const res = await api.exportContextPack({
        projectId: activeProject.meta.id,
        fileIds: selectedFileIds,
        kbItemIds: selectedKbIds,
        promptTitle: activePreset.label,
        promptBody: promptText,
        includeLatestDraft: includeLatestDraft && hasLatestDraft,
      });
      await revealItemInDir(res.path);
      notify(t.gemini.exportedToast, "success");
    } catch (e) {
      notify(fmt(t.errors.export, { error: String(e) }), "error");
    }
  };

  const handleOpenGemini = async () => {
    try {
      await openUrl("https://gemini.google.com/app");
    } catch (e) {
      notify(fmt(t.errors.openGemini, { error: String(e) }), "error");
    }
  };

  const handleBackupProjectZip = async () => {
    if (!activeProject) return;
    try {
      const zipPath = await api.exportProjectZip(activeProject.meta.id);
      await revealItemInDir(zipPath);
      notify(t.app.backupCreatedToast, "success");
    } catch (e) {
      notify(fmt(t.errors.export, { error: String(e) }), "error");
    }
  };

  const handleSuggestKb = () => {
    if (!activeProject || kbItems.length === 0) return;
    const query = `${activeProject.meta.name} ${activeProject.meta.description} ${activeProject.meta.files.map((f) => f.display_name).join(" ")}`;
    const suggested = suggestRelevantKbIds(query, kbItems, 5);
    if (suggested.length === 0) {
      notify(t.gemini.suggestKbNone, "info");
      return;
    }
    setSelectedKbIds(suggested);
    notify(fmt(t.gemini.suggestKbToast, { count: suggested.length }), "success");
  };

  const handleCompareWithPrevious = async (reviewId: string) => {
    if (!activeProject) return;
    const idx = activeProject.meta.reviews.findIndex((r) => r.id === reviewId);
    if (idx < 0 || idx + 1 >= activeProject.meta.reviews.length) return;
    try {
      const newer = await api.readReview(activeProject.meta.id, reviewId);
      const older = await api.readReview(
        activeProject.meta.id,
        activeProject.meta.reviews[idx + 1].id
      );
      setActiveReviewId(reviewId);
      setActiveReviewText(newer);
      setReviewDiff(diffReviews(older, newer));
    } catch (e) {
      notify(fmt(t.errors.generic, { error: String(e) }), "error");
    }
  };

  const handleOpenFolder = async (path: string) => {
    try {
      await openPath(path);
    } catch (e) {
      notify(fmt(t.errors.openFolder, { error: String(e) }), "error");
    }
  };

  const handleSaveReview = async () => {
    if (!activeProject) return;
    if (!reviewPaste.trim()) {
      notify(t.gemini.pasteRequiredWarning, "warning");
      return;
    }
    setBusy(true);
    try {
      const details = await api.saveReview({
        projectId: activeProject.meta.id,
        title: reviewTitle,
        presetId: selectedPresetId,
        presetLabel: activePreset.label,
        promptUsed: promptText,
        fileIds: selectedFileIds,
        content: reviewPaste,
        markAsLatest,
      });
      setActiveProject(details);
      setReviewTitle("");
      setReviewPaste("");
      await refreshProjects(activeProject.meta.id);
      if (details.meta.reviews.length > 0) {
        const latest = details.meta.reviews[0];
        setActiveReviewId(latest.id);
        const txt = await api.readReview(details.meta.id, latest.id);
        setActiveReviewText(txt);
      }
      setActiveTab("reviews");
      notify(t.reviews.savedToast, "success");
    } catch (e) {
      notify(fmt(t.errors.save, { error: String(e) }), "error");
    } finally {
      setBusy(false);
    }
  };

  const handleOpenReview = async (reviewId: string) => {
    if (!activeProject) return;
    setActiveReviewId(reviewId);
    try {
      const txt = await api.readReview(activeProject.meta.id, reviewId);
      setActiveReviewText(txt);
    } catch (e) {
      setActiveReviewText(fmt(t.errors.generic, { error: String(e) }));
    }
  };

  const handleSetLatestDraft = async (reviewId: string) => {
    if (!activeProject) return;
    try {
      const details = await api.setLatestDraft(activeProject.meta.id, reviewId);
      setActiveProject(details);
      notify(t.reviews.draftUpdatedToast, "success");
    } catch (e) {
      notify(fmt(t.errors.generic, { error: String(e) }), "error");
    }
  };

  const handleDeleteReview = (reviewId: string) => {
    if (!activeProject) return;
    const projectId = activeProject.meta.id;
    setConfirmState({
      title: t.reviews.confirmDelete,
      message: t.reviews.confirmDelete,
      onConfirm: async () => {
        setConfirmState(null);
        try {
          const details = await api.deleteReview(projectId, reviewId);
          setActiveProject(details);
          if (activeReviewId === reviewId) {
            setActiveReviewId(null);
            setActiveReviewText("");
            setReviewDiff(null);
          }
          await refreshProjects(projectId);
          notify(t.reviews.deletedToast, "info");
        } catch (e) {
          notify(fmt(t.errors.generic, { error: String(e) }), "error");
        }
      },
    });
  };

  const toggleFileSelection = (id: string) => {
    setSelectedFileIds((prev) =>
      prev.includes(id) ? prev.filter((item) => item !== id) : [...prev, id]
    );
  };

  const allSelected =
    activeProject !== null &&
    activeProject.meta.files.length > 0 &&
    selectedFileIds.length === activeProject.meta.files.length;

  return (
    <div className="app-shell">
      {isDragging && (
        <div className="drop-overlay">
          <div className="drop-overlay-card">
            <Upload size={34} color="var(--primary)" />
            <strong>{t.drag.title}</strong>
            <div style={{ fontSize: 13, color: "var(--text-muted)", marginTop: 4 }}>
              {t.drag.subtitle}
            </div>
          </div>
        </div>
      )}

      {/* Sidebar */}
      <aside className="sidebar">
        <div className="sidebar-header">
          <div className="brand">
            <div className="brand-icon">
              <BookOpen size={18} />
            </div>
            <div>
              <h1>{t.app.name}</h1>
              <p>{t.app.tagline}</p>
            </div>
          </div>
          <button
            className="btn btn-primary btn-full"
            onClick={() => setShowNewModal(true)}
          >
            <Plus size={16} /> {t.app.newResearch}
          </button>
        </div>

        <div className="sidebar-list">
          {projects.length === 0 ? (
            <div style={{ padding: 12, fontSize: 13, color: "var(--text-muted)" }}>
              {t.app.noResearchYet}
            </div>
          ) : (
            projects.map((p) => (
              <button
                key={p.id}
                className={`project-item ${
                  activeProject?.meta.id === p.id ? "active" : ""
                }`}
                onClick={() => selectProject(p.id)}
              >
                <div className="project-item-title">{p.name}</div>
                <div className="project-item-meta">
                  <span>{p.file_count} file</span>
                  <span>{p.review_count} review</span>
                </div>
              </button>
            ))
          )}
        </div>

        <div className="sidebar-footer">
          <div className="lang-row">
            <span className="lang-label">
              <Globe size={13} /> {t.app.languageLabel}
            </span>
            <div className="lang-switch">
              <button
                className={`lang-btn ${locale === "en" ? "active" : ""}`}
                onClick={() => handleLanguageChange("en")}
              >
                EN
              </button>
              <button
                className={`lang-btn ${locale === "it" ? "active" : ""}`}
                onClick={() => handleLanguageChange("it")}
              >
                IT
              </button>
            </div>
          </div>
          <button
            className={`btn btn-sm btn-full ${showKbView ? "btn-primary" : ""}`}
            onClick={() => {
              setShowSettingsView(false);
              setShowKbView(true);
            }}
          >
            <Library size={14} /> {t.kb.navLabel} ({kbItems.length})
          </button>
          <button
            className={`btn btn-sm btn-full ${showSettingsView ? "btn-primary" : ""}`}
            onClick={() => {
              setShowKbView(false);
              setShowSettingsView(true);
            }}
          >
            <Settings size={14} /> {t.settings.navLabel}
          </button>
          <button
            className="btn btn-sm btn-full"
            onClick={() => setShowWizard(true)}
          >
            <Sparkles size={14} />{" "}
            {settings.gemini_verified
              ? t.app.geminiConnected
              : t.app.connectGemini}
          </button>
          <button
            className="btn btn-sm btn-full"
            onClick={() => workspaceRoot && handleOpenFolder(workspaceRoot)}
            disabled={!workspaceRoot}
          >
            <FolderOpen size={14} /> {t.app.openArchive}
          </button>
        </div>
      </aside>

      {/* Main area */}
      <main className="main">
        {showSettingsView ? (
          <SettingsView
            settings={settings}
            t={t}
            onSave={persistSettings}
            onOpenWizard={() => setShowWizard(true)}
            notify={notify}
          />
        ) : showKbView ? (
          <KbView
            items={kbItems}
            defaultQuery={settings.default_kb_query}
            t={t}
            onRefresh={refreshKb}
            notify={notify}
          />
        ) : !activeProject ? (
          <div className="empty-state">
            <BookOpen size={44} strokeWidth={1.5} />
            <h2>{t.empty.title}</h2>
            <p>{t.empty.description}</p>
            <div className="action-bar">
              <button
                className="btn btn-primary"
                onClick={() => setShowNewModal(true)}
              >
                <Plus size={16} /> {t.empty.createCta}
              </button>
              <button className="btn" onClick={() => setShowWizard(true)}>
                <Sparkles size={16} /> {t.empty.connectCta}
              </button>
            </div>
          </div>
        ) : (
          <>
            <header className="topbar">
              <div className="topbar-row">
                <div>
                  <h2>{activeProject.meta.name}</h2>
                  {activeProject.meta.description && (
                    <p className="topbar-desc">{activeProject.meta.description}</p>
                  )}
                </div>
                <div className="topbar-actions">
                  <button
                    className={`status-pill ${
                      settings.gemini_verified ? "connected" : ""
                    }`}
                    onClick={() => setShowWizard(true)}
                    title={
                      settings.gemini_verified
                        ? t.app.geminiReadyPill
                        : t.app.connectGeminiPill
                    }
                    aria-label={
                      settings.gemini_verified
                        ? t.app.geminiReadyPill
                        : t.app.connectGeminiPill
                    }
                  >
                    {settings.gemini_verified ? (
                      <CheckCircle2 size={14} />
                    ) : (
                      <Sparkles size={14} />
                    )}
                    {settings.gemini_verified
                      ? t.app.geminiReadyPill
                      : t.app.connectGeminiPill}
                  </button>
                  <button
                    className="icon-btn"
                    onClick={handleBackupProjectZip}
                    title={t.app.backupZipTooltip}
                    aria-label={t.app.backupZipTooltip}
                  >
                    <Archive size={16} />
                  </button>
                  <button
                    className="icon-btn"
                    onClick={() => handleOpenFolder(activeProject.path)}
                    title={t.app.openFolder}
                    aria-label={t.app.openFolder}
                  >
                    <FolderOpen size={16} />
                  </button>
                  <button
                    className="icon-btn icon-btn-danger"
                    onClick={handleDeleteProject}
                    title={t.app.deleteProjectTooltip}
                    aria-label={t.app.deleteProjectTooltip}
                  >
                    <Trash2 size={16} />
                  </button>
                </div>
              </div>

              <div className="tabs">
                <button
                  className={`tab-btn ${activeTab === "files" ? "active" : ""}`}
                  onClick={() => setActiveTab("files")}
                >
                  <FileText size={15} /> {t.tabs.documents}
                  <span className="tab-count">{activeProject.meta.files.length}</span>
                </button>
                <button
                  className={`tab-btn ${activeTab === "gemini" ? "active" : ""}`}
                  onClick={() => setActiveTab("gemini")}
                >
                  <Sparkles size={15} /> {t.tabs.gemini}
                </button>
                <button
                  className={`tab-btn ${activeTab === "reviews" ? "active" : ""}`}
                  onClick={() => setActiveTab("reviews")}
                >
                  <History size={15} /> {t.tabs.reviews}
                  <span className="tab-count">
                    {activeProject.meta.reviews.length}
                  </span>
                </button>
                <button
                  className={`tab-btn ${activeTab === "publish" ? "active" : ""}`}
                  onClick={() => setActiveTab("publish")}
                >
                  <FileCheck2 size={15} /> {t.tabs.publish}
                </button>
              </div>
            </header>

            <section className="content">
              {activeTab === "files" && (
                <>
                  <div className="banner banner-info">
                    <ShieldCheck size={17} />
                    <span>
                      <strong>{t.files.bannerTitle}</strong> {t.files.bannerBody}
                    </span>
                  </div>

                  <div className="section-header">
                    <h3>
                      {fmt(t.files.heading, {
                        count: activeProject.meta.files.length,
                      })}
                    </h3>
                    <div className="action-bar">
                      {activeProject.meta.files.length > 0 && (
                        <>
                          <button
                            className="btn btn-sm"
                            onClick={() =>
                              setSelectedFileIds(
                                allSelected
                                  ? []
                                  : activeProject.meta.files.map((f) => f.id)
                              )
                            }
                          >
                            {allSelected ? t.files.deselectAll : t.files.selectAll}
                          </button>
                          <button
                            className="btn btn-sm btn-success"
                            onClick={() => setActiveTab("gemini")}
                            disabled={selectedFileIds.length === 0}
                          >
                            <Sparkles size={14} />{" "}
                            {fmt(t.files.goToGemini, {
                              count: selectedFileIds.length,
                            })}
                          </button>
                        </>
                      )}
                      <button
                        className="btn btn-primary btn-sm"
                        onClick={handleImportFiles}
                        disabled={busy}
                        style={{
                          display:
                            activeProject.meta.files.length === 0 ? "none" : "inline-flex",
                        }}
                      >
                        <FilePlus2 size={15} /> {t.files.importBtn}
                      </button>
                    </div>
                  </div>

                  {activeProject.meta.files.length === 0 ? (
                    <div className="dropzone-empty">
                      <Upload size={34} color="var(--primary)" />
                      <h3 style={{ margin: "10px 0 6px" }}>
                        {t.files.dropzoneTitle}
                      </h3>
                      <p
                        style={{
                          margin: "0 0 16px",
                          color: "var(--text-muted)",
                          fontSize: 13.5,
                        }}
                      >
                        {t.files.dropzoneDescPrefix} (<code>.xls</code>,{" "}
                        <code>.xlsx</code>), {t.files.dropzoneDescMid} (
                        <code>.doc</code>, <code>.docx</code>),{" "}
                        {t.files.dropzoneDescEnd}
                      </p>
                      <button
                        className="btn btn-primary"
                        onClick={handleImportFiles}
                      >
                        <FilePlus2 size={16} /> {t.files.pickFromComputer}
                      </button>
                    </div>
                  ) : (
                    <div className="split-grid">
                      <div className="file-list">
                        {activeProject.meta.files.map((file) => {
                          const checked = selectedFileIds.includes(file.id);
                          return (
                            <div
                              key={file.id}
                              className={`file-row ${checked ? "selected" : ""}`}
                            >
                              <input
                                type="checkbox"
                                checked={checked}
                                onChange={() => toggleFileSelection(file.id)}
                                style={{ marginTop: 4, width: 16, height: 16 }}
                                aria-label={file.display_name}
                              />
                              <div className="file-row-body">
                                <div className="file-name">{file.display_name}</div>
                                <div className="file-meta">
                                  <span className="badge badge-format">
                                    {file.format}
                                  </span>
                                  {statusBadge(file.status)}
                                  <span>{formatBytes(file.size_bytes)}</span>
                                  {file.word_count > 0 && (
                                    <span>
                                      {fmt(t.files.wordsCount, {
                                        count: file.word_count.toLocaleString(
                                          numberLocale
                                        ),
                                      })}
                                    </span>
                                  )}
                                </div>
                                {file.note && (
                                  <div className="file-note">{file.note}</div>
                                )}
                                <div className="file-actions">
                                  <button
                                    className="icon-btn"
                                    onClick={() => handlePreviewFile(file)}
                                    title={t.files.previewBtn}
                                    aria-label={t.files.previewBtn}
                                  >
                                    <Eye size={15} />
                                  </button>
                                  <button
                                    className="icon-btn"
                                    onClick={() => handleOpenOriginal(file)}
                                    title={t.files.openCopyBtn}
                                    aria-label={t.files.openCopyBtn}
                                  >
                                    <ExternalLink size={15} />
                                  </button>
                                  <button
                                    className="icon-btn icon-btn-danger"
                                    onClick={() => handleRemoveFile(file)}
                                    title={t.files.removeTitle}
                                    aria-label={t.files.removeTitle}
                                  >
                                    <Trash2 size={15} />
                                  </button>
                                </div>
                              </div>
                            </div>
                          );
                        })}
                      </div>

                      <div className="card">
                        <div className="section-header">
                          <h3>
                            {previewFile
                              ? previewFile.display_name
                              : t.files.previewHeading}
                          </h3>
                        </div>
                        {previewFile ? (
                          <pre className="preview-box">{previewText}</pre>
                        ) : (
                          <p style={{ color: "var(--text-muted)", margin: 0 }}>
                            {t.files.previewPlaceholder}
                          </p>
                        )}
                      </div>
                    </div>
                  )}
                </>
              )}

              {activeTab === "gemini" && (
                <>
                  {!hasSelectedDocs ? (
                    <div className="dropzone-empty">
                      <FileText size={34} color="var(--text-muted)" />
                      <h3 style={{ margin: "10px 0 6px" }}>
                        {activeProject.meta.files.length === 0
                          ? t.gemini.noFilesTitle
                          : t.gemini.noSelectedTitle}
                      </h3>
                      <p
                        style={{
                          margin: "0 0 16px",
                          color: "var(--text-muted)",
                          fontSize: 13.5,
                        }}
                      >
                        {activeProject.meta.files.length === 0
                          ? t.gemini.noFilesDesc
                          : t.gemini.noSelectedDesc}
                      </p>
                      <div className="action-bar" style={{ justifyContent: "center" }}>
                        {activeProject.meta.files.length === 0 ? (
                          <button
                            className="btn btn-primary"
                            onClick={handleImportFiles}
                          >
                            <FilePlus2 size={16} /> {t.files.importBtn}
                          </button>
                        ) : (
                          <button
                            className="btn btn-primary"
                            onClick={() => setActiveTab("files")}
                          >
                            <FileText size={16} /> {t.gemini.selectDocsBtn}
                          </button>
                        )}
                      </div>
                    </div>
                  ) : (
                    <div className="gemini-grid">
                      <div className="card">
                        <div className="section-header">
                          <h3>{t.gemini.step1Title}</h3>
                          <span style={{ fontSize: 12.5, color: "var(--text-muted)" }}>
                            {fmt(t.gemini.filesSelected, {
                              selected: selectedFileIds.length,
                              total: activeProject.meta.files.length,
                            })}
                          </span>
                        </div>

                        <div className="field" style={{ marginBottom: 10 }}>
                          <label htmlFor="gemini-role">{t.gemini.roleLabel}</label>
                          <select
                            id="gemini-role"
                            className="input"
                            value={selectedRole}
                            onChange={(e) => {
                              setSelectedRole(e.target.value as RoleKey);
                              setCustomPromptOverride(null);
                            }}
                          >
                            {ROLE_KEYS.map((rk) => (
                              <option key={rk} value={rk}>
                                {t.gemini.roles[rk]}
                              </option>
                            ))}
                          </select>
                        </div>

                        <div className="preset-grid-2">
                          {PRESET_KEYS.map((key) => {
                            const preset = t.presets[key];
                            return (
                              <button
                                key={key}
                                className={`preset-card ${
                                  selectedPresetId === key ? "active" : ""
                                }`}
                                onClick={() => handlePresetChange(key)}
                              >
                                <div className="preset-title">{preset.label}</div>
                                <div className="preset-desc">{preset.shortDesc}</div>
                              </button>
                            );
                          })}
                        </div>

                        <button
                          className="disclosure-btn"
                          onClick={() => setShowPromptEditor((v) => !v)}
                        >
                          <span>
                            {showPromptEditor
                              ? t.gemini.customizeHide
                              : t.gemini.customizeShow}
                          </span>
                          {showPromptEditor ? (
                            <ChevronUp size={15} />
                          ) : (
                            <ChevronDown size={15} />
                          )}
                        </button>

                        {showPromptEditor && (
                          <div className="field" style={{ marginTop: 10 }}>
                            <textarea
                              className="textarea"
                              rows={7}
                              value={promptText}
                              onChange={(e) =>
                                setCustomPromptOverride(e.target.value)
                              }
                            />
                          </div>
                        )}

                        {hasLatestDraft && (
                          <div style={{ marginTop: 10 }}>
                            <label className="checkbox-inline">
                              <input
                                type="checkbox"
                                checked={includeLatestDraft}
                                onChange={(e) =>
                                  setIncludeLatestDraft(e.target.checked)
                                }
                              />
                              {t.gemini.includeDraft}
                            </label>
                          </div>
                        )}

                        {kbItems.length > 0 && (
                          <div
                            style={{
                              marginTop: 12,
                              paddingTop: 10,
                              borderTop: "1px solid var(--border)",
                            }}
                          >
                            <div
                              style={{
                                display: "flex",
                                justifyContent: "space-between",
                                fontSize: 12.5,
                                fontWeight: 600,
                                marginBottom: 6,
                              }}
                            >
                              <span>{t.kb.selectInGeminiTitle}</span>
                              <div className="action-bar" style={{ gap: 6 }}>
                                {selectedKbIds.length > 0 && (
                                  <span style={{ color: "var(--primary)" }}>
                                    {fmt(t.kb.selectInGeminiSelected, {
                                      count: selectedKbIds.length,
                                    })}
                                  </span>
                                )}
                                <button
                                  className="btn btn-sm"
                                  style={{ padding: "2px 8px", fontSize: 11.5 }}
                                  onClick={handleSuggestKb}
                                >
                                  {t.gemini.suggestKbBtn}
                                </button>
                              </div>
                            </div>
                            <div
                              style={{
                                display: "flex",
                                flexDirection: "column",
                                gap: 4,
                                maxHeight: 130,
                                overflowY: "auto",
                              }}
                            >
                              {kbItems.map((kbItem) => {
                                const checked = selectedKbIds.includes(kbItem.id);
                                return (
                                  <label key={kbItem.id} className="checkbox-inline">
                                    <input
                                      type="checkbox"
                                      checked={checked}
                                      onChange={() =>
                                        setSelectedKbIds((prev) =>
                                          prev.includes(kbItem.id)
                                            ? prev.filter((id) => id !== kbItem.id)
                                            : [...prev, kbItem.id]
                                        )
                                      }
                                    />
                                    <span
                                      style={{
                                        overflow: "hidden",
                                        textOverflow: "ellipsis",
                                        whiteSpace: "nowrap",
                                      }}
                                    >
                                      {kbItem.year ? `(${kbItem.year}) ` : ""}
                                      {kbItem.title}
                                    </span>
                                  </label>
                                );
                              })}
                            </div>
                          </div>
                        )}
                      </div>

                      <div className="stack">
                        <div className="card">
                          <div className="section-header">
                            <h3>{t.gemini.step2Title}</h3>
                          </div>

                          {contextPack && (
                            <>
                              <div className="stats-row">
                                <span>
                                  <strong>{localizedSizeLabel(contextPack)}</strong>
                                </span>
                                <span>
                                  {fmt(t.gemini.wordsLabel, {
                                    count: contextPack.word_count.toLocaleString(
                                      numberLocale
                                    ),
                                  })}
                                </span>
                                <span>
                                  {fmt(t.gemini.tokensLabel, {
                                    count:
                                      contextPack.estimated_tokens.toLocaleString(
                                        numberLocale
                                      ),
                                  })}
                                </span>
                              </div>

                              {(() => {
                                const pct = Math.min(
                                  100,
                                  Math.round((contextPack.estimated_tokens / 30_000) * 100)
                                );
                                const barColor =
                                  contextPack.estimated_tokens > 30_000
                                    ? "var(--danger)"
                                    : contextPack.estimated_tokens > 18_000
                                    ? "var(--warning)"
                                    : "var(--success)";
                                const topFiles = activeProject.meta.files
                                  .filter((f) => selectedFileIds.includes(f.id) && f.estimated_tokens > 0)
                                  .sort((a, b) => b.estimated_tokens - a.estimated_tokens)
                                  .slice(0, 3);
                                return (
                                  <div style={{ marginBottom: 10 }}>
                                    <div
                                      style={{
                                        display: "flex",
                                        justifyContent: "space-between",
                                        fontSize: 11.5,
                                        color: "var(--text-muted)",
                                        marginBottom: 4,
                                      }}
                                    >
                                      <span>{fmt(t.gemini.budgetLabel, { pct })}</span>
                                    </div>
                                    <div
                                      style={{
                                        height: 6,
                                        background: "var(--surface-alt)",
                                        borderRadius: 999,
                                        overflow: "hidden",
                                      }}
                                    >
                                      <div
                                        style={{
                                          width: `${pct}%`,
                                          height: "100%",
                                          background: barColor,
                                          transition: "width 0.2s",
                                        }}
                                      />
                                    </div>
                                    {topFiles.length > 0 && (
                                      <div
                                        style={{
                                          marginTop: 5,
                                          fontSize: 11.5,
                                          color: "var(--text-muted)",
                                        }}
                                      >
                                        {t.gemini.budgetTopFiles}{" "}
                                        {topFiles
                                          .map(
                                            (f) =>
                                              `${f.display_name} (~${Math.round(
                                                f.estimated_tokens
                                              ).toLocaleString(numberLocale)})`
                                          )
                                          .join(" · ")}
                                      </div>
                                    )}
                                  </div>
                                );
                              })()}

                              {contextPack.skipped_files.length > 0 && (
                                <div className="banner banner-warning">
                                  <AlertTriangle size={16} />
                                  <span>
                                    {t.gemini.attachManually}{" "}
                                    <strong>
                                      {contextPack.skipped_files.join(", ")}
                                    </strong>
                                  </span>
                                </div>
                              )}
                            </>
                          )}

                          <div className="action-bar">
                            <button
                              className="btn btn-primary"
                              onClick={handleCopyForGemini}
                            >
                              <Copy size={15} /> {t.gemini.copyAllBtn}
                            </button>
                            <button className="btn" onClick={handleOpenGemini}>
                              <ExternalLink size={15} /> {t.gemini.openGeminiBtn}
                            </button>
                            <button className="btn" onClick={handleExportPack}>
                              <Download size={15} /> {t.gemini.exportMdBtn}
                            </button>
                          </div>

                          {contextPack && contextPack.parts.length > 1 && (
                            <div className="chunk-bar">
                              <span
                                style={{
                                  width: "100%",
                                  fontSize: 12,
                                  color: "var(--warning)",
                                  fontWeight: 600,
                                }}
                              >
                                {t.gemini.longTextWarning}
                              </span>
                              {contextPack.parts.map((part) => (
                                <button
                                  key={part.part_number}
                                  className={`btn btn-sm ${
                                    copiedPart === part.part_number
                                      ? "btn-success"
                                      : ""
                                  }`}
                                  onClick={() => handleCopyChunk(part.part_number)}
                                >
                                  {copiedPart === part.part_number ? (
                                    <Check size={13} />
                                  ) : (
                                    <Copy size={13} />
                                  )}
                                  {fmt(t.gemini.partBtn, {
                                    part: part.part_number,
                                    total: part.total_parts,
                                  })}
                                </button>
                              ))}
                            </div>
                          )}
                        </div>

                        <div className="card">
                          <div className="section-header">
                            <h3>{t.gemini.step3Title}</h3>
                          </div>

                          <div className="field">
                            <input
                              className="input"
                              aria-label={fmt(t.gemini.reviewTitlePlaceholder, {
                                preset: activePreset.label,
                              })}
                              placeholder={fmt(t.gemini.reviewTitlePlaceholder, {
                                preset: activePreset.label,
                              })}
                              value={reviewTitle}
                              onChange={(e) => setReviewTitle(e.target.value)}
                            />
                          </div>

                          <div className="field">
                            <textarea
                              className="textarea"
                              rows={6}
                              aria-label={t.gemini.reviewPastePlaceholder}
                              placeholder={t.gemini.reviewPastePlaceholder}
                              value={reviewPaste}
                              onChange={(e) => setReviewPaste(e.target.value)}
                            />
                          </div>

                          <div
                            style={{
                              display: "flex",
                              justifyContent: "space-between",
                              alignItems: "center",
                              flexWrap: "wrap",
                              gap: 8,
                            }}
                          >
                            <label className="checkbox-inline">
                              <input
                                type="checkbox"
                                checked={markAsLatest}
                                onChange={(e) => setMarkAsLatest(e.target.checked)}
                              />
                              {t.gemini.latestDraftLabel}
                            </label>
                            <button
                              className="btn btn-success btn-sm"
                              onClick={handleSaveReview}
                              disabled={busy}
                            >
                              <Check size={15} /> {t.gemini.saveReviewBtn}
                            </button>
                          </div>
                        </div>
                      </div>
                    </div>
                  )}
                </>
              )}

              {activeTab === "reviews" && (
                <>
                  {activeProject.meta.reviews.length === 0 ? (
                    <div className="dropzone-empty">
                      <History size={34} color="var(--text-muted)" />
                      <h3 style={{ margin: "10px 0 6px" }}>
                        {t.reviews.emptyTitle}
                      </h3>
                      <p
                        style={{
                          margin: "0 0 16px",
                          color: "var(--text-muted)",
                          fontSize: 13.5,
                        }}
                      >
                        {t.reviews.emptyDesc}
                      </p>
                      <button
                        className="btn btn-primary"
                        onClick={() => setActiveTab("gemini")}
                      >
                        {t.reviews.emptyCta}
                      </button>
                    </div>
                  ) : (
                    <div className="split-grid">
                      <div className="file-list">
                        {activeProject.meta.reviews.map((rev) => (
                          <div
                            key={rev.id}
                            className={`file-row ${
                              activeReviewId === rev.id ? "selected" : ""
                            }`}
                            style={{ cursor: "pointer" }}
                            onClick={() => handleOpenReview(rev.id)}
                          >
                            <div className="file-row-body">
                              <div className="file-name">
                                {rev.title}{" "}
                                {rev.is_latest_draft && (
                                  <span className="badge badge-ok">
                                    <Star size={10} /> {t.reviews.latestBadge}
                                  </span>
                                )}
                              </div>
                              <div className="file-meta">
                                <span className="badge badge-format">
                                  {rev.preset_label}
                                </span>
                                <span>{rev.created_at}</span>
                              </div>
                              <div
                                className="file-actions"
                                onClick={(e) => e.stopPropagation()}
                              >
                                {!rev.is_latest_draft && (
                                  <button
                                    className="icon-btn"
                                    onClick={() => handleSetLatestDraft(rev.id)}
                                    title={t.reviews.useAsDraftBtn}
                                    aria-label={t.reviews.useAsDraftBtn}
                                  >
                                    <Star size={14} />
                                  </button>
                                )}
                                {activeProject.meta.reviews.findIndex(
                                  (r) => r.id === rev.id
                                ) +
                                  1 <
                                  activeProject.meta.reviews.length && (
                                  <button
                                    className="icon-btn"
                                    onClick={() => handleCompareWithPrevious(rev.id)}
                                    title={t.reviews.compareBtn}
                                    aria-label={t.reviews.compareBtn}
                                  >
                                    <GitCompareArrows size={14} />
                                  </button>
                                )}
                                <button
                                  className="icon-btn icon-btn-danger"
                                  onClick={() => handleDeleteReview(rev.id)}
                                  title={t.app.close}
                                  aria-label={t.app.close}
                                >
                                  <Trash2 size={14} />
                                </button>
                              </div>
                            </div>
                          </div>
                        ))}
                      </div>

                      <div className="card">
                        <div className="section-header">
                          <h3>{t.reviews.contentHeading}</h3>
                          {activeReviewText && (
                            <button
                              className="btn btn-sm"
                              onClick={async () => {
                                await writeText(activeReviewText);
                                notify(t.reviews.copiedToast, "success");
                              }}
                            >
                              <Copy size={13} /> {t.reviews.copyBtn}
                            </button>
                          )}
                        </div>
                        {reviewDiff && (
                          <div className="banner banner-warning" style={{ flexDirection: "column", alignItems: "stretch", gap: 4 }}>
                            <strong>
                              {fmt(t.reviews.diffSummary, {
                                added: reviewDiff.linesAdded,
                                removed: reviewDiff.linesRemoved,
                              })}
                            </strong>
                            {reviewDiff.numbersRemoved.length > 0 && (
                              <span style={{ fontSize: 12 }}>
                                {t.reviews.diffNumsRemoved}{" "}
                                <strong>{reviewDiff.numbersRemoved.join(", ")}</strong>
                              </span>
                            )}
                            {reviewDiff.numbersAdded.length > 0 && (
                              <span style={{ fontSize: 12 }}>
                                {t.reviews.diffNumsAdded}{" "}
                                <strong>{reviewDiff.numbersAdded.join(", ")}</strong>
                              </span>
                            )}
                          </div>
                        )}
                        {activeReviewText ? (
                          <pre className="preview-box">{activeReviewText}</pre>
                        ) : (
                          <p style={{ color: "var(--text-muted)", margin: 0 }}>
                            {t.reviews.placeholder}
                          </p>
                        )}
                      </div>
                    </div>
                  )}
                </>
              )}
              {activeTab === "publish" && (
                <PublishView
                  project={activeProject}
                  selectedKbIds={selectedKbIds}
                  defaultAuthor={settings.default_author}
                  defaultAffiliation={settings.default_affiliation}
                  t={t}
                  notify={notify}
                />
              )}
            </section>
          </>
        )}
      </main>

      {showNewModal && (
        <div
          className="modal-backdrop"
          onClick={() => !busy && setShowNewModal(false)}
        >
          <div className="modal" onClick={(e) => e.stopPropagation()}>
            <h3>{t.newProject.title}</h3>
            <div className="field" style={{ marginTop: 12 }}>
              <label htmlFor="new-name">{t.newProject.nameLabel}</label>
              <input
                id="new-name"
                className="input"
                autoFocus
                placeholder={t.newProject.namePlaceholder}
                value={newName}
                onChange={(e) => setNewName(e.target.value)}
                onKeyDown={(e) => e.key === "Enter" && handleCreateProject()}
              />
            </div>
            <div className="field">
              <label htmlFor="new-desc">{t.newProject.descLabel}</label>
              <textarea
                id="new-desc"
                className="textarea"
                rows={3}
                placeholder={t.newProject.descPlaceholder}
                value={newDesc}
                onChange={(e) => setNewDesc(e.target.value)}
              />
            </div>
            <div className="modal-actions">
              <button
                className="btn"
                onClick={() => setShowNewModal(false)}
                disabled={busy}
              >
                {t.app.cancel}
              </button>
              <button
                className="btn btn-primary"
                onClick={handleCreateProject}
                disabled={busy}
              >
                {t.app.create}
              </button>
            </div>
          </div>
        </div>
      )}

      {showWizard && (
        <GeminiWizard
          settings={settings}
          env={envStatus}
          t={t}
          locale={locale}
          onSave={persistSettings}
          onClose={() => setShowWizard(false)}
          notify={notify}
        />
      )}

      {confirmState && (
        <ConfirmModal
          title={confirmState.title}
          message={confirmState.message}
          confirmLabel={t.app.deleteBtn}
          cancelLabel={t.app.cancel}
          backupLabel={confirmState.withBackup ? t.app.backupFirstBtn : undefined}
          onBackup={confirmState.withBackup ? handleBackupProjectZip : undefined}
          onConfirm={confirmState.onConfirm}
          onCancel={() => setConfirmState(null)}
        />
      )}

      {toast && (
        <div className={`toast toast-${toast.kind}`}>
          <span>{toast.msg}</span>
          <button
            className="toast-close"
            onClick={() => setToast(null)}
            aria-label={t.app.close}
          >
            <X size={15} />
          </button>
        </div>
      )}
    </div>
  );
}
