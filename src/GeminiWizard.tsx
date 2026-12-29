import { useState } from "react";
import { openUrl } from "@tauri-apps/plugin-opener";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import {
  CheckCircle2,
  Copy,
  ExternalLink,
  Laptop,
  ShieldCheck,
  Sparkles,
  X,
} from "lucide-react";
import { fmt, type Locale } from "./i18n";
import type { TranslationDict } from "./i18n/en";
import type { AppSettings, LocalEnvStatus, ToastKind } from "./types";

interface GeminiWizardProps {
  settings: AppSettings;
  env: LocalEnvStatus | null;
  t: TranslationDict;
  locale: Locale;
  onSave: (next: AppSettings) => Promise<void>;
  onClose: () => void;
  notify: (msg: string, kind?: ToastKind) => void;
}

export function GeminiWizard({
  settings,
  env,
  t,
  locale,
  onSave,
  onClose,
  notify,
}: GeminiWizardProps) {
  const [step, setStep] = useState<1 | 2 | 3>(1);
  const [mode, setMode] = useState<string>(settings.preferred_mode || "clipboard");
  const [testReply, setTestReply] = useState("");
  const [saving, setSaving] = useState(false);

  const handleOpenGemini = async () => {
    try {
      await openUrl("https://gemini.google.com/app");
      notify(t.wizard.openedToast, "info");
    } catch (e) {
      notify(fmt(t.errors.openGemini, { error: String(e) }), "error");
    }
  };

  const handleCopyTest = async () => {
    try {
      await writeText(t.wizard.testPhrase);
      notify(t.wizard.testCopiedToast, "success");
    } catch (e) {
      notify(fmt(t.errors.copy, { error: String(e) }), "error");
    }
  };

  const finish = async (verified: boolean) => {
    setSaving(true);
    try {
      await onSave({
        ...settings,
        wizard_completed: true,
        gemini_verified: verified || settings.gemini_verified,
        preferred_mode: mode,
        verified_at: verified
          ? new Date().toLocaleString(locale === "it" ? "it-IT" : "en-US")
          : settings.verified_at,
      });
      notify(
        verified ? t.wizard.savedVerifiedToast : t.wizard.savedPrefsToast,
        "success"
      );
      onClose();
    } catch (e) {
      notify(fmt(t.errors.save, { error: String(e) }), "error");
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="modal-backdrop" onClick={() => !saving && onClose()}>
      <div
        className="modal modal-wide"
        onClick={(e) => e.stopPropagation()}
        role="dialog"
        aria-modal="true"
        aria-label={t.wizard.title}
      >
        <div className="modal-header">
          <div>
            <h3>{t.wizard.title}</h3>
            <p className="modal-subtitle">{t.wizard.subtitle}</p>
          </div>
          <button
            className="btn btn-sm btn-ghost"
            onClick={onClose}
            aria-label={t.app.close}
          >
            <X size={16} />
          </button>
        </div>

        <div className="stepper">
          <div className={`stepper-item ${step >= 1 ? "active" : ""}`}>
            <span className="stepper-dot">1</span>
            <span>{t.wizard.step1}</span>
          </div>
          <div className="stepper-line" />
          <div className={`stepper-item ${step >= 2 ? "active" : ""}`}>
            <span className="stepper-dot">2</span>
            <span>{t.wizard.step2}</span>
          </div>
          <div className="stepper-line" />
          <div className={`stepper-item ${step >= 3 ? "active" : ""}`}>
            <span className="stepper-dot">3</span>
            <span>{t.wizard.step3}</span>
          </div>
        </div>

        {step === 1 && (
          <div className="wizard-body">
            <div className="banner banner-info" style={{ marginBottom: 14 }}>
              <ShieldCheck size={18} />
              <span>{t.wizard.privacyNote}</span>
            </div>

            <div className="env-list">
              <div className="env-row">
                <CheckCircle2 size={18} color="var(--success)" />
                <div className="env-row-text">
                  <strong>{t.wizard.browserTitle}</strong>
                  <span>{t.wizard.browserDesc}</span>
                </div>
                <span className="badge badge-ok">{t.wizard.badgeReady}</span>
              </div>

              <div className="env-row">
                <Laptop
                  size={18}
                  color={
                    env?.antigravity_installed
                      ? "var(--success)"
                      : "var(--text-muted)"
                  }
                />
                <div className="env-row-text">
                  <strong>{t.wizard.agTitle}</strong>
                  <span>
                    {env?.antigravity_installed
                      ? t.wizard.agInstalled
                      : t.wizard.agMissing}
                  </span>
                </div>
                <span
                  className={`badge ${
                    env?.antigravity_installed ? "badge-ok" : "badge-format"
                  }`}
                >
                  {env?.antigravity_installed
                    ? t.wizard.badgeInstalled
                    : t.wizard.badgeOptional}
                </span>
              </div>

              <div className="env-row">
                <Sparkles
                  size={18}
                  color={
                    env?.os_name === "macos" || env?.libreoffice_installed
                      ? "var(--success)"
                      : "var(--text-muted)"
                  }
                />
                <div className="env-row-text">
                  <strong>{t.wizard.docTitle}</strong>
                  <span>
                    {env?.os_name === "macos"
                      ? t.wizard.docMac
                      : env?.libreoffice_installed
                      ? t.wizard.docLibre
                      : t.wizard.docBasic}
                  </span>
                </div>
                <span
                  className={`badge ${
                    env?.os_name === "macos" || env?.libreoffice_installed
                      ? "badge-ok"
                      : "badge-manual"
                  }`}
                >
                  {env?.os_name === "macos" || env?.libreoffice_installed
                    ? t.wizard.badgeEnabled
                    : t.wizard.badgeBasic}
                </span>
              </div>
            </div>
          </div>
        )}

        {step === 2 && (
          <div className="wizard-body">
            <p style={{ marginTop: 0, marginBottom: 12 }}>
              <strong>{t.wizard.step2Intro1}</strong> {t.wizard.step2Text1}
            </p>
            <button
              className="btn btn-primary"
              style={{ marginBottom: 18 }}
              onClick={handleOpenGemini}
            >
              <ExternalLink size={16} /> {t.wizard.step2OpenBtn}
            </button>

            <p style={{ marginTop: 0, marginBottom: 8 }}>
              <strong>{t.wizard.step2Intro2}</strong> {t.wizard.step2Text2}
            </p>
            <div className="mode-grid">
              <button
                className={`preset-card ${mode === "clipboard" ? "active" : ""}`}
                onClick={() => setMode("clipboard")}
              >
                <div className="preset-title">{t.wizard.modeClipboardTitle}</div>
                <div className="preset-desc">{t.wizard.modeClipboardDesc}</div>
              </button>
              <button
                className={`preset-card ${mode === "export_md" ? "active" : ""}`}
                onClick={() => setMode("export_md")}
              >
                <div className="preset-title">{t.wizard.modeExportTitle}</div>
                <div className="preset-desc">{t.wizard.modeExportDesc}</div>
              </button>
              {env?.antigravity_installed && (
                <button
                  className={`preset-card ${mode === "antigravity" ? "active" : ""}`}
                  onClick={() => setMode("antigravity")}
                >
                  <div className="preset-title">{t.wizard.modeAgTitle}</div>
                  <div className="preset-desc">{t.wizard.modeAgDesc}</div>
                </button>
              )}
            </div>
          </div>
        )}

        {step === 3 && (
          <div className="wizard-body">
            <p style={{ marginTop: 0, marginBottom: 10 }}>{t.wizard.step3Intro}</p>
            <div className="action-bar" style={{ marginBottom: 12 }}>
              <button className="btn btn-primary btn-sm" onClick={handleCopyTest}>
                <Copy size={14} /> {t.wizard.copyTestBtn}
              </button>
              <button className="btn btn-sm" onClick={handleOpenGemini}>
                <ExternalLink size={14} /> {t.wizard.goGeminiBtn}
              </button>
            </div>
            <div className="field">
              <label htmlFor="wizard-reply">{t.wizard.pasteTestLabel}</label>
              <textarea
                id="wizard-reply"
                className="textarea"
                rows={3}
                placeholder={t.wizard.pasteTestPlaceholder}
                value={testReply}
                onChange={(e) => setTestReply(e.target.value)}
              />
            </div>
          </div>
        )}

        <div className="modal-actions" style={{ justifyContent: "space-between" }}>
          <div>
            {step > 1 && (
              <button
                className="btn"
                onClick={() => setStep((s) => (s - 1) as 1 | 2 | 3)}
                disabled={saving}
              >
                {t.app.back}
              </button>
            )}
          </div>
          <div className="action-bar">
            {step < 3 ? (
              <button
                className="btn btn-primary"
                onClick={() => setStep((s) => (s + 1) as 1 | 2 | 3)}
              >
                {t.app.next}
              </button>
            ) : (
              <>
                <button
                  className="btn"
                  onClick={() => finish(false)}
                  disabled={saving}
                >
                  {t.wizard.saveWithoutTest}
                </button>
                <button
                  className="btn btn-success"
                  onClick={() => finish(true)}
                  disabled={saving}
                >
                  <CheckCircle2 size={16} />{" "}
                  {testReply.trim()
                    ? t.wizard.confirmConnected
                    : t.wizard.alreadyVerified}
                </button>
              </>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
