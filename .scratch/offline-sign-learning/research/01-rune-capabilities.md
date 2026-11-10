# Rune capabilities for an offline sign-language app

Researched against the pinned `dev` rev `b73010b85b451ad687a7189d347dd8875fb91e24`
(sparse clone at `/tmp/opencode/rune-src`). Paths below are relative to that clone:
`crates/rune/...`, `crates/rune-kit/...`, `examples/...`. The clone contains only
`crates/rune`, `crates/rune-kit`, `examples/hello` and `examples/kit-gallery`;
`crates/rune-motion` is **not** in the sparse clone, so claims about `Cycle`, `Sequence` and
`LoopSpec` are taken from their public use in `crates/rune` and its README, not from the
motion crate's own source. Nothing here was run through `cargo`.

## Summary

- **Images**: `rune::ImageCache` decodes PNG/JPEG/GIF/WebP/APNG/BMP/ICO, AVIF with the
  non-default `avif` feature, and, with the default-on `svg` feature, SVG/SVGZ, on a worker
  thread. Draw the resulting `Image` with `El::pixels` or `El::pixels_fit`; size it with
  ordinary layout. Raster images **cannot be tinted**; `Icon` bodies and `Shape` vectors can.
- **Animation**: multi-frame GIF/WebP/APNG play on their own and wake only while visible. For
  a controlled 2–3 frame flipbook, either swap preloaded `Image` handles from `AppSpec::poll`
  on `Tx::clock`, or stack frames with `El::cycle(Cycle { .. })`, whose `still` value holds a
  chosen frame under reduced motion. `El::sequence` animates opacity/scale only, never image
  content.
- **Persistence**: `rune::dirs::AppDirs` gives config/data/cache/state/log directories but
  creates nothing. `rune::prefs::Prefs` is the only built-in atomic writer (whole-file temp +
  `sync_all` + rename, JSON). `AppSpec::init` and `AppSpec::setup` both run before the first
  frame.
- **Theming**: parse an app-owned palette with `rune::Theme::from_json(src, dark)`, or use the
  core neutral palette `rune::tok::theme(dark)`, and choose with `Cx::system_dark()`. The view
  re-runs when the OS appearance changes.
- **Accessibility**: AccessKit exposes role, label, description, value, state, focus and
  actions on macOS/Windows/Linux. A visual card is a `role("image")` with a `label`; a custom
  control also needs `.focusable(true)`.
- **Packaging**: Rune has no asset bundler or resource-path helper. The examples embed
  everything (inline `Icon` bodies; `include_bytes!` fonts). `cache.file` reads a process-cwd
  relative path, so embedded bytes or `current_exe`-relative paths are the reliable options.

## 1. Bundled raster and SVG/line-art assets

### APIs

- `rune::ImageCache::new(waker: Waker) -> ImageCache` — construct once, in `AppSpec::setup`,
  with the waker Rune supplies. Decoding runs on worker threads; a completed decode wakes the
  app. Handles are content-addressed, so the same bytes decode once.
  (`crates/rune/src/image.rs:145`, `:158`; construction guidance at `:142-144`)
- Loaders:
  - `cache.load(bytes)` — sniffed raster/vector; SVG rasterized at twice its own size. PNG,
    JPEG, GIF, WebP, BMP and ICO on native; AVIF needs the `avif` feature; WebP/AVIF are
    browser-decoded on web (`image.rs:175-190`)
  - `cache.svg(bytes, size_pt, scale)` — rasterize a vector at the size it draws at
    (`image.rs:192-204`)
  - `cache.load_mime(bytes, mime, size_pt, scale)` (`image.rs:208`)
  - `cache.file(path, size_pt, scale)` — read on the worker; `.svg`/`.svgz` or sniffed SVG is
    rasterized, other files decoded (`image.rs:213-231`)
  - `cache.rgba(w, h, straight_alpha_srgb_bytes)` (`image.rs:234`)
  - `cache.app_icon(path, size_pt)` / `cache.app_icon_scaled(path, size_pt, scale)` for OS
    file/app icons (`image.rs:246`, `:258`)
- Handles: `Image::pixels() -> &Pixels`, `Image::size() -> Option<[u32; 2]>`,
  `is_ready()`, `error()`, and `wait()` (tests/headless fixtures only).
  (`image.rs:54`, `:56`, `:60`, `:61`, `:64`)
- Draw: `El::pixels(&Pixels)` scales into the element's rect and clips to its corner radius;
  `El::pixels_fit(&Pixels, SurfaceFit::Fit | Fill)` letterboxes or crops.
  (`crates/rune/src/el/visuals.rs:210-228`; README `:1872-1895`)

A picture that sets only one side takes the other from the image's aspect ratio, updating when
the image decodes; setting both sides fixes the box. The height is 0 while the image is still
decoding (`el/visuals.rs:210-214`; README `:1878-1883`), so a fixed `size(..)` avoids a
one-frame collapse.

### Minimal load + draw

