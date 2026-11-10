//! Sign Language Learn — an offline DGS/ASL starter app built with Rune.
//!
//! Two tracks, one starter lesson each: a sign carousel, a recall check, and a sentence-order
//! question. Progress stays on this machine.

mod art;
mod content;
mod fonts;
mod state;

use rune::prefs::Prefs;
use rune::tok::{self, radius, space, type_};
use rune::{
    AppSpec, Color, Cx, El, Family, Key, LiveRegion, TextStyle, canvas, col, el, row, text,
};
use rune_kit::{Badge, Button, ButtonVariant, Combobox, Kit, TextInput};

use crate::content::{Lang, Track, tr};
use crate::state::{App, MAX_SIZE, MIN_SIZE, Screen};

/// Content width inside the window padding, and inside a home card. Text must be given a width
/// to wrap; `w_full` lets it run past its container.
const CONTENT_W: f32 = 512.0;
const CARD_W: f32 = 224.0;

/// The app's type scale: a family plus the factor relative to the 13 pt baseline.
#[derive(Clone, Copy)]
struct Typeface {
    family: Family,
    scale: f32,
}

impl Typeface {
    fn new(app: &App) -> Self {
        Self {
            family: fonts::family(&app.typography.family),
            scale: app.scale(),
        }
    }

    fn size(&self, size: f32, weight: f32) -> TextStyle {
        TextStyle::new(size * self.scale, weight).family(self.family)
    }

    fn of(&self, style: TextStyle) -> TextStyle {
        TextStyle {
            size: style.size * self.scale,
            line_height: style.line_height * self.scale,
            ..style
        }
        .family(self.family)
    }
}

/// Scales every kit style so buttons and badges follow the size setting.
fn scale_kit(k: &mut Kit, scale: f32) {
    let ty = &mut k.ty;
    for style in [
        &mut ty.ui,
        &mut ty.ui_medium,
        &mut ty.ui_compact,
        &mut ty.small,
        &mut ty.small_medium,
        &mut ty.body,
        &mut ty.body_medium,
        &mut ty.text_small,
        &mut ty.text_small_medium,
        &mut ty.text_xsmall,
        &mut ty.text_xsmall_medium,
        &mut ty.mono,
    ] {
        style.size *= scale;
        style.line_height *= scale;
    }
}

fn startup_typography() -> state::Typography {
    let mut typography = Prefs::open(state::APP_ID)
        .get::<state::Typography>("typography")
        .unwrap_or_default();
    typography.size = typography.size.clamp(MIN_SIZE, MAX_SIZE);
    if !fonts::is_installed(&typography.family) {
        typography.family = fonts::DEFAULT.to_owned();
    }
    typography
}

fn startup_family(typography: &state::Typography) -> &'static str {
    fonts::intern(if fonts::is_installed(&typography.family) {
        &typography.family
    } else {
        fonts::DEFAULT
    })
}

/// Larger type needs a taller window; width stays fixed so the layout keeps its measure.
fn window_for(size: u32) -> (f32, f32) {
    let steps = size.saturating_sub(MIN_SIZE) as f32;
    (560.0, 680.0 + steps * 20.0)
}

fn large(s: &mut App) {
    s.typography.size = MAX_SIZE;
    s.size_input.text = MAX_SIZE.to_string();
}

fn main() {
    let typography = startup_typography();
    let family = startup_family(&typography);
    rune::run(AppSpec::<App> {
        fonts: fonts::app_fonts(family),
        families: (family, family),
        on_key: Some(handle_key),
        scenes: &[
            ("home", |_s: &mut App| {}),
            ("lesson", |s: &mut App| {
                s.progress.learned.clear();
                s.open_track(Track::Dgs);
            }),
            ("lesson-hunger", |s: &mut App| {
                s.progress.learned.clear();
                s.open_track(Track::Dgs);
                s.sign = 5;
            }),
            ("lesson-vater", |s: &mut App| {
                s.progress.learned.clear();
                s.open_track(Track::Dgs);
                s.sign = 7;
            }),
            ("lesson-oma", |s: &mut App| {
                s.progress.learned.clear();
                s.open_track(Track::Dgs);
                s.sign = 9;
            }),
            ("recall", |s: &mut App| {
                s.progress.learned.clear();
                s.open_track(Track::Dgs);
                s.start_recall();
            }),
            ("sentence", |s: &mut App| {
                s.progress.learned.clear();
                s.open_track(Track::Dgs);
                s.start_sentences();
            }),
            ("done", |s: &mut App| {
                s.open_track(Track::Asl);
                s.screen = Screen::Done;
            }),
            ("settings", |s: &mut App| s.open_settings()),
            ("home-large", |s: &mut App| large(s)),
            ("settings-large", |s: &mut App| {
                large(s);
                s.open_settings();
            }),
            ("lesson-large", |s: &mut App| {
                large(s);
                s.open_track(Track::Dgs);
            }),
        ],
        ..AppSpec::new(
            "Sign Language Learn",
            window_for(typography.size),
            App::load,
            view,
        )
    });
}

