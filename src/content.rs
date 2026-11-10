//! The app's content: two tracks (DGS/German, ASL/English), one starter lesson each.
//!
//! Only the starter lesson is illustrated so far; the full 60-sign list from the research notes is
//! content work for later. Every sign here is a citation form drawn schematically and still needs
//! review by a Deaf signer (see `.scratch/offline-sign-learning/map.md`).
//!
//! A gloss is internal notation and is never shown to the learner; the learner sees `translation`.

use crate::art::{HandShape, Pose};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Track {
    Dgs,
    Asl,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    De,
    En,
}

impl Track {
    pub fn lang(self) -> Lang {
        match self {
            Track::Dgs => Lang::De,
            Track::Asl => Lang::En,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Track::Dgs => "DGS",
            Track::Asl => "ASL",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Track::Dgs => "dgs",
            Track::Asl => "asl",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Track::Dgs => "Deutsche Gebärdensprache",
            Track::Asl => "American Sign Language",
        }
    }

    pub fn lesson(self) -> &'static str {
        match self {
            Track::Dgs => "Lektion 1 · Begrüßung & Familie",
            Track::Asl => "Lesson 1 · Greetings",
        }
    }

    pub fn signs(self) -> &'static [Sign] {
        match self {
            Track::Dgs => DGS,
            Track::Asl => ASL,
        }
    }

    pub fn sentences(self) -> &'static [Sentence] {
        match self {
            Track::Dgs => DGS_SENTENCES,
            Track::Asl => ASL_SENTENCES,
        }
    }
}

pub fn tr<'a>(lang: Lang, de: &'a str, en: &'a str) -> &'a str {
    match lang {
        Lang::De => de,
        Lang::En => en,
    }
}

pub struct Sign {
    /// Internal gloss, for content review only.
    pub gloss: &'static str,
    pub translation: &'static str,
    pub form: &'static str,
    pub movement: &'static str,
    pub variant: Option<&'static str>,
    /// A draft has been drawn but not reviewed by a Deaf signer.
    pub draft: bool,
    pub frames: &'static [Pose],
}

impl Sign {
    /// The reference this entry was checked against; shown in the app's attribution.
    pub fn source(&self) -> &'static str {
        match self.gloss {
            "HALLO" => "DW-DGS 1349#4",
            "DANKE" => "DW-DGS 1349#1",
            "BITTE" => "DW-DGS 1018#1",
            "JA" => "DW-DGS (gap, signer review)",
            "NEIN" => "DW-DGS 1311#2",
            "HUNGER" => "DW-DGS 93#3",
            "MUTTER" => "DW-DGS 329#3",
            "VATER" => "DW-DGS 79#1",
            "SCHWESTER" => "DW-DGS 164#1",
            "OMA" => "DW-DGS 264#1",
            "OPA" => "DW-DGS 98#1",
            "HELLO" => "ASLU hello",
            "THANK-YOU" => "ASLU thank-you",
            "PLEASE" => "ASLU please",
            "YES" => "ASLU yes",
            "NO" => "ASLU no",
            "HUNGRY" => "ASLU hungry",
            _ => "unattributed",
        }
    }
}

pub struct Sentence {
    /// The spoken sentence the learner is asked to express.
    pub prompt: &'static str,
    /// Correct sign-order chips.
    pub correct: &'static [&'static str],
    /// Spoken-word-order distractor chips.
    pub wrong: &'static [&'static str],
    /// Why the sign order is what it is.
    pub explanation: &'static str,
}

use HandShape::{Fist, Flat, Open};

