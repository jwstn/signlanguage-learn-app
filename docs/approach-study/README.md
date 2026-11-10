# Sign illustration approach study

Ten structurally different ways to draw the same sign — DGS HUNGER: flat hand at the belly,
up to the chest, back down, once. Unlike a palette study, each file changes the *kind* of
illustration, not only its colours.

| File | Approach | What it is good at |
|---|---|---|
| `01-storyboard.svg` | Three panels, one per key pose | Sequence at a glance; matches a carousel |
| `02-motion-trail.svg` | Fading hands along the path | Shows start, end and travel in one image |
| `03-plate.svg` | Body map + enlarged hand inset | Handshape and contact point in detail |
| `04-continuous-line.svg` | Single unbroken contour | Light, editorial, low ink |
| `05-low-poly.svg` | Faceted polygons | Distinctive brand, strong silhouette |
| `06-isometric.svg` | Extruded 2.5D | Adds depth cues without a 3D engine |
| `07-halftone.svg` | Comic dots, speed lines, burst | Energy and high contrast |
| `08-woodcut.svg` | Carved black shapes, gouge lines | Bold, print-like, very high contrast |
| `09-rendered.svg` | Gradients and soft shading | Closest to a real hand |
| `10-pictogram.svg` | Public-signage minimal | Instant reading at small sizes |

Regenerate with `python3 generate.py`, then
`magick -density 192 <file>.svg <file>.png`.