fn view(app: &App, cx: &mut Cx<App>) -> El {
    let dark = cx.system_dark();
    let t = tok::theme(dark);
    let mut k = Kit::neutral(dark);
    scale_kit(&mut k, app.scale());
    let accent = tok::accent(0, dark);
    let ty = Typeface::new(app);
    let mut layer = Vec::new();

    let body = match app.screen {
        Screen::Home => home(app, &t, &k, accent, &ty),
        Screen::Lesson => lesson(app, &t, &k, accent, &ty),
        Screen::Recall => recall(app, &t, &k, accent, &ty),
        Screen::Sentence => sentence(app, &t, &k, accent, &ty),
        Screen::Done => done(app, &t, &k, accent, &ty),
        Screen::Settings => settings(app, &t, &k, &ty, &mut layer),
    };
    rune_kit::root(body, layer)
}

/// Screen-wide keys: Left/Right move the sign carousel, Escape returns home.
fn handle_key(app: &mut App, ev: &rune::KeyEvent, _tx: &mut rune::Tx) -> bool {
    match ev.key {
        Key::Left if app.screen == Screen::Lesson => {
            app.step_frame(-1);
            true
        }
        Key::Right if app.screen == Screen::Lesson => {
            app.step_frame(1);
            true
        }
        Key::Escape => {
            app.home();
            true
        }
        _ => false,
    }
}

// --- home -----------------------------------------------------------------

fn home(app: &App, t: &tok::Theme, k: &Kit, accent: Color, ty: &Typeface) -> El {
    let cards = row()
        .w_full()
        .gap(space::S3)
        .child(track_card(app, t, k, accent, Track::Dgs, ty))
        .child(track_card(app, t, k, accent, Track::Asl, ty));

    col()
        .w_full()
        .h_full()
        .padding(space::S6)
        .gap(space::S6)
        .fill(t.bg)
        .child(
            col()
                .w_full()
                .gap(space::S1)
                .child(
                    text(tr(
                        app.lang,
                        "Gebärdensprache lernen",
                        "Learn sign language",
                    ))
                    .w(CONTENT_W)
                    .wrap()
                    .font(ty.size(30.0, 600.0))
                    .color(t.text),
                )
                .child(
                    text(tr(
                        app.lang,
                        "DGS und ASL üben — offline, ohne Konto.",
                        "Practise DGS and ASL — offline, no account.",
                    ))
                    .w(CONTENT_W)
                    .wrap()
                    .font(ty.of(type_::BODY))
                    .color(t.text_secondary),
                ),
        )
        .child(cards)
        .child(
            col()
                .w_full()
                .gap(space::S2)
                .child(
                    text(tr(app.lang, "So funktioniert's", "How it works"))
                        .font(ty.of(type_::SECTION))
                        .color(t.text_secondary),
                )
                .child(
                    row()
                        .w_full()
                        .items_center()
                        .gap(space::S3)
                        .child(step_note(t, ty, "1", tr(app.lang, "Ansehen", "Look")))
                        .child(step_note(t, ty, "2", tr(app.lang, "Üben", "Practise")))
                        .child(step_note(t, ty, "3", tr(app.lang, "Sätze", "Sentences"))),
                ),
        )
        .child(el().grow(1.0))
        .child(
            col()
                .w_full()
                .gap(space::S2)
                .child(
                    text(tr(
                        app.lang,
                        "Schematische Illustrationen · v0.1",
                        "Schematic illustrations · v0.1",
                    ))
                    .w_full()
                    .font(ty.of(type_::SECTION))
                    .color(t.text_secondary),
                )
                .child(
                    text(tr(
                        app.lang,
                        "Prüfung durch gehörlose Personen steht aus.",
                        "Awaiting review by Deaf signers.",
                    ))
                    .w_full()
                    .font(ty.of(type_::SECTION))
                    .color(t.text_secondary),
                )
                .child(
                    row()
                        .w_full()
                        .items_center()
                        .justify_end()
                        .gap(space::S2)
                        .child(
                            text("Rune")
                                .font(ty.of(type_::SECTION))
                                .color(t.text_secondary),
                        )
                        .child(gear_button(t, app.lang)),
                ),
        )
}

