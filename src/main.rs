//! Sign Language Learn — an offline DGS/ASL starter app built with Rune.
//!
//! Two tracks, one starter lesson each: a sign carousel, a recall check, and a sentence-order
//! question. Progress stays on this machine.

mod art;
mod content;
mod state;

use rune::tok::{self, radius, space, type_};
use rune::{AppSpec, Color, Cx, El, Key, LiveRegion, TextStyle, canvas, col, el, row, text};
use rune_kit::{Badge, Button, ButtonVariant, Kit};

use crate::content::{Track, tr};
use crate::state::{App, Screen};

fn main() {
    rune::run(AppSpec::<App> {
        on_key: Some(handle_key),
        scenes: &[
            ("home", |_s: &mut App| {}),
            ("lesson", |s: &mut App| {
                s.progress.learned.clear();
                s.open_track(Track::Dgs);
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
        ],
        ..AppSpec::new("Sign Language Learn", (560.0, 680.0), App::load, view)
    });
}

fn view(app: &App, cx: &mut Cx<App>) -> El {
    let dark = cx.system_dark();
    let t = tok::theme(dark);
    let k = Kit::neutral(dark);
    let accent = tok::accent(0, dark);

    match app.screen {
        Screen::Home => home(app, &t, &k, accent),
        Screen::Lesson => lesson(app, &t, &k, accent),
        Screen::Recall => recall(app, &t, &k, accent),
        Screen::Sentence => sentence(app, &t, &k, accent),
        Screen::Done => done(app, &t, &k, accent),
    }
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

fn home(app: &App, t: &tok::Theme, k: &Kit, accent: Color) -> El {
    let cards = row()
        .w_full()
        .gap(space::S3)
        .child(track_card(app, t, k, accent, Track::Dgs))
        .child(track_card(app, t, k, accent, Track::Asl));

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
                    text("Gebärdensprache lernen")
                        .font(TextStyle::new(30.0, 600.0))
                        .color(t.text),
                )
                .child(
                    text("DGS und ASL üben — offline, ohne Konto.")
                        .font(type_::BODY)
                        .color(t.text_secondary),
                ),
        )
        .child(cards)
        .child(
            col()
                .w_full()
                .gap(space::S2)
                .child(
                    text("So funktioniert's")
                        .font(type_::SECTION)
                        .color(t.text_secondary),
                )
                .child(
                    row()
                        .w_full()
                        .items_center()
                        .gap(space::S3)
                        .child(step_note(t, "1", "Ansehen"))
                        .child(step_note(t, "2", "Üben"))
                        .child(step_note(t, "3", "Sätze")),
                ),
        )
        .child(el().grow(1.0))
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .child(
                    col()
                        .gap(2.0)
                        .child(
                            text("Schematische Illustrationen · v0.1")
                                .font(type_::SECTION)
                                .color(t.text_secondary),
                        )
                        .child(
                            text("Prüfung durch gehörlose Personen steht aus.")
                                .font(type_::SECTION)
                                .color(t.text_secondary),
                        ),
                )
                .child(text("Rune").font(type_::SECTION).color(t.text_secondary)),
        )
}

fn track_card(app: &App, t: &tok::Theme, k: &Kit, accent: Color, track: Track) -> El {
    let learned = app.learned_for(track);
    let total = track.signs().len();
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
                    text(format!(
                        "{} · {}",
                        total,
                        tr(track.lang(), "Begriffe", "signs")
                    ))
                    .font(type_::SECTION)
                    .color(t.text_secondary),
                ),
        )
        .child(text(track.title()).font(type_::TITLE).color(t.text))
        .child(
            text(track.lesson())
                .font(type_::BODY)
                .color(t.text_secondary),
        )
        .child(el().grow(1.0))
        .child(
            row()
                .w_full()
                .items_center()
                .gap(space::S2)
                .child(
                    el().h(6.0)
                        .w_full()
                        .grow(1.0)
                        .radius(3.0)
                        .fill(t.control_track)
                        .child(
                            el().h_full()
                                .grow(learned as f32 / total.max(1) as f32)
                                .radius(3.0)
                                .fill(accent),
                        ),
                )
                .child(text(progress).font(type_::SECTION).color(t.text_secondary)),
        )
}

// --- lesson ---------------------------------------------------------------