```rust
use rune::{Cx, El, Image, ImageCache, Waker, el};

struct App {
    cache: Option<ImageCache>,
    pose: Option<Image>,
    arrows: Option<Image>,
}

fn init() -> App {
    App { cache: None, pose: None, arrows: None }
}

fn setup(s: &mut App, waker: Waker) {
    let cache = ImageCache::new(waker);
    // Raster: PNG/JPEG/GIF/WebP/APNG, decoded on the cache worker.
    s.pose = Some(cache.load(&include_bytes!("../assets/pose-1.png")[..]));
    // Vector: rasterize at the largest size it draws at (2x for Retina).
    s.arrows = Some(cache.svg(&include_bytes!("../assets/arrows.svg")[..], 320.0, 2.0));
    s.cache = Some(cache); // keep the cache alive with the handles
}

fn view(s: &App, _cx: &mut Cx<App>) -> El {
    let mut card = el().size(320.0, 320.0).radius(12.0);
    if let Some(pose) = &s.pose {
        card = card.pixels(pose.pixels());
    }
    card
}
```

To load an asset file at runtime instead of embedding it, use
`cache.file("assets/pose-1.png", 320.0, env.scale)` (`env.scale` from `cx.env().scale`).
On native it calls `std::fs::read` on the path as given (`image.rs:107-113`, `:218-231`);
see §6 for the cwd problem.

### Sizing and tinting

- **Sized**: yes. Use `.w/.h/.size`, `.pixels_fit`, `.aspect_ratio(w / h)` and
  `.aspect_fit(w / h)`; `.radius` clips the image itself. `cache.svg(bytes, size_pt, scale)`
  picks the raster size.
- **Tinted**: **not for raster or SVG images.** The shader multiplies an image only by
  `fill.a` (opacity), not by RGB (`crates/rune/src/shader.wgsl:474-485`), and the image
  instance is emitted with `fill: [0.0, 0.0, 0.0, alpha]`
  (`crates/rune/src/runtime/paint/content.rs:95-107`). `El::color` changes text and icon
  colours only (`crates/rune/src/el.rs:1338-1352`). SVG loaded through `ImageCache` is
  rasterized with `usvg::Options::default()`; `currentColor` is not substituted with the
  element colour (`image.rs:452-460`).

  Workarounds, in order of fit for line art:
  1. **Author it as an `Icon` body.** `Icon { name, view, body }` is a static SVG fragment;
     `icon(&ICON, size).color(c)` tints it, and `currentColor` in the body is replaced with
     the element's colour (`crates/rune/src/text/icon.rs:10-18`, `el.rs:646-652`,
     `text/color_icon.rs:83`, `:95`). Icons live in the glyph atlas, so this suits
     icon-sized marks, not a 320 pt illustration. It is compile-time only: the body is
     `&'static str`.
  2. **Build the drawing as a `Shape`** with runtime `Color`s: `Shape::stroke`,
     `Shape::fill`, `Shape::stroke_path`, `Shape::fill_path`, optional
     `Shape::view_box(w, h)`, drawn with `canvas(shape)` or `El::shape` and re-emitted every
     frame (`crates/rune/src/shape.rs:49-124`, `el.rs:655`, `el/visuals.rs:203`). Fully
     tintable and crisp at any size, but you author points/paths, not SVG files; the SVG-path
     parser used by icons (`text/icon.rs:233`) is private.
  3. **Pre-tint the SVG source per appearance** before `cache.svg`: replace a placeholder or
     `currentColor` with the theme hex, then cache one handle per theme (`cache.svg` hashes
     its bytes, `image.rs:196-203`).
  4. **Ship one raster per appearance** (`pose-light.png`, `pose-dark.png`) and choose with
     `cx.system_dark()`.
  5. **Recolour pixels yourself** and hand them to `cache.rgba(w, h, bytes)`.

  `El::icon_one_color()` can turn a multi-colour `Icon` into a silhouette in the element's
  colour (`el/visuals.rs:94-100`).

## 2. A 2–3 frame illustration as a short loop

There are four usable mechanisms; only the last two give an explicit reduced-motion hold.

### a. Animated image files (least code)

`ImageCache::load` decodes every frame of APNG, GIF and WebP; frames are selected by time on
the app clock, and the window wakes only for the next frame while the image is drawn in a
shown window (`crates/rune/src/image/animated.rs:1-6`, `:29-36`, `:66-140`;
`crates/rune/src/pixels.rs:258-278`; `runtime/paint/content.rs:83-93`). Looping follows the
file: a GIF's loop count, APNG/WebP as authored; a finite animation rests on its last frame
(`animated.rs:22-25`).

```rust
// assets/hello.png is a 2-3 frame APNG that loops forever.
let hello = cache.load(&include_bytes!("../assets/hello.png")[..]);
el().size(240.0, 240.0).radius(12.0).pixels(hello.pixels())
```

On desktop all three formats animate; on web only APNG does, with GIF/WebP showing their
first frame (`image.rs:175-182`).

**Reduced motion:** animated images do **not** consult the preference. The paint path always
passes `Some(self.t)` into `ImageAtlas::place_at` (`runtime/paint/content.rs:34`, `:88`;
`pixels.rs:262-278`), and there is no public seek/pause API. To hold a frame, draw a separate
still image when `cx.is_reduced_motion()` is true:

```rust
let art = if cx.is_reduced_motion() { &s.hello_still } else { &s.hello_loop };
el().size(240.0, 240.0).pixels(art.pixels())
```