fn track_card(
    app: &App,
    t: &tok::Theme,
    k: &Kit,
    accent: Color,
    track: Track,
    ty: &Typeface,
) -> El {
    let learned = app.learned_for(track);
    let total = track.signs().iter().filter(|s| !s.draft).count();
    let drafts = track.signs().iter().filter(|s| s.draft).count();
    let summary = if drafts > 0 {
        format!(
            "{} {} · {} {}",
            total,
            tr(track.lang(), "Begriffe", "signs"),
            drafts,
            tr(track.lang(), "Entwürfe", "drafts")
        )
    } else {
        format!("{total} {}", tr(track.lang(), "Begriffe", "signs"))
    };
    let progress = if learned == 0 {
        tr(track.lang(), "Noch nicht begonnen", "Not started yet").to_owned()
    } else if learned == total {
        tr(track.lang(), "Lektion abgeschlossen", "Lesson complete").to_owned()
    } else {
        format!(
            "{} / {} {}",
            learned,
            total,
            tr(track.lang(), "gelernt", "learned")
        )
    };

    col()
        .key(track.id())
        .w(248.0)
        .padding(space::S3)
        .gap(space::S2)
        .radius(radius::LG)
        .fill(t.card)
        .border(1.0, t.card_border)
        .cursor(rune::Cursor::Pointer)
        .focusable(true)
        .role("button")
        .label(track.title())
        .on_press(move |s: &mut App| s.open_track(track))
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .child(Badge::new(track.code()).build(k))
                .child(
                    text(summary)
                        .w(CARD_W)
                        .wrap()
                        .font(ty.of(type_::SECTION))
                        .color(t.text_secondary),
                ),
        )
        .child(
            text(track.title())
                .w(CARD_W)
                .wrap()
                .font(ty.of(type_::TITLE))
                .color(t.text),
        )
        .child(
            text(track.lesson())
                .w(CARD_W)
                .wrap()
                .font(ty.of(type_::BODY))
                .color(t.text_secondary),
        )
        .child(el().grow(1.0))
        .child(
            col()
                .w_full()
                .gap(space::S1)
                .child(
                    el().h(6.0)
                        .w_full()
                        .radius(3.0)
                        .fill(t.control_track)
                        .child(
                            el().h_full()
                                .grow(learned as f32 / total.max(1) as f32)
                                .radius(3.0)
                                .fill(accent),
                        ),
                )
                .child(
                    text(progress)
                        .w(CARD_W)
                        .wrap()
                        .font(ty.of(type_::SECTION))
                        .color(t.text_secondary),
                ),
        )
}

// --- lesson ---------------------------------------------------------------

fn lesson(app: &App, t: &tok::Theme, k: &Kit, accent: Color, ty: &Typeface) -> El {
    let sign = app.current_sign();
    let frames = sign.frames.len();

    let header = row()
        .w_full()
        .items_center()
        .gap(space::S2)
        .child(Badge::new(app.track.code()).build(k))
        .child(el().grow(1.0))
        .child(
            text(format!(
                "{} {} / {}",
                tr(app.lang, "Begriff", "Sign"),
                app.sign + 1,
                app.signs().len()
            ))
            .font(ty.of(type_::LABEL))
            .color(t.text_secondary),
        );

    let picture = if frames > 1 {
        canvas(art::trail(t, sign.frames, app.frame))
    } else {
        canvas(art::bust(t, sign.frames[0]))
    };
    let art_h = 250.0 + (app.typography.size.saturating_sub(MIN_SIZE)) as f32 * 11.0;
    let art_w = art_h * art::VIEW_W / art::VIEW_H;
    let picture = picture
        .key("frame")
        .size(art_w, art_h)
        .role("img")
        .label(sign.translation)
        .description(format!("{} {}", sign.form, sign.movement));

    let mut carousel = row()
        .w_full()
        .items_center()
        .justify_center()
        .gap(space::S3);
    if frames > 1 {
        carousel = carousel
            .child(nav_button(
                t,
                app.frame > 0,
                false,
                tr(app.lang, "Vorheriger Schritt", "Previous step"),
            ))
            .child(picture)
            .child(nav_button(
                t,
                app.frame + 1 < frames,
                true,
                tr(app.lang, "Nächster Schritt", "Next step"),
            ));
    } else {
        carousel = carousel.child(picture);
    }

    // Storyboard strip: one panel per key pose, the current one highlighted.
    let strip = row()
        .w_full()
        .items_start()
        .justify_center()
        .gap(space::S2)
        .children((0..frames).map(|i| {
            let active = i == app.frame;
            col()
                .items_center()
                .gap(2.0)
                .child(
                    el().size(72.0, 78.0)
                        .key(format!("frame-{i}"))
                        .padding(2.0)
                        .radius(radius::MD)
                        .fill(t.card)
                        .border(
                            if active { 2.0 } else { 1.0 },
                            if active { accent } else { t.card_border },
                        )
                        .focusable(true)
                        .role("button")
                        .label(format!("{} {}", tr(app.lang, "Schritt", "Step"), i + 1))
                        .on_press(move |s: &mut App| s.select_frame(i))
                        .child(
                            canvas(art::bust(t, sign.frames[i]))
                                .size(68.0, 74.0)
                                .a11y_hidden(),
                        ),
                )
                .child(
                    text((i + 1).to_string())
                        .font(ty.of(type_::SECTION))
                        .color(if active { accent } else { t.text_secondary }),
                )
        }));

    let step_line = row()
        .w_full()
        .items_center()
        .justify_center()
        .gap(space::S2)
        .child(
            text(format!(
                "{} {} / {}",
                tr(app.lang, "Schritt", "Step"),
                app.frame + 1,
                frames
            ))
            .font(ty.of(type_::SECTION))
            .color(t.text_secondary),
        );

    let mut details = col().w_full().gap(space::S1);
    if sign.draft {
        details = details.child(
            text(tr(
                app.lang,
                "Entwurf — noch nicht von gehörlosen Personen geprüft.",
                "Draft — not yet reviewed by Deaf signers.",
            ))
            .w(CONTENT_W)
            .wrap()
            .font(ty.of(type_::SECTION))
            .color(accent),
        );
    }
    details = details
        .child(
            text(sign.form)
                .w(CONTENT_W)
                .wrap()
                .font(ty.of(type_::BODY))
                .color(t.text_secondary),
        )
        .child(
            text(sign.movement)
                .w(CONTENT_W)
                .wrap()
                .font(ty.of(type_::BODY))
                .color(t.text),
        );
    if let Some(variant) = sign.variant {
        details = details.child(
            text(format!("Regional: {variant}"))
                .w(CONTENT_W)
                .wrap()
                .font(ty.of(type_::SECTION))
                .color(t.text_secondary),
        );
    }
    details = details.child(
        text(format!(
            "{} {}",
            tr(app.lang, "Quelle:", "Source:"),
            sign.source()
        ))
        .w(CONTENT_W)
        .wrap()
        .font(ty.of(type_::SECTION))
        .color(t.text_secondary),
    );

    let back = Button::new(tr(app.lang, "Startseite", "Home"))
        .variant(ButtonVariant::Ghost)
        .on_press(|s: &mut App| s.home())
        .build(k);
    let forward_label = if app.sign + 1 < app.signs().len() {
        tr(app.lang, "Nächster Begriff", "Next sign")
    } else {
        tr(app.lang, "Zur Übung", "To practice")
    };

    col()
        .w_full()
        .h_full()
        .padding(space::S6)
        .gap(space::S3)
        .fill(t.bg)
        .child(header)
        .child(
            row()
                .w(CONTENT_W)
                .items_center()
                .gap(space::S2)
                .child(
                    text(sign.translation)
                        .grow(1.0)
                        .wrap()
                        .font(ty.size(26.0, 600.0))
                        .color(t.text),
                )
                .children(
                    sign.draft
                        .then(|| Badge::new(tr(app.lang, "Entwurf", "Draft")).build(k)),
                ),
        )
        .child({
            let mut card = col()
                .w_full()
                .gap(space::S2)
                .padding(space::S3)
                .radius(radius::LG)
                .fill(t.card)
                .border(1.0, t.card_border)
                .role("group")
                .label(tr(app.lang, "Gebärde in Schritten", "Sign in steps"))
                .child(carousel);
            if frames > 1 {
                card = card.a11y_value(format!(
                    "{} {} / {}",
                    tr(app.lang, "Schritt", "Step"),
                    app.frame + 1,
                    frames
                ));
                card = card.child(strip).child(step_line);
            }
            card
        })
        .child(details)
        .child(el().grow(1.0))
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .child(back)
                .child(
                    Button::new(forward_label)
                        .variant(ButtonVariant::Contrast)
                        .on_press(|s: &mut App| s.next_sign())
                        .build(k)
                        .key("next-sign"),
                ),
        )
}

