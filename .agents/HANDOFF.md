# Agent Handoff: ThoxMail

Last verified: 2026-12-30 by Odette Lark
Policy: THOX-REPO-001 v1.0

## Status
- Done: renamed from MailCraft `c45f0fd`; THOX icon and lockups; TXF 5 greys and THOX green default accent in desktop, web and (source only) Android; upstream client id, report relay and release keys removed; new Windows installer codes; docs.
- Done 2026-12-30: Microsoft app registered and its id set; Issues turned on.
- In progress: nothing.
- Next: see the queue.

## Key files
| Path | Role |
|---|---|
| `tools/rebrand/rebrand.py` | the repeatable upstream rename |
| `crates/ui-egui/src/theme.rs`, `theme/accent.rs` | tokens and accents |
| `crates/ui-egui/src/theme_contrast_tests.rs` | contrast gate |
| `assets/brand/`, `assets/app-icon/source/thoxmail.svg` | marks |
| `.cargo/config.toml` | Microsoft client id (THOX.ai's); Google ids and relay, empty |
| `crates/net/src/update.rs` | update repository and release keys |

## Conventions
- Naming: ThoxMail in text, `thoxmail` in code, `ai.thox.thoxmail` for app ids.
- Commit style: one line of what changed; `[skip ci]`, since GitHub Actions are not used.
- Test command: `XTASK_CI_ONLY=test cargo xtask ci` (not as root: two `drag_out` tests need an ordinary user).
- Build command: `cargo run --release -p thoxmail -- --sample`

## Decision log
| Decision | Why |
|---|---|
| Rename the crates too, by script | one deterministic step keeps upstream merges workable |
| Keep the "MailCraft" labels in file formats | they are format bytes; changing them breaks opening and published vectors |
| Ship THOX.ai's Microsoft client id, never upstream's | registered 2026-12-30 in the THOX.ai LLC directory; upstream's is another program's |
| Registration named "THOX.ai Mail Client" | Entra refused "ThoxMail" ("is not allowed", no reason given); name chosen by Tommy 2026-12-30 |
| Empty release keys | upstream's keys would let their releases install over ThoxMail |
| #047C3D as the light accent | TXF's action shade; #05A451 fails 4.5:1 on white |
| Theme follows the system | TXF defines light and dark; the owner's desktop decides |
| Icon: chip with envelope core | the ThoxWork pattern; approved by Tommy 2026-12-30 |

## Validation
Run on Linux x86_64, 2026-12-29, on this tree.

| Check | Result |
|---|---|
| `cargo test --workspace --no-fail-fast` as root, with a made-up client id | 19,006 passed, 2 failed, 51 ignored |
| Those 2 (`drag_out_tests`, which need file permissions root ignores) as an ordinary user | passed |
| clippy `-D warnings`, fmt, wasm check | passed |
| xtask assets, baseline, spdx, test-files, text-part, account-list, workflows, layers, wasm-clock, i18n, docs-log, release-notes | passed |
| Desktop app under a virtual display, `--sample`, 25 s | ran without error |
| CLI: save, list, open a `.mailcraft` file | worked |
| Built desktop program searched for upstream's client id, relay and update key | none found |
| Rename tool rerun on `c45f0fd` | same tree as the rename commit, but for the format labels now kept |
| 2026-12-30, with THOX.ai's Microsoft id built in: `cargo test --workspace` as root | 19,006 passed, the same 2 failed, 51 ignored; those 2 passed as an ordinary user |
| 2026-12-30: the id in both debug programs, upstream's not in the desktop one | as expected |
| 2026-12-30: Microsoft's sign-in page opened with the id and `http://localhost` | account picker, no error; nobody signed in |
| 2026-12-30: fmt, xtask assets, baseline, spdx, test-files, layers, i18n, docs-log, release-notes, workflows | passed (clippy and wasm not rerun) |
| 2026-12-30, macOS 27.4 arm64: `packaging/macos/package.sh --arch aarch64` on `53a33d8` | built app, DMG and CLI zip; ad-hoc signed, not notarized; signature verifies |
| 2026-12-30, that app, a live Microsoft account | signed in; 14 folders and 300 messages in the first sync, stopped on request; 0 problems logged. Sending not tested |
| Same run: certification authorities for S/MIME | none could be read, so digital signatures are not checked against them; not investigated |

Not run: `cargo deny` (not installed; dependency versions are upstream's), Android, Windows, FreeBSD and
Intel Mac builds, the installers themselves, sending from a live account, a real upstream sync.

```
Security baseline: INCOMPLETE
CASA affected: sign-in and relay rows (AUTH, RELAY): status unchanged; THOX.ai's own Microsoft client id ships (an identifier), no relay
DASA affected: DASA-1.6.2 PASS -> PASS, no release key, so nothing is downloaded
Checks run: as above, exit 0 but for the 2 root-only tests
Not verified: cargo deny; installers after the new Windows codes
Existing gaps (not blocking): upstream's FAIL and UNKNOWN rows in docs/casa-requirements.md
```

## Development queue
1. Send one message from the macOS build with the signed-in Microsoft account. Owner: Odette Lark, when Tommy's Mac is reachable.
2. Verify the publisher in Entra (needs a Microsoft partner id), so people outside THOX.ai can approve the app themselves. Owner: Tommy.
3. Have trademark counsel check the name ThoxMail before a public release. Owner: Tommy.
4. Build Android, record new Paparazzi baselines, check the icon on a device. Owner: unassigned.
5. Google registration and verification, if Gmail sign-in is wanted. Owner: Tommy.
6. `cargo xtask release-key new`, sign, and cut the first release. Owner: unassigned.
7. Retake `docs/images/` pictures that still show MailCraft's blue look (html-mail, add-account, import-pst, swipe, labels, people). Owner: unassigned.
8. Decide what replaces `CLA.md`, `GOVERNANCE.md` and `CONTRIBUTING.md`, still upstream's text. Owner: Tommy.

## Blockers and open questions
- Microsoft sign-in: works for reading on macOS; sending not tested.
- Google sign-in: blocked on a registration.

## Compliance
| Section | State (present / partial / missing) |
|---|---|
| README, badges, previews | present |
| Licence, NOTICE.md, trademarks | present |
| User guide, quick start, development | present |
| Agent handoff | present |
| Formal release | missing (none shipped) |
