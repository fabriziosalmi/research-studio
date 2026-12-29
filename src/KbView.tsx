import { useMemo, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { openUrl } from "@tauri-apps/plugin-opener";
import {
  ExternalLink,
  Eye,
  FilePlus2,
  Globe,
  Library,
  Paperclip,
  Search,
  Trash2,
  X,
} from "lucide-react";
import { api } from "./api";
import { ConfirmModal } from "./ConfirmModal";
import { fmt } from "./i18n";
import type { TranslationDict } from "./i18n/en";
import type { KbImportReport, KbItem, OpenAlexCandidate, ToastKind } from "./types";

interface KbViewProps {
  items: KbItem[];
  defaultQuery: string;
  t: TranslationDict;
  onRefresh: () => Promise<void>;
  notify: (msg: string, kind?: ToastKind) => void;
}

export function KbView({
  items,
  defaultQuery,
  t,
  onRefresh,
  notify,
}: KbViewProps) {
  const [query, setQuery] = useState("");
  const [previewItem, setPreviewItem] = useState<KbItem | null>(null);
  const [previewText, setPreviewText] = useState("");
  const [busy, setBusy] = useState(false);

  const [showOnline, setShowOnline] = useState(false);
  const [oaQuery, setOaQuery] = useState(defaultQuery || "");
  const [oaSearching, setOaSearching] = useState(false);
  const [oaResults, setOaResults] = useState<OpenAlexCandidate[] | null>(null);
  const [oaSelected, setOaSelected] = useState<string[]>([]);
  const [pendingRemove, setPendingRemove] = useState<KbItem | null>(null);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return items;
    return items.filter((item) => {
      const hay = [
        item.title,
        item.authors.join(" "),
        item.venue ?? "",
        item.doi ?? "",
        item.abstract_text ?? "",
        item.year ? String(item.year) : "",
      ]
        .join(" ")
        .toLowerCase();
      return hay.includes(q);
    });
  }, [items, query]);

  const reportImport = (res: KbImportReport) => {
    if (res.added.length > 0 && res.duplicates.length === 0) {
      notify(fmt(t.kb.importedToast, { added: res.added.length }), "success");
    } else if (res.added.length > 0 && res.duplicates.length > 0) {
      notify(
        fmt(t.kb.importedWithDupesToast, {
          added: res.added.length,
          dupes: res.duplicates.length,
        }),
        "warning"
      );
    } else if (res.duplicates.length > 0) {
      notify(fmt(t.kb.onlyDupesToast, { dupes: res.duplicates.length }), "warning");
    }
    if (res.errors.length > 0) {
      notify(fmt(t.errors.import, { error: res.errors[0] }), "error");
    }
  };

  const handleImportBib = async () => {
    try {
      const picked = await open({
        multiple: false,
        directory: false,
        filters: [{ name: "Bibliography", extensions: ["bib", "bibtex", "ris", "csv"] }],
      });
      if (!picked || Array.isArray(picked)) return;
      setBusy(true);
      const res = await api.importKbBibliography(picked);
      await onRefresh();
      reportImport(res);
    } catch (e) {
      notify(fmt(t.errors.import, { error: String(e) }), "error");
    } finally {
      setBusy(false);
    }
  };

  const handleImportFiles = async () => {
    try {
      const picked = await open({
        multiple: true,
        directory: false,
        filters: [
          {
            name: t.files.dialogFilterDocs,
            extensions: ["pdf", "doc", "docx", "txt", "md", "rtf"],
          },
          { name: t.files.dialogFilterAll, extensions: ["*"] },
        ],
      });
      if (!picked) return;
      const paths = Array.isArray(picked) ? picked : [picked];
      if (paths.length === 0) return;
      setBusy(true);
      const res = await api.importKbFiles(paths);
      await onRefresh();
      reportImport(res);
    } catch (e) {
      notify(fmt(t.errors.import, { error: String(e) }), "error");
    } finally {
      setBusy(false);
    }
  };

  const handleAttachFile = async (item: KbItem) => {
    try {
      const picked = await open({
        multiple: false,
        directory: false,
        filters: [
          { name: "Documents", extensions: ["pdf", "doc", "docx", "txt", "md", "rtf"] },
        ],
      });
      if (!picked || Array.isArray(picked)) return;
      setBusy(true);
      await api.attachKbFile(item.id, picked);
      await onRefresh();
      notify(t.kb.attachedToast, "success");
    } catch (e) {
      notify(fmt(t.errors.import, { error: String(e) }), "error");
    } finally {
      setBusy(false);
    }
  };

  const handlePreview = async (item: KbItem) => {
    setPreviewItem(item);
    try {
      const text = await api.readKbItemContent(item.id);
      setPreviewText(text);
    } catch (e) {
      setPreviewText(fmt(t.files.previewError, { error: String(e) }));
    }
  };

  const handleRemove = (item: KbItem) => {
    setPendingRemove(item);
  };

  const confirmRemoveKb = async () => {
    if (!pendingRemove) return;
    const item = pendingRemove;
    setPendingRemove(null);
    try {
      await api.removeKbItem(item.id);
      if (previewItem?.id === item.id) {
        setPreviewItem(null);
        setPreviewText("");
      }
      await onRefresh();
      notify(t.kb.removedToast, "info");
    } catch (e) {
      notify(fmt(t.errors.remove, { error: String(e) }), "error");
    }
  };

  const handleSearchOpenAlex = async () => {
    if (!oaQuery.trim()) return;
    setOaSearching(true);
    setOaResults(null);
    setOaSelected([]);
    try {
      const results = await api.searchOpenAlex(oaQuery);
      setOaResults(results);
    } catch (e) {
      notify(fmt(t.errors.generic, { error: String(e) }), "error");
      setOaResults([]);
    } finally {
      setOaSearching(false);
    }
  };

  const handleAddSelectedOpenAlex = async () => {
    if (!oaResults || oaSelected.length === 0) return;
    const picked = oaResults.filter((r) => oaSelected.includes(r.openalex_id));
    setBusy(true);
    try {
      const res = await api.addOpenAlexCandidates(picked);
      await onRefresh();
      reportImport(res);
      setShowOnline(false);
      setOaResults(null);
      setOaSelected([]);
    } catch (e) {
      notify(fmt(t.errors.save, { error: String(e) }), "error");
    } finally {
      setBusy(false);
    }
  };

  return (
    <>
      <header className="topbar">
        <div className="topbar-row" style={{ marginBottom: 14 }}>
          <div>
            <h2>{t.kb.title}</h2>
            <p className="topbar-desc">{t.kb.subtitle}</p>
          </div>
          <div className="topbar-actions">
            <button
              className="btn btn-sm"
              onClick={handleImportBib}
              disabled={busy}
            >
              <Library size={15} /> {t.kb.importBibBtn}
            </button>
            <button
              className="btn btn-sm"
              onClick={handleImportFiles}
              disabled={busy}
            >
              <FilePlus2 size={15} /> {t.kb.importFilesBtn}
            </button>
            <button
              className="btn btn-primary btn-sm"
              onClick={() => setShowOnline(true)}
              disabled={busy}
            >
              <Globe size={15} /> {t.kb.searchOnlineBtn}
            </button>
          </div>
        </div>
      </header>

      <section className="content">
        {items.length > 0 && (
          <div className="field" style={{ maxWidth: 480, marginBottom: 14 }}>
            <div style={{ position: "relative" }}>
              <Search
                size={15}
                style={{
                  position: "absolute",
                  left: 10,
                  top: 10,
                  color: "var(--text-muted)",
                }}
              />
              <input
                className="input"
                style={{ paddingLeft: 32 }}
                aria-label={t.kb.searchPlaceholder}
                placeholder={t.kb.searchPlaceholder}
                value={query}
                onChange={(e) => setQuery(e.target.value)}
              />
            </div>
          </div>
        )}

        {items.length === 0 ? (
          <div className="dropzone-empty">
            <Library size={36} color="var(--primary)" />
            <h3 style={{ margin: "10px 0 6px" }}>{t.kb.emptyTitle}</h3>
            <p
              style={{
                margin: "0 auto 18px",
                maxWidth: 520,
                color: "var(--text-muted)",
                fontSize: 13.5,
              }}
            >
              {t.kb.emptyDesc}
            </p>
            <div className="action-bar" style={{ justifyContent: "center" }}>
              <button className="btn btn-primary" onClick={() => setShowOnline(true)}>
                <Globe size={15} /> {t.kb.searchOnlineBtn}
              </button>
              <button className="btn" onClick={handleImportBib}>
                <Library size={15} /> {t.kb.importBibBtn}
              </button>
              <button className="btn" onClick={handleImportFiles}>
                <FilePlus2 size={15} /> {t.kb.importFilesBtn}
              </button>
            </div>
          </div>
        ) : (
          <div className="split-grid">
            <div className="file-list">
              {filtered.map((item) => (
                <div
                  key={item.id}
                  className={`file-row ${previewItem?.id === item.id ? "selected" : ""}`}
                >
                  <div className="file-row-body">
                    <div className="file-name">{item.title}</div>
                    <div className="file-meta">
                      {item.year && <span className="badge badge-format">{item.year}</span>}
                      <span
                        className={`badge ${
                          item.extracted_rel_path ? "badge-ok" : "badge-manual"
                        }`}
                      >
                        {item.extracted_rel_path ? t.kb.badgePdf : t.kb.badgeCard}
                      </span>
                      <span className="badge badge-format">{item.source}</span>
                      {item.venue && <span>{item.venue}</span>}
                    </div>
                    {item.authors.length > 0 && (
                      <div
                        style={{
                          fontSize: 12.5,
                          color: "var(--text-muted)",
                          marginTop: 4,
                        }}
                      >
                        {item.authors.slice(0, 5).join(", ")}
                        {item.authors.length > 5 ? " et al." : ""}
                      </div>
                    )}
                    <div className="file-actions">
                      <button
                        className="icon-btn"
                        onClick={() => handlePreview(item)}
                        title={t.kb.previewBtn}
                        aria-label={t.kb.previewBtn}
                      >
                        <Eye size={15} />
                      </button>
                      {!item.extracted_rel_path && (
                        <button
                          className="icon-btn"
                          onClick={() => handleAttachFile(item)}
                          title={t.kb.attachPdfBtn}
                          aria-label={t.kb.attachPdfBtn}
                        >
                          <Paperclip size={15} />
                        </button>
                      )}
                      {item.url && (
                        <button
                          className="icon-btn"
                          onClick={() => openUrl(item.url!)}
                          title={t.kb.openLinkBtn}
                          aria-label={t.kb.openLinkBtn}
                        >
                          <ExternalLink size={15} />
                        </button>
                      )}
                      <button
                        className="icon-btn icon-btn-danger"
                        onClick={() => handleRemove(item)}
                        title={t.app.close}
                        aria-label={t.app.close}
                      >
                        <Trash2 size={15} />
                      </button>
                    </div>
                  </div>
                </div>
              ))}
            </div>

            <div className="card">
              <div className="section-header">
                <h3>{previewItem ? previewItem.title : t.files.previewHeading}</h3>
              </div>
              {previewItem ? (
                <pre className="preview-box">{previewText}</pre>
              ) : (
                <p style={{ color: "var(--text-muted)", margin: 0 }}>
                  {t.kb.previewPlaceholder}
                </p>
              )}
            </div>
          </div>
        )}
      </section>

      {showOnline && (
        <div
          className="modal-backdrop"
          onClick={() => !oaSearching && !busy && setShowOnline(false)}
        >
          <div
            className="modal modal-wide"
            style={{ maxWidth: 680 }}
            onClick={(e) => e.stopPropagation()}
          >
            <div className="modal-header">
              <div>
                <h3>{t.kb.openAlexTitle}</h3>
                <p className="modal-subtitle">{t.kb.openAlexSubtitle}</p>
              </div>
              <button
                className="btn btn-sm btn-ghost"
                onClick={() => setShowOnline(false)}
                aria-label={t.app.close}
              >
                <X size={16} />
              </button>
            </div>

            <div className="action-bar" style={{ marginBottom: 12 }}>
              <input
                className="input"
                style={{ flex: 1 }}
                autoFocus
                aria-label={t.kb.openAlexPlaceholder}
                placeholder={t.kb.openAlexPlaceholder}
                value={oaQuery}
                onChange={(e) => setOaQuery(e.target.value)}
                onKeyDown={(e) => e.key === "Enter" && handleSearchOpenAlex()}
              />
              <button
                className="btn btn-primary"
                onClick={handleSearchOpenAlex}
                disabled={oaSearching || !oaQuery.trim()}
              >
                <Search size={15} /> {t.kb.openAlexSearchBtn}
              </button>
            </div>

            {oaSearching && (
              <p style={{ color: "var(--text-muted)", fontSize: 13 }}>
                {t.kb.openAlexSearching}
              </p>
            )}

            {oaResults && oaResults.length === 0 && (
              <p style={{ color: "var(--text-muted)", fontSize: 13 }}>
                {t.kb.openAlexEmpty}
              </p>
            )}

            {oaResults && oaResults.length > 0 && (
              <div
                className="file-list"
                style={{ maxHeight: 340, overflowY: "auto", marginBottom: 12 }}
              >
                {oaResults.map((cand) => {
                  const checked = oaSelected.includes(cand.openalex_id);
                  return (
                    <label
                      key={cand.openalex_id}
                      className={`file-row ${checked ? "selected" : ""}`}
                      style={{ cursor: "pointer" }}
                    >
                      <input
                        type="checkbox"
                        checked={checked}
                        onChange={() =>
                          setOaSelected((prev) =>
                            prev.includes(cand.openalex_id)
                              ? prev.filter((id) => id !== cand.openalex_id)
                              : [...prev, cand.openalex_id]
                          )
                        }
                        style={{ marginTop: 4 }}
                      />
                      <div className="file-row-body">
                        <div className="file-name">{cand.title}</div>
                        <div className="file-meta">
                          {cand.year && (
                            <span className="badge badge-format">{cand.year}</span>
                          )}
                          {cand.venue && <span>{cand.venue}</span>}
                          {cand.open_access_pdf_url && (
                            <span className="badge badge-ok">OA PDF</span>
                          )}
                        </div>
                        {cand.authors.length > 0 && (
                          <div style={{ fontSize: 12, color: "var(--text-muted)" }}>
                            {cand.authors.slice(0, 4).join(", ")}
                            {cand.authors.length > 4 ? " et al." : ""}
                          </div>
                        )}
                      </div>
                    </label>
                  );
                })}
              </div>
            )}

            <div className="modal-actions">
              <button
                className="btn"
                onClick={() => setShowOnline(false)}
                disabled={busy}
              >
                {t.app.cancel}
              </button>
              <button
                className="btn btn-primary"
                onClick={handleAddSelectedOpenAlex}
                disabled={busy || oaSelected.length === 0}
              >
                {fmt(t.kb.openAlexAddBtn, { count: oaSelected.length })}
              </button>
            </div>
          </div>
        </div>
      )}
      {pendingRemove && (
        <ConfirmModal
          title={t.kb.navLabel}
          message={fmt(t.kb.confirmRemove, { title: pendingRemove.title })}
          confirmLabel={t.app.deleteBtn}
          cancelLabel={t.app.cancel}
          onConfirm={confirmRemoveKb}
          onCancel={() => setPendingRemove(null)}
        />
      )}
    </>
  );
}