fn step_note(t: &tok::Theme, ty: &Typeface, number: &str, title: &str) -> El {
    row()
        .items_center()
        .gap(space::S2)
        .child(
            el().size(22.0, 22.0)
                .radius(11.0)
                .center()
                .fill(t.control_track)
                .child(
                    text(number)
                        .font(ty.size(11.0, 600.0))
                        .color(t.text_secondary),
                ),
        )
        .child(text(title).font(ty.of(type_::LABEL)).color(t.text))
}

fn settings(app: &App, t: &tok::Theme, k: &Kit, ty: &Typeface, layer: &mut Vec<El>) -> El {
    let size_field = TextInput::new(&app.size_input)
        .label(tr(app.lang, "Punktgröße", "Point size"))
        .width(Some(72.0))
        .on_edit(|s: &mut App| &mut s.size_input)
        .on_change(|s: &mut App, tx: &mut rune::Tx| {
            if let Ok(size) = s.size_input.text.trim().parse::<u32>()
                && (MIN_SIZE..=MAX_SIZE).contains(&size)
                && size != s.typography.size
            {
                s.set_size(size);
                tx.resize_window(window_for(size));
            }
        })
        .on_submit(|s: &mut App, tx: &mut rune::Tx| {
            let size = s
                .size_input
                .text
                .trim()
                .parse::<u32>()
                .unwrap_or(s.typography.size);
            s.set_size(size);
            s.size_input.text = s.typography.size.to_string();
            tx.resize_window(window_for(s.typography.size));
        })
        .build(k)
        .key("size-input");

    let family_picker = Combobox::new(
        "font-family",
        &app.family_combo,
        &app.font_options,
        |s: &mut App| &mut s.family_combo,
    )
    .label(tr(app.lang, "Schriftart", "Font family"))
    .current(Some(&app.typography.family))
    .search_placeholder(tr(app.lang, "Schrift suchen…", "Search fonts…"))
    .width(360.0)
    .max_height(240.0)
    .on_choose(|s: &mut App, family: &str, tx: &mut rune::Tx| {
        s.set_family(family);
        let name = s.typography.family.clone();
        tx.set_font_families(name.clone(), name);
    })
    .build(k, layer);

    let step = |label: &'static str, delta: i32| {
        Button::new(label)
            .variant(ButtonVariant::Neutral)
            .on_press_tx(move |s: &mut App, tx: &mut rune::Tx| {
                let next = s.typography.size as i32 + delta;
                s.set_size(next as u32);
                s.size_input.text = s.typography.size.to_string();
                tx.resize_window(window_for(s.typography.size));
            })
            .build(k)
    };

    let preview = col()
        .w_full()
        .gap(space::S2)
        .padding(space::S3)
        .radius(radius::LG)
        .fill(t.card)
        .border(1.0, t.card_border)
        .child(
            text(tr(app.lang, "Vorschau", "Preview"))
                .w(CONTENT_W - 24.0)
                .wrap()
                .font(ty.of(type_::SECTION))
                .color(t.text_secondary),
        )
        .child(
            text(tr(
                app.lang,
                "Gebärdensprache lernen",
                "Learn sign language",
            ))
            .w(CONTENT_W - 24.0)
            .wrap()
            .font(ty.size(26.0, 600.0))
            .color(t.text),
        )
        .child(
            text(tr(
                app.lang,
                "Die Gebärde Schritt für Schritt durchblättern.",
                "Step through the sign, one pose at a time.",
            ))
            .w(CONTENT_W - 24.0)
            .wrap()
            .font(ty.of(type_::BODY))
            .color(t.text_secondary),
        );

    col()
        .w_full()
        .h_full()
        .padding(space::S6)
        .gap(space::S6)
        .fill(t.bg)
        .child(
            row()
                .w_full()
                .items_center()
                .gap(space::S2)
                .child(
                    text(tr(app.lang, "Einstellungen", "Settings"))
                        .font(ty.size(24.0, 600.0))
                        .color(t.text),
                )
                .child(el().grow(1.0))
                .child(
                    Button::new(tr(app.lang, "Zurück", "Back"))
                        .variant(ButtonVariant::Neutral)
                        .on_press(|s: &mut App| s.home())
                        .build(k)
                        .key("settings-back"),
                ),
        )
        .child(preview)
        .child(
            col()
                .w_full()
                .gap(space::S1)
                .child(
                    text(tr(app.lang, "Schriftgröße", "Font size"))
                        .font(ty.of(type_::LABEL))
                        .color(t.text),
                )
                .child(
                    row()
                        .items_center()
                        .gap(space::S2)
                        .child(step("−", -1).key("size-down"))
                        .child(size_field)
                        .child(step("+", 1).key("size-up"))
                        .child(
                            text(format!("{MIN_SIZE}–{MAX_SIZE} pt"))
                                .font(ty.of(type_::SECTION))
                                .color(t.text_secondary),
                        ),
                ),
        )
        .child(
            col()
                .w_full()
                .gap(space::S1)
                .child(
                    text(tr(app.lang, "Schriftart", "Font family"))
                        .font(ty.of(type_::LABEL))
                        .color(t.text),
                )
                .child(family_picker),
        )
        .child(el().grow(1.0))
        .child(
            col()
                .w_full()
                .gap(space::S1)
                .child(
                    text(tr(
                        app.lang,
                        "Formen: DGS nach DW-DGS (Universität Hamburg), ASL nach allgemeinem Schul-ASL.",
                        "Forms: DGS after DW-DGS (University of Hamburg), ASL after general school ASL.",
                    ))
                    .w(CONTENT_W)
                    .wrap()
                    .font(ty.of(type_::SECTION))
                    .color(t.text_secondary),
                )
                .child(
                    text(tr(
                        app.lang,
                        "Quellen: DW-DGS (Langer et al. 2024), ASLU, Gallaudet Dictionary. Illustrationen: eigene, schematische Zeichnungen.",
                        "Sources: DW-DGS (Langer et al. 2024), ASLU, Gallaudet Dictionary. Illustrations: original, schematic drawings.",
                    ))
                    .w(CONTENT_W)
                    .wrap()
                    .font(ty.of(type_::SECTION))
                    .color(t.text_secondary),
                ),
        )
        .child(
            text(tr(
                app.lang,
                "Änderungen gelten sofort und bleiben gespeichert.",
                "Changes apply immediately and are remembered.",
            ))
            .font(ty.of(type_::SECTION))
            .color(t.text_secondary),
        )
}