`cx.time_scale(0.0)` freezes the whole window clock, including images
(`runtime/cx.rs:261-264`), but it also freezes every fade and transition. `El::time_scale(0)`
is per-subtree (`el/visuals.rs:407-425`) but does **not** hold an animated image, because
image frames use the runtime clock (`t`), not the node clock.

### b. App-driven frame swap (exact timing and hold)

Preload 2–3 `Image` handles, keep `frame` and a `next` deadline in state, and advance in
`AppSpec::poll`. `poll(state, clock, tx)` runs before every frame and returns `true` when state
changed (`crates/rune/src/tooling.rs:33-35`); `tx.wake_at(due)` schedules the next poll and
`tx.clock()` / the `clock` argument are the logical seconds (`crates/rune/src/el/tx.rs:210-224`).

```rust
use std::cell::Cell;
use rune::{Cx, El, Image, Tx, el};

const HOLD: f64 = 0.45;

struct App {
    frames: Vec<Image>,   // 2-3 preloaded frames
    frame: usize,
    next: f64,            // initialise to HOLD
    reduced: Cell<bool>,  // written by the view, read by poll
}

fn poll(s: &mut App, clock: f64, tx: &mut Tx) -> bool {
    if s.reduced.get() { return false; }          // hold; request no frames
    if clock < s.next { tx.wake_at(s.next); return false; }
    s.frame = (s.frame + 1) % s.frames.len();
    s.next = clock + HOLD;
    tx.wake_at(s.next);
    true
}

fn view(s: &App, cx: &mut Cx<App>) -> El {
    s.reduced.set(cx.is_reduced_motion());
    let i = if s.reduced.get() { s.frames.len() - 1 } else { s.frame };
    el().size(240.0, 240.0).radius(12.0).pixels(s.frames[i].pixels())
}
```

`tx.wake_after(Duration)` is equivalent when the delay is known rather than the absolute time
(`el/tx.rs:195-208`). `poll` has no `Cx`, so mirror `cx.is_reduced_motion()` into state from
the view (as above) if the hold matters.

### c. Stacked frames with an opacity `Cycle` (no poll, engine-driven, reduced-motion-safe)

Rune's periodic loop can drive each frame's opacity. `El::cycle(Cycle { period, phase, stops,
still, fps })` installs a render-clock opacity loop (`crates/rune/src/el/visuals.rs:555-558`;
`Cycle` is re-exported at `crates/rune/src/el.rs:438` / `lib.rs:103`). `stops` are
`(fraction of the period, opacity)` pairs; the same shape is used by rune-kit's radar spinner
(`crates/rune-kit/src/feedback/radar.rs:83-89`) and by the loop tests
(`crates/rune/src/runtime/tests/loop_sleep.rs:44-50`).

```rust
use rune::{Cx, Cycle, El, Image, el};

const PERIOD: f32 = 1.2;
// Near-adjacent stops make an effectively hard cut at each third.
const STOPS: &[(f32, f32)] = &[(0.0, 1.0), (0.333, 1.0), (0.334, 0.0), (1.0, 0.0)];

fn frame_layer(img: &Image, phase: f32, still: f32) -> El {
    el().absolute(0.0, 0.0).size(240.0, 240.0)
        .pixels(img.pixels())
        .cycle(Cycle { period: PERIOD, phase, stops: STOPS, still, fps: 30.0 })
}

fn view(s: &App, _cx: &mut Cx<App>) -> El {
    el().size(240.0, 240.0)
        .child(frame_layer(&s.frames[0], 0.000, 1.0))
        .child(frame_layer(&s.frames[1], 0.333, 0.0))
        .child(frame_layer(&s.frames[2], 0.666, 0.0))
}
```

`still` is the opacity the track holds under reduced motion (rune-kit's radar documents it as
"its opacity under reduced motion"): set it to `1.0` for the frame that should remain and
`0.0` for the others. Under reduced motion loops sleep rather than waking
(`runtime/paint/build.rs:535-544`; `runtime/tests/loop_sleep.rs:66-70`), and the sample uses
the reduced-motion flag (`runtime/paint/build.rs:280-285`). This keeps all frames
resident and costs no view re-runs, but it is an opacity flipbook, not image seeking.

### d. Animated shapes

`El::shape`/`canvas` re-emits geometry every frame, so an arrow or hand outline can move
independently of the pose. `El::looping(LoopSpec::slide(...))` moves an element across its own
size and is the pattern rune-kit uses for an indeterminate bar
(`crates/rune-kit/src/feedback.rs:174`; `el.rs:1185`). Under reduced motion periodic motion
holds its first pose (`crates/rune/README.md:314-316`). This is best for a hint arrow over a
held pose, not for the pose itself.

**`El::sequence(Sequence)` is not a frame player.** It is a one-shot opacity/scale
choreography sampled from `Beat`s, holds its last pose, and is replayed by using a new element
key (`el.rs:1178-1182`; README `:1062-1082`). It cannot change which image is drawn.

## 3. Persisting progress

### Where to write

`rune::dirs::AppDirs::new(app_id) -> Option<AppDirs>` resolves the platform folders once at
startup. It creates nothing; the first writer makes the folder
(`crates/rune/src/dirs.rs:26-27`, `:53-56`).

