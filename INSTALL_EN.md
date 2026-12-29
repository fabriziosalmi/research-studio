# Installation & First-Run Guide — Research Studio (Windows & macOS)

Step-by-step instructions to run **Research Studio** from a private ZIP package **without paid code signing / notarization**.

---

## 1. Windows 10 & Windows 11 (recommended)

### Step 1 — Extract the ZIP
1. Save the `.zip` file to **Downloads** or **Documents**.
2. **Right-click** the `.zip` → **Extract All...** → **Extract**.
3. Do not launch the app from inside the ZIP preview; open the extracted folder first.

### Step 2 — Unblock the file (recommended)
1. Find `Research Studio.exe` (or the `.msi` / `-setup.exe` installer).
2. **Right-click** → **Properties**.
3. At the bottom, if you see **Unblock** (*"This file came from another computer"*), check it.
4. Click **Apply** → **OK**.

### Step 3 — First launch (Windows SmartScreen warning)
If you see the blue **"Windows protected your PC"** dialog:
1. Click **More info**.
2. Click **Run anyway**.
3. This is expected for privately shared unsigned builds and won't reappear after the first launch.

### Step 4 — If the window does not open on Windows 10
Tauri uses **Microsoft Edge WebView2** (preinstalled on Windows 11 and most updated Windows 10 systems). If missing, install the official **WebView2 Runtime (Evergreen Standalone)** from Microsoft and launch the app again.

### Step 5 — Windows Defender quarantine (only if triggered)
1. Open **Windows Security** → **Virus & threat protection** → **Protection history**.
2. Select `Research Studio.exe` → **Actions** → **Allow on device**.

---

## 2. Windows 7 note
- **Microsoft ended support for Windows 7** and WebView2 stopped at version 109 (Jan 2023).
- This desktop build targets **Windows 10/11** and **macOS**. For Windows 7, use the local browser-based fallback instead.

---

## 3. macOS
1. Extract the ZIP and drag `Research Studio.app` into **Applications**.
2. On first launch, if macOS reports an unverified developer:
   - **Right-click** `Research Studio.app` → **Open** → **Open**, **or**
   - Go to **System Settings** → **Privacy & Security** → click **Open Anyway**.

---

## 4. Connect your Google / Gemini account (no API key)
1. Open **Research Studio**. The language defaults to **English**, or **Italian** automatically if your OS locale is Italian. You can switch between **EN** and **IT** in the bottom-left sidebar at any time.
2. Click **Connect Gemini** and follow the 3-step wizard:
   - **Check PC**: verifies browser/local tools.
   - **Google sign-in**: opens `gemini.google.com` in your default browser (sign in once).
   - **Verify**: copy the short test phrase, paste Gemini's reply, and confirm.

---

## 5. Backups & updates
- **Data location**:
  - Windows: `Documents\ResearchStudio\`
  - macOS: `~/Documents/ResearchStudio/`
- **Originals are never modified**: every imported file is copied into `originals/` inside the project folder.
- **Backup**: copy `Documents\ResearchStudio` to an external drive.
- **Update**: close the app and replace the app folder with the new extracted build. All projects and reviews stay untouched.