fn gear_button(t: &tok::Theme, lang: Lang) -> El {
    let ink = t.text_secondary;
    let mut shape = rune::shape::Shape::new().stroke_with(
        art::ellipse([12.0, 12.0], 4.5, 4.5, 32),
        true,
        1.8,
        rune::shape::LineCap::Round,
        ink,
    );
    for i in 0..8 {
        let a = i as f32 / 8.0 * std::f32::consts::TAU;
        let (sin, cos) = a.sin_cos();
        shape = shape.line(
            [12.0 + 6.0 * cos, 12.0 + 6.0 * sin],
            [12.0 + 9.0 * cos, 12.0 + 9.0 * sin],
            2.4,
            rune::shape::LineCap::Round,
            ink,
        );
    }
    el().size(36.0, 36.0)
        .radius(18.0)
        .center()
        .fill(t.control_track)
        .focusable(true)
        .role("button")
        .label(tr(lang, "Einstellungen", "Settings"))
        .on_press(|s: &mut App| s.open_settings())
        .key("settings")
        .child(canvas(shape).size(24.0, 24.0).a11y_hidden())
}

fn nav_button(t: &tok::Theme, enabled: bool, forward: bool, label: &'static str) -> El {
    let ink = if enabled {
        t.text
    } else {
        t.text_secondary.alpha(0.4)
    };
    let mut shape = rune::shape::Shape::new();
    if forward {
        shape = shape
            .line(
                [7.0, 4.0],
                [16.0, 14.0],
                2.0,
                rune::shape::LineCap::Round,
                ink,
            )
            .line(
                [16.0, 14.0],
                [7.0, 24.0],
                2.0,
                rune::shape::LineCap::Round,
                ink,
            );
    } else {
        shape = shape
            .line(
                [16.0, 4.0],
                [7.0, 14.0],
                2.0,
                rune::shape::LineCap::Round,
                ink,
            )
            .line(
                [7.0, 14.0],
                [16.0, 24.0],
                2.0,
                rune::shape::LineCap::Round,
                ink,
            );
    }
    let button = el()
        .size(36.0, 36.0)
        .radius(18.0)
        .center()
        .fill(t.control_track)
        .focusable(enabled)
        .disabled(!enabled)
        .role("button")
        .label(label)
        .child(canvas(shape).size(24.0, 28.0).a11y_hidden());

    if enabled {
        button.on_press(move |s: &mut App| {
            if s.screen == Screen::Lesson {
                s.step_frame(if forward { 1 } else { -1 });
            }
        })
    } else {
        button
    }
}

