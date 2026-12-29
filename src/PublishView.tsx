import { useEffect, useState } from "react";
import { openPath, revealItemInDir } from "@tauri-apps/plugin-opener";
import {
  AlertTriangle,
  CheckCircle2,
  ChevronDown,
  ChevronUp,
  FileCheck2,
  FolderOpen,
  History,
  Printer,
  ShieldAlert,
  Sparkles,
  Wand2,
} from "lucide-react";
import { api } from "./api";
import { ConfirmModal } from "./ConfirmModal";
import { fmt } from "./i18n";
import { autoFixEnglishText, lintEnglishText } from "./lintEnglish";
import type { TranslationDict } from "./i18n/en";
import type {
  CheckStatus,
  ProjectDetails,
  PublicationVersion,
  ToastKind,
  VerificationReport,
} from "./types";

interface PublishViewProps {
  project: ProjectDetails;
  selectedKbIds: string[];
  defaultAuthor: string;
  defaultAffiliation: string;
  t: TranslationDict;
  notify: (msg: string, kind?: ToastKind) => void;
}

export function PublishView({
  project,
  selectedKbIds,
  defaultAuthor,
  defaultAffiliation,
  t,
  notify,
}: PublishViewProps) {
  const [title, setTitle] = useState(project.meta.name);
  const [authors, setAuthors] = useState(defaultAuthor || "");
  const [affiliation, setAffiliation] = useState(defaultAffiliation || "");
  const [keywords, setKeywords] = useState("");
  const [abstractText, setAbstractText] = useState("");
  const [manuscript, setManuscript] = useState("");
  const [template, setTemplate] = useState<"arxiv" | "ieee" | "researchgate">("ieee");
  const [verifyOnline, setVerifyOnline] = useState(true);

  const [verifying, setVerifying] = useState(false);
  const [exporting, setExporting] = useState(false);
  const [report, setReport] = useState<VerificationReport | null>(null);
  const [versions, setVersions] = useState<PublicationVersion[]>([]);
  const [showLintDetails, setShowLintDetails] = useState(false);
  const [svgChart, setSvgChart] = useState<string | null>(null);
  const [confirmExportFail, setConfirmExportFail] = useState(false);

  const handleGenerateChart = async () => {
    try {
      const svg = await api.generateChartSvg(title || project.meta.name, manuscript);
      setSvgChart(svg);
    } catch (e) {
      notify(String(e), "warning");
      setSvgChart(null);
    }
  };

  const lintIssues = lintEnglishText(`${abstractText}\n${manuscript}`);
  const fixableCount = lintIssues.filter(
    (i) => i.rule === "duplicate_word" || i.rule === "typo" || i.rule === "spacing"
  ).length;

  const handleAutoFix = () => {
    setAbstractText((prev) => autoFixEnglishText(prev));
    setManuscript((prev) => autoFixEnglishText(prev));
    notify(t.publish.lintFixedToast, "success");
  };

  const loadVersions = async () => {
    try {
      const list = await api.listPublications(project.meta.id);
      setVersions(list);
    } catch {
      setVersions([]);
    }
  };

  useEffect(() => {
    setTitle(project.meta.name);
    setReport(null);
    loadVersions();
  }, [project.meta.id]);

  const statusBadge = (status: CheckStatus) => {
    if (status === "pass") {
      return (
        <span className="badge badge-ok">
          <CheckCircle2 size={11} /> {t.publish.statusPass}
        </span>
      );
    }
    if (status === "warning") {
      return (
        <span className="badge badge-partial">
          <AlertTriangle size={11} /> {t.publish.statusWarning}
        </span>
      );
    }
    return (
      <span className="badge badge-failed">
        <ShieldAlert size={11} /> {t.publish.statusFail}
      </span>
    );
  };

  const latestDraft = project.meta.reviews.find((r) => r.is_latest_draft);

  const handleLoadDraft = async () => {
    if (!latestDraft) return;
    try {
      const txt = await api.readReview(project.meta.id, latestDraft.id);
      setManuscript(txt);
    } catch (e) {
      notify(fmt(t.errors.generic, { error: String(e) }), "error");
    }
  };

  const buildInput = () => ({
    project_id: project.meta.id,
    title,
    authors,
    affiliation,
    abstract_text: abstractText,
    keywords,
    manuscript,
    kb_item_ids: selectedKbIds,
    verify_online: verifyOnline,
    template,
  });

  const handleVerify = async () => {
    setVerifying(true);
    try {
      const res = await api.verifyManuscript(buildInput());
      setReport(res);
      notify(t.publish.verifiedToast, "success");
    } catch (e) {
      notify(fmt(t.errors.generic, { error: String(e) }), "error");
    } finally {
      setVerifying(false);
    }
  };

  const executeExport = async () => {
    setConfirmExportFail(false);
    setExporting(true);
    try {
      const [meta, res] = await api.exportPublication(buildInput());
      setReport(res);
      await loadVersions();
      notify(
        fmt(t.publish.exportedToast, { version: meta.version }),
        "success"
      );
    } catch (e) {
      notify(fmt(t.errors.export, { error: String(e) }), "error");
    } finally {
      setExporting(false);
    }
  };

  const handleExport = () => {
    if (report && report.overall_status === "fail") {
      setConfirmExportFail(true);
      return;
    }
    executeExport();
  };

  return (
    <div className="gemini-grid">
      {/* Left column: metadata & manuscript */}
      <div className="card">
        <div className="section-header">
          <div>
            <h3>{t.publish.heading}</h3>
            <p style={{ margin: "2px 0 0", fontSize: 12.5, color: "var(--text-muted)" }}>
              {t.publish.subtitle}
            </p>
          </div>
          {latestDraft && (
            <button className="btn btn-sm" onClick={handleLoadDraft}>
              <Sparkles size={13} /> {t.publish.loadDraftBtn}
            </button>
          )}
        </div>

        <div className="field">
          <label htmlFor="pub-title">{t.publish.titleLabel}</label>
          <input
            id="pub-title"
            className="input"
            placeholder={t.publish.titlePlaceholder}
            value={title}
            onChange={(e) => setTitle(e.target.value)}
          />
        </div>

        <div className="split-grid" style={{ gap: 10 }}>
          <div className="field">
            <label htmlFor="pub-authors">{t.publish.authorsLabel}</label>
            <input
              id="pub-authors"
              className="input"
              placeholder={t.publish.authorsPlaceholder}
              value={authors}
              onChange={(e) => setAuthors(e.target.value)}
            />
          </div>
          <div className="field">
            <label htmlFor="pub-affil">{t.publish.affiliationLabel}</label>
            <input
              id="pub-affil"
              className="input"
              placeholder={t.publish.affiliationPlaceholder}
              value={affiliation}
              onChange={(e) => setAffiliation(e.target.value)}
            />
          </div>
        </div>

        <div className="split-grid" style={{ gap: 10 }}>
          <div className="field">
            <label htmlFor="pub-keywords">{t.publish.keywordsLabel}</label>
            <input
              id="pub-keywords"
              className="input"
              placeholder={t.publish.keywordsPlaceholder}
              value={keywords}
              onChange={(e) => setKeywords(e.target.value)}
            />
          </div>
          <div className="field">
            <label htmlFor="pub-template">{t.publish.templateLabel}</label>
            <select
              id="pub-template"
              className="input"
              value={template}
              onChange={(e) =>
                setTemplate(e.target.value as "arxiv" | "ieee" | "researchgate")
              }
            >
              <option value="ieee">IEEE (2-column)</option>
              <option value="arxiv">arXiv Preprint</option>
              <option value="researchgate">ResearchGate Report</option>
            </select>
          </div>
        </div>

        <div className="field">
          <label htmlFor="pub-abstract">{t.publish.abstractLabel}</label>
          <textarea
            id="pub-abstract"
            className="textarea"
            rows={3}
            lang="en"
            spellCheck={true}
            placeholder={t.publish.abstractPlaceholder}
            value={abstractText}
            onChange={(e) => setAbstractText(e.target.value)}
          />
        </div>

        <div className="field" style={{ marginBottom: 4 }}>
          <label htmlFor="pub-body">{t.publish.manuscriptLabel}</label>
          <textarea
            id="pub-body"
            className="textarea"
            rows={10}
            lang="en"
            spellCheck={true}
            placeholder={t.publish.manuscriptPlaceholder}
            value={manuscript}
            onChange={(e) => setManuscript(e.target.value)}
          />
        </div>

        {(abstractText.trim() || manuscript.trim()) && (
          <>
            <div className="lint-bar">
              <button
                className="btn btn-sm btn-ghost"
                style={{ padding: "2px 6px" }}
                onClick={() => setShowLintDetails((v) => !v)}
              >
                {lintIssues.length === 0 ? (
                  <span style={{ color: "var(--success)", fontWeight: 600 }}>
                    {t.publish.lintClean}
                  </span>
                ) : (
                  <span style={{ color: "var(--warning)", fontWeight: 600 }}>
                    {fmt(t.publish.lintIssues, { count: lintIssues.length })}
                  </span>
                )}
                {lintIssues.length > 0 &&
                  (showLintDetails ? (
                    <ChevronUp size={14} />
                  ) : (
                    <ChevronDown size={14} />
                  ))}
              </button>

              {fixableCount > 0 && (
                <button
                  className="btn btn-sm"
                  onClick={handleAutoFix}
                  title={t.publish.lintAutoFixBtn}
                >
                  <Wand2 size={13} /> {t.publish.lintAutoFixBtn} ({fixableCount})
                </button>
              )}
            </div>

            {showLintDetails && lintIssues.length > 0 && (
              <div className="lint-list">
                {lintIssues.map((issue) => (
                  <div key={issue.id} className="lint-item">
                    <span>
                      {issue.line > 0 && (
                        <code style={{ marginRight: 6 }}>
                          {fmt(t.publish.lintLine, { line: issue.line })}
                        </code>
                      )}
                      <strong>{issue.snippet}</strong> — {issue.suggestion}
                    </span>
                    <span
                      className={`badge ${
                        issue.severity === "error"
                          ? "badge-failed"
                          : issue.severity === "warning"
                          ? "badge-partial"
                          : "badge-format"
                      }`}
                    >
                      {issue.rule}
                    </span>
                  </div>
                ))}
              </div>
            )}
          </>
        )}
      </div>

      {/* Right column: deterministic checks & version archive */}
      <div className="stack">
        <div className="card">
          <div className="section-header">
            <h3>
              <FileCheck2 size={15} style={{ verticalAlign: "-2px", marginRight: 5 }} />
              {t.publish.verifyBtn}
            </h3>
            {report && statusBadge(report.overall_status)}
          </div>

          <div style={{ marginBottom: 10 }}>
            <label className="checkbox-inline">
              <input
                type="checkbox"
                checked={verifyOnline}
                onChange={(e) => setVerifyOnline(e.target.checked)}
              />
              {t.publish.verifyOnlineLabel}
            </label>
          </div>

          <div className="action-bar" style={{ marginBottom: report ? 12 : 0 }}>
            <button
              className="btn"
              onClick={handleVerify}
              disabled={verifying || exporting}
            >
              <CheckCircle2 size={15} />{" "}
              {verifying ? t.publish.verifying : t.publish.verifyBtn}
            </button>
            <button
              className="btn btn-primary"
              onClick={handleExport}
              disabled={verifying || exporting}
            >
              <Printer size={15} />{" "}
              {exporting ? t.publish.exporting : t.publish.exportBtn}
            </button>
            <button
              className="btn btn-sm"
              onClick={handleGenerateChart}
              title={t.publish.chartBtn}
            >
              {t.publish.chartBtn}
            </button>
          </div>

          {svgChart && (
            <div
              className="env-row"
              style={{ flexDirection: "column", alignItems: "stretch", marginBottom: 10 }}
            >
              <strong style={{ fontSize: 12.5, marginBottom: 6 }}>
                {t.publish.chartHeading}
              </strong>
              <div
                style={{ overflowX: "auto" }}
                dangerouslySetInnerHTML={{ __html: svgChart }}
              />
            </div>
          )}

          {report && (
            <div className="stack" style={{ gap: 8 }}>
              <div className="env-row" style={{ flexDirection: "column", alignItems: "stretch" }}>
                <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
                  <strong style={{ fontSize: 13 }}>{t.publish.numericHeading}</strong>
                  {statusBadge(report.numeric_check.status)}
                </div>
                <div style={{ fontSize: 12.5, color: "var(--text-muted)", marginTop: 4 }}>
                  {fmt(t.publish.numericSummary, {
                    grounded: report.numeric_check.grounded_count,
                    total: report.numeric_check.total_numbers_checked,
                  })}
                </div>
                {report.numeric_check.ungrounded_samples.length > 0 && (
                  <div className="file-note">
                    {t.publish.ungroundedLabel}{" "}
                    <strong>{report.numeric_check.ungrounded_samples.join(", ")}</strong>
                  </div>
                )}
                {report.numeric_check.provenance?.length > 0 && (
                  <div style={{ marginTop: 6, fontSize: 11.5, color: "var(--text-muted)" }}>
                    <strong>{t.publish.provenanceHeading}:</strong>{" "}
                    {report.numeric_check.provenance
                      .slice(0, 8)
                      .map((p) => `${p.value}→${p.sources[0]}`)
                      .join(" · ")}
                  </div>
                )}
              </div>

              <div className="env-row" style={{ flexDirection: "column", alignItems: "stretch" }}>
                <strong style={{ fontSize: 13, marginBottom: 4 }}>
                  {fmt(t.publish.doisHeading, { count: report.doi_checks.length })}
                </strong>
                {report.doi_checks.length === 0 ? (
                  <span style={{ fontSize: 12.5, color: "var(--text-muted)" }}>
                    {t.publish.noDois}
                  </span>
                ) : (
                  report.doi_checks.map((d) => (
                    <div
                      key={d.doi}
                      style={{
                        display: "flex",
                        justifyContent: "space-between",
                        gap: 8,
                        fontSize: 12,
                        marginTop: 4,
                      }}
                    >
                      <span style={{ wordBreak: "break-all" }}>
                        <code>{d.doi}</code> — {d.resolved_title ?? d.message}
                      </span>
                      {statusBadge(d.status)}
                    </div>
                  ))
                )}
              </div>

              <div className="env-row" style={{ flexDirection: "column", alignItems: "stretch" }}>
                <strong style={{ fontSize: 13, marginBottom: 4 }}>
                  {fmt(t.publish.urlsHeading, { count: report.url_checks.length })}
                </strong>
                {report.url_checks.length === 0 ? (
                  <span style={{ fontSize: 12.5, color: "var(--text-muted)" }}>
                    {t.publish.noUrls}
                  </span>
                ) : (
                  report.url_checks.map((u) => (
                    <div
                      key={u.url}
                      style={{
                        display: "flex",
                        justifyContent: "space-between",
                        gap: 8,
                        fontSize: 12,
                        marginTop: 4,
                      }}
                    >
                      <span style={{ wordBreak: "break-all" }}>
                        {u.url} ({u.message})
                      </span>
                      {statusBadge(u.status)}
                    </div>
                  ))
                )}
              </div>
            </div>
          )}
        </div>

        <div className="card">
          <div className="section-header">
            <h3>
              <History size={15} style={{ verticalAlign: "-2px", marginRight: 5 }} />
              {t.publish.versionsHeading}
            </h3>
          </div>

          {versions.length === 0 ? (
            <p style={{ margin: 0, fontSize: 13, color: "var(--text-muted)" }}>
              {t.publish.versionsEmpty}
            </p>
          ) : (
            <div className="file-list">
              {versions.map((v) => (
                <div key={v.version} className="file-row">
                  <div className="file-row-body">
                    <div className="file-name">
                      <span className="badge badge-format" style={{ marginRight: 6 }}>
                        {v.version}
                      </span>
                      {v.title}
                    </div>
                    <div className="file-meta">
                      {statusBadge(v.overall_status)}
                      <span>{v.created_at}</span>
                      <code>SHA: {v.html_sha256.slice(0, 10)}</code>
                    </div>
                    <div className="file-actions">
                      {v.pdf_path && (
                        <button
                          className="icon-btn icon-btn-primary"
                          onClick={() => openPath(v.pdf_path!)}
                          title={t.publish.openPdfBtn}
                          aria-label={t.publish.openPdfBtn}
                        >
                          <FileCheck2 size={15} />
                        </button>
                      )}
                      <button
                        className={`icon-btn ${!v.pdf_path ? "icon-btn-primary" : ""}`}
                        onClick={() => openPath(v.html_path)}
                        title={t.publish.openHtmlBtn}
                        aria-label={t.publish.openHtmlBtn}
                      >
                        <Printer size={15} />
                      </button>
                      <button
                        className="icon-btn"
                        onClick={() => revealItemInDir(v.html_path)}
                        title={t.publish.revealBtn}
                        aria-label={t.publish.revealBtn}
                      >
                        <FolderOpen size={15} />
                      </button>
                    </div>
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>
      </div>

      {confirmExportFail && (
        <ConfirmModal
          title={t.publish.statusFail}
          message={t.publish.blockedFailConfirm}
          confirmLabel={t.publish.exportBtn}
          cancelLabel={t.app.cancel}
          onConfirm={executeExport}
          onCancel={() => setConfirmExportFail(false)}
        />
      )}
    </div>
  );
}
