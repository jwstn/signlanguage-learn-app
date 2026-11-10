# Assemble the build spec

Type: grilling
Status: resolved
Blocked by: 03, 04, 05, 06, 07, 08, 09

## Question

Assemble the destination: the data model, screen list and navigation, asset pipeline, storage,
acceptance criteria, and an ordered implementation roadmap for an offline desktop Rune app.
Reconcile conflicts between earlier answers, record them on this map, and make sure a fresh
session can build the app without further decisions.

## Answer

The spec is the app: `src/content.rs` (tracks, signs, sentence patterns), `src/art.rs` (poses and
line art), `src/state.rs` (screens, quiz flow, progress), `src/main.rs` (screens and keyboard),
`packaging/` (installer, desktop entry, icons), `README.md` and `CONTEXT.md`. Tests cover the
carousel bounds, option building, grading, persistence and the lesson flow; snapshots cover every
screen in dark and light.

