import { useState } from "react";
import { Check, Settings, Sparkles } from "lucide-react";
import type { TranslationDict } from "./i18n/en";
import type { AppSettings, ToastKind } from "./types";

interface SettingsViewProps {
  settings: AppSettings;
  t: TranslationDict;
  onSave: (next: AppSettings) => Promise<void>;
  onOpenWizard: () => void;
  notify: (msg: string, kind?: ToastKind) => void;
}

export function SettingsView({
  settings,
  t,
  onSave,
  onOpenWizard,
  notify,
}: SettingsViewProps) {
  const [author, setAuthor] = useState(settings.default_author || "");
  const [affiliation, setAffiliation] = useState(settings.default_affiliation || "");
  const [orcid, setOrcid] = useState(settings.default_orcid || "");
  const [kbQuery, setKbQuery] = useState(settings.default_kb_query || "");
  const [lang, setLang] = useState<string>(settings.language ?? "auto");
  const [mode, setMode] = useState<string>(settings.preferred_mode || "clipboard");
  const [saving, setSaving] = useState(false);

  const handleSave = async () => {
    setSaving(true);
    try {
      await onSave({
        ...settings,
        default_author: author.trim(),
        default_affiliation: affiliation.trim(),
        default_orcid: orcid.trim(),
        default_kb_query: kbQuery.trim(),
        language: lang === "en" || lang === "it" ? lang : null,
        preferred_mode: mode,
      });
      notify(t.settings.savedToast, "success");
    } catch (e) {
      notify(String(e), "error");
    } finally {
      setSaving(false);
    }
  };

  return (
    <>
      <header className="topbar">
        <div className="topbar-row" style={{ marginBottom: 14 }}>
          <div>
            <h2>
              <Settings size={18} style={{ verticalAlign: "-3px", marginRight: 7 }} />
              {t.settings.title}
            </h2>
            <p className="topbar-desc">{t.settings.subtitle}</p>
          </div>
          <div className="topbar-actions">
            <button className="btn btn-sm" onClick={onOpenWizard}>
              <Sparkles size={14} /> {t.settings.wizardBtn}
            </button>
          </div>
        </div>
      </header>

      <section className="content">
        <div className="gemini-grid">
          <div className="card">
            <div className="section-header">
              <h3>{t.settings.profileHeading}</h3>
            </div>
            <div className="field">
              <label htmlFor="set-author">{t.settings.authorLabel}</label>
              <input
                id="set-author"
                className="input"
                placeholder={t.settings.authorPlaceholder}
                value={author}
                onChange={(e) => setAuthor(e.target.value)}
              />
            </div>
            <div className="field">
              <label htmlFor="set-affil">{t.settings.affiliationLabel}</label>
              <input
                id="set-affil"
                className="input"
                placeholder={t.settings.affiliationPlaceholder}
                value={affiliation}
                onChange={(e) => setAffiliation(e.target.value)}
              />
            </div>
            <div className="field">
              <label htmlFor="set-orcid">{t.settings.orcidLabel}</label>
              <input
                id="set-orcid"
                className="input"
                placeholder={t.settings.orcidPlaceholder}
                value={orcid}
                onChange={(e) => setOrcid(e.target.value)}
              />
            </div>
            <div className="field">
              <label htmlFor="set-kb">{t.settings.kbQueryLabel}</label>
              <input
                id="set-kb"
                className="input"
                placeholder={t.settings.kbQueryPlaceholder}
                value={kbQuery}
                onChange={(e) => setKbQuery(e.target.value)}
              />
            </div>
          </div>

          <div className="card">
            <div className="section-header">
              <h3>{t.settings.prefsHeading}</h3>
            </div>
            <div className="field">
              <label htmlFor="set-lang">{t.app.languageLabel}</label>
              <select
                id="set-lang"
                className="input"
                value={lang}
                onChange={(e) => setLang(e.target.value)}
              >
                <option value="auto">{t.settings.autoLang}</option>
                <option value="en">English (EN)</option>
                <option value="it">Italiano (IT)</option>
              </select>
            </div>
            <div className="field">
              <label htmlFor="set-mode">{t.settings.modeLabel}</label>
              <select
                id="set-mode"
                className="input"
                value={mode}
                onChange={(e) => setMode(e.target.value)}
              >
                <option value="clipboard">{t.wizard.modeClipboardTitle}</option>
                <option value="export_md">{t.wizard.modeExportTitle}</option>
                <option value="antigravity">{t.wizard.modeAgTitle}</option>
              </select>
            </div>

            <div style={{ marginTop: 16 }}>
              <button
                className="btn btn-primary"
                onClick={handleSave}
                disabled={saving}
              >
                <Check size={15} /> {t.settings.saveBtn}
              </button>
            </div>
          </div>
        </div>
      </section>
    </>
  );
}
