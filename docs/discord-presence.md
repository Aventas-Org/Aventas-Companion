# Discord Rich Presence

The Windows Companion runs a native background task that reads the signed-in player's VALORANT state and publishes it to the locally running Discord desktop client. It continues with Companion minimized or closed to the tray, independently of Aventas sign-in and WebView timers. The shipped public Application ID belongs to the existing Aventas bot (`1538783794142904410`); no bot token is bundled or needed. Discord controls the activity's application name.

## Testing the Windows build

1. Install the build containing this change and open Discord desktop and VALORANT on the same PC. Enable Discord's activity sharing in its privacy settings.
2. In Companion → Settings → General → Discord activity, leave **Show my game on Discord** enabled. The connection indicator should become **Connected to Discord** while VALORANT is open.
3. Join the Range. Expect `VALORANT · The Range` and `Practicing`. When Riot exposes your character, the agent is added.
4. Queue Swiftplay. Verify queuing, agent select, then `Swiftplay · <map>` and `In match · <agent> · <team score>`. Check Competitive, Unrated, Deathmatch, Team Deathmatch and a custom game too. Unknown queue IDs remain visible rather than being mislabeled as Competitive.
5. Minimize both apps and close Companion to its tray. Confirm the status keeps changing from another Discord profile/client. Normal activity updates are limited to one every 15 seconds; polling and reconnect attempts happen every five seconds after the previous operation completes.
6. Quit and reopen Discord, including starting Discord after Companion. Presence should recover automatically. Requests have three-second IPC deadlines; offline Discord cannot freeze Companion.
7. Disable sharing, restart Companion and verify it stays off. Re-enable it, exit VALORANT, and verify the old activity clears. Tray **Quit** ends the native process and closes its Discord pipe.

## Data and limitations

- Phases are menus, queuing, agent select, in match and Range practice. Buy/combat/spike phases are not supplied by the current source and are not fabricated. Team scores are not interpreted as round numbers.
- Local Riot APIs are read-only, loopback-only, proxy-free and reject redirects. Responses are capped at 2 MiB; credentials are never sent to the UI or logs.
- Own-agent enrichment reads the local client's entitlement token, pins requests to one of seven fixed Riot game-service hosts, uses normal TLS verification, and immediately discards other players' data. These client endpoints are unofficial and may change or become unavailable. No game memory, injection, automatic agent selection or opponent analytics are used.
- Agent names/client version come from the community `valorant-api.com` service over HTTPS, without Riot credentials. Metadata is refreshed hourly, failures back off for five minutes. Agent lookups run at most once per 15 seconds, except phase/map changes, and fail closed without reusing a failed lookup's agent.
- Map labels are a bundled public metadata snapshot from `https://valorant-api.com/v1/maps` (2026-12-07). Unknown maps fall back to their map identifier. Both Range path variants are supported.
- Discord receives only mode, map, phase, agent name and team scores. No Riot IDs, tokens, match IDs, party IDs, or opponent information are included.
- The preference is saved in the native app configuration directory as `discord-presence.json`. Invalid stored JSON disables sharing. The main window alone may read or update these settings; the overlay cannot.
- Discord activity visibility remains controlled by the user's Discord privacy/status settings. Browser/mobile Discord alone cannot accept the local Windows IPC connection.

Automated parser, payload, privacy selection and IPC protocol tests are included. A real Windows + VALORANT + Discord smoke test is required before calling this feature production-validated; compilation and a mock Discord pipe do not establish that the live Riot endpoints still return every field.
