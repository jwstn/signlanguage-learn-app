# Configurable typography

Type: task
Status: resolved
Blocked by: —

## Question

Make the app's type larger and configurable. Settings is a full screen opened from a gear on
Home; it offers a free numeric point size and a family picker over installed fonts, persists both,
and applies them live.

- Size: numeric field with − / +, clamped 13–24 pt, default 17 pt (up from 13), scaling every text
  style including headings.
- Family: bundled Inter plus installed system families, searchable; applies app-wide; an unknown
  saved family falls back to Inter.
- Acceptance: default type is larger; size and family survive a restart; no screen clips at 24 pt;
  Settings renders headlessly in dark and light; tests cover clamping, persistence and fallback.

## Answer

Implemented. Default size is 17 pt, the range 13–24 clamps in `App::set_size`, and typography is
stored under the `typography` prefs key. `src/fonts.rs` catalogues installed families with `fontdb`,
registers their regular faces at startup for live swaps through `Tx::set_font_families`, and falls
back to Inter. Settings is a full screen opened from Home; the size field has −/+ buttons and
free typing; the family picker is a searchable `rune-kit` combobox. Larger sizes grow the window
taller (`window_for`), and long text uses explicit widths plus `.wrap()` so 24 pt fits. Tests:
clamping, persistence across a restart, family fallback; `home-large`/`settings-large`/
`lesson-large` snapshots at 560×900.

