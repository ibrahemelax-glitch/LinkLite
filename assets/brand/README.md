# The LinkLite mark

Interlocking capsule link brackets (phone and PC) joined by an active bridge bar
over a deep-slate tile.

| File | What it is |
|---|---|
| `icon.svg` | The full-color app icon: deep-slate tile, cool-cyan glow, cyan rim |
| `icon-flat.svg` | The same without the glow and highlights, for flat contexts |
| `icon-mono.svg` | The mark alone in white, for one-color uses (notifications, themed icons) |
| `icon-512.png` | `icon.svg` at 512 × 512 |

The apps draw the mark themselves from the same geometry:
`desktop/app/src/mark.rs` (the Windows icon, tray and notifications at every
size), `desktop/credprov/src/tile.bgra`, and `android/app/src/main/res/drawable/ic_launcher_*.xml`
and `ic_notification.xml`.

Colors: tile `#0F172A`, glow `#1E3A5F`, phone bracket `#F8FAFC`, PC bracket `#38BDF8`,
bridge `#2DD4BF`.