fn lesson(app: &App, t: &tok::Theme, k: &Kit, accent: Color) -> El {
    let sign = app.current_sign();
    let frames = sign.frames.len();
    let dark = t.bg.a > 0.5;

    let header = row()
        .w_full()
        .items_center()
        .gap(space::S2)
        .child(Badge::new(app.track.code()).build(k))
        .child(
            text(app.track.lesson())
                .font(type_::LABEL)
                .color(t.text_secondary),
        )
        .child(el().grow(1.0))
        .child(
            text(format!(
                "{} {} / {}",
                tr(app.lang, "Begriff", "Sign"),
                app.sign + 1,
                app.signs().len()
            ))
            .font(type_::LABEL)
            .color(t.text_secondary),
        );

    let carousel = row()
        .w_full()
        .items_center()
        .justify_center()
        .gap(space::S3)
        .child(nav_button(
            t,
            accent,
            app.frame > 0,
            false,
            tr(app.lang, "Vorheriger Schritt", "Previous step"),
        ))
        .child(
            canvas(art::bust(t, sign.frames[app.frame]))
                .key("frame")
                .size(220.0, 235.0)
                .role("img")
                .label(sign.translation)
                .description(format!("{} {}", sign.form, sign.movement)),
        )
        .child(nav_button(
            t,
            accent,
            app.frame + 1 < frames,
            true,
            tr(app.lang, "Nächster Schritt", "Next step"),
        ));

    let dots = row().items_center().gap(6.0).children((0..frames).map(|i| {
        let active = i == app.frame;
        el().size(7.0, 7.0)
            .radius(3.5)
            .fill(if active { accent } else { t.control_off })
    }));

    let step_line = row()
        .w_full()
        .items_center()
        .justify_center()
        .gap(space::S2)
        .child(dots)
        .child(
            text(format!(
                "{} {} / {}",
                tr(app.lang, "Schritt", "Step"),
                app.frame + 1,
                frames
            ))
            .font(type_::SECTION)
            .color(t.text_secondary),
        );

    let mut details = col()
        .w_full()
        .gap(space::S1)
        .child(text(sign.form).font(type_::BODY).color(t.text_secondary))
        .child(text(sign.movement).font(type_::BODY).color(t.text));
    if let Some(variant) = sign.variant {
        details = details.child(
            text(format!("Regional: {variant}"))
                .font(type_::SECTION)
                .color(t.text_secondary),
        );
    }

    let back = Button::new(tr(app.lang, "Startseite", "Home"))
        .variant(ButtonVariant::Ghost)
        .on_press(|s: &mut App| s.home())
        .build(k);
    let forward_label = if app.sign + 1 < app.signs().len() {
        tr(app.lang, "Nächster Begriff", "Next sign")
    } else {
        tr(app.lang, "Zur Übung", "To practice")
    };

    let _ = dark;

    col()
        .w_full()
        .h_full()
        .padding(space::S6)
        .gap(space::S6)
        .fill(t.bg)
        .child(header)
        .child(
            col()
                .w_full()
                .gap(space::S1)
                .child(
                    text(sign.translation)
                        .font(TextStyle::new(28.0, 600.0))
                        .color(t.text),
                )
                .child(
                    text(app.track.lesson())
                        .font(type_::BODY)
                        .color(t.text_secondary),
                ),
        )
        .child(
            col()
                .w_full()
                .gap(space::S2)
                .padding(space::S3)
                .radius(radius::LG)
                .fill(t.card)
                .border(1.0, t.card_border)
                .role("group")
                .label(tr(app.lang, "Gebärde in Schritten", "Sign in steps"))
                .a11y_value(format!(
                    "{} {} / {}",
                    tr(app.lang, "Schritt", "Step"),
                    app.frame + 1,
                    frames
                ))
                .child(carousel)
                .child(step_line),
        )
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

fn step_note(t: &tok::Theme, number: &str, title: &str) -> El {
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
                        .font(TextStyle::new(11.0, 600.0))
                        .color(t.text_secondary),
                ),
        )
        .child(text(title).font(type_::LABEL).color(t.text))
}

fn nav_button(
    t: &tok::Theme,
    accent: Color,
    enabled: bool,
    forward: bool,
    label: &'static str,
) -> El {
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
    let _ = accent;

    el().size(36.0, 36.0)
        .radius(18.0)
        .center()
        .fill(t.control_track)
        .focusable(enabled)
        .disabled(!enabled)
        .role("button")
        .label(label)
        .on_press(move |s: &mut App| {
            if s.screen == Screen::Lesson {
                s.step_frame(if forward { 1 } else { -1 });
            }
        })
        .child(canvas(shape).size(24.0, 28.0).a11y_hidden())
}

// --- recall ---------------------------------------------------------------