// --- recall ---------------------------------------------------------------

fn recall(app: &App, t: &tok::Theme, k: &Kit, accent: Color, ty: &Typeface) -> El {
    let sign = &app.signs()[app.recall.queue[app.recall.at]];
    let answered = app.recall.choice.is_some();

    let options = col()
        .w_full()
        .gap(space::S2)
        .children(app.recall.options.iter().map(|i| {
            let option = &app.signs()[*i];
            let index = *i;
            let correct = *i == app.recall.queue[app.recall.at];
            let chosen = app.recall.choice.map(|choice| choice == *i);
            let mark = Mark::of(chosen, correct);
            choice_button(
                t,
                ty,
                accent,
                option.translation,
                mark,
                !answered,
                move |s: &mut App| s.answer_recall(index),
            )
        }));

    let feedback = match app.recall.choice {
        None => text(tr(
            app.lang,
            "Wähle die richtige Bedeutung.",
            "Choose the right meaning.",
        ))
        .font(ty.of(type_::BODY))
        .color(t.text_secondary),
        Some(choice) if choice == app.recall.queue[app.recall.at] => {
            text(tr(app.lang, "Richtig.", "Correct."))
                .font(ty.of(type_::LABEL))
                .color(accent)
        }
        Some(_) => text(format!(
            "{} {}",
            tr(
                app.lang,
                "Noch nicht — die Bedeutung ist",
                "Not yet — the meaning is"
            ),
            sign.translation
        ))
        .font(ty.of(type_::LABEL))
        .color(t.text),
    };

    let progress = format!(
        "{} {} / {}",
        tr(app.lang, "Frage", "Question"),
        app.recall.at + 1,
        app.recall.queue.len()
    );

    let mut footer = row().w_full().items_center().justify_between().child(
        Button::new(tr(app.lang, "Startseite", "Home"))
            .variant(ButtonVariant::Ghost)
            .on_press(|s: &mut App| s.home())
            .build(k),
    );
    if answered {
        footer = footer.child(
            Button::new(tr(app.lang, "Weiter", "Next"))
                .variant(ButtonVariant::Contrast)
                .on_press(|s: &mut App| s.recall_next())
                .build(k)
                .key("recall-next"),
        );
    } else {
        footer = footer.child(el());
    }

    col()
        .w_full()
        .h_full()
        .padding(space::S6)
        .gap(space::S6)
        .fill(t.bg)
        .child(
            row()
                .w_full()
                .items_center()
                .gap(space::S2)
                .child(Badge::new(app.track.code()).build(k))
                .child(
                    text(tr(app.lang, "Übung", "Practice"))
                        .font(ty.of(type_::LABEL))
                        .color(t.text_secondary),
                )
                .child(el().grow(1.0))
                .child(
                    text(progress)
                        .font(ty.of(type_::LABEL))
                        .color(t.text_secondary),
                ),
        )
        .child(
            text(tr(
                app.lang,
                "Welche Bedeutung hat diese Gebärde?",
                "What does this sign mean?",
            ))
            .w(CONTENT_W)
            .wrap()
            .font(ty.size(24.0, 600.0))
            .color(t.text),
        )
        .child(
            col().w_full().items_center().child(
                canvas(art::bust(t, sign.frames[0]))
                    .size(180.0, 192.0)
                    .role("img")
                    .label(sign.translation)
                    .description(format!("{} {}", sign.form, sign.movement)),
            ),
        )
        .child(
            text(tr(
                app.lang,
                "Versuche die Gebärde zuerst selbst zu gebärden.",
                "Try signing it yourself first.",
            ))
            .w(CONTENT_W)
            .wrap()
            .font(ty.of(type_::SECTION))
            .color(t.text_secondary),
        )
        .child(options)
        .child(feedback.live_region(LiveRegion::Polite))
        .child(el().grow(1.0))
        .child(footer)
}

