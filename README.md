# Aventas Companion

A VALORANT stats tracker for Windows, written in Rust. It signs in with your Aventas account and shows matches, agents, maps and rank progress from the Aventas website's Companion API.

![Overview with sample data](docs/screenshots/overview.png)

## Status

- **The live API is open to listed testers only.** The website answers `/api/companion/*` with 404 unless the member's confirmed email is in its `COMPANION_TESTERS` secret. Everyone else sees "Companion isn't open yet" and can browse sample data.
- **There are no real matches yet.** They depend on Riot's production API and RSO approval, handled on the website. The app is ready for them: Settings and Overview offer to connect VALORANT as soon as the website says it is open.
- **The Live page isn't a live scoreboard.** Riot offers no feed of a match being played and bans looking up opponents beforehand, so the page adds each of your matches once it ends.

- **The Discord status belongs to the "Aventas Tracker" application.** Its name and icon are set in the [Discord developer portal](https://discord.com/developers/applications). It works without signing in, for as long as the app is open.
- **Aventas Pro isn't on sale.** The app reads Pro status and the chosen accent, title and badge from the website. The match score is for everyone; the reasons behind it are for Pro.

## Layout

| Path | What it holds |
| --- | --- |
| `crates/core` | API client, browser sign-in, settings, match review, the Grind, recaps, Discord status, game detection, game art, updates. No UI. |
| `crates/app` | The window, built with [egui](https://github.com/emilk/egui), plus tray, startup and link handling. |
| `installer` | Inno Setup script for a per-user installer. |
| `scripts` | Fixture capture, installer build and Windows smoke test. |

## Develop

Needs a current stable Rust. Windows is the only supported platform, but the app also opens on Linux for UI work.

```sh
cargo run                      # open the app
cargo test --workspace         # everything, including UI tests
AVENTAS_SHOTS=out cargo test -p aventas-companion --test screens   # also save a picture of each screen
AVENTAS_ART=cache AVENTAS_SHOTS=out cargo test -p aventas-companion --test screens   # the same, with game art
```

Debug builds read `AVENTAS_SITE` to use a local website, for example `AVENTAS_SITE=http://127.0.0.1:8788`. Release builds always use `https://aventasgaming.com` and refuse plain HTTP.

After the website's Companion API changes, recapture its responses and run the tests. They fail if this client can no longer read them:

```sh
bun scripts/capture-api-fixtures.ts ../Aventas-website
```

After a change to how the website reads Riot's matches or answers about teammates, do the same with `scripts/capture-riot-fixtures.ts`.

The first script also records what the website's match review and Grind rules make of the sample matches. The tests check that `review.rs` and `grind.rs` in `crates/core` agree, so run it after changing either side.

Before a release, go through [the checks to do by hand on a Windows PC](docs/test-on-your-pc.md).

## Privacy and fair play

- Game detection reads the names of running programs. It never opens, reads or changes the game.
- The sign-in token is kept in Windows Credential Manager. It is only sent to the Aventas website.
- Goals and settings are kept on this computer only.
- The Discord status goes to the Discord app on the same computer while VALORANT is open. It never includes rank or stats, and Settings can turn it off.
- Pictures to share are drawn on this computer and only show the player's own results. Nothing is posted: the player copies or saves the picture.
- Agent, map and rank pictures are downloaded from [valorant-api.com](https://valorant-api.com), the community index the website also uses, and kept in `%LOCALAPPDATA%\Aventas Companion\art`. No account details are sent. Without them the app shows names only.
- Sign-in happens in the browser, so the app never sees a password. The website ends each session after 30 days.

## Release

For each release:

1. Raise `version` in `Cargo.toml` and say what changed in `CHANGELOG.md`. Players see that list.
2. Merge it into `main`. CI builds the installer, then drafts a release.
3. Publish the draft on GitHub. Until then nobody gets it.

Installed copies look for a new version when they open and every hour, then offer it in the app, or in a small window on the desktop when the app is out of sight. Copies older than 0.2.3 can't update themselves and need the installer once.

An installer is only run if its SHA-256 matches the one in the release's `latest.json`. Both come from this repository's releases over HTTPS, so anyone who can publish a release here can update every copy: keep write access to few people, with two-factor sign-in.

Optional: `scripts/make-update-key.ps1` makes a free signing key and walks you through adding it to the Actions settings. Copies built after that only accept updates signed with it, so if the key is lost they can't update.

The installer isn't Authenticode-signed, so Windows SmartScreen warns about it on first install. Fixing that needs a code-signing certificate.

---

Aventas Companion isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games and all associated properties are trademarks or registered trademarks of Riot Games, Inc.
