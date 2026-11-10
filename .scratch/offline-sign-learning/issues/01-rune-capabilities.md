# Rune capabilities for an offline sign-language app

Type: research
Status: resolved
Blocked by: —

## Question

What can Rune (`dev` rev `b73010b8`) do that this app needs, with exact API names and a minimal
snippet per capability, plus gaps the app must work around?

- Render bundled raster images and SVG/line-art assets from app assets (not only icon bodies in
  an atlas), sized and tinted per theme.
- Play a 2–3 frame illustration as a short looping sequence with arrows (image swap, animated
  frames, or animated shapes), and hold the last frame under reduced motion.
- Persist progress to disk: file format, app-data location, atomic write, and reading it back
  before the first frame.
- Light/dark theming of custom assets and the system appearance hook.
- Keyboard focus order, roles and labels good enough for a visual-first app.
- Ship asset files with a desktop build on macOS/Windows/Linux (embedded vs resource files).

Source the answer from `crates/rune/README.md`, `crates/rune/src` and `examples/` at the pinned
rev (a sparse clone exists at `/tmp/opencode/rune-src`).

## Answer

Full findings and `file:line` sources: [research/01-rune-capabilities.md](../research/01-rune-capabilities.md).

- **Images**: `ImageCache::new(waker)` in `AppSpec::setup`; load embedded bytes with `cache.load`
  or `cache.svg(bytes, size_pt, scale)`, draw with `El::pixels` / `El::pixels_fit`. Raster images
  are **not tintable** (the shader applies only alpha). For themeable line art: tint the SVG source
  per appearance before rasterizing, use `Icon` bodies, or draw `Shape`s.
- **Frame sequences**: preload 2–3 frames, advance them from `poll(state, clock, tx)` with
  `tx.wake_at(next)`, and draw the last frame when `Cx::is_reduced_motion()`. Animated GIF/APNG
  loop on their own but ignore reduced motion and cannot be paused or seeked.
- **Persistence**: `rune::prefs::Prefs` is the built-in atomic writer (whole-file temp + rename,
  JSON, `config/<id>/prefs.json`); `rune::dirs::AppDirs` gives per-OS config/data/state/cache dirs
  but creates nothing. For a progress file elsewhere, copy the temp + `sync_all` + rename pattern.
  `AppSpec::init` and `setup` both run before the first frame, so a synchronous read is safe.
- **Theming**: `Theme::from_json(src, dark)` plus `Cx::system_dark()`; ship both appearance themes.
- **Accessibility**: `role`, `label`, `description`, `focusable`, `tab_index`, `a11y_hidden`,
  `a11y_value`, `live_region`; label each illustration card once and hide the individual frames.
- **Packaging**: Rune has no asset bundler or resource-path helper. Embed illustrations and themes
  with `include_bytes!`/`include_str!`; do not rely on `cache.file` (cwd-relative).

Gaps the spec must own: no raster tint, no pause/seek for animated images, no atomic-write helper
outside `Prefs`, no resource lookup, and SVG text must be converted to paths before rasterizing.
