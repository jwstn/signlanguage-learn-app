//! App state, the lesson/quiz flow, and progress persistence.

use rune::TextEdit;
use rune::prefs::Prefs;
use rune_kit::{ComboboxOption, ComboboxState};
use serde::{Deserialize, Serialize};

use crate::content::{Lang, Track};
use crate::fonts;

pub const APP_ID: &str = "de.signlanguage.learn";
pub const MIN_SIZE: u32 = 13;
pub const MAX_SIZE: u32 = 24;
pub const DEFAULT_SIZE: u32 = 17;

#[derive(Clone, Serialize, Deserialize)]
pub struct Typography {
    pub family: String,
    pub size: u32,
}

impl Default for Typography {
    fn default() -> Self {
        Self {
            family: fonts::DEFAULT.to_owned(),
            size: DEFAULT_SIZE,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Home,
    Lesson,
    Recall,
    Sentence,
    Done,
    Settings,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Progress {
    /// Glosses of signs answered correctly at least once.
    pub learned: Vec<String>,
}

/// One recall question: a sign to identify and the options offered with it.
#[derive(Clone, Default)]
pub struct Recall {
    pub queue: Vec<usize>,
    pub at: usize,
    pub options: Vec<usize>,
    pub choice: Option<usize>,
}

#[derive(Clone, Default)]
pub struct Sentences {
    pub at: usize,
    /// `Some(true)` when the sign-order chips were chosen.
    pub choice: Option<bool>,
}

pub struct App {
    pub screen: Screen,
    pub track: Track,
    pub lang: Lang,
    pub sign: usize,
    pub frame: usize,
    pub recall: Recall,
    pub sentences: Sentences,
    pub progress: Progress,
    pub typography: Typography,
    pub size_input: TextEdit,
    pub family_combo: ComboboxState,
    pub font_options: Vec<ComboboxOption>,
    prefs: Prefs,
}

impl App {
    pub fn load() -> App {
        App::with_prefs(Prefs::open(APP_ID))
    }

    pub fn with_prefs(prefs: Prefs) -> App {
        let mut typography: Typography = prefs.get("typography").unwrap_or_default();
        typography.size = typography.size.clamp(MIN_SIZE, MAX_SIZE);
        if !fonts::is_installed(&typography.family) {
            typography.family = fonts::DEFAULT.to_owned();
        }
        let size_input = TextEdit::new(typography.size.to_string());
        let font_options = fonts::families()
            .iter()
            .map(|family| ComboboxOption::new(family.clone(), family.clone()))
            .collect();
        App {
            screen: Screen::Home,
            track: Track::Dgs,
            lang: Lang::De,
            sign: 0,
            frame: 0,
            recall: Recall::default(),
            sentences: Sentences::default(),
            progress: Progress::default(),
            typography,
            size_input,
            family_combo: ComboboxState::default(),
            font_options,
            prefs,
        }
    }

    /// UI scale relative to the 13 pt baseline the type scale is written in.
    pub fn scale(&self) -> f32 {
        self.typography.size as f32 / 13.0
    }

    pub fn set_size(&mut self, size: u32) {
        let size = size.clamp(MIN_SIZE, MAX_SIZE);
        if self.typography.size == size {
            return;
        }
        self.typography.size = size;
        self.save_typography();
    }

    pub fn set_family(&mut self, family: &str) {
        let family = if fonts::is_installed(family) {
            family.to_owned()
        } else {
            fonts::DEFAULT.to_owned()
        };
        if self.typography.family == family {
            return;
        }
        self.typography.family = family;
        self.save_typography();
    }

    fn save_typography(&mut self) {
        let _ = self.prefs.set("typography", &self.typography);
    }

    pub fn open_settings(&mut self) {
        self.size_input.text = self.typography.size.to_string();
        self.screen = Screen::Settings;
    }

    pub fn signs(&self) -> &'static [crate::content::Sign] {
        self.track.signs()
    }

    /// Signs the learner may be tested on: drafts stay visible but out of recall and progress.
    pub fn study_indices(&self) -> Vec<usize> {
        self.signs()
            .iter()
            .enumerate()
            .filter(|(_, sign)| !sign.draft)
            .map(|(i, _)| i)
            .collect()
    }

    /// Signs that count toward the track's progress.
    pub fn study_count(&self) -> usize {
        self.signs().iter().filter(|s| !s.draft).count()
    }

    pub fn current_sign(&self) -> &'static crate::content::Sign {
        &self.signs()[self.sign]
    }

    pub fn learned_count(&self) -> usize {
        self.learned_in(self.track, &self.progress)
    }

    /// Learned signs for a track, read from its saved progress (the home screen shows both).
    pub fn learned_for(&self, track: Track) -> usize {
        let progress: Progress = self.prefs.get(&progress_key(track)).unwrap_or_default();
        self.learned_in(track, &progress)
    }

    fn learned_in(&self, track: Track, progress: &Progress) -> usize {
        track
            .signs()
            .iter()
            .filter(|s| !s.draft && progress.learned.iter().any(|l| l == s.gloss))
            .count()
    }

    pub fn is_learned(&self, gloss: &str) -> bool {
        self.progress.learned.iter().any(|l| l == gloss)
    }

    // --- navigation -------------------------------------------------------

    pub fn open_track(&mut self, track: Track) {
        self.track = track;
        self.lang = track.lang();
        self.progress = self.prefs.get(&progress_key(track)).unwrap_or_default();
        self.sign = 0;
        self.frame = 0;
        self.screen = Screen::Lesson;
    }

    pub fn home(&mut self) {
        self.screen = Screen::Home;
    }

    pub fn step_frame(&mut self, delta: isize) {
        let len = self.current_sign().frames.len();
        self.frame = clamp_step(self.frame, delta, len);
    }

    pub fn select_frame(&mut self, index: usize) {
        let len = self.current_sign().frames.len();
        self.frame = clamp_step(index, 0, len);
    }

    pub fn step_sign(&mut self, delta: isize) {
        let len = self.signs().len();
        self.sign = clamp_step(self.sign, delta, len);
        self.frame = 0;
    }

    pub fn next_sign(&mut self) {
        if self.sign + 1 < self.signs().len() {
            self.step_sign(1);
        } else {
            self.start_recall();
        }
    }

    // --- recall -----------------------------------------------------------

    pub fn start_recall(&mut self) {
        let pool = self.study_indices();
        let n = pool.len();
        self.recall = Recall {
            queue: (0..n).map(|i| pool[(i + 2) % n]).collect(),
            at: 0,
            options: Vec::new(),
            choice: None,
        };
        self.fill_options();
        self.screen = Screen::Recall;
    }

    fn fill_options(&mut self) {
        let pool = self.study_indices();
        let n = pool.len();
        let correct = self.recall.queue[self.recall.at];
        let at = pool.iter().position(|i| *i == correct).unwrap_or(0);
        let mut options = vec![correct];
        for k in 1..4.min(n) {
            let next = pool[(at + k) % n];
            if !options.contains(&next) {
                options.push(next);
            }
        }
        // Rotate so the correct answer is not always first.
        let shift = self.recall.at % options.len();
        options.rotate_left(shift);
        self.recall.options = options;
        self.recall.choice = None;
    }

    pub fn answer_recall(&mut self, option: usize) {
        if self.recall.choice.is_some() {
            return;
        }
        self.recall.choice = Some(option);
        if option == self.recall.queue[self.recall.at] {
            self.mark_learned(self.recall.queue[self.recall.at]);
        }
    }

    pub fn recall_next(&mut self) {
        if self.recall.at + 1 < self.recall.queue.len() {
            self.recall.at += 1;
            self.fill_options();
        } else {
            self.start_sentences();
        }
    }

    // --- sentences --------------------------------------------------------

    pub fn start_sentences(&mut self) {
        self.sentences = Sentences::default();
        self.screen = Screen::Sentence;
    }

    pub fn answer_sentence(&mut self, correct: bool) {
        if self.sentences.choice.is_none() {
            self.sentences.choice = Some(correct);
        }
    }

    pub fn sentence_next(&mut self) {
        if self.sentences.at + 1 < self.track.sentences().len() {
            self.sentences.at += 1;
            self.sentences.choice = None;
        } else {
            self.screen = Screen::Done;
        }
    }

    // --- progress ---------------------------------------------------------

    fn mark_learned(&mut self, sign: usize) {
        let gloss = self.signs()[sign].gloss;
        if self.is_learned(gloss) {
            return;
        }
        self.progress.learned.push(gloss.to_owned());
        let _ = self.prefs.set(&progress_key(self.track), &self.progress);
    }

    #[cfg(test)]
    pub fn progress(&self) -> &Progress {
        &self.progress
    }
}

/// Moves `step` by `delta`, stopping at both ends of `len`.
pub fn clamp_step(step: usize, delta: isize, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    let last = len - 1;
    let next = step as isize + delta;
    next.clamp(0, last as isize) as usize
}

fn progress_key(track: Track) -> String {
    format!("progress_{}", track.id())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::prefs::Prefs;

    #[test]
    fn carousel_stops_at_both_ends() {
        assert_eq!(clamp_step(0, -1, 3), 0);
        assert_eq!(clamp_step(2, 1, 3), 2);
        assert_eq!(clamp_step(0, 1, 3), 1);
        assert_eq!(clamp_step(1, -1, 3), 0);
        assert_eq!(clamp_step(0, 1, 0), 0);
    }

    #[test]
    fn recall_options_hold_the_answer_once() {
        let mut app = App::with_prefs(Prefs::memory());
        app.open_track(Track::Dgs);
        app.start_recall();
        for at in 0..app.recall.queue.len() {
            app.recall.at = at;
            app.fill_options();
            let correct = app.recall.queue[at];
            assert!(app.recall.options.contains(&correct));
            let mut seen = app.recall.options.clone();
            seen.sort_unstable();
            seen.dedup();
            assert_eq!(seen.len(), app.recall.options.len());
        }
    }

    #[test]
    fn a_correct_answer_learns_the_sign_and_saves_it() {
        let prefs = Prefs::memory();
        let mut app = App::with_prefs(prefs);
        app.open_track(Track::Dgs);
        app.start_recall();
        let correct = app.recall.queue[0];
        app.answer_recall(correct);
        assert_eq!(app.progress().learned.len(), 1);
        assert!(app.is_learned(app.signs()[correct].gloss));
    }

    #[test]
    fn a_wrong_answer_does_not_learn() {
        let mut app = App::with_prefs(Prefs::memory());
        app.open_track(Track::Dgs);
        app.start_recall();
        let correct = app.recall.queue[0];
        let wrong = *app.recall.options.iter().find(|o| **o != correct).unwrap();
        app.answer_recall(wrong);
        assert!(app.progress().learned.is_empty());
    }

    #[test]
    fn typography_clamps_and_survives_a_restart() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/typography-test.json");
        let _ = std::fs::remove_file(&path);

        let mut app = App::with_prefs(Prefs::at(&path));
        assert_eq!(app.typography.size, 17);
        app.set_size(99);
        assert_eq!(app.typography.size, 24);
        app.set_size(1);
        assert_eq!(app.typography.size, 13);
        app.set_family("Definitely Not A Font 123");
        assert_eq!(app.typography.family, "Inter");

        let reloaded = App::with_prefs(Prefs::at(&path));
        assert_eq!(reloaded.typography.size, 13);
        assert_eq!(reloaded.typography.family, "Inter");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn drafts_stay_out_of_recall_and_progress() {
        let mut app = App::with_prefs(Prefs::memory());
        app.open_track(Track::Dgs);
        assert_eq!(app.signs().len(), 11);
        assert_eq!(app.study_count(), 6);
        assert!(app.study_indices().iter().all(|i| !app.signs()[*i].draft));
    }

    #[test]
    fn the_lesson_walks_frames_then_signs_then_the_quiz() {
        let mut app = App::with_prefs(Prefs::memory());
        app.open_track(Track::Asl);
        assert_eq!(app.screen, Screen::Lesson);
        app.step_frame(1);
        assert_eq!(app.frame, 1);
        app.step_frame(-1);
        assert_eq!(app.frame, 0);
        let signs = app.signs().len();
        for _ in 0..signs - 1 {
            app.next_sign();
        }
        assert_eq!(app.sign, signs - 1);
        app.next_sign();
        assert_eq!(app.screen, Screen::Recall);
    }
}
