# Aventas Companion

A VALORANT stats tracker for Windows, written in Rust. It signs in with your Aventas account and shows matches, agents, maps and rank progress from the Aventas website's Companion API.

![Overview with sample data](docs/screenshots/overview.png)

## Status

- **The live API is open to listed testers only.** The website answers `/api/companion/*` with 404 unless the member's confirmed email is in its `COMPANION_TESTERS` secret. Everyone else sees "Companion isn't open yet" and can browse sample data.
- **There are no real matches yet.** They depend on Riot's production API and RSO approval, handled on the website. The app needs no change when they arrive.
- **The Live page isn't a live scoreboard.** Riot offers no feed of a match being played and bans looking up opponents beforehand, so the page adds each of your matches once it ends.

- **The Discord status is off in builds without an application ID.** Set the repository variable `AVENTAS_DISCORD_APP_ID` to the ID of a [Discord application](https://discord.com/developers/applications). It isn't a secret. The application's name is what Discord shows.
- **Aventas Pro isn't on sale.** The app reads Pro status and the chosen accent, title and badge from the website. The match score is for everyone; the reasons behind it are for Pro.

## Layout

| Path | What it holds |
| --- | --- |
| `crates/core` | API client, browser sign-in, settings, match review, the Grind, recaps, Discord status, game detection, game art, signed updates. No UI. |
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

This also records what the website's match review and Grind rules make of the sample matches. The tests check that `review.rs` and `grind.rs` in `crates/core` agree, so run it after changing either side.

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

One-time setup, on your own Windows PC: run `scripts/make-update-key.ps1`. It makes the key that signs updates and walks you through adding both halves to this repository's Actions settings: the variable `AVENTAS_UPDATE_PUBLIC_KEY` and the secret `AVENTAS_UPDATE_SECRET_KEY`. Keep the key backed up and private. If it is lost, installed copies can't update.

For each release:

1. Raise `version` in `Cargo.toml` and say what changed in `CHANGELOG.md`. Players see that list.
2. Merge it into `main`. CI builds and signs the installer, then drafts a release.
3. Publish the draft on GitHub. Until then nobody gets it.

Installed copies look for a new version when they open and every three hours, then offer it. Copies built before the key was added can't update themselves and need the installer once.

The installer isn't Authenticode-signed, so Windows SmartScreen warns about it on first install. Fixing that needs a code-signing certificate.

---

Aventas Companion isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games and all associated properties are trademarks or registered trademarks of Riot Games, Inc.