static DGS: &[Sign] = &[
    Sign {
        gloss: "HALLO",
        translation: "Hallo",
        form: "Offene Hand am Kopf, Handfläche zum Gegenüber, Finger gespreizt.",
        movement: "Zweimal leicht zur Seite winken.",
        variant: None,
        draft: false,
        frames: &[
            Pose {
                hand: Open,
                at: [126.0, -185.0],
            },
            Pose {
                hand: Open,
                at: [160.0, -185.0],
            },
        ],
    },
    Sign {
        gloss: "DANKE",
        translation: "Danke",
        form: "Flache Hand am Kinn, Finger zusammen, Handfläche zum Körper.",
        movement: "Die Hand vom Kinn nach unten zum Körper führen.",
        variant: None,
        draft: false,
        frames: &[
            Pose {
                hand: Flat,
                at: [50.0, -146.0],
            },
            Pose {
                hand: Flat,
                at: [65.0, -118.0],
            },
            Pose {
                hand: Flat,
                at: [50.0, -70.0],
            },
        ],
    },
    Sign {
        gloss: "BITTE",
        translation: "Bitte",
        form: "Flache Hand vor der Brust, Handfläche nach oben.",
        movement: "Eine kleine Kreisbewegung vor der Brust.",
        variant: Some("Regional auch mit einer Handbewegung nach vorn."),
        draft: false,
        frames: &[
            Pose {
                hand: Flat,
                at: [45.0, -60.0],
            },
            Pose {
                hand: Flat,
                at: [70.0, -45.0],
            },
            Pose {
                hand: Flat,
                at: [40.0, -45.0],
            },
        ],
    },
    Sign {
        gloss: "JA",
        translation: "Ja",
        form: "Faust vor der Brust, Daumen an der Seite.",
        movement: "Die Faust einmal nach unten bewegen, wie ein Nicken.",
        variant: None,
        draft: false,
        frames: &[
            Pose {
                hand: Fist,
                at: [50.0, -75.0],
            },
            Pose {
                hand: Fist,
                at: [50.0, -48.0],
            },
        ],
    },
    Sign {
        gloss: "NEIN",
        translation: "Nein",
        form: "Flache Hand vor dem Körper, Finger zusammen.",
        movement: "Die Hand einmal zur Seite bewegen.",
        variant: None,
        draft: false,
        frames: &[
            Pose {
                hand: Flat,
                at: [35.0, -60.0],
            },
            Pose {
                hand: Flat,
                at: [72.0, -60.0],
            },
        ],
    },
    Sign {
        gloss: "HUNGER",
        translation: "Hunger haben",
        form: "Flache Hand am Bauch, Finger zusammen, Handfläche zum Körper.",
        movement: "Einmal vom Bauch zur Brust und zurück.",
        variant: Some("Mancherorts eine kreisende statt einer auf- und ab-Bewegung."),
        draft: false,
        frames: &[
            Pose {
                hand: Flat,
                at: [50.0, -6.0],
            },
            Pose {
                hand: Flat,
                at: [50.0, -56.0],
            },
            Pose {
                hand: Flat,
                at: [50.0, -6.0],
            },
        ],
    },
    Sign {
        gloss: "MUTTER",
        translation: "Mutter",
        form: "Flache Hand an der Kinnseite, Finger zusammen, Handfläche zum Gesicht.",
        movement: "Einmal kurz am Kinn abwärts.",
        variant: None,
        draft: true,
        frames: &[
            Pose {
                hand: Flat,
                at: [5.0, -212.0],
            },
            Pose {
                hand: Flat,
                at: [10.0, -196.0],
            },
        ],
    },
    Sign {
        gloss: "VATER",
        translation: "Vater",
        form: "Offene Hand an der Stirn, Handfläche zum Gesicht.",
        movement: "Von der Stirn zum Kinn führen.",
        variant: None,
        draft: true,
        frames: &[
            Pose {
                hand: Open,
                at: [10.0, -220.0],
            },
            Pose {
                hand: Open,
                at: [16.0, -205.0],
            },
            Pose {
                hand: Flat,
                at: [-8.0, -190.0],
            },
        ],
    },
    Sign {
        gloss: "SCHWESTER",
        translation: "Schwester",
        form: "Flache Hand am Kinn, Finger zusammen, Handfläche zum Körper.",
        movement: "Vom Kinn abwärts führen.",
        variant: None,
        draft: true,
        frames: &[
            Pose {
                hand: Flat,
                at: [0.0, -212.0],
            },
            Pose {
                hand: Flat,
                at: [0.0, -182.0],
            },
        ],
    },
    Sign {
        gloss: "OMA",
        translation: "Oma",
        form: "Offene Hand an der Stirn, Handfläche zum Gesicht.",
        movement: "Eine kleine Bewegung an der Stirn, einmal wiederholt.",
        variant: None,
        draft: true,
        frames: &[
            Pose {
                hand: Open,
                at: [12.0, -218.0],
            },
            Pose {
                hand: Open,
                at: [30.0, -208.0],
            },
            Pose {
                hand: Open,
                at: [12.0, -218.0],
            },
        ],
    },
    Sign {
        gloss: "OPA",
        translation: "Opa",
        form: "Flache Hand vor der Brust, Handfläche zum Körper.",
        movement: "Von der Brust über das Kinn zur Stirn führen.",
        variant: None,
        draft: true,
        frames: &[
            Pose {
                hand: Flat,
                at: [0.0, -70.0],
            },
            Pose {
                hand: Flat,
                at: [-8.0, -190.0],
            },
            Pose {
                hand: Open,
                at: [12.0, -218.0],
            },
        ],
    },
];