fn recall(app: &App, t: &tok::Theme, k: &Kit, accent: Color) -> El {
    let sign = &app.signs()[app.recall.queue[app.recall.at]];
    let answered = app.recall.choice.is_some();

    let options = col()
        .w_full()
        .gap(space::S2)
        .children(app.recall.options.iter().map(|i| {
            let option = &app.signs()[*i];
            let correct = *i == app.recall.queue[app.recall.at];
            let mark = match app.recall.choice {
                None => Mark::None,
                Some(choice) if choice == *i => {
                    if correct {
                        Mark::Good
                    } else {
                        Mark::Bad
                    }
                }
                Some(_) if correct => Mark::Good,
                Some(_) => Mark::None,
            };
            let index = *i;
            choice_button(
                t,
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
        .font(type_::BODY)
        .color(t.text_secondary),
        Some(choice) if choice == app.recall.queue[app.recall.at] => {
            text(tr(app.lang, "Richtig.", "Correct."))
                .font(type_::LABEL)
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
        .font(type_::LABEL)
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
                        .font(type_::LABEL)
                        .color(t.text_secondary),
                )
                .child(el().grow(1.0))
                .child(text(progress).font(type_::LABEL).color(t.text_secondary)),
        )
        .child(
            text(tr(
                app.lang,
                "Welche Bedeutung hat diese Gebärde?",
                "What does this sign mean?",
            ))
            .font(TextStyle::new(24.0, 600.0))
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
        .child(options)
        .child(feedback.live_region(LiveRegion::Polite))
        .child(el().grow(1.0))
        .child(footer)
}

// --- sentence -------------------------------------------------------------

fn sentence(app: &App, t: &tok::Theme, k: &Kit, accent: Color) -> El {
    let sentence = &app.track.sentences()[app.sentences.at];
    let answered = app.sentences.choice.is_some();
    let chosen = app.sentences.choice;

    let option = |label: String, is_correct: bool| {
        let mark = match chosen {
            None => Mark::None,
            Some(answer) if answer == is_correct => {
                if is_correct {
                    Mark::Good
                } else {
                    Mark::Bad
                }
            }
            Some(_) if is_correct => Mark::Good,
            Some(_) => Mark::None,
        };
        choice_button(t, accent, &label, mark, !answered, move |s: &mut App| {
            s.answer_sentence(is_correct)
        })
    };

    let explanation = match chosen {
        None => text(tr(
            app.lang,
            "Welche Reihenfolge folgt der Gebärdensprache?",
            "Which order follows the sign language?",
        ))
        .font(type_::BODY)
        .color(t.text_secondary),
        Some(true) => text(sentence.explanation).font(type_::BODY).color(t.text),
        Some(false) => text(format!(
            "{} {}",
            tr(app.lang, "Noch nicht.", "Not yet."),
            sentence.explanation
        ))
        .font(type_::BODY)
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
                        .font(type_::LABEL)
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
                    .font(type_::LABEL)
                    .color(t.text_secondary),
                ),
        )
        .child(
            col()
                .w_full()
                .gap(space::S1)
                .child(
                    text(tr(app.lang, "Bilde den Satz", "Build the sentence"))
                        .font(TextStyle::new(24.0, 600.0))
                        .color(t.text),
                )
                .child(
                    text(sentence.prompt)
                        .font(type_::BODY)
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

fn done(app: &App, t: &tok::Theme, k: &Kit, accent: Color) -> El {
    let total = app.signs().len();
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
                .child(text("✓").font(TextStyle::new(28.0, 600.0)).color(accent)),
        )
        .child(
            text(tr(app.lang, "Fertig!", "Done!"))
                .font(TextStyle::new(30.0, 600.0))
                .color(t.text),
        )
        .child(
            text(format!(
                "{} / {} {}",
                learned,
                total,
                tr(app.lang, "Begriffe gelernt.", "signs learned."),
            ))
            .font(type_::BODY)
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

fn choice_button(
    t: &tok::Theme,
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
        .child(text(label).font(type_::BODY).color(ink))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::prefs::Prefs;
    use rune::{Env, Runtime};

    #[test]
    fn every_sign_has_frames_and_a_translation() {
        for track in [Track::Dgs, Track::Asl] {
            assert_eq!(track.signs().len(), 6);
            for sign in track.signs() {
                assert!(!sign.frames.is_empty(), "{} has no frames", sign.gloss);
                assert!(!sign.translation.is_empty());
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
    fn unknown_signs_are_not_marked_learned() {
        let app = App::with_prefs(Prefs::memory());
        assert_eq!(app.learned_count(), 0);
    }
}