| Folder | macOS / iOS | Windows | elsewhere (XDG) |
| --- | --- | --- | --- |
| `config()` | `~/Library/Application Support/<id>` | `%APPDATA%\<id>` | `$XDG_CONFIG_HOME/<id>` |
| `data()` | `~/Library/Application Support/<id>` | `%APPDATA%\<id>` | `$XDG_DATA_HOME/<id>` |
| `cache()` | `~/Library/Caches/<id>` | `%LOCALAPPDATA%\<id>\Cache` | `$XDG_CACHE_HOME/<id>` |
| `state()` | `~/Library/Application Support/<id>` | `%LOCALAPPDATA%\<id>` | `$XDG_STATE_HOME/<id>` |
| `logs()` | `~/Library/Logs/<id>` | `%LOCALAPPDATA%\<id>\Logs` | `$XDG_STATE_HOME/<id>/logs` |

(`dirs.rs:8-14`; accessors `:80-92`.) `RUNE_DIRS_ROOT` relocates every folder under one root
for tests and isolated runs (`dirs.rs:34`, `:63-66`). Use `state()` for machine-local progress
and `data()` for records the user would expect to keep; either is fine for one offline
learner. `config()` is where `Prefs` lives.

### Atomic write

The only built-in atomic writer is `rune::prefs::Prefs`. Every `set` and `remove` rewrites the
whole JSON file through a temporary file in the same directory, `sync_all`s it, then renames
over the target; a failed write removes the temp. A file that doesn't parse is moved to
`prefs.json.bad` and the store starts empty; where no config directory is found it stays in
memory and `is_persistent()` returns false (`crates/rune/src/prefs.rs:1-20`, `:63-78`,
`:93-112`, `:127-145`).

```rust
use rune::prefs::Prefs;
use serde::{Deserialize, Serialize};

#[derive(Default, Serialize, Deserialize)]
struct Progress { lesson: usize, seen: Vec<String> }

let mut prefs = Prefs::open("com.example.signlearn"); // config()/prefs.json
let progress: Progress = prefs.get("progress").unwrap_or_default();
prefs.set("progress", &progress)?; // atomic whole-file rewrite
```

`Prefs` is a JSON object of independent keys, so one `"progress"` key holding a serde struct is
the intended shape; every set rewrites the whole map, which is negligible at this data size.
An error still leaves the value set for the current run (`prefs.rs:92-97`).

For a separate `progress.json` in `data()`/`state()`, the app must implement the same pattern;
the private helper is a template (`prefs.rs:127-145`):

```rust
fn write_atomic(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let dir = path.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(std::path::Path::new("."));
    std::fs::create_dir_all(dir)?;
    let tmp = dir.join(format!(".{}.{}.tmp", std::process::id(), 0)); // add a per-process counter
    let result = (|| {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        std::fs::rename(&tmp, path)
    })();
    if result.is_err() { let _ = std::fs::remove_file(&tmp); }
    result
}
```

### Loading before the first frame

- `AppSpec::init: fn() -> S` runs in `App::into_parts`, before the window is created
  (`crates/rune/src/tooling.rs:17-30`; `crates/rune/src/app.rs:607-612`;
  `crates/rune/src/window.rs:496-500`). A synchronous `Prefs::open` or `fs::read` there is
  complete before the first frame, at the cost of delaying window creation by the read. When
  the initial state needs captured values, wrap it with `App::new(spec).init(move || ..)`
  (`app.rs:326-330`).
- `AppSpec::setup: Option<fn(&mut S, Waker)>` is called by `runtime_for` while the window is
  being created, also before the first frame (`tooling.rs:32`, `:146-148`). This is the place
  for `ImageCache::new(waker)` and any background startup work; the waker wakes the app so
  `poll` can drain the result.
- `AppSpec::poll` then runs before every frame and returns whether state changed
  (`tooling.rs:33-35`). There is no async/await lifecycle and no built-in loading scene: either
  block in `init`, or start a thread in `setup`, keep a `loading`/`Option<Progress>` field,
  draw a placeholder from the default state, and flip it in `poll`.

```rust
use rune::{AppSpec, Cx, El, ImageCache, Waker, el, text};
use rune::dirs::AppDirs;
use rune::prefs::Prefs;

struct App {
    dirs: Option<AppDirs>,
    prefs: Prefs,
    progress: Progress,
    cache: Option<ImageCache>,
    loading: bool,
}

fn init() -> App {
    let dirs = AppDirs::new("com.example.signlearn");
    let prefs = Prefs::open("com.example.signlearn");
    let progress = prefs.get("progress").unwrap_or_default();
    App { dirs, prefs, progress, cache: None, loading: false }
}

fn setup(s: &mut App, waker: Waker) {
    s.cache = Some(ImageCache::new(waker));
}

fn view(s: &App, _cx: &mut Cx<App>) -> El {
    if s.loading { return text("Loading progress…"); }
    // draw the card from s.progress ...
    el()
}

let app = AppSpec { setup: Some(setup), ..AppSpec::new("Sign Learn", (900.0, 640.0), init, view) };
```

