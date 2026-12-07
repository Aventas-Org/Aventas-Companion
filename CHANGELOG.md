# Changelog

All notable changes to **Aventas Companion** are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.2] - 2026-12-07

### Changed

- Redesigned layout across every page: compact sidebar, plain page headers, a single stat strip and a match table on Overview, sentence-case labels and lighter panels.
- Gaming Utilities shows game detection as one status row.

## [0.2.1] - 2026-12-07

### Fixed

- Release packaging: the Windows installer now ships with a signed update manifest, so the in-app updater works from this version on.

## [0.2.0] - 2026-12-07

### Added

- **Live match bar**: map, mode and score in the top bar while you play, read from the Riot Client on your PC (your own presence only).
- **Auto-sync after matches**: stats refresh on their own when a match ends, with an optional Windows notification.
- **Browser sign-in**: approve the app on aventasgaming.com instead of typing a password into it.
- **Offline mode**: your last synced stats stay readable without a connection.
- **Tray, start with Windows, single instance**: closing sends the app to the tray; a second launch focuses the running one.
- **Automatic updates**: signed updates from GitHub Releases, checked at start and every six hours.
- **Crash reports**: saved on your PC only, in Settings → Advanced, with copy and clear.
- **First-run setup**: account, startup and notification choices in three short steps.

### Changed

- Pages and the overlay load on demand; start-up JavaScript dropped from 338 kB to about 76 kB.
- Accessibility: readable text on accent buttons for every accent colour, contrast fixes, screen-reader names that match visible labels, keyboard scrolling.

### Developer

- Rust clippy and tests run in CI on Windows; a Playwright smoke and axe accessibility suite covers every page.
- Release workflow builds signed update packages and `latest.json`, and supports Azure Trusted Signing.

## [0.1.0-preview] - 2026-12-06

### Added

- **Valorant Tracker & Companion Views**: Added Live Tracker, Overview, Match History, Statistics, Insights, Performance, Benchmark, Grind Engine, Agent Mastery, Tournament Board, and Player Directory views.
- **Full Rank Tier & Diamond 1–3 Progression**: Added support for all 9 competitive rank tiers (Iron through Radiant), including Diamond 1–3 parsing, rank-up win estimation, and rank badge asset resolution.
- **12 Competitive Maps + Corrode**: Added map layouts, callouts, anchors, banners, and minimap indexing for all 12 competitive maps including Corrode.
- **Hit-Zone, Weapon & RR Analytics**: Added hit-distribution tracking, per-agent/per-map/weapon breakdowns, ACS/K/D/RR trend series, and a Practice Lab demo dataset for offline exploration.
- **Settings Data Tools**: Added local data export and clearing tools for `aventas.*` `localStorage` keys, plus Riot Games non-endorsement, privacy, and support disclosures.
- **Release & CI Tooling**: Added `LICENSE`, `CHANGELOG.md`, Tauri bundle metadata, `SHA256SUMS.txt` release checksum generation, and frontend lint/format CI gates.

### Security & Hardening

- **Tauri & IPC Hardening**: Pinned production API origin to `https://aventasgaming.com`, restricted sensitive IPC commands to the main window, enforced strict Content Security Policy (CSP), and kept bearer session tokens in Rust memory only.
- **Tournament Contract Validation**: Added strict validation for official tournament brackets, rejecting malformed scores, unknown statuses, and forged or mismatched payloads.

### Reliability

- **Offline & Error Resilience**: Added graceful offline and service-unreachable notices, retry actions in Player Directory, preserved last-known profile state during transient poll failures, and null-safe statistics/asset fallbacks.
