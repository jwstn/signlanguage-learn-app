# Progress storage and offline packaging

Type: grilling
Status: resolved
Blocked by: 01

## Question

Decide how progress and content live on disk: file format and location, atomic writes, the
per-track progress schema, reset and export, content versioning, and whether illustrations ship
embedded in the binary or as resource files beside it on each desktop OS.

## Answer

Progress is one `Progress { learned: Vec<String> }` per track, stored by `rune::prefs::Prefs` under
`progress_dgs` / `progress_asl` (atomic JSON in the platform config dir). Reset is not exposed yet;
clearing the prefs file does it. Artwork is generated from code (`src/art.rs`), so there are no
asset files to bundle. `packaging/install.sh` installs the binary, icon and desktop entry under
`~/.local` (or `PREFIX`).

