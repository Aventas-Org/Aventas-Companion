# Troubleshooting Guide

Solutions for common issues with **Aventas Companion** on Windows.

---

## Windows SmartScreen warning ("Windows protected your PC")

**Symptom:** Running `-setup.exe` or the `.msi` installer triggers a blue Windows Defender SmartScreen popup saying _"Windows protected your PC"_.

**Why it happens:** Preview builds (`0.1.0-preview`) are currently **unsigned** while code-signing infrastructure is finalized for public release.

**What to do:**

1. First, verify the installer's SHA256 hash against `SHA256SUMS.txt` from the [GitHub Release](https://github.com/Aventas-Org/Aventas-Companion/releases) page:
   ```powershell
   Get-FileHash .\Aventas-Companion_*_x64-setup.exe -Algorithm SHA256
   Get-Content .\SHA256SUMS.txt
   ```
2. If the hash matches, click **More info** on the SmartScreen dialog, confirm the app name, and click **Run anyway**.
3. **Important:** Do **not** attempt to bypass managed workplace, school, or IT-enforced security policies.

---

## WebView2 Runtime missing or blank window

**Symptom:** Aventas Companion fails to open, shows an error about Microsoft Edge WebView2, or opens to a blank white/dark window.

**Why it happens:** Aventas Companion is built with Tauri v2, which uses the **Microsoft Edge WebView2 Runtime** on Windows. It is pre-installed on Windows 11 and most updated Windows 10 systems, but may be missing on older or stripped-down installations.

**What to do:**

1. Download and install the **Evergreen Standalone Installer** for Microsoft Edge WebView2 Runtime from Microsoft's official WebView2 download page.
2. Restart Aventas Companion after installation completes.

---

## Riot RSO pending status / empty match history

**Symptom:** You signed into your Aventas account in **Live Tracker**, but your hero badge shows **"Riot access pending"** and **Match history** / **Agents** / **Maps** are empty.

**Why it happens:**

- Production VALORANT match ingestion requires approved Riot Games production API access and player-authorized Riot Sign On (RSO).
- Companion only displays verified records returned by `aventasgaming.com` and **never** invents or backfills fake match history when Riot data is absent.

**What to do:**

- No action is needed on your PC. Once Riot RSO linking is enabled for your account on `aventasgaming.com`, synced matches will populate automatically.
- In the meantime, you can explore **The Grind** (guest mode) or the **Demo:** workspaces to preview analytics layouts with sample data.

---

## Memory-only session on restart (asked to sign in again)

**Symptom:** Every time you close and reopen Aventas Companion, the top bar returns to **Guest session** and **Live Tracker** asks you to sign in again.

**Why it happens:** By design, your Aventas session bearer token is stored **only in native Rust process memory**. It is never written to disk, cookies, Windows Credential Manager, or `localStorage`. Closing the app permanently clears the token from memory.

**What to do:**

- This is expected security behavior. Sign in again via **Live Tracker** when starting a new desktop session.
- Remember that **Discord-only** website accounts cannot sign in with email/password yet; use an Aventas email/password account.

---

## VALORANT process detection ("VALORANT is not running" or "Detector unavailable")

**Symptom:** **Gaming Utilities** shows _"VALORANT is not running"_ even though Riot Client is open, or shows _"Windows game monitor unavailable"_.

**Why it happens:**

- Companion uses read-only Windows `ToolHelp32` process snapshots (`CreateToolhelp32Snapshot`) to look specifically for `VALORANT-Win64-Shipping.exe`—not the Riot Client launcher or Vanguard. It never injects into the game or reads game memory.
- Having only the Riot Client open does not count as an active game session.

**What to do:**

- Launch VALORANT itself (past the Riot Client play button) and wait a few seconds for the 5-second status poll to update.
- If you see _"Windows game monitor unavailable"_, check whether endpoint security software is blocking standard Windows process enumeration for unsigned apps, or restart Companion.

---

## Offline behavior & `aventasgaming.com` unreachable

**Symptom:** An **Offline** banner appears at the top of the window, or **Live Tracker** / **Tournaments** / **Player Directory** fail to load data.

**Why it happens:**

- When Windows reports no network connection, Companion displays the **Offline** banner and pauses live sync and tournament updates.
- If your PC is online but `aventasgaming.com` is temporarily unreachable (or rate-limited/under maintenance), API requests time out after 12 seconds.
- Companion **never** silently substitutes demo data for real account or tournament data during an outage.

**What to do:**

1. Check your internet connection and confirm you can reach `https://aventasgaming.com` in a browser.
2. Use the **Retry** button on the affected workspace once connectivity is restored.
3. If the issue persists, check for open service notices or file a report on [GitHub Issues](https://github.com/Aventas-Org/Aventas-Companion/issues).
