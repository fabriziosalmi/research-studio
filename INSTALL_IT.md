# Guida di installazione e primo avvio — Research Studio (Windows e macOS)

Questa guida spiega passo per passo come aprire **Research Studio** partendo dallo ZIP ricevuto, **senza firma digitale commerciale** (quindi il sistema operativo mostrerà un normale avviso di sicurezza al primo avvio).

---

## 1. Windows 10 e Windows 11 (consigliato)

### Passo 1 — Estrai lo ZIP
1. Salva il file `.zip` in una cartella comoda (es. **Download** o **Documenti**).
2. Fai **clic destro** sul file `.zip` → **Estrai tutto...** → **Estrai**.
3. Non avviare il programma direttamente dall'interno dello ZIP: entra prima nella cartella estratta.

### Passo 2 — Rimuovi il blocco di sicurezza di Windows (consigliato)
1. Dentro la cartella estratta, trova `Research Studio.exe` (oppure il file installer `.msi` / `-setup.exe`).
2. Fai **clic destro** sul file → **Proprietà**.
3. In basso, se vedi la casella **Annulla blocco** (accanto a *"Il file proviene da un altro computer"*), metti la spunta.
4. Clicca **Applica** → **OK**.

### Passo 3 — Primo avvio (avviso SmartScreen)
Se appare la schermata blu **"Windows ha protetto il PC"**:
1. Clicca la scritta sottolineata **Ulteriori informazioni**.
2. Clicca il pulsante **Esegui comunque**.
3. Questo avviso è normale per le app distribuite privatamente senza certificato a pagamento. Al secondo avvio non apparirà più.

### Passo 4 — Se l'app non si apre su Windows 10
Tauri utilizza **Microsoft Edge WebView2** (già presente su Windows 11 e sulla quasi totalità dei Windows 10 aggiornati). Se manca:
- Scarica e installa il **WebView2 Runtime (Evergreen Standalone)** direttamente dal sito ufficiale Microsoft, poi riapri `Research Studio.exe`.

### Passo 5 — Windows Defender (solo se blocca l'eseguibile)
1. Apri **Sicurezza di Windows** → **Protezione da virus e minacce** → **Cronologia protezione**.
2. Se `Research Studio.exe` è stato messo in quarantena, selezionalo → **Azioni** → **Consenti nel dispositivo**.

---

## 2. Nota importante su Windows 7
- **Microsoft ha terminato il supporto a Windows 7** e al componente WebView2 (fermo alla versione 109 di gennaio 2023).
- Su Windows 7 questa versione desktop di Research Studio **potrebbe non avviarsi o non collegarsi correttamente**.
- Se il PC usa Windows 7, avvisa Fabrizio per valutare la variante web locale apribile nel browser.

---

## 3. macOS (per test o uso su Mac)
1. Estrai lo ZIP e trascina `Research Studio.app` dentro **Applicazioni**.
2. Al primo avvio, se compare *"Impossibile verificare lo sviluppatore"*:
   - Fai **clic destro** su `Research Studio.app` → **Apri** → **Apri**.
   - Oppure vai in **Impostazioni di Sistema** → **Privacy e sicurezza** → clicca **Apri comunque**.

---

## 4. Primo utilizzo: collegare il tuo account Google / Gemini
Non serve nessuna **chiave API** e nessun abbonamento extra.

1. Apri **Research Studio**. La lingua si imposta da sola in **Italiano** se il computer è in italiano (puoi cambiarla in basso a sinistra tra **EN** e **IT**).
2. Clicca **Collega Gemini** (in alto a destra o in basso a sinistra).
3. Segui i 3 passaggi guidati:
   - **Controllo PC**: verifica automaticamente cosa è disponibile.
   - **Accesso Google**: apre `gemini.google.com` nel tuo browser normale; fai login una volta sola col tuo account Google.
   - **Verifica**: copia la frase di prova, incollala in Gemini, incolla la risposta e conferma.

---

## 5. Come lavorare in sicurezza
1. Clicca **Nuova ricerca** e dai un nome al progetto.
2. Trascina dentro la finestra i tuoi file (`xls`, `xlsx`, `doc`, `docx`, `pdf`, `csv`, `txt`) oppure clicca **Importa file**.
3. **I tuoi file originali sul computer non vengono mai modificati**: l'app lavora sempre su una copia sicura salvata in:
   - **Windows**: `Documenti\ResearchStudio\<nome-progetto>\`
   - **macOS**: `~/Documents/ResearchStudio/<nome-progetto>/`
4. Nella scheda **Chiedi a Gemini**:
   - Scegli il tipo di analisi (es. *Adversarial Review*, *Refinement*, *Verifica dati*).
   - Clicca **Copia tutto** → **Apri Gemini** → incolla nella chat (`Ctrl+V` su Windows, `⌘V` su Mac).
   - Se la ricerca è molto lunga, usa i pulsanti **Parte 1/N**, **Parte 2/N** oppure esporta **File .md** e trascinalo in chat.
5. Incolla la risposta ricevuta in **Salva la risposta** → **Salva nello storico**.

---

## 6. Aggiornamenti e backup
- **Backup**: basta copiare l'intera cartella `Documenti\ResearchStudio` su chiavetta USB o disco esterno.
- **Aggiornamento**: chiudi l'app, sostituisci la vecchia cartella con il nuovo ZIP estratto. Tutte le tue ricerche restano intatte perché vivono in `Documenti\ResearchStudio`.
