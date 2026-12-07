# Getting Started with Aventas Companion

Welcome to **Aventas Companion** — your competitive desk for Windows. This guide walks through your first launch, exploring Practice lab demo data, connecting an Aventas account, using Live Tracker, and enabling the click-through Practice overlay.

---

## 1. First-run guest experience

When you open Aventas Companion for the first time, it starts in **Guest session** mode (shown in the top bar). You do not need to sign in to explore the app:

- **Overview** — Displays your current connection state, local VALORANT process status, and quick navigation across workspaces.
- **Tournaments** — Read-only view of official public Aventas tournament brackets, teams, scores, and champions synced from `aventasgaming.com`.
- **Player Directory** — Search and view players who have explicitly opted in to public profile visibility on Aventas.
- **Gaming Utilities** — Live read-only Windows CPU and RAM gauges alongside local VALORANT game process detection and an observation timer.
- **Settings** — Customize your theme/appearance, manage local browser preferences (`localStorage`), export local data, or clear the static asset cache.

> **Keyboard shortcuts:** Press `Ctrl+K` at any time to open **Quick jump** (Command Palette) and jump between pages, or press `Ctrl+/` (or `?`) to view all keyboard shortcuts.

---

## 2. Practice lab & demo data

Before connecting an account—or while Riot RSO integration is pending—you can explore Companion's analytics layouts using clearly labeled simulated data:

- **The Grind (Guest mode)** — Shows a deterministic **Sample data** record (marked with a `Sample data` badge) so you can preview rank progression, agent mastery, map pool breakdowns, daily check-ins, and session coaching.
- **Demo workspaces** — Sidebar items prefixed with **Demo:** (`Round Analysis`, `Benchmark`, `Insights`, `Matches`, `Statistics`) use simulated fixtures so you can test layouts and charts without real match history.

Companion **never** mixes simulated demo numbers with verified account records. If you sign in and have no synced matches yet, you will see an explicit empty state rather than placeholder stats.

---

## 3. Connecting an Aventas account

To view your personal synced records and manage account visibility:

1. Open **Live Tracker** from the left sidebar (or use `Ctrl+K` and type `Live Tracker`).
2. Enter the **email address** and **password** for your `aventasgaming.com` account.
   - Need an account? Visit [aventasgaming.com](https://aventasgaming.com) to register.
   - _Note:_ Accounts created exclusively via Discord OAuth cannot sign in with email/password yet; a browser/device authorization flow is planned for a future release.
3. Click **Connect Aventas account**.
4. Once verified, the top bar updates from **Guest session** to **Account connected**.

### How your session is handled

- Your bearer token is held **strictly in native Rust process memory**—never in React state, cookies, `localStorage`, or disk.
- Because the session is memory-only, **restarting the app requires signing in again**.
- Clicking **Sign out** (in Live Tracker or Settings) notifies `aventasgaming.com` when reachable and clears the in-memory token immediately.

---

## 4. Using Live Tracker

Once connected, **Live Tracker** displays your official account records synchronized by `aventasgaming.com` across six tabs:

- **Summary** — High-level performance metrics, current/peak rank badge, and recent form.
- **Match history** — Filterable archive of verified matches by map, agent, queue, or outcome (`Win` / `Loss`).
- **Agents** — Per-agent win rate, K/D, ACS, and headshot percentage.
- **Maps** — Map-by-map performance breakdown.
- **Progress** — Rank rating (RR) and progression over time.
- **Insights** — Actionable performance takeaways derived from your synced matches.

> **Riot access pending:** If your Aventas account is connected but Riot RSO / backend match ingestion is not yet linked or approved, Live Tracker displays **"Riot access pending"** and empty archive states. See [Troubleshooting](troubleshooting.md#riot-rso-pending-status) for details.

---

## 5. Using the Practice Overlay

Aventas Companion includes an optional, read-only **Practice overlay** for Windows:

1. Navigate to **Gaming Utilities** in the sidebar.
2. Locate the **Practice overlay** panel.
3. Read and check the acknowledgment box confirming that the overlay displays simulated historical statistics only (not live match data or verified Riot history).
4. Click **Show preview overlay** (and **Hide preview overlay** when you want to close it).

### Important overlay safeguards

- **Always click-through:** Native Windows click-through is applied before the overlay is shown, so mouse clicks always pass through to VALORANT. If Windows cannot enable click-through, the overlay will remain hidden.
- **No game interference:** The overlay cannot access your Aventas account, official website APIs, game memory, or live opponent statistics, and it never alters gameplay inputs.

---

## Next steps

- Hit a snag? Check the [Troubleshooting Guide](troubleshooting.md).
- Found a bug or have a suggestion? Open an issue on [GitHub Issues](https://github.com/Aventas-Org/Aventas-Companion/issues).