If progress is loaded on a thread, keep a `loading: bool` in `Progress`/state and set it false
in `poll`; return `true` so the view rebuilds. For deterministic headless tests, load through
`init` or call `Image::wait` (`image.rs:64`) rather than sleeping, and step frames with
`rt.frame(dt)`.

## 4. Theming and system light/dark

- **Appearance signal**: `Cx::system_dark() -> bool` (`crates/rune/src/runtime/cx.rs:125-127`).
  `Cx::env()` returns `Env { system_dark, scale }` (`cx.rs:5-8`, `:122-124`). The window sets
  it from the OS at creation and on `WindowEvent::ThemeChanged`, and the runtime marks itself
  dirty so the view re-runs (`window/create.rs:156`, `window/events.rs:344-346`;
  `runtime/system_settings.rs:24-29`).
- **Core palette**: `rune::tok::theme(dark) -> tok::Theme` returns semantic colours (`bg`,
  `card`, `text`, `text_secondary`, `control_off`, `separator`, hover/press, shadows, …);
  `tok::accent(i, dark)` gives one of six accents (`crates/rune/src/tok.rs:145-220`). These
  are the neutral defaults, not a brand.
- **Palette as data**: `rune::Theme::from_json(src, dark)` reads `palette`, per-appearance
  `light`/`dark` token maps, and `numbers`; tokens may be hex, rgba or palette references, and
  `"blend"` describes sRGB-authored translucency (`crates/rune/src/theme.rs:1-22`,
  `:107-147`). Read tokens with `theme.color(name)`, `theme.num(name)` and `theme.alpha(c, a)`
  (`theme.rs:157-179`).
- **System accent**: `Cx::accent()` and `Cx::focus_color()` follow the user's accent for the
  current appearance (`cx.rs:215-226`); the window refreshes them on change
  (`window/events.rs:570-574`).

```rust
use rune::{Cx, El, col, el, icon, tok};
use rune_kit::glyphs;

fn view(s: &App, cx: &mut Cx<App>) -> El {
    let dark = cx.system_dark();
    let t = tok::theme(dark);
    let art = if dark { &s.art_dark } else { &s.art_light };
    col().fill(t.bg)
        .child(el().w(240.0).pixels(art.pixels()))
        // Line art authored as an Icon follows the theme through currentColor.
        .child(icon(&glyphs::CLOSE, 16.0).color(t.text))
}
```

For a custom palette, parse both appearances once in `init` and select in the view:

```rust
const THEME_JSON: &str = include_str!("../assets/theme.json");
let light = rune::Theme::from_json(THEME_JSON, false)?;
let dark = rune::Theme::from_json(THEME_JSON, true)?;
let t = if cx.system_dark() { &dark } else { &light };
let bg = t.color("bg");
```

**Assets and appearance.** `Icon` bodies with `currentColor` are the only asset kind that
re-tints automatically (`text/color_icon.rs:83`, `:95`); use `.color(t.text)` or another token.
`Shape` takes a `Color` directly, so it follows tokens too. Raster images and SVGs from
`ImageCache` cannot be re-tinted (§1), so ship light/dark variants, pre-tint the SVG bytes, or
draw the art as `Shape`. `rune::text::set_icon_swap(Some(fn))` can swap a whole static icon set
at runtime (`text/icon.rs:20-31`), but only `&'static Icon`s.

## 5. Keyboard focus, roles, labels, accessibility metadata

Rune exposes its element tree through AccessKit — UI Automation on Windows, NSAccessibility on
macOS, AT-SPI on Linux — with the default `accessibility` feature
(`crates/rune/src/a11y/mod.rs`, `crates/rune/Cargo.toml:56`). The tree is built lazily only
when an assistive client asks (`crates/rune/README.md:2340-2350`).

- **Focus**: `.focusable(true)` opts a custom element into keyboard and pointer focus;
  `.tab_index(i32)` orders it; `.focus_group()` gives a group arrow-key roving;
  `.focus_selected(bool)` sets a group's Tab stop; `.focus_ring(width, offset, color)` draws
  a keyboard-only ring; `.no_focus_ring()` suppresses the default; `.autofocus()` is the
  control a modal focuses; `.focus_highlight(color)` gives a menu/list row the shared
  pointer/keyboard highlight (`crates/rune/src/el.rs:1003-1159`). `.modal(...)` traps Tab and
  makes the background inert (`el.rs:1161-1173`).
- **Tab order**: by default Tab follows macOS (text fields and lists only); the OS full-keyboard
  setting or `App::tab_visits_controls(true)` makes it visit every control
  (`runtime/system_settings.rs:55-63`; `app.rs:243-246`; key routing in README `:235-285`).
- **Roles**: `.role("...")` takes ARIA names. `roles.rs` maps `button`, `switch`, `checkbox`,
  `radio`, `slider`, `link`, `text`, `label`, `image`/`img`, `canvas`, `heading`, `list`,
  `listitem`, `listbox`, `option`, `tree`, `treeitem`, `grid`, `table`, `row`, `cell`, `tab`,
  `tablist`, `dialog`, `alertdialog`, `status`, `alert`, `progressbar`, `meter`, `region`,
  `main`, `navigation`, `form`, `figure`, `group`, etc.
  (`crates/rune/src/a11y/roles.rs:24-106`). An unknown role with a press handler falls back to
  `Button` (`roles.rs:103`).