// --- sentence -------------------------------------------------------------

fn sentence(app: &App, t: &tok::Theme, k: &Kit, accent: Color, ty: &Typeface) -> El {
    let sentence = &app.track.sentences()[app.sentences.at];
    let answered = app.sentences.choice.is_some();
    let chosen = app.sentences.choice;

    let option = |label: String, is_correct: bool| {
        let chosen = app.sentences.choice.map(|answer| answer == is_correct);
        let mark = Mark::of(chosen, is_correct);
        choice_button(
            t,
            ty,
            accent,
            &label,
            mark,
            !answered,
            move |s: &mut App| s.answer_sentence(is_correct),
        )
    };

    let explanation = match chosen {
        None => text(tr(
            app.lang,
            "Welche Reihenfolge folgt der Gebärdensprache?",
            "Which order follows the sign language?",
        ))
        .font(ty.of(type_::BODY))
        .color(t.text_secondary),
        Some(true) => text(sentence.explanation)
            .w(CONTENT_W)
            .wrap()
            .font(ty.of(type_::BODY))
            .color(t.text),
        Some(false) => text(format!(
            "{} {}",
            tr(app.lang, "Noch nicht.", "Not yet."),
            sentence.explanation
        ))
        .w(CONTENT_W)
        .wrap()
        .font(ty.of(type_::BODY))
        .color(t.text),
    };

    let mut footer = row().w_full().items_center().justify_between().child(
        Button::new(tr(app.lang, "Startseite", "Home"))
            .variant(ButtonVariant::Ghost)
            .on_press(|s: &mut App| s.home())
            .build(k),
    );
    if answered {
        footer = footer.child(
            Button::new(tr(app.lang, "Weiter", "Next"))
                .variant(ButtonVariant::Contrast)
                .on_press(|s: &mut App| s.sentence_next())
                .build(k)
                .key("sentence-next"),
        );
    } else {
        footer = footer.child(el());
    }

    col()
        .w_full()
        .h_full()
        .padding(space::S6)
        .gap(space::S6)
        .fill(t.bg)
        .child(
            row()
                .w_full()
                .items_center()
                .gap(space::S2)
                .child(Badge::new(app.track.code()).build(k))
                .child(
                    text(tr(app.lang, "Satzbau", "Word order"))
                        .font(ty.of(type_::LABEL))
                        .color(t.text_secondary),
                )
                .child(el().grow(1.0))
                .child(
                    text(format!(
                        "{} {} / {}",
                        tr(app.lang, "Satz", "Sentence"),
                        app.sentences.at + 1,
                        app.track.sentences().len()
                    ))
                    .font(ty.of(type_::LABEL))
                    .color(t.text_secondary),
                ),
        )
        .child(
            col()
                .w_full()
                .gap(space::S1)
                .child(
                    text(tr(app.lang, "Bilde den Satz", "Build the sentence"))
                        .font(ty.size(24.0, 600.0))
                        .color(t.text),
                )
                .child(
                    text(sentence.prompt)
                        .w(CONTENT_W)
                        .wrap()
                        .font(ty.of(type_::BODY))
                        .color(t.text_secondary),
                ),
        )
        .child(
            col()
                .w_full()
                .gap(space::S2)
                .child(option(sentence.correct.join("  ·  "), true))
                .child(option(sentence.wrong.join("  ·  "), false)),
        )
        .child(explanation.live_region(LiveRegion::Polite))
        .child(el().grow(1.0))
        .child(footer)
}

// --- done -----------------------------------------------------------------

