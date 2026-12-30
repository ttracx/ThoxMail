# Developing ThoxMail

## Architecture

```mermaid
flowchart TD
  D[apps/thoxmail desktop] --> UI[crates/ui-egui]
  W[apps/thoxmail-web] --> UI
  C[apps/thoxmail-cli] --> MCP[crates/mcp]
  A[apps/thoxmail-android] --> MOB[crates/mobile]
  UI --> E[crates/engine: every action is a command]
  MCP --> E
  MOB --> E
  E --> M[crates/model]
  D --> N[crates/net, jmap, ews, dav]
  C --> N
  N --> M
  TXF[TXF 5 tokens] -.-> T[ui-egui theme.rs, theme/accent.rs]
  T --> UI
```

[architecture.md](architecture.md) has the detail.

## Build and check

```sh
cargo run --release -p thoxmail -- --sample   # the app on an invented mailbox
XTASK_CI_ONLY=test cargo xtask ci             # every test
cargo xtask ci                                # the full gate; needs cargo-deny and the wasm32 target
```

A bare `cargo test` needs `THOXMAIL_MS_CLIENT_ID` set to any made-up GUID, or the sign-in tests wait
for a page that never opens; the xtask sets one.

No GitHub Actions: run the checks locally.

## Brand

- Colours come from `Tokens` (`crates/ui-egui/src/theme.rs`) and `Accent::Green` (`theme/accent.rs`). Values are TXF 5's: #05A451 on dark, its action shade #047C3D on light, dark ink on green buttons. `theme_contrast_tests.rs` holds text at 4.5:1 and high contrast at 7:1.
- Logos are the brand library's masters in `assets/brand/`, unmodified. The app icon is `assets/app-icon/source/thoxmail.svg`; run `cargo xtask icon` after a change.
- Purple is MagStack's. The Violet accent is an owner's choice inherited from upstream and never a default.

## Taking in upstream's changes

`tools/rebrand/rebrand.py` turns an upstream tree into a ThoxMail one, the same way every time, so
only ThoxMail's own edits can conflict.

```sh
git remote add upstream https://github.com/UCSLabs/mailcraft
git fetch upstream
cp tools/rebrand/rebrand.py /tmp/rebrand.py
git switch -c upstream-sync 57e1ece           # later syncs: git switch upstream-sync
git read-tree -u --reset upstream/main        # exactly upstream's files
python3 /tmp/rebrand.py && cargo fmt --all
git checkout main -- tools/rebrand            # ours, not upstream's
git add -A && git commit -m "Upstream <sha>, renamed"
git switch main && git merge upstream-sync
```

The rename step was rehearsed on `c45f0fd` and reproduced the first rename commit; a merge of newer upstream work has not been run yet. After one, check three things by hand:
`.cargo/config.toml` still names no upstream client id or relay, `RELEASE_KEYS` in
`crates/net/src/update.rs` holds no upstream key, and no document claims upstream's releases or
assessments as ThoxMail's.

## Known limits

See the README's Limits and `.agents/HANDOFF.md`.
