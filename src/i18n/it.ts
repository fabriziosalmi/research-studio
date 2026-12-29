import type { TranslationDict } from "./en";

export const it: TranslationDict = {
  app: {
    name: "Research Studio",
    tagline: "Copie di lavoro sicure",
    newResearch: "Nuova ricerca",
    noResearchYet: "Nessuna ricerca ancora. Crea la prima per iniziare.",
    openArchive: "Apri archivio lavori",
    connectGemini: "Collega account Gemini",
    geminiConnected: "Gemini collegato",
    geminiReadyPill: "Gemini pronto",
    connectGeminiPill: "Collega Gemini",
    openFolder: "Apri cartella",
    backupZipTooltip: "Backup progetto (.zip + SHA-256)",
    backupCreatedToast: "Backup ZIP del progetto creato con manifest SHA-256.",
    deleteProjectTooltip: "Elimina copia di lavoro",
    languageLabel: "Lingua",
    langAutoHint: "Auto",
    close: "Chiudi",
    cancel: "Annulla",
    deleteBtn: "Elimina",
    backupFirstBtn: "Backup ZIP prima",
    create: "Crea ricerca",
    back: "Indietro",
    next: "Avanti",
  },
  tabs: {
    documents: "Documenti",
    gemini: "Chiedi a Gemini",
    reviews: "Review e Storico",
    publish: "Pubblica",
  },
  empty: {
    title: "Crea la tua prima ricerca",
    description:
      "Importa i tuoi file Excel, Word, PDF, CSV o TXT: l'app crea una copia di lavoro sicura senza mai toccare gli originali, pronta per il tuo account Google / Gemini.",
    createCta: "Crea ricerca",
    connectCta: "Collega Gemini",
  },
  drag: {
    title: "Rilascia qui i file",
    subtitle: "Verranno copiati nella ricerca senza toccare gli originali",
    noProjectWarning: "Crea o seleziona prima una ricerca per importare i file.",
  },
  files: {
    bannerTitle: "Originali sempre protetti:",
    bannerBody:
      "i file che importi o trascini qui vengono copiati nella cartella di lavoro senza mai modificare gli originali sul computer.",
    heading: "File nella ricerca ({count})",
    selectAll: "Seleziona tutti",
    deselectAll: "Deseleziona tutti",
    goToGemini: "Vai a Gemini ({count})",
    importBtn: "Importa file",
    dropzoneTitle: "Trascina qui i file della ricerca",
    dropzoneDescPrefix: "Supportati: Excel",
    dropzoneDescMid: "Word",
    dropzoneDescEnd: "PDF, CSV e TXT.",
    pickFromComputer: "Scegli file dal computer",
    previewBtn: "Anteprima",
    openCopyBtn: "Apri copia",
    removeTitle: "Rimuovi dalla copia di lavoro",
    previewHeading: "Anteprima contenuto",
    previewPlaceholder:
      "Clicca Anteprima su un documento per controllare il testo che verrà letto da Gemini.",
    previewError: "Impossibile aprire l'anteprima: {error}",
    wordsCount: "{count} parole",
    confirmRemove:
      "Rimuovere \"{name}\" dalla copia di lavoro?\nIl file originale sul computer non verrà toccato.",
    removedToast: "File rimosso dalla copia di lavoro.",
    importedSuccess: "Importati {count} file nella copia di lavoro (originali intatti).",
    importedWithDupes:
      "Importati {imported} file ({duplicates} già presenti saltati).",
    onlyDupes: "File già presenti nella ricerca: {names}",
    dialogTitle: "Scegli i file da copiare nella ricerca",
    dialogFilterDocs: "Documenti di ricerca",
    dialogFilterAll: "Tutti i file",
    status: {
      ok: "Pronto",
      partial: "Parziale",
      manual_required: "Da allegare",
      unsupported: "Solo originale",
      failed: "Errore",
    },
  },
  gemini: {
    noFilesTitle: "Prima aggiungi almeno un documento",
    noSelectedTitle: "Nessun documento selezionato",
    noFilesDesc:
      "Importa i file della ricerca (Excel, Word, PDF, CSV o TXT) per preparare la richiesta a Gemini.",
    noSelectedDesc:
      "Torna nella scheda Documenti e seleziona i file da includere.",
    selectDocsBtn: "Seleziona documenti",
    step1Title: "1. Che analisi vuoi fare?",
    filesSelected: "{selected} / {total} file",
    customizeShow: "Personalizza le istruzioni (opzionale)",
    customizeHide: "Nascondi testo istruzioni",
    includeDraft: "Includi anche l'ultima bozza salvata",
    step2Title: "2. Manda a Gemini",
    wordsLabel: "{count} parole",
    tokensLabel: "~{count} token",
    attachManually: "Allega manualmente in Gemini:",
    copyAllBtn: "Copia tutto",
    openGeminiBtn: "Apri Gemini",
    exportMdBtn: "Esporta .md",
    longTextWarning: "Testo lungo: copia e invia una parte alla volta",
    partBtn: "Parte {part}/{total}",
    step3Title: "3. Salva la risposta",
    reviewTitlePlaceholder: "Titolo breve (es. {preset})",
    reviewPastePlaceholder: "Incolla qui la risposta di Gemini...",
    latestDraftLabel: "Bozza attuale",
    saveReviewBtn: "Salva nello storico",
    copiedAllToast: "Copiati richiesta + {count} file. Ora incolla in Gemini.",
    copiedPartToast: "Copiata Parte {part} di {total}. Incollala in Gemini.",
    exportedToast: "File .md creato: trascinalo direttamente dentro Gemini.",
    pasteRequiredWarning: "Incolla prima la risposta ricevuta da Gemini.",
    sizeSmall: "Piccolo — sta tutto in un messaggio",
    sizeMedium: "Medio — gestibile in un messaggio",
    sizeLarge: "Grande — dividi in {parts} parti o esporta .md",
    roleLabel: "Ruolo revisore",
    roles: {
      general: "Revisore generale",
      safety_engineer: "Ingegnere sicurezza nucleare e rischio",
      journal_referee: "Referee rivista / IEEE",
      statistical_auditor: "Auditor statistico",
      concise_editor: "Editor sintetico",
    },
    suggestKbBtn: "Suggerisci pertinenti",
    suggestKbToast: "Selezionate {count} pubblicazioni pertinenti dalla KB.",
    suggestKbNone: "Nessuna pubblicazione pertinente trovata in KB.",
    budgetLabel: "Budget contesto ({pct}% del target 30k)",
    budgetTopFiles: "File più pesanti:",
  },
  reviews: {
    emptyTitle: "Nessuna review salvata",
    emptyDesc:
      "Quando incolli una risposta di Gemini, comparirà qui con data e file usati.",
    emptyCta: "Vai a Chiedi a Gemini",
    latestBadge: "Bozza attuale",
    useAsDraftBtn: "Usa come bozza",
    contentHeading: "Contenuto review",
    copyBtn: "Copia",
    placeholder: "Seleziona una review a sinistra per leggerla.",
    confirmDelete: "Eliminare questa review salvata?",
    deletedToast: "Review eliminata.",
    savedToast: "Risposta salvata nello storico della ricerca.",
    draftUpdatedToast: "Impostata come bozza attuale di riferimento.",
    copiedToast: "Testo copiato negli appunti.",
    compareBtn: "Confronta con precedente",
    diffSummary: "+{added} / -{removed} righe",
    diffNumsRemoved: "Numeri rimossi:",
    diffNumsAdded: "Numeri aggiunti:",
  },
  newProject: {
    title: "Nuova ricerca",
    nameLabel: "Nome",
    namePlaceholder: "Es. Analisi bilanci 2025, Ricerca storica...",
    descLabel: "Obiettivo (opzionale)",
    descPlaceholder: "Breve nota su cosa vuoi verificare o migliorare.",
    nameRequired: "Scrivi prima un nome per la ricerca.",
    createdToast: "Nuova ricerca creata. Ora importa i tuoi documenti.",
    confirmDelete:
      "Vuoi eliminare la copia di lavoro \"{name}\"?\nI tuoi file originali sul computer NON saranno toccati.",
    deletedToast: "Copia di lavoro eliminata.",
  },
  wizard: {
    title: "Collega il tuo account Google / Gemini",
    subtitle:
      "Nessuna chiave API, nessun abbonamento extra: usi il tuo account normale.",
    step1: "Controllo PC",
    step2: "Accesso Google",
    step3: "Verifica",
    privacyNote:
      "L'app non legge e non salva mai la tua password Google. Il collegamento avviene in sicurezza direttamente nel browser o in Antigravity.",
    browserTitle: "Gemini nel browser",
    browserDesc: "Sempre disponibile con il tuo normale account Google",
    badgeReady: "Pronto",
    agTitle: "Antigravity",
    agInstalled: "Rilevato su questo computer",
    agMissing: "Non rilevato (opzionale)",
    badgeInstalled: "Installato",
    badgeOptional: "Opzionale",
    docTitle: "Supporto file .doc legacy",
    docMac: "Attivo tramite convertitore integrato macOS",
    docLibre: "Attivo tramite LibreOffice",
    docBasic: "Salva i .doc come .docx oppure allegali in Gemini",
    badgeEnabled: "Attivo",
    badgeBasic: "Base",
    step2Intro1: "1.",
    step2Text1:
      "Apri Gemini nel browser e accedi una volta sola con il tuo account Google (resta collegato):",
    step2OpenBtn: "Apri Gemini e fai accesso",
    step2Intro2: "2.",
    step2Text2: "Scegli il modo che preferisci usare ogni giorno:",
    modeClipboardTitle: "Copia e incolla veloce",
    modeClipboardDesc: "Consigliato: un clic per copiare, incolli in Gemini.",
    modeExportTitle: "Allega file .md",
    modeExportDesc: "Ideale per ricerche lunghe con tanti documenti.",
    modeAgTitle: "Cartella in Antigravity",
    modeAgDesc: "Apri l'intera ricerca come workspace locale.",
    step3Intro: "Fai una prova di 10 secondi per essere sicuro che tutto funzioni:",
    testPhrase:
      "Ciao Gemini, confermami con una sola riga che sei pronto ad analizzare i miei documenti di ricerca in italiano.",
    copyTestBtn: "Copia frase di prova",
    goGeminiBtn: "Vai su Gemini",
    pasteTestLabel: "Incolla la risposta ricevuta da Gemini (facoltativo)",
    pasteTestPlaceholder:
      "Incolla qui la risposta breve di Gemini per confermare...",
    saveWithoutTest: "Salva senza prova",
    confirmConnected: "Conferma collegamento",
    alreadyVerified: "Ho già verificato",
    openedToast: "Gemini aperto nel browser: accedi col tuo account Google.",
    testCopiedToast: "Frase di prova copiata! Incollala in Gemini.",
    savedVerifiedToast: "Account Gemini collegato e verificato.",
    savedPrefsToast: "Preferenze salvate.",
  },
  kb: {
    navLabel: "Knowledge Base",
    title: "Knowledge Base personale",
    subtitle:
      "Salva una volta i tuoi lavori passati e richiamali in qualsiasi nuova ricerca.",
    searchPlaceholder: "Cerca per titolo, autore, anno, rivista o abstract...",
    importBibBtn: "Importa .bib / .ris / .csv",
    importFilesBtn: "Importa PDF / DOC",
    searchOnlineBtn: "Cerca online (OpenAlex)",
    emptyTitle: "La tua Knowledge Base è vuota",
    emptyDesc:
      "Importa un file bibliografico (.bib/.ris/.csv esportato da Google Scholar, ResearchGate o Zotero), aggiungi i PDF dal computer oppure cerca le pubblicazioni su OpenAlex.",
    badgePdf: "File locale",
    badgeCard: "Solo scheda",
    attachPdfBtn: "Allega PDF",
    openLinkBtn: "Apri link",
    previewBtn: "Anteprima",
    previewPlaceholder:
      "Seleziona una pubblicazione per leggere l'abstract o il testo estratto.",
    confirmRemove: "Rimuovere \"{title}\" dalla Knowledge Base?",
    removedToast: "Pubblicazione rimossa dalla Knowledge Base.",
    attachedToast: "File allegato ed estratto nella Knowledge Base.",
    importedToast: "Aggiunti {added} lavori alla Knowledge Base.",
    importedWithDupesToast: "Aggiunti {added} lavori ({dupes} duplicati saltati).",
    onlyDupesToast: "Già presenti nella Knowledge Base ({dupes} saltati).",
    openAlexTitle: "Cerca pubblicazioni online (OpenAlex)",
    openAlexSubtitle: "Catalogo scientifico pubblico, nessuna chiave API.",
    openAlexPlaceholder: "Nome autore (es. Mario Rossi), titolo o DOI...",
    openAlexSearchBtn: "Cerca",
    openAlexSearching: "Ricerca su OpenAlex...",
    openAlexEmpty: "Nessuna pubblicazione trovata per questa ricerca.",
    openAlexAddBtn: "Aggiungi selezionate ({count})",
    selectInGeminiTitle: "Lavori passati dalla Knowledge Base (opzionale)",
    selectInGeminiEmpty: "Nessun lavoro in KB — aggiungili dalla sezione Knowledge Base.",
    selectInGeminiSelected: "{count} selezionati",
  },
  publish: {
    heading: "Prepara pubblicazione e verifica",
    subtitle:
      "Controlli deterministici su DOI, URL e numeri, più archivio versionato HTML/PDF e BibTeX.",
    loadDraftBtn: "Carica ultima bozza",
    titleLabel: "Titolo del paper",
    titlePlaceholder: "Es. Analisi empirica di...",
    authorsLabel: "Autori",
    authorsPlaceholder: "Es. Mario Rossi, ...",
    affiliationLabel: "Affiliazione / Ente",
    affiliationPlaceholder: "Opzionale",
    keywordsLabel: "Parole chiave",
    keywordsPlaceholder: "separate da virgola",
    abstractLabel: "Abstract",
    abstractPlaceholder: "Breve riassunto del lavoro...",
    manuscriptLabel: "Manoscritto (Markdown)",
    manuscriptPlaceholder:
      "Scrivi o incolla qui il testo finale. Usa ## per i titoli, - per elenchi, | col | per tabelle.",
    verifyOnlineLabel: "Verifica DOI e URL online (OpenAlex / HTTP)",
    verifyBtn: "Esegui verifica",
    verifying: "Verifica in corso...",
    exportBtn: "Crea versione (HTML + .bib)",
    exporting: "Esportazione...",
    statusPass: "Verificato",
    statusWarning: "Attenzione",
    statusFail: "Da correggere",
    doisHeading: "DOI verificati ({count})",
    urlsHeading: "URL verificati ({count})",
    numericHeading: "Coerenza numeri e date",
    numericSummary: "{grounded} / {total} numeri trovati nei file sorgente",
    ungroundedLabel: "Controlla sui file originali:",
    noDois: "Nessun DOI rilevato.",
    noUrls: "Nessun URL esterno rilevato.",
    versionsHeading: "Versioni archiviate",
    versionsEmpty: "Nessuna versione pubblicata ancora.",
    openHtmlBtn: "Apri HTML / Stampa PDF",
    openPdfBtn: "Apri PDF (Typst)",
    templateLabel: "Modello",
    revealBtn: "Mostra file",
    exportedToast: "Salvata versione {version} con checksum SHA-256.",
    verifiedToast: "Verifica completata.",
    lintClean: "Check EN: 0 problemi",
    lintIssues: "Check EN: {count} avvisi",
    lintAutoFixBtn: "Auto-fix",
    lintFixedToast: "Corretti refusi, spazi doppi e parole ripetute.",
    lintLine: "R{line}",
    chartBtn: "Grafico SVG da tabella",
    chartHeading: "Grafico SVG generato",
    provenanceHeading: "Matrice di provenienza",
    blockedFailConfirm:
      "I controlli deterministici hanno trovato errori (DOI o URL non raggiungibili). Vuoi esportare comunque questa versione?",
  },
  settings: {
    navLabel: "Impostazioni",
    title: "Impostazioni e Profilo Autore",
    subtitle: "Imposta una volta i dati ripetitivi: si compilano da soli in Pubblica e Knowledge Base.",
    profileHeading: "Profilo autore predefinito",
    authorLabel: "Nome autore predefinito",
    authorPlaceholder: "Es. Mario Rossi",
    affiliationLabel: "Affiliazione / Ente predefinito",
    affiliationPlaceholder: "Es. Ricercatore indipendente",
    orcidLabel: "ORCID (opzionale)",
    orcidPlaceholder: "0000-0000-0000-0000",
    kbQueryLabel: "Ricerca predefinita OpenAlex",
    kbQueryPlaceholder: "Es. Mario Rossi",
    prefsHeading: "Workspace e lingua",
    autoLang: "Automatica (OS)",
    modeLabel: "Modalità Gemini preferita",
    saveBtn: "Salva impostazioni",
    savedToast: "Impostazioni salvate.",
    wizardBtn: "Apri wizard collegamento Gemini",
  },
  errors: {
    init: "Errore inizializzazione: {error}",
    openProject: "Errore apertura progetto: {error}",
    import: "Errore importazione: {error}",
    remove: "Errore rimozione: {error}",
    copy: "Errore copia: {error}",
    export: "Errore esportazione: {error}",
    save: "Errore salvataggio: {error}",
    openFile: "Errore apertura file: {error}",
    openFolder: "Impossibile aprire la cartella: {error}",
    openGemini: "Impossibile aprire Gemini: {error}",
    delete: "Errore eliminazione: {error}",
    generic: "Errore: {error}",
  },
  presets: {
    adversarial_review: {
      label: "Adversarial Review",
      shortDesc: "Trova errori, contraddizioni e punti deboli",
      prompt: `Agisci come un revisore critico ed esigente.
Esamina con attenzione i documenti qui sotto e produci un'analisi in italiano strutturata in questi punti:

1. Punti deboli e falle logiche: affermazioni non dimostrate, passaggi poco chiari, salti di ragionamento.
2. Contraddizioni tra i documenti: numeri, date, nomi o conclusioni che non combaciano (cita sempre il nome esatto del file).
3. Dati mancanti: quali prove, fonti o verifiche servirebbero per rendere il lavoro solido.
4. Rischi principali: ordinati per gravità (Alta / Media / Bassa).
5. Correzioni concrete: cosa modificare per primo.

Non inventare mai fatti o numeri che non compaiono nei documenti.`,
    },
    refinement: {
      label: "Refinement / Miglioramento",
      shortDesc: "Rende il testo più chiaro, rigoroso e leggibile",
      prompt: `Migliora e riorganizza il contenuto dei documenti di lavoro in un testo italiano chiaro, rigoroso e professionale.

Regole:
- Mantieni fedelmente tutti i dati, le date, i nomi e i numeri originali (non inventare nulla).
- Elimina ripetizioni, frasi ambigue o ridondanti.
- Usa titoli chiari, elenchi puntati dove aiutano la lettura e frasi dirette.
- Alla fine aggiungi una breve sezione "Dubbi da verificare" con eventuali passaggi ambigui trovati nei file originali.`,
    },
    data_check: {
      label: "Verifica dati e tabelle",
      shortDesc: "Controlla numeri, somme, date e incrocia i file",
      prompt: `Esegui una verifica puntuale di tutti i dati numerici, date, percentuali e tabelle presenti nei documenti.

Restituisci in italiano:
1. Controllo coerenza: confronta le stesse grandezze citate in file diversi e segnala eventuali discrepanze.
2. Anomalie o valori sospetti: campi vuoti, unità di misura incoerenti, totali che non tornano.
3. Tabella riassuntiva verificata: solo i dati certi con riferimento al file sorgente.
4. Cose da controllare sui file originali.`,
    },
    executive_summary: {
      label: "Sintesi esecutiva",
      shortDesc: "Riassunto breve con punti chiave e prossimi passi",
      prompt: `Scrivi una sintesi esecutiva in italiano chiara e diretta basata esclusivamente sui documenti allegati.

Struttura:
- In breve (massimo 5 righe)
- Fatti principali emersi (elenco puntato con riferimento al file)
- Punti aperti o incerti
- Prossimi passi consigliati (3-5 azioni concrete)`,
    },
    critical_questions: {
      label: "Domande critiche",
      shortDesc: "Prepara le obiezioni di un lettore esperto",
      prompt: `Immagina di essere un esperto indipendente chiamato a mettere alla prova questa ricerca.
Formula le 10 domande più difficili e pertinenti che faresti all'autore sulla base dei documenti.
Per ogni domanda indica:
- perché è importante
- quale documento o passaggio la fa nascere
- che tipo di risposta o dato servirebbe per chiuderla.`,
    },
    ablation: {
      label: "Ablation e Sensibilità",
      shortDesc: "Verifica cosa crolla se cade un'ipotesi o parametro",
      prompt: `Esegui un'analisi di ablation e sensibilità sui documenti allegati.
Per ogni ipotesi chiave, dataset o parametro principale:
1. Indica cosa succede alla conclusione se quell'ipotesi cade o varia di +/-20%.
2. Classifica la robustezza: Robusta / Sensibile / Fragile.
3. Evidenzia i punti di singola rottura (conclusioni rette da un solo numero o fonte non verificata).
Non inventare dati assenti dai documenti.`,
    },
    custom: {
      label: "Prompt libero",
      shortDesc: "Scrivi liberamente la tua richiesta",
      prompt: `Analizza i documenti allegati e rispondi in italiano citando sempre il nome del file di origine quando riprendi un dato.`,
    },
  },
};