- **Names**: `.label(...)` names the element; text-bearing elements use their text if no label
  is set. An image/icon needs an explicit label: an unlabelled `role("image")` is dropped from
  the tree unless keyed or labelled (`roles.rs:44`, `:111-117`). `.description(...)` adds a
  longer explanation read after the name (`el/a11y.rs:105-108`); `.help(...)` doubles as the
  description unless one is set.
- **State/metadata**: `.checked(bool)`, `.checked_mixed()`, `.expanded(bool)`, `.level(u32)`,
  `.disabled(bool)`, `.a11y_value("12 of 20")`, `.range_value(v, min, max)`,
  `.range_step(step)`, `.position_in_set(i, n)`, `.shortcut_hint("Space")`, `.invalid(bool)`,
  `.read_only(bool)`, `.live_region(LiveRegion::Polite | Assertive)`, `.sorted(..)` and
  `.active_descendant(key)` (`crates/rune/src/el/a11y.rs:102-200`, `el.rs:1235-1246`).
- **Decorative content**: `.a11y_hidden()` keeps a subtree out of the tree while it still
  draws and takes input (`el/a11y.rs:176-180`). Use it on each frame of a flipbook and label
  the card once, so a frame swap does not churn the tree.
- **Activation**: Space presses a focused button/switch/toggle; Return presses a focused row or
  link (README `:260-285`). A custom `el()` control still needs `.focusable(true)` even with
  `role("button")` and `on_press`.
- **Tools**: `cargo run -- --tree snapshots/tree.json` writes role, key, name, value, states,
  actions and bounds under `"accessibility"`; `Runtime::accessibility_json` and
  `Runtime::accessibility_tree` return the same to tests, and
  `Runtime::accessibility_action(key, action, data)` runs an assistive action
  (`crates/rune/src/a11y/tree.rs:263`, `:273`; `a11y/actions.rs:121`;
  README `:2375-2379`).

Minimal sign card:

```rust
use rune::{Cx, El, LiveRegion, el};

fn sign_card(s: &App, cx: &mut Cx<App>) -> El {
    el().key("sign-a")
        .role("button")                    // "image" for a non-interactive card
        .label("DGS letter A")
        .description("Fist with the thumb at the side; the arrow shows a small twist.")
        .a11y_value(if s.revealed { "Revealed" } else { "Hidden" })
        .focusable(true)
        .tab_index(0)
        .focus_ring(2.0, 2.0, cx.focus_color())
        .on_press(|s: &mut App| s.reveal())
        .child(el().a11y_hidden().pixels(s.frame.pixels()))
        // Status text is announced politely when it changes.
        .child(rune::text(if s.revealed { "Answer shown" } else { "" })
            .live_region(LiveRegion::Polite))
}
```

## 6. Shipping asset files on macOS / Windows / Linux

**Rune does not bundle apps or copy resources.** `cargo run` starts a bare binary with no
bundle, icon or resource directory (`crates/rune/README.md:880-881`). The only packaging helper
is the macOS `scripts/mac-app`, which installs the binary as `~/Applications/NAME.app` and
documents `--icon assets/icon.icns`, `--scheme`, `--mic` and `--wait-idle`; no documented flag
copies arbitrary resources (`README:878-895`). The script is not in this sparse checkout, so
its internals were not inspected. Windows and Linux have no documented packaging step at all.

Consequences:

- `ImageCache::file(path, ...)` calls `std::fs::read` on the path as given
  (`crates/rune/src/image.rs:107-113`, `:218-231`). Native paths resolve against the **process
  working directory**, which for a macOS `.app` launched from Finder is `/`, not
  `Contents/Resources`. There is no `asset_dir()`/`resource_path()` helper and no `NSBundle`
  lookup. On web, `cache.file` treats the same string as a page-relative URL
  (`image.rs:213-217`; README `:1862-1865`).
- If files ship next to the executable, resolve them from
  `std::env::current_exe().parent()` and join the relative path. This is portable across the
  three desktops, but the app owns the layout, installer and missing-file fallback.
- The reliable option, and what the examples do, is **embedding**:
  - **Fonts**: `AppSpec::fonts: &'static [&'static [u8]]` plus `AppSpec::families` embeds faces
    and names them (`crates/rune/src/tooling.rs:26-30`; README `:334-335`). Rune itself uses
    `include_bytes!` for its bundled Inter faces
    (`crates/rune/src/text/default_fonts.rs:5-9`; `assets/Inter-*.ttf`).
  - **Icons/line art**: `Icon { name, view, body: &'static str }` bodies are string literals;
    rune-kit's glyphs are exactly this (`crates/rune-kit/src/glyphs.rs:9-30`), and the gallery's
    icon stories draw them from code, not files
    (`examples/kit-gallery/src/stories/icons.rs`).
  - **Cursor art**: `CursorImage::png(include_bytes!("pencil.png"), [2.0, 30.0])`
    (README `:161`).
  - **Images**: `include_bytes!` + `cache.load`/`cache.svg` as in §1. Content-addressed caching
    means each embedded asset decodes once, and there is no runtime file IO.
