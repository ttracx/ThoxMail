# ThoxMail app icon

The **THOX chip** in brand green (#05A451) with a white **envelope at its core**, on the TXF canvas
colour (#09090B): the pattern of the ThoxWork icon, with mail in place of its glyph. It is a mark of
THOX.ai LLC and not under the project's open-source licences ([TRADEMARKS.md](../../TRADEMARKS.md)).
The corporate lockup, used unmodified in About, is in [`assets/brand/`](../brand/).

## Files

| Path | What |
|---|---|
| `source/thoxmail.svg` | The source: everything else here is written from it |
| `hicolor/` | Linux: PNGs from 16 to 512 px, and the SVG as the scalable icon |
| `thoxmail.ico` | Windows: 16 to 256 px |
| `thoxmail.icns`, `thoxmail-macos-512.png` | macOS, on Apple's 824/1024 grid |
| `thoxmail-1024.png` | The icon at 1024 px |
| `apps/thoxmail-android/app/src/main/res/` | Android: the adaptive launcher icon, its one-colour layer, and the status-bar envelope, as vectors |

## Geometry

The tile is fitted to the canvas. The macOS files keep Apple's margin (an 824 px body on a 1024 px
canvas). The 16, 24, 32 and 48 px files show the drawing closer inside the same tile (1.3, 1.2, 1.2
and 1.08 times), so the chip and its envelope still read.

## Changing it

Edit `source/thoxmail.svg`, run `cargo xtask icon`, and commit what changed. The Android vectors are
not written by it: copy a change into them by hand.
