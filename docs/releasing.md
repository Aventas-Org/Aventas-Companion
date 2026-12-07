# Releasing Aventas Companion

Installers are not code-signed. Windows SmartScreen shows "Windows protected
your PC" for new files until they build download reputation, so each release
follows the steps below to keep that warning as short-lived as possible.

## One-time setup

- Repository secret `TAURI_SIGNING_PRIVATE_KEY` holds the updater key. Without
  it, releases have no `latest.json` and installed apps cannot update.
  Keep an offline backup of the key: losing it means users must reinstall.

## Every release

1. Bump the version in `package.json`, `src-tauri/tauri.conf.json` and
   `src-tauri/Cargo.toml`, and add a `CHANGELOG.md` entry. Merge to `main`.
2. Tag the merged commit and push the tag: `git tag v0.3.0 && git push origin v0.3.0`.
   The version must be higher than every preview already published.
3. When the workflow finishes, check the release has:
   - the versioned `-setup.exe` and `.msi`
   - `Aventas-Companion-Setup.exe` (the website's download button points here)
   - `latest.json` and `SHA256SUMS.txt`
4. Submit `Aventas-Companion-Setup.exe` to Microsoft at
   <https://www.microsoft.com/en-us/wdsi/filesubmission>: choose **Software
   developer**, then **Incorrectly detected as malware/malicious** and mention
   the SmartScreen warning. This often clears the warning for that file within
   a few days. Each new version is a new file, so submit every release.
5. Install the release on a clean Windows PC and confirm an older install
   offers the update.

Preview builds from `main` are published as prereleases. They never reach
`releases/latest`, so they do not change what the website or the updater serve.
