# Aventas Companion

**Your competitive desk for Windows.** A personal workspace for verified
VALORANT performance, Aventas tournament brackets, opted-in public player
profiles and local system monitoring.

Aventas Companion is a [Tauri v2](https://tauri.app/) desktop application
built with React, TypeScript and Rust. It is part of the Aventas platform
alongside [the website](https://github.com/Aventas-Org/Aventas-website) and
[tournament Discord service](https://github.com/Aventas-Org/Aventas-tournaments).

## Windows installation (Preview)

1. Open [Companion Releases](https://github.com/Aventas-Org/Aventas-Companion/releases) and select the latest Windows preview release.
2. Under **Assets**, download the Windows x64 installer ending in `-setup.exe` (or the `.msi` alternative installer) along with `SHA256SUMS.txt`.
3. **Verify the SHA256 checksum** before running the installer:
   ```powershell
   Get-FileHash .\Aventas-Companion_*_x64-setup.exe -Algorithm SHA256
   Get-Content .\SHA256SUMS.txt
   ```
   Confirm the computed hash matches the corresponding entry in `SHA256SUMS.txt`.
4. Run the installer. Because preview builds are currently **unsigned**, Windows Defender SmartScreen may display _"Windows protected your PC"_:
   - Click **More info**, verify the filename, and click **Run anyway**.
   - Do **not** bypass managed workplace or school security policies; public releases will use proper code signing.
5. Launch **Aventas Companion** from the Start menu. See [Getting Started](docs/getting-started.md) for a walkthrough of guest mode, Practice lab, Live Tracker, and the Overlay, or check [Troubleshooting](docs/troubleshooting.md) if you hit an issue.

Every successful push to `main` publishes a GitHub prerelease after the frontend and native tests and Windows build pass. The preview tag and installer share a numeric version. Pull request builds are available as [Actions artifacts](https://github.com/Aventas-Org/Aventas-Companion/actions/workflows/build-windows.yml).

## Features

| Workspace                                          | Data source                                       | Status                                           |
| -------------------------------------------------- | ------------------------------------------------- | ------------------------------------------------ |
| Home                                               | Website account + public events + Windows process | Preview                                          |
| Live Tracker                                       | Authenticated website Companion API               | Preview; data may be empty pending Riot approval |
| Match archive, agents, maps, progression, insights | Authenticated owner-only website API              | Preview                                          |
| Tournaments + full brackets                        | Official public website D1 snapshots              | Preview, read-only                               |
| Player directory                                   | Explicitly opted-in website profiles              | Preview                                          |
| Account visibility                                 | Website account owner privacy API via Settings    | Preview                                          |
| Gaming utilities                                   | Windows read-only CPU, RAM and process APIs       | Preview                                          |
| Practice lab                                       | Clearly labeled simulated fixtures                | Demo                                             |
| Overlay                                            | Historical self-only sample HUD                   | Demo, opt-in                                     |

The website owns official event registrations, matchups, scores and results.
The Discord bot publishes organizer-approved official brackets; the desktop
client **never** invents competing tournament records.

The production VALORANT ingestion pipeline still requires approved Riot access
and player consent. Companion does not inject into VALORANT, inspect memory,
scrape opponents or bypass Vanguard. The test build is functional without
a Riot token, but real gameplay history may be empty until account linking
is approved.

## Development

On Windows with Node.js 24+, a Rust MSVC toolchain and Tauri Windows prerequisites:

```powershell
npm ci
npm test
npm run build
cargo test --locked --manifest-path src-tauri/Cargo.toml
npm run tauri:dev
```

To package a local Windows installer:

```powershell
npm run tauri:build
```

The frontend is **not** a standalone authenticated web client: the website
transport and session token are intentionally handled in Rust native commands.
Running only `npm run dev` does not provide the native API and process detector.

## Documentation and support

- [Getting Started Guide](docs/getting-started.md) — guest mode, Practice lab, connecting your Aventas account, Live Tracker, and Overlay.
- [Releasing](docs/releasing.md) — release steps, including the Microsoft submission that shortens the SmartScreen warning.
- [Troubleshooting Guide](docs/troubleshooting.md) — SmartScreen, WebView2 runtime, Riot RSO pending status, session persistence, VALORANT process detection, and offline behavior.
- [Security Policy](SECURITY.md) — how to report vulnerabilities responsibly without exposing tokens or secrets.
- [GitHub Issues](https://github.com/Aventas-Org/Aventas-Companion/issues) — report bugs or request features.

## Privacy & Data Handling

- **Memory-only bearer token:** Your Aventas session bearer token is stored strictly in native Rust process memory (`src-tauri/src/platform_api.rs`), never in React state, cookies, or disk. Signing out or closing the app clears it immediately.
- **Local storage (`localStorage`):** Only non-sensitive preferences and local UI state are stored in `localStorage` (theme/appearance settings, Grind check-ins and mode filter, and a cached VALORANT static asset index). You can export or clear local data anytime in **Settings**.
- **Network endpoints:**
  - `aventasgaming.com` — allowlisted HTTPS API for Aventas account authentication, synced tracker records, official tournaments, and opt-in public player profiles.
  - `valorant-api.com` (and `media.valorant-api.com`) — public, unauthenticated static VALORANT agent, map, weapon, and rank artwork/metadata.
- **Privacy controls:** The overlay cannot access account or official website APIs. Opt-in public profiles never expose email addresses, PUUIDs, or private individual matches, and visibility can be toggled in **Settings** with server-confirmed consent. Losing network access never silently substitutes demo statistics for real data.

## Architecture

- `src-tauri/src/platform_api.rs` — reviewed, allowlisted HTTPS APIs, native memory-only website session, public tournament browser opener.
- `src-tauri/src/process.rs` and `system_metrics.rs` — read-only Windows OS queries; no game state access.
- `src/pages/` — data-driven workspaces and explicit offline/empty states.
- `src/components/WorkspaceUI.tsx` — shared Aventas presentation primitives.
- `src/services/tournamentContract.mjs` — official bracket payload validator.
- `docs/platform-release-gates.md` — coordinated website/bot/desktop rollout.
- `docs/companion-design-system.md` — design rationale and Windows test plan.

## Current external release gates

- **Riot RSO / production VALORANT API** — application access, player consent
  and approved backend match ingestion.
- **Public distribution** — signed installer, staged website/tournament
  acceptance and real Windows smoke tests.

Track outstanding work in [GitHub Issues](https://github.com/Aventas-Org/Aventas-Companion/issues).

## Legal

Aventas Companion isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.

### Discord activity

Companion can share your current VALORANT map, mode, phase, team score and available own-agent details with Discord desktop while running in the system tray. Control sharing under **Settings → General → Discord activity**. See [setup, acceptance checks and source limitations](docs/discord-presence.md).
