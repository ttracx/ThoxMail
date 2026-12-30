<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/brand/thox-horizontal-on-dark.svg">
  <img src="assets/brand/thox-horizontal-on-light.svg" width="300" alt="THOX.ai">
</picture>

<img src="assets/app-icon/hicolor/128x128/apps/ai.thox.thoxmail.png" width="96" alt="The ThoxMail icon: a green chip with a white envelope at its core">

# ThoxMail

**Mail, calendar, contacts and tasks in one native Rust app, for people who want their mail on their own machine.**

[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)
[![Last commit](https://img.shields.io/github/last-commit/ttracx/ThoxMail)](https://github.com/ttracx/ThoxMail/commits/main)
[![THOX.ai](https://img.shields.io/badge/THOX.ai-05A451)](https://thox.ai)
[![Rust 1.95+](https://img.shields.io/badge/rust-1.95%2B-orange?logo=rust)](https://www.rust-lang.org)

</div>

ThoxMail is THOX.ai's mail client. It is a native, GPU-rendered program (no Electron, no web view)
for macOS, Windows, Linux, FreeBSD and the browser, with a ribbon, rules, a full calendar, and a
command line, control channel and MCP server that let your own agents drive it. It is based on
[MailCraft](https://github.com/UCSLabs/mailcraft) by the MailCraft contributors, with THOX.ai's
identity and TXF 5 design tokens.

**Status: pre-release source.** No ThoxMail build has been released. Sign in with Microsoft
works for reading a Microsoft 365 account; sending is not yet tested. See [Limits](#limits).

![The ThoxMail inbox, dark theme](docs/previews/mail-dark.png)

| | |
|---|---|
| ![The inbox, light theme](docs/previews/mail-light.png) | ![The calendar, week view](docs/previews/calendar-week-dark.png) |
| ![About ThoxMail](docs/previews/about-dark.png) | ![Accent choices, THOX green first](docs/previews/options-dark.png) |

The pictures show the invented sample mailbox (`--sample`).

## Quick start

```sh
git clone https://github.com/ttracx/ThoxMail
cd ThoxMail
cargo run --release -p thoxmail -- --sample
```

`--sample` opens an invented mailbox and keeps nothing. More: [docs/QUICKSTART.md](docs/QUICKSTART.md).

## What it does

- **Mail:** IMAP and SMTP over TLS, JMAP, Exchange servers; conversations, flags, categories, rules, search, drafts, signatures.
- **Calendar, people, tasks:** recurring meetings, invitations, reminders, contacts and to-dos.
- **Private by construction:** nothing in a message runs, remote pictures load only when you ask, passwords stay in the system's credential store. No telemetry.
- **Agents:** every action is a command, open to the CLI, the control channel and MCP ([docs/mcp.md](docs/mcp.md)).
- **THOX look:** TXF greys in light, dark and high contrast, with THOX green (#05A451) as the default accent.

## Limits

- **Microsoft sign-in is lightly tested.** On macOS, one live Microsoft account signed in and downloaded mail on 2026-12-30. Sending, personal accounts and other systems have not been tried. Microsoft's page shows the app as "THOX.ai Mail Client". It has no verified publisher, so in other organisations an administrator has to approve it.
- **Google sign-in is off** until THOX.ai registers its own app. MailCraft's registrations are not shipped. IMAP with an app password works by design; it was not tested against a live account for this fork.
- **No update channel.** The updater asks only this repository, and no release key is set, so nothing installs itself.
- **No report relay.** Problem reports open on GitHub; none go to MailCraft's servers.
- **Android** is renamed and rethemed in source but has not been built, and its screenshot baselines are still upstream's.

## Repository layout

| Path | What |
|---|---|
| `apps/` | Desktop app, CLI, browser build, Android app |
| `crates/` | Model, protocols, engine (every command), MCP, egui interface |
| `assets/brand/`, `assets/app-icon/` | THOX.ai lockups and the ThoxMail icon |
| `crates/ui-egui/src/theme*` | Design tokens and accents |
| `tools/rebrand/` | The repeatable upstream-to-ThoxMail rename |
| `packaging/`, `xtask/` | Installers and workspace checks |

## Documentation

[Quick start](docs/QUICKSTART.md) · [User guide](docs/USER_GUIDE.md) · [Development](docs/DEVELOPMENT.md) · [What comes from upstream](docs/UPSTREAM.md) · [Ecosystem map](docs/ecosystem_map.md) · [Privacy](PRIVACY.md) · [Security](SECURITY.md)

[Releases](https://github.com/ttracx/ThoxMail/releases) (none yet) · Agents: start at [.agents/HANDOFF.md](.agents/HANDOFF.md).

## License

Code: [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. The THOX.ai and ThoxMail
names, logos and icons are trademarks of THOX.ai LLC and are not covered: [TRADEMARKS.md](TRADEMARKS.md),
[NOTICE.md](NOTICE.md). ThoxMail is not affiliated with or endorsed by UCS Labs.

**Your AI. Your Data. Your Rules.™**
