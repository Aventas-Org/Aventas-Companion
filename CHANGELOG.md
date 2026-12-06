# Changelog

All notable changes to **Aventas Companion** are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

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
