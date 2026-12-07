# Security Policy

## Supported Versions

Aventas Companion is currently in preview (`0.1.0-preview`). Security fixes are applied to the latest `main` branch and published in subsequent prerelease builds.

| Version                         | Supported                                |
| ------------------------------- | ---------------------------------------- |
| `0.1.0-preview` (latest `main`) | Yes                                      |
| Older preview builds            | No — please update to the latest release |

---

## Reporting a Vulnerability

**Please do not report security vulnerabilities through public GitHub Issues, pull requests, or discussions.**

If you discover a security issue in Aventas Companion (such as an IPC bypass, CSP weakness, credential exposure, or unsafe network behavior):

1. Open the repository's **Security** tab on GitHub and click **Report a vulnerability** (GitHub Private Vulnerability Reporting / Security Advisories) at:
   `https://github.com/Aventas-Org/Aventas-Companion/security/advisories/new`
2. Include:
   - A clear description of the vulnerability and potential impact.
   - Step-by-step reproduction instructions or a minimal proof of concept.
   - The Companion version / release tag and Windows version affected.

### Never include secrets or tokens

When submitting any security report—or any public bug report—**do not include**:

- Aventas account passwords or session bearer tokens
- Riot Games API keys, RSO tokens, or PUUIDs
- Personal email addresses, cookies, or unredacted environment/log dumps

---

## Security Architecture Summary

- **Memory-only authentication:** Website bearer tokens are held strictly in native Rust process memory (`src-tauri/src/platform_api.rs`) and are never exposed to React state, cookies, or `localStorage`.
- **Allowlisted HTTPS origin:** Native API calls are pinned to `https://aventasgaming.com` with no redirects, a 12-second timeout, and a 2 MiB response cap, restricted to the `main` window.
- **Strict Content Security Policy (CSP):** Configured in `src-tauri/tauri.conf.json` to restrict script, frame, object, and network origins.
- **Read-only OS integration:** Windows CPU, RAM, and `VALORANT-Win64-Shipping.exe` detection use read-only Windows APIs with zero process injection, game memory reading, or Vanguard interference.
- **Isolated overlay:** The click-through Practice overlay cannot access account or official website APIs.
