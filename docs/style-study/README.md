# Sign-card illustration style study

Ten SVG treatments of the same sign — DGS HUNGER: flat hand at the belly, up to the chest,
back down, once. Every file uses the same geometry, so only the style changes.

| File | Style |
|---|---|
| `01-line.svg` | Clean line art on dark (the app's current language) |
| `02-blueprint.svg` | Blueprint with construction and grid |
| `03-flat.svg` | Flat colour blocks, subtle hand outline |
| `04-silhouette.svg` | Solid silhouette, reversed hand |
| `05-ink.svg` | Ink on paper with hatching |
| `06-duotone.svg` | Yellow/black duotone |
| `07-paper.svg` | Layered paper cut-out with shadow |
| `08-neon.svg` | Neon glow on near-black |
| `09-landmark.svg` | Pose landmarks and joints |
| `10-engraved.svg` | Cream engraving on deep green |

Regenerate with `python3 generate.py`; rasterise with `magick -density 192 <file>.svg <file>.png`.
