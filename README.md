# Sign Language Learn

An offline desktop app for learning German Sign Language (DGS) and American Sign Language (ASL),
built with [Rune](https://github.com/anomalyco/rune). No account, no network, progress on this
machine only.

- **Two tracks** — DGS with a German interface, ASL with an English one.
- **Sign card** — a motion trail shows the whole movement in one drawing (ghosted hands along the
  path), with a storyboard strip below (one panel per key pose). Arrow buttons, Left/Right keys, or
  a click on a panel select the step; the ends stop rather than wrap.
- **Recall practice** — identify a sign's meaning from four options.
- **Sentence order** — choose the order the sign language uses (DGS SOV, ASL SVO) with an
  explanation after each answer.
- **Light and dark** — follows the system appearance.
- **Typography settings** — a Settings screen (from Home) with a free point size (13–24 pt,
  default 17) and a searchable picker of installed font families. Both apply immediately, persist,
  and the window grows taller with larger type. A missing saved family falls back to Inter.
- **Keyboard and screen readers** — labels on illustrations, focusable controls, focus rings,
  live feedback.

## Run

```sh
cargo run
```

`rust-toolchain.toml` pins Rust 1.99.1. Linux needs a Vulkan driver, X11 or Wayland, and the
development packages Rune links at build time:

```sh
# Fedora
sudo dnf install gcc gcc-c++ libxkbcommon-devel wayland-devel
# Debian / Ubuntu
sudo apt-get install build-essential libxkbcommon-dev libwayland-dev
```

## Install locally

```sh
cargo build --release
./packaging/install.sh          # ~/.local/bin, icon and .desktop entry
```

`PREFIX=/usr/local sudo -E ./packaging/install.sh` installs system-wide.

## Check it headlessly

```sh
cargo test                                              # state, quiz, carousel keys
cargo run -- --snap snapshots/home.png                  # home
cargo run -- --snap snapshots/lesson.png --scene lesson # sign carousel
cargo run -- --snap snapshots/recall.png --scene recall
cargo run -- --snap snapshots/sentence.png --scene sentence
cargo run -- --snap snapshots/settings.png --scene settings
cargo run -- --tree snapshots/tree.json                 # layout and accessibility tree
```

Scenes: `home`, `lesson`, `lesson-hunger`, `lesson-vater`, `lesson-oma`, `recall`, `sentence`,
`done`, `settings`, plus `home-large`,
`settings-large` and `lesson-large` at 24 pt (use `--size 560x900` with those). Snapshots land in
`snapshots/`, which is git-ignored. Use `RUNE_DIRS_ROOT=$PWD/.scratch/run-root` to keep headless
runs away from real progress.

## Content status

This is a starter release: **one lesson per track** with schematic line art — six greeting signs
for ASL and eleven for DGS (greetings plus five family drafts) — and two sentence patterns each.
The full 60-sign list and the illustration spec are tracked in
`.scratch/offline-sign-learning/` and on GitHub issues.

The illustrations are drawn to test layout and movement — they are not production sign
illustrations. Every sign needs review by a Deaf signer and DGS/ASL teachers before release;
`CONTEXT.md` defines gloss, translation and variant notes.

## Dependencies

Rune is pre-release, so both crates are pinned to a `dev` rev in `Cargo.toml`. Update by changing
both revs and running `cargo update -p rune -p rune-kit`.