- The cloned examples have **no asset directories**: `examples/hello/src/main.rs` is the whole
  app (tokens, shapes, a switch) and `examples/kit-gallery` contains only Rust sources,
  `Cargo.toml` and JSON interaction scripts. Neither demonstrates a resource folder.
- SVG support is behind the default-on `svg` feature (`crates/rune/Cargo.toml:32`). If it is
  turned off, `cache.svg` and SVG files resolve to `Image::error`; keep the feature on for
  line-art SVGs.

```rust
// Embedded: identical on macOS, Windows and Linux, no install layout to get wrong.
const POSE: &[u8] = include_bytes!("../assets/sign-hello.png");
const ARROWS: &[u8] = include_bytes!("../assets/arrows.svg");
let scale = cx.env().scale; // inside the view; cache construction lives in AppSpec::setup
let pose = cache.load(POSE);
let arrows = cache.svg(ARROWS, 240.0, scale);

// Beside the executable: the app owns the folder layout and the missing-file case.
let exe = std::env::current_exe()?;
let assets = exe.parent().unwrap().join("assets");
let pose = cache.file(assets.join("sign-hello.png"), 240.0, scale);
```

Recommendation for this app: embed illustration frames and SVGs with `include_bytes!`, parse
themes with `include_str!`, and decode through `ImageCache`. Keep a build-time manifest so art
can still be regenerated and reviewed outside the binary.

## Gaps and workarounds

| Gap | Consequence | Workaround |
| --- | --- | --- |
| No RGB tint for raster/SVG images | One PNG/SVG cannot be recoloured per theme | Pre-tinted variants; pre-tint SVG bytes before `cache.svg`; `Icon` body + `.color()`; `Shape`; `cache.rgba` |
| Animated images ignore reduced motion | GIF/APNG/WebP keep moving for users who asked for less | Draw a still `Image` when `cx.is_reduced_motion()`; or use the `Cycle` flipbook whose `still` holds a frame |
| No public seek/pause for an animated image | Cannot freeze on an arbitrary frame of a GIF/APNG | Ship a separate still asset; use `Cycle` layers or `poll`-driven frame swap |
| `El::sequence` animates only opacity/scale | Cannot drive frame content | Frame index in state; replay with a new element key |
| Only `Prefs` has an atomic writer | A hand-written progress file can truncate on crash | Copy the temp + `sync_all` + rename pattern (`prefs.rs:127-145`) into `AppDirs::state()`/`data()` |
| `AppDirs` creates no folders | First write fails on a missing directory | `std::fs::create_dir_all` before writing (`prefs.rs:129-131`) |
| No resource-path helper or bundler | `cache.file("assets/x.svg")` depends on the process cwd | Embed bytes; or `current_exe().parent()` + a packaged folder |
| `AppSpec::init`/`setup` are plain `fn` pointers, no async | A blocking read delays the window; no built-in loading state | Cheap sync read in `init`; thread + `setup` waker + `poll` flag for slow work |
| No public SVG-path → `Shape` parser | Tintable vector art cannot be loaded from an SVG file at runtime | Author `Icon` bodies (static) or build `Shape`/`Path` yourself |
| SVG text needs fonts resvg is not given | Labels inside SVG art render wrong | Convert text to paths before shipping (`README:1869`) |
| Image role is not automatic | An unlabelled picture becomes a generic group or is dropped | `.role("image").label("...")` on the card; `.a11y_hidden()` on individual frames |
| `Icon` bodies are `&'static str` | Icons cannot be loaded or edited at runtime | `Shape` for runtime vectors; `set_icon_swap` for a static alternative set |
| `Cycle` flips opacity, not image content | All frames stay resident and the track is a cross-fade/cut | Fine for 2–3 small frames; use `poll` swap if memory matters |
| No native asset hot reload | Editing art needs a rebuild (unless using `cache.file`) | Accept for v1; `cache.file` only sees an edit after old handles drop (`image.rs:215-216`) |

## Sources

All paths relative to the pinned clone `/tmp/opencode/rune-src`.

### Images and drawing

- `crates/rune/src/image.rs:142-158` — `ImageCache` construction, worker, waker
- `crates/rune/src/image.rs:175-190` — `load` formats, SVG at 2×, animation playback, web limits
- `crates/rune/src/image.rs:192-231` — `svg`, `load_mime`, `file` (native read vs web URL)
- `crates/rune/src/image.rs:234-268` — `rgba`, `app_icon`, `app_icon_scaled`
- `crates/rune/src/image.rs:54-68` — `pixels`, `size`, `is_ready`, `error`, `wait`
- `crates/rune/src/image.rs:452-460` — resvg default options
- `crates/rune/src/el/visuals.rs:210-228` — `El::pixels`, `El::pixels_fit`, aspect behaviour
- `crates/rune/src/runtime/paint/content.rs:34`, `:83-107` — image frame selection; `fill` alpha only
- `crates/rune/src/shader.wgsl:474-485` — image texel × `fill.a`, no RGB tint
- `crates/rune/src/text/icon.rs:10-31` — `Icon` body, `currentColor`, `set_icon_swap`
- `crates/rune/src/text/color_icon.rs:83`, `:95` — `currentColor` replacement
- `crates/rune/src/el.rs:646-652`, `:1338-1352` — `icon()`, `El::color` scope
- `crates/rune/src/el/visuals.rs:94-100` — `icon_one_color`
- `crates/rune/src/shape.rs:49-124` — `Shape`, `Path`, `view_box`
- `crates/rune/src/el.rs:655`, `el/visuals.rs:203` — `canvas`, `El::shape`
- `crates/rune/README.md:1818-1905` — pixels, cache usage, SVG, fit, app icons, SVG text caveat

