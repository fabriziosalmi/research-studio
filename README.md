# Research Studio

Desktop app (Tauri v2, React/TypeScript, Rust) for managing isolated working copies of research projects with mixed documents (`xlsx`, `xls`, `ods`, `docx`, `doc`, `pdf`, `csv`, `tsv`, `txt`, `md`) and preparing instant reviews and refinements with a regular **Google / Gemini** account or **Antigravity** (no API key required).

## Guides
- **Italian step-by-step install guide (unsigned ZIP for Windows/macOS):** [INSTALL_IT.md](INSTALL_IT.md)
- **English step-by-step install guide:** [INSTALL_EN.md](INSTALL_EN.md)

## Key features
- **Protected working copies**: imported or dragged-and-dropped files are copied into `~/Documents/ResearchStudio/<project>/originals/` without ever modifying the originals.
- **Atomic persistence & duplicate detection**: writes `project.json`, `_settings.json`, `AGENTS.md`, exports, and reviews atomically (temp + `sync_all` + rename) and skips exact duplicate files.
- **Native Rust extraction**: `txt/md/json`, `csv/tsv` (auto-detects `;` for Italian Excel exports), `xlsx/xls/ods`, `docx`, `pdf`, plus `.doc`/`.rtf` via `textutil` (macOS) or LibreOffice when available.
- **Decoupled i18n (`en` default, `it` auto-detected)**: if the OS locale starts with `it`, the UI and prompts automatically default to Italian; otherwise English. Switchable anytime via `EN` / `IT` and persisted in `_settings.json`.
- **Google / Gemini connection wizard (no API key)**: honest 3-step setup with real local environment detection (`Antigravity`, `gemini` CLI, `LibreOffice`), browser sign-in, preferred mode, and quick verification.
- **Real multi-part chunking**: contexts above 30,000 estimated tokens are split into numbered `Part 1/N` clipboard chunks or exported as a single `.md` file for chat upload.
- **Antigravity-ready**: every project maintains an up-to-date `AGENTS.md` inside its workspace folder.

## Development & verification
```bash
npm install
npm run tauri dev
```

```bash
npm run build
cd src-tauri && cargo test -j 2
```

## Windows 7 note
Tauri v2 requires **WebView2**, which Microsoft stopped supporting on Windows 7 at v109 (Jan 2023). Supported desktop targets are **macOS** and **Windows 10/11**.