static ASL: &[Sign] = &[
    Sign {
        gloss: "HELLO",
        translation: "Hello",
        form: "Open hand at the temple, palm facing out, fingers spread.",
        movement: "Wave the hand to the side once or twice.",
        variant: None,
        draft: false,
        frames: &[
            Pose {
                hand: Open,
                at: [126.0, -180.0],
            },
            Pose {
                hand: Open,
                at: [160.0, -180.0],
            },
        ],
    },
    Sign {
        gloss: "THANK-YOU",
        translation: "Thank you",
        form: "Flat hand at the chin, fingers together, palm toward you.",
        movement: "Move the hand down and away from the chin.",
        variant: None,
        draft: false,
        frames: &[
            Pose {
                hand: Flat,
                at: [50.0, -140.0],
            },
            Pose {
                hand: Flat,
                at: [82.0, -112.0],
            },
        ],
    },
    Sign {
        gloss: "PLEASE",
        translation: "Please",
        form: "Flat hand on the chest, palm toward the body.",
        movement: "A small circle on the chest.",
        variant: None,
        draft: false,
        frames: &[
            Pose {
                hand: Flat,
                at: [45.0, -60.0],
            },
            Pose {
                hand: Flat,
                at: [70.0, -45.0],
            },
            Pose {
                hand: Flat,
                at: [45.0, -40.0],
            },
        ],
    },
    Sign {
        gloss: "YES",
        translation: "Yes",
        form: "Fist in front of the chest, thumb at the side.",
        movement: "Move the fist down once, like a nod.",
        variant: None,
        draft: false,
        frames: &[
            Pose {
                hand: Fist,
                at: [50.0, -75.0],
            },
            Pose {
                hand: Fist,
                at: [50.0, -48.0],
            },
        ],
    },
    Sign {
        gloss: "NO",
        translation: "No",
        form: "Flat hand in front of the body, fingers together.",
        movement: "Move the hand to the side once.",
        variant: None,
        draft: false,
        frames: &[
            Pose {
                hand: Flat,
                at: [35.0, -60.0],
            },
            Pose {
                hand: Flat,
                at: [72.0, -60.0],
            },
        ],
    },
    Sign {
        gloss: "HUNGRY",
        translation: "Hungry",
        form: "Flat hand on the chest, fingers together, palm toward the body.",
        movement: "A small circle on the chest.",
        variant: None,
        draft: false,
        frames: &[
            Pose {
                hand: Flat,
                at: [50.0, -70.0],
            },
            Pose {
                hand: Flat,
                at: [70.0, -45.0],
            },
            Pose {
                hand: Flat,
                at: [40.0, -45.0],
            },
        ],
    },
];

static DGS_SENTENCES: &[Sentence] = &[
    Sentence {
        prompt: "Ich habe Hunger.",
        correct: &["Ich", "Hunger"],
        wrong: &["Ich", "habe", "Hunger"],
        explanation: "DGS stellt das Verb ans Ende: Subjekt – Objekt – Verb. Artikel und \"sein\" fehlen.",
    },
    Sentence {
        prompt: "Wie heißt du?",
        correct: &["Du", "Name", "was"],
        wrong: &["Wie", "heißt", "du"],
        explanation: "In DGS steht die W-Frage am Ende: Subjekt – Objekt – Fragezeichen. Die Brauen gehen dabei nach unten.",
    },
];

static ASL_SENTENCES: &[Sentence] = &[
    Sentence {
        prompt: "I want water.",
        correct: &["I", "want", "water"],
        wrong: &["I", "water", "want"],
        explanation: "ASL is subject – verb – object. Articles and the copula are left out.",
    },
    Sentence {
        prompt: "What's your name?",
        correct: &["You", "name", "what"],
        wrong: &["What", "your", "name"],
        explanation: "The wh-sign tends to come at the end, with the brows lowered.",
    },
];