### Animation and reduced motion

- `crates/rune/src/image/animated.rs:1-6`, `:22-36`, `:64-140` — frame decode, timing, loop counts
- `crates/rune/src/pixels.rs:258-278` — `place_at`, frame selection, next-frame wake
- `crates/rune/src/runtime/paint/content.rs:83-93` — animated image wake only while shown
- `crates/rune/src/el.rs:1178-1188` — `El::sequence`, `El::looping`
- `crates/rune/src/el/visuals.rs:555-558` — `El::cycle`
- `crates/rune/src/el.rs:438`, `lib.rs:103` — `Cycle` re-export
- `crates/rune/src/runtime/tests/loop_sleep.rs:44-70` — `Cycle` fields and reduced-motion sleep
- `crates/rune-kit/src/feedback/radar.rs:83-89` — `Cycle` `still` as the reduced-motion opacity
- `crates/rune/src/runtime/paint/build.rs:280-285`, `:533-541` — loop sampling and wake gate
- `crates/rune/src/runtime/cx.rs:236-264` — reduced-motion override and window `time_scale`
- `crates/rune/src/tooling.rs:32-38` — `setup`, `poll`, `on_key`
- `crates/rune/src/el/tx.rs:195-224` — `wake_after`, `clock`, `wake_at`
- `crates/rune/README.md:314-316` — periodic motion and reduced motion
- `crates/rune/README.md:1062-1082` — finite `Sequence` semantics

### Persistence

- `crates/rune/src/dirs.rs:1-35`, `:53-101` — `AppDirs`, folder table, `ROOT_ENV`
- `crates/rune/src/prefs.rs:1-20`, `:63-112`, `:127-145` — `Prefs`, atomic rewrite, corrupt file
- `crates/rune/src/tooling.rs:17-38` — `AppSpec` fields (`init`, `fonts`, `setup`, `poll`)
- `crates/rune/src/tooling.rs:135-149` — `runtime_for` calls `setup`
- `crates/rune/src/app.rs:326-330`, `:607-612` — `App::init` override; `AppSpec::init` before window
- `crates/rune/src/window.rs:496-500` — runtime/window setup order

### Theming

- `crates/rune/src/theme.rs:1-22`, `:107-179` — `Theme::from_json`, `color`, `num`, `alpha`
- `crates/rune/src/tok.rs:145-220` — neutral `Theme`, `theme(dark)`, `accent`
- `crates/rune/src/runtime/cx.rs:5-12`, `:122-127`, `:215-226` — `Env`, `system_dark`, accent, focus colour
- `crates/rune/src/window/create.rs:156`; `window/events.rs:344-346`, `:570-574` — OS appearance/accent updates
- `crates/rune/src/runtime/system_settings.rs:24-29`, `:55-72` — dirtying on appearance and a11y settings
- `examples/kit-gallery/src/main.rs:116` — `kit(s, cx.system_dark())`
- `crates/rune/README.md:15`, `:42-54`, `:337-340` — tokens, theme animation, themes as data

### Accessibility and input

- `crates/rune/src/a11y/mod.rs`; `crates/rune/Cargo.toml:56` — AccessKit adapters and feature
- `crates/rune/src/a11y/roles.rs:24-117` — role string → AccessKit role; image needs key/label
- `crates/rune/src/el.rs:1003-1173`, `:1214-1246` — focus builders, modal, role, label, level, expanded
- `crates/rune/src/el/a11y.rs:102-200` — description, value, range, checked, disabled, hidden, live region, set position, shortcut
- `crates/rune/src/a11y/tree.rs:263`, `:273`; `a11y/actions.rs:121` — tree JSON and actions
- `crates/rune/README.md:225-320` — focus builders, key routing, Enter/Space activation
- `crates/rune/README.md:2340-2379` — accessibility overview, defaults, builders, tools

### Packaging and examples

- `crates/rune/README.md:161` — cursor PNG via `include_bytes!`
- `crates/rune/README.md:334-335` — fonts as data
- `crates/rune/README.md:645`, `:878-895` — no app bundling; `scripts/mac-app` flags
- `crates/rune/README.md:1862-1865` — `cache.file` as a page-relative URL on web
- `crates/rune/src/text/default_fonts.rs:5-16` — `include_bytes!` fonts
- `crates/rune/src/tooling.rs:26-30` — `AppSpec::fonts`, `families`
- `crates/rune-kit/src/glyphs.rs:9-30` — inline SVG icon bodies
- `examples/hello/src/main.rs:1-30` — smallest app, no assets
- `examples/kit-gallery/src/stories/icons.rs` — icon gallery from code, no asset files
