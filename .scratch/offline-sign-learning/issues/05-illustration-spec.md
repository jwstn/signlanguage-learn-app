# Illustration and motion spec

Type: grilling
Status: resolved
Blocked by: 01, 02

## Question

Specify the artwork: canvas and viewbox, hand/body line-art style and stroke weights, how many
frames per sign, the arrow vocabulary (path, repetition, handshape change, orientation), light and
dark palettes, alt text for each illustration, and the file and naming convention the app loads.
Keep it cheap enough that 60 signs per language can actually be drawn.

## Comments

- **2026-11-10 — multi-step requirement.** A single end-state still is not enough: the card must
  show the movement as ordered key poses. For the DGS HUNGER entry, the reference clip in DW-DGS
  93.1 (form 93.1, `clips/3977879_1.mp4`) shows the flat hand start at the belly, rise along the
  chest to about sternum height, then return to the belly — one loop, palm toward the body, fingers
  together. Not a small circle above the stomach, and not only an approach from signing space.
  The prototype now renders it as three steps with up/down arrows; the spec should define how many
  poses (2–4) and how the loop/repetition is drawn.

- **2026-11-10 — carousel navigation (decided).** Whenever a sign needs more than one image, the
  lesson screen shows an **image carousel**: one image at a time, never a strip of all poses.
  - Navigation: click the left/right arrow buttons, **or** press Left/Right on the keyboard
    anywhere on the lesson screen, as long as no text field has focus.
  - Stop at the ends: the first image's back arrow and the last image's forward arrow are
    disabled (muted, out of the tab order, no handler) and the matching key does nothing. No wrap.
  - Show position with dots or "Schritt n von m"; the carousel exposes "Schritt n von m" as its
    accessibility value.
  - Arrow buttons are real buttons with labels ("Vorheriger Schritt" / "Nächster Schritt"),
    reachable by Tab and showing the focus ring; keys work without focusing the carousel first.
  - A sign with one image renders no carousel chrome (no arrows, no dots).
  - Reduced motion: no slide animation between images; swap in place.
  - Acceptance: a 3-image sign is fully readable and navigable with mouse only, and with keyboard
    only, from the lesson screen; the position indicator always matches the visible image; the
    arrow keys never move focus or scroll the page.

## Answer

Implemented in `src/main.rs` and `src/art.rs`: one 220×235 line-art canvas per step, left/right
buttons, dots and "Schritt n von m" as the group's accessibility value, Left/Right handled
screen-wide through `AppSpec::on_key`, and disabled arrows at the ends. Signs carry 2–3 frames.
Alt text pairs the form description with the movement. Arrows are not drawn over the artwork in
v1 — the steps and the movement line carry the motion; per-pose arrow overlays remain illustration
work.

**Superseded in part (2026-11-10):** the lesson now shows a motion trail plus a storyboard strip
(one panel per key pose) instead of only one image at a time. The strip is a navigation index; the
carousel rules above still apply to its selection.

