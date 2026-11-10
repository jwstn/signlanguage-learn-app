# Offline DGS + ASL learner — map

## Destination

A build plan for an offline, desktop-only Rune app that teaches DGS (German UI) and ASL
(English UI): the fingerspelling alphabet, ~60 everyday signs drawn as original line-art frame
sequences with arrows, introduce → recall practice, and sentence exercises in each language's own
grammar — DGS is SOV, ASL is SVO, and topic-comment is a marked construction taught later, not the
default. The plan is done when a fresh session can build the app from it without further
decisions.

## Notes

- Domain: DGS and ASL are distinct languages, not encodings of German or English.
- Facts that shape every ticket: DGS is strictly SOV and ASL is SVO (topic-comment is marked, not
  the default); DGS fingerspelling is one-handed, like ASL's (two-handed alphabets are British).
- Skills every session should consult: `grilling`, `domain-modeling`, `prototype`, `research`
  (and `tdd` once building starts).
- Standing preferences: offline only — no accounts, sync or telemetry; desktop only
  (macOS/Windows/Linux; Rune has no mobile target); illustrations, not video; no spaced repetition
  in v1; original art owned by the project; one track per UI language.
- Rune is pinned to `dev` rev `b73010b85b451ad687a7189d347dd8875fb91e24`; UI work is checked
  headlessly with `cargo run -- --snap snapshots/<name>.png`.
- Tracker: GitHub issues, <https://github.com/jwstn/signlanguage-learn-app/issues> (`gh issue
  list`). The markdown files under `.scratch/offline-sign-learning/issues/` are the archived plan;
  issue N corresponds to file `NN-*.md`.
- **Implementation status (2026-11-10):** a starter app is built and installable — both tracks, six
  signs each, carousel, recall, sentence order, per-track progress, light/dark, tests, snapshots.
  The app lives at the repo root; the remaining content is ticket 12.

## Decisions so far

- [Rune capabilities for an offline sign-language app](issues/01-rune-capabilities.md): images load
  through `ImageCache` and draw with `El::pixels` (raster cannot be tinted; tint SVG source per
  appearance or use `Shape`), frame sequences are driven by `poll` + `wake_at` with
  `is_reduced_motion()` holding the last frame, progress persists via atomic `Prefs` JSON or the
  same temp+rename pattern under `AppDirs`, assets must be embedded with `include_bytes!`.
- [Reference vocabulary and conventions for DGS and ASL](issues/02-reference-vocabulary.md): DGS
  fingerspelling is one-handed; a gloss is a label, so every entry needs gloss + translation + form
  description; name a reference variety and note variants in text; DGS SOV / ASL SVO with the six
  beginner patterns glossed; dictionaries are citation-only, all art must be original; candidate
  60-sign lists exist with nine DGS gaps left for issue 09.
- [Teaching sign language through still frames](issues/11-still-frame-pedagogy.md): movement is the
  weakest channel and frames+arrows vs video is untested — treat it as a hypothesis; draw the
  canonical front view with explicit handedness, thumb/finger selection and contact points; teach
  the arrow vocabulary as notation; grade minimal-pair discrimination and require a production
  attempt before revealing the model; alt text describes parameters, not the gloss.
- [Content model and curriculum shape](issues/03-content-model.md): a lesson is six signs, a recall
  pass and two sentence questions; correct recall marks a sign learned; progress is per track.
- [Recall and sentence exercise design](issues/04-recall-and-sentences.md): four translations with
  rotating order, feedback names the meaning, sign order is contrasted with spoken order, no SRS.
- [Illustration and motion spec](issues/05-illustration-spec.md): 2–3 poses per sign in a 220×235
  front-view canvas, carousel stops at the ends, arrow buttons plus screen-wide Left/Right, dots,
  accessibility value; no arrow overlays on the art yet.
- [Prototype the lesson and sentence screens in Rune](issues/06-prototype-screens.md): replaced by
  the real screens; the prototype render is kept at `snapshots/sign-example.png`.
- [Progress storage and offline packaging](issues/07-storage-and-packaging.md): `Prefs` JSON per
  track, code-generated art needs no asset bundle, `packaging/install.sh` installs under `~/.local`.
- [Track selection, UI language and accessibility](issues/08-tracks-and-accessibility.md): track
  picker sets the UI language, separate progress, screen-wide keys, labelled illustrations, live
  feedback, system light/dark.
- [Choose the first 60 signs and sentence patterns](issues/09-sign-list.md): six greeting signs per
  track shipped from the researched list; the remaining 54 are ticket 12.
- [Assemble the build spec](issues/10-build-spec.md): the spec is the app — content, art, state,
  screens, tests, installer, README and CONTEXT.md.
- [Configurable typography](issues/13-typography-settings.md): 17 pt default, 13–24 pt numeric
  field, installed-family picker with Inter fallback, persisted and applied live; the window grows
  taller with the type size and long text wraps.
- [3D sign rendering and external sign-language sources](issues/14-3d-and-sources.md): Rune has no
  3D; pre-render from an own CC0 rig if pursued, never SMPL-X/MANO or NC corpora. SignDict (per-video
  CC), SignWriting (OFL) and Global Signbank NGT (CC BY 4.0) are the reusable data; everything else
  is citation-only.

## Not yet specified

- Illustration production process beyond the style spec: who draws, in what tool, and how frames are
  named and reviewed.
- Review of every drawn sign, gloss and sentence by a Deaf signer and DGS/ASL teachers before
  release — now ticket 12.
- How numerals 1–10 are taught: as signs, as a chart, or as counting drills (issue 11 flags this).
- Windows and macOS packaging, code signing.
- Fingerspelling transitions and reception drills — a chart teaches letter shapes, not the
  coarticulation reception needs; decide whether v1 claims fingerspelling reception at all.
- Reset/export for progress.

## Out of scope

- Native iOS/Android apps — Rune has no mobile target.
- The web build — this effort ships desktop only.
- Video clips of signers — illustrations were chosen instead.
- Camera-based signing feedback or recording review.
- Spaced repetition, streaks and gamification.
- Online accounts, sync, community or cloud-delivered content.
- A third sign language, or more than 60 signs in v1.
- Localisation beyond German and English.
- Monetisation.