fn done(app: &App, t: &tok::Theme, k: &Kit, accent: Color, ty: &Typeface) -> El {
    let total = app.study_count();
    let learned = app.learned_count();

    col()
        .w_full()
        .h_full()
        .padding(space::S6)
        .gap(space::S6)
        .fill(t.bg)
        .center()
        .child(
            el().size(56.0, 56.0)
                .radius(28.0)
                .center()
                .fill(t.control_track)
                .child(text("✓").font(ty.size(28.0, 600.0)).color(accent)),
        )
        .child(
            text(tr(app.lang, "Fertig!", "Done!"))
                .font(ty.size(30.0, 600.0))
                .color(t.text),
        )
        .child(
            text(format!(
                "{} / {} {}",
                learned,
                total,
                tr(app.lang, "Begriffe gelernt.", "signs learned."),
            ))
            .w(CONTENT_W)
            .wrap()
            .font(ty.of(type_::BODY))
            .color(t.text_secondary),
        )
        .child(
            Button::new(tr(app.lang, "Zur Startseite", "Back to start"))
                .variant(ButtonVariant::Contrast)
                .on_press(|s: &mut App| s.home())
                .build(k)
                .key("home"),
        )
}

// --- shared ---------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mark {
    None,
    Good,
    Bad,
}

impl Mark {
    /// `chosen` says whether this option is the one pressed, `correct` whether it is right.
    fn of(chosen: Option<bool>, correct: bool) -> Mark {
        match (chosen, correct) {
            (Some(true), true) | (Some(false), true) => Mark::Good,
            (Some(true), false) => Mark::Bad,
            _ => Mark::None,
        }
    }
}

fn choice_button(
    t: &tok::Theme,
    ty: &Typeface,
    accent: Color,
    label: &str,
    mark: Mark,
    enabled: bool,
    on_press: impl Fn(&mut App) + 'static,
) -> El {
    let bad = tok::accent(3, t.bg.a > 0.5);
    let (border, ink) = match mark {
        Mark::None => (t.card_border, t.text),
        Mark::Good => (accent, t.text),
        Mark::Bad => (bad, t.text),
    };
    let fill = match mark {
        Mark::None => t.card,
        Mark::Good | Mark::Bad => t.control_track,
    };

    el().w_full()
        .padding(space::S3)
        .radius(radius::MD)
        .fill(fill)
        .border(if mark == Mark::None { 1.0 } else { 2.0 }, border)
        .focusable(enabled)
        .disabled(!enabled)
        .role("button")
        .label(label)
        .cursor(rune::Cursor::Pointer)
        .on_press(on_press)
        .child(
            text(label)
                .w_full()
                .wrap()
                .font(ty.of(type_::BODY))
                .color(ink),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::prefs::Prefs;
    use rune::{Env, Runtime};

    #[test]
    fn every_sign_has_frames_and_a_translation() {
        assert_eq!(Track::Asl.signs().len(), 6);
        assert_eq!(Track::Dgs.signs().len(), 11);
        for track in [Track::Dgs, Track::Asl] {
            for sign in track.signs() {
                assert!(!sign.frames.is_empty(), "{} has no frames", sign.gloss);
                assert!(!sign.translation.is_empty());
                assert_ne!(
                    sign.source(),
                    "unattributed",
                    "{} has no source",
                    sign.gloss
                );
            }
        }
    }

    #[test]
    fn a_scene_renders_headlessly() {
        let env = Env {
            system_dark: true,
            scale: 2.0,
        };
        let mut rt = Runtime::new(App::with_prefs(Prefs::memory()), view, (560.0, 680.0), env);
        rt.frame(0.0);
        assert!(rt.find("dgs").is_some());
    }

    #[test]
    fn arrow_keys_move_the_carousel() {
        let env = Env {
            system_dark: true,
            scale: 2.0,
        };
        let mut app = App::with_prefs(Prefs::memory());
        app.open_track(Track::Dgs);
        let mut rt = Runtime::new(app, view, (560.0, 680.0), env);
        rt.on_key = Some(handle_key);
        rt.frame(0.0);
        rt.key(Key::Right.into());
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.frame, 1);
        rt.key(Key::Left.into());
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.frame, 0);
    }

    #[test]
    fn clicking_a_track_card_opens_its_lesson() {
        let env = Env {
            system_dark: true,
            scale: 2.0,
        };
        let mut rt = Runtime::new(App::with_prefs(Prefs::memory()), view, (560.0, 680.0), env);
        rt.frame(0.0);
        let (x, y) = rt.find("asl").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        for _ in 0..4 {
            rt.frame(1.0 / 60.0);
        }
        assert_eq!(rt.state.screen, Screen::Lesson);
        assert_eq!(rt.state.track, Track::Asl);
    }

    #[test]
    fn clicking_a_storyboard_panel_selects_that_step() {
        let env = Env {
            system_dark: true,
            scale: 2.0,
        };
        let mut app = App::with_prefs(Prefs::memory());
        app.open_track(Track::Dgs);
        app.sign = 5;
        let mut rt = Runtime::new(app, view, (560.0, 760.0), env);
        rt.frame(0.0);
        let (x, y) = rt.find("frame-2").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        for _ in 0..4 {
            rt.frame(1.0 / 60.0);
        }
        assert_eq!(rt.state.frame, 2);
    }

    #[test]
    fn unknown_signs_are_not_marked_learned() {
        let app = App::with_prefs(Prefs::memory());
        assert_eq!(app.learned_count(), 0);
    }
}
