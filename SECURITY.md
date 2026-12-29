# Security Policy

## Reporting a Vulnerability
If you discover a security vulnerability in Research Studio, please report it privately before opening a public issue:
- GitHub Security Advisories (preferred, if public)
- Or contact the maintainer directly via GitHub: https://github.com/fabriziosalmi

## Scope & Privacy Design
- Research Studio is local-first: imported files are copied into `~/Documents/ResearchStudio/` without modifying originals.
- No API keys or Google credentials are stored by the app.
- External network calls are only triggered explicitly by the user:
  - OpenAlex metadata search in Knowledge Base
  - Optional DOI/URL verification in Publish
  - Opening `https://gemini.google.com/app` in the default browser
- File paths inside project folders are validated against directory traversal (`safe_join`).
- Tauri `opener:allow-open-path` is scoped to `$DOCUMENT/ResearchStudio/**` and `$HOME/ResearchStudio/**`.
