# Signed Companion update preparation

This is a packaging rehearsal, not a released in-app updater. Existing automatic unsigned preview releases remain unchanged. The native Tauri updater dependency, reviewed Cargo.lock, pinned public key in shipping builds, explicit installation UI and end-to-end Windows acceptance are subsequent gates. No candidate produced here is automatically published or installed.

## Owner setup (before running the manual workflow)

1. On a trusted developer machine with npm dependencies installed, run `npm run tauri signer generate -- -w ~/.tauri/aventas-updater.key`. Choose a strong password and store the private key and recovery copy securely. Do not paste it in chat, commit it, or send it to logs.
2. Create GitHub environment `companion-signed-updates` with main-only branch restrictions and required reviewers where supported. Add environment variable `TAURI_UPDATE_PUBLIC_KEY` (the contents of the .pub file), and environment secrets `TAURI_SIGNING_PRIVATE_KEY` (key contents) and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. The public key is the permanent trust anchor; do not rotate it casually.
3. Review that the configured version is strictly newer than all installed versions intended to receive the candidate. Preview builds have run-number-derived versions; migrate them with a deliberately higher stable version (for example a new minor or major), not a lower patch.
4. After the workflow is merged, dispatch **Signed update candidate (manual rehearsal)** on main. It builds a signed NSIS package and constructs a candidate latest.json. It cannot publish GitHub Releases. The output manifest is a proposal for a future signed-v<version> release, so its URL is not live yet. Workflow artifacts in a public repository may be accessible to readers; never place secrets in them.

## Release gates

- Add official tauri-plugin-updater and commit a Cargo-resolved lockfile; existing locked CI must pass.
- Embed the verified public key in shipping builds, use a stable signed-only update endpoint, and ensure legacy unsigned releases cannot replace its manifest.
- Validate signatures using a real installed updater; test modified installers, wrong keys, stale versions, unavailable feeds, offline/retry and an update during gameplay. The manifest generator checks packaging shape only, not cryptographic authenticity.
- Keep automatic check/download separate from user-approved installation; defer restart while VALORANT is running.
- Windows Authenticode publisher signing is separate from Tauri updater signing.
- Use a protected release publication flow with immutable version/tag, exact-head checks and successful artifact verification; do not publish this rehearsal artifact until all gates are met.
