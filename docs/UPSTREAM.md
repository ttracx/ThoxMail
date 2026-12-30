# What ThoxMail takes from MailCraft

ThoxMail is a fork of [MailCraft](https://github.com/UCSLabs/mailcraft), taken at commit `c45f0fd`
(29 December 2026, version 0.20.0-rc.1). This page says what is upstream's, so nobody reads
upstream's record as ThoxMail's.

## Facts that are MailCraft's, not ThoxMail's

| Subject | MailCraft | ThoxMail |
|---|---|---|
| Releases v0.1.0 to v0.19.0 | published by UCS Labs | none |
| Google verification, December 2026 | its registration | no registration |
| CASA assessment, AL1 | passed December 2026 | not assessed |
| DASA assessment | none | none |
| Microsoft app registration | its own | THOX.ai LLC's own, "THOX.ai Mail Client", 2026-12-30; publisher not verified |
| Release signing keys | its own | none; both slots are empty |
| Report relay | on its website | none |
| Test records in `docs/` | its runs | see `.agents/HANDOFF.md` for ThoxMail's |

## Cut on purpose

- The Microsoft client id, the report relay address and the two release public keys.
- The UCS Labs marks, the MailCraft icon and its colour variants, the sponsorship files.
- The Windows installer's upgrade and component codes, so neither program replaces the other.

## Kept on purpose

- Copyright lines, `ATTRIBUTION.md` authorship, the contributors list in About.
- `ROADMAP.md`, `docs/log.d/`, `packaging/release-notes*`, `CLA.md`, `GOVERNANCE.md`, `CONTRIBUTING.md` and `CODE_OF_CONDUCT.md`, in upstream's words. They describe upstream's project.
- The labels "MailCraft ..." inside the mailbox, key-lock and recovery file formats. ThoxMail also opens `.mailcraft` files.
