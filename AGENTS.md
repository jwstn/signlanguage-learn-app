# Repository rules

## Tracker

Issues live in GitHub (`gh issue list --state open`). Record new work there rather than in new
markdown files. `.scratch/offline-sign-learning/` holds the archived plan: `map.md` and the
original tickets, where issue N corresponds to `issues/NN-*.md`.

## Checking UI work

Before presenting any UI change:

1. Run `cargo test`.
2. Render the affected scenes with `cargo run -- --snap snapshots/<name>.png [--scene <scene>]`
   and look at the PNGs. Scenes: `home`, `lesson`, `lesson-hunger`, `lesson-vater`, `lesson-oma`,
   `recall`, `sentence`, `done`, `settings`, plus `home-large`, `settings-large`, `lesson-large`
   at 24 pt with `--size 560x900`.
3. Dump `cargo run -- --tree snapshots/tree.json` when you need exact layout numbers.

Rune apps animate on a virtual clock in tests, so never sleep or poll for a result: step frames
with `rt.frame(dt)`. Use `RUNE_DIRS_ROOT=$PWD/.scratch/run-root` for headless runs so snapshots
don't touch real progress.

## Content

Glosses are internal notation and are never shown to learners; the learner sees `translation`.
Read `CONTEXT.md` before adding signs. No sign illustration ships without review by a Deaf signer;
the artwork in `src/art.rs` is schematic.

## Rune version

Both Rune crates in `Cargo.toml` must stay on the same pinned `dev` rev. Change the revs together
and run `cargo update -p rune -p rune-kit`; do not depend on `dev` or a branch.
