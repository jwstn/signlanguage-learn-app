# Reference vocabulary and conventions for DGS and ASL

Research for issue `02-reference-vocabulary`. All URLs accessed **2026-11-10**.
Everything below is a **proposal for a Deaf signer to review**, not a finished content set. Where I could
not verify a fact against a primary source, the text says so instead of filling the gap.

## 0. Two corrections to the brief before anything else

1. **DGS fingerspelling is one-handed, not two-handed.** The brief assumes DGS = two-handed and
   ASL = one-handed. That is wrong, and it matters because it would drive the wrong illustrations
   for half the app. The IDGS Hamburg glossary defines the German alphabet as one-handed
   ("besteht aus einhändigen Handzeichen"), and the German Deaf association's (BAT) explainer lists
   German alongside American as a one-hand alphabet, with British as the two-hand type. Two-handed
   alphabets belong to **BSL, Auslan and NZSL** — different languages, different letter forms.
2. **SignWriting is a notation, not a dictionary and not a sign language.** It is one option for
   encoding form, but it is not a source of vocabulary and it does not replace video. Nothing in this
   plan depends on it.

If the product brief specifically wants a two-handed alphabet as a *feature*, that is BSL, not DGS,
and should be scoped as a third language rather than folded into DGS.

## 1. Fingerspelling: what each alphabet is, and what a learner must master

### DGS

- One hand, dominant hand, roughly shoulder height, palm generally facing the viewer; the hand
  travels minimally while the handshape changes. A handful of letters carry a specific movement.
- The inventory is the 26 Latin letters **plus** dedicated handshapes for **Ä, Ö, Ü** and for the
  combinations **CH** and **SCH** — the German alphabet encodes written German, including its
  digraphs, not English letters.
- Function: names, foreign words, technical terms, and new concepts with no established sign.
  Convention is to spell a name once, then use an established name sign if one exists.
- A second, genuinely linguistic function: single alphabet handshapes are used as **initialisation**
  (a letter handshape plus movement, e.g. `G` → GYMNASIUM) and as a **mouthing aid** that makes a
  simultaneously produced mouth picture readable. Fluent, reduced spelling of known names and
  acronyms is treated in the literature as **lexicalised** — it behaves like a sign, not a spelling.
- Learner must master: the 31 handshapes (26 + 3 umlauts + 2 digraphs), clear **contrast** between
  near-identical handshapes, the ability to read *reduced* spelling (first and last letter only),
  and the social rule that spelling is a repair strategy, not a substitute for vocabulary.

### ASL

- One hand, 26 handshapes, dominant hand, held in one place just below the dominant shoulder, palm
  toward the addressee for most letters; **G/H** turn sideways, **P/Q** point down; **J** and **Z** are
  the only letters with movement.
- Double letters are shown by a small slide, a bounce, or repeating the handshape — *not* by spelling
  the letter twice at the same spot.
- **Lexicalised fingerspelling** (`#BUS`, `#JOB`) is a distinct category from ordinary spelling
  (`fs-JOHN`) and should be taught as vocabulary, not as spelling.
- Learner must master: production accuracy, then — the harder half — **receptive** reading at speed.
  Fluent signers do not form every letter crisply; readers recognise word shapes. A beginner app that
  only trains production trains the easy half.

**Implication for the app:** both alphabets are *secondary* systems. Teaching them as "the alphabet"
first, without teaching when to spell and how to read spelling, reproduces the most common beginner
failure mode.

## 2. Gloss: why a gloss is not a translation

A gloss is an **identifier for a sign**, written in the surrounding spoken language's words. It is a
label for retrieval and analysis. Three consequences:

- One sign usually maps to **several** spoken words, and one spoken word to several signs. The DW-DGS
  entry `22` covers "nicht / kein / nicht vorhanden sein / fehlen / nicht haben / nicht erlebt
  haben" across four senses; Lifeprint's GLASSES also denotes Gallaudet University and Moses. A
  single English or German word cannot be "the meaning".
- Gloss order is **sign order**, not sentence order in the spoken language. `IX-1 NOT-KNOW` is not
  bad English; it is a correct transcription of a different language.
- Gloss **cannot** carry the simultaneous layer: eyebrows, head, gaze, mouthing, holds, torso. Those
  need a second tier. Any app string that drops them is a lossy label, so the app must never present
  a gloss line as "the sign language sentence".

### Minimal notation used in this document (plain-text, accessible)

I use bracket-scoped non-manual markers rather than overbars, because overbars break in Markdown,
in screen readers, and in copy-paste:

| Token | Meaning |
| --- | --- |
| `[br: …]` | brows raised over the bracketed span (topic, yes/no question, conditional) |
| `[wh: …]` | brows lowered/furrowed over the span (wh-question) |
| `[neg: …]` | negative headshake over the span |
| `[hs: …]` | headshake, when quoting a source that marks it separately |
| `IX-1 / IX-2` | pointing sign to self / addressee |
| `POSS-1` | possessive pointing |
| `CL:…` | classifier/depicting construction |
| `#WORD` | lexicalised fingerspelling |
| `fs-WORD` | ordinary fingerspelling |
| `++` | repeated movement |

**DGS glossing** follows the same logic with German lemmas in capitals (`MUTTER BLUME KAUF NICHT`),
non-manuals on a line above, mouthing noted separately. DGS glossing practice is **less standardised
than ASL's**; the DGS-Korpus project publishes its own annotation conventions, and dictionaries
lemmatise by German headword, which is why the app should store both a stable ID and a display gloss.
**ASL glossing** has no academy either. Lifeprint states plainly that gloss is not a written form of
ASL, not English in capitals, and that there is "no universal modern academic standard"; Gallaudet's
BIBIBI conventions and the ASLLRP SignStream conventions are the closest thing to reference practice.

## 3. Regional variation and which variety to name

### DGS

Variation is **lexical and pervasive**, and it is documented, not anecdotal. The DGS-Korpus project
filmed 330 signers in **13 regions** (2010–2012) chosen partly by the catchment areas of current and
former schools for the deaf, state borders, the former East/West border and suspected dialect
boundaries. Its elicitation list was built from concepts *known* to vary: bread, egg, water, man,
woman, birthday, satisfied, mistake, plus months, seasons and colours. Published distribution maps
show e.g. BLUE3 concentrated in the south and several distinct GREEN and BROWN variants.

**Reference variety to name:** none exists in the sense of a standard. The honest label is
**"citation forms as lemmatised in the DW-DGS (DGS-Korpus, University of Hamburg), with regional
variants noted"** — that is a documented, citable basis rather than an invented standard.

### ASL

ASL also varies by region, by generation, and by community — **Black ASL** is the best-documented
case of a systematic variety, not a "dialect error". There is no academy and no official variety.
Lifeprint's own glossing page warns against folk rules such as "ASL always uses topic-comment".

**Reference variety to name:** **"documented citation forms, region of the reviewer stated"**. For a
first release, name the reviewing signer's region (e.g. "reviewed by a signer from the US Midwest")
or the lexicon used (ASL-LEX / ASLLRP Sign Bank), and treat that as the project's variety.

### How to mention variants without drawing everything twice

Policy I recommend, and that the content model can carry:

1. **One illustrated citation form per entry.** Never two drawings for one sense.
2. A short **text note** under the entry: "also signed: …" with the *regions* named in words, no
   second picture.
3. **Only promote a variant to its own entry** when it is not mutually intelligible in context, or
   when the app is region-targeted.
4. Where a concept is a known variation hotspot (bread, water, man, woman, colours, months), say so
   *in the entry*, because pretending uniformity is the thing learners get burned by.
5. Store `variant_of` and `region` fields per item from day one; retrofitting them later means
   re-recording the whole set.

## 4. Grammar for six topic-comment patterns

Both languages are **topic-prominent**: fronted, brow-raised material followed by a comment. Both
**lack articles**, both lack an overt copula in predicative constructions, and both mark sentence
type on the face rather than by word order. The examples below are **constructed illustrations of
the cited patterns**; a native signer must confirm each before it ships.

### DGS at a glance

- Basic order **SOV**; the verb is clause-final in main and embedded clauses alike. An empirical
  sentence-reproduction study (22 native/near-native signers) found (S)OV at 64.7%, (S)VO 12.6%,
  SV 12.2%, other 10.5%, with **verb type** as the main predictor: agreement, spatial and
  handling-classifier verbs favour OV, plain body-anchored verbs favour VO.
- **Time and place come first**, before the subject.
- **No articles, no copula.** Linking a subject to a predicate uses determiners instead: `DA`
  (existential/possessive 'there is / have'), and a locative or article determiner in predicative
  constructions (Happ & Vorköper).
- **Two topic markings**: base-generated/frame-setting topics take **lowered brows + dense eyes**;
  moved/aboutness topics take **raised brows**. So "raised brows = topic" is an over-simplification.
- **Yes/no questions**: same word order as declaratives; **raised brows scoped over the whole
  clause**, head forward, final sign held.
- **Wh-questions**: **lowered/furrowed brows + head tilted slightly forward**; the wh-sign's position
  **varies** (initial, in the position of the questioned constituent, or final), and repetition of
  the wh-sign is attested. Wh-doubling is a real pattern, not an error.
- **Negation**: manual `NICHT` follows the verb, and the **headshake is obligatory**. A headshake on
  `NICHT` alone is ungrammatical in DGS; the shake must cover the predicate (and may spread over
  whole constituents). Manual negation is optional only in the sense that the non-manual alone can
  negate; the reverse is not allowed. Negative signs also include `NICHTS`, `KEIN`, `NIE`.
- **Mouthing** (Mundbild) accompanies many signs and is part of the lexical entry, not decoration.

Six patterns (DGS):

| # | Pattern | Gloss | Meaning |
| --- | --- | --- | --- |
| 1 | Statement, no copula | `IX-1 HUNGRIG` | "I'm hungry." |
| 2 | Topic + comment | `[br: BROT] IX-1 MÖGEN` | "Bread — I like it." |
| 3 | Possession | `POSS-1 MUTTER ARBEIT` | "My mother works." (no verb 'to be') |
| 4 | Negation | `[neg: IX-1 KAFFEE TRINKEN NICHT]` | "I don't drink coffee." |
| 5 | Yes/no question | `[br: IX-2 HUNGRIG]` | "Are you hungry?" |
| 6 | Wh-question | `[wh: IX-2 WOHNEN WO]` | "Where do you live?" (also `WO … WOHNEN`) |

Note on 4: the headshake must span `TRINKEN … NICHT`; a shake only on `NICHT` is the classic learner
error and is ungrammatical per Pfau's description. Note on 6: DGS commonly keeps `WAS`/`WO` in a
clause-final or doubled position, which is exactly where German-speaking learners put it wrong.

### ASL at a glance

- Basic order **SVO**, with **topic-comment** as a frequent discourse strategy that fronts old
  information; time is usually established first. Recent work argues apparent rightward wh-movement
  is really a topic-comment effect, so "wh always goes last" is a teaching shortcut, not a rule.
- **No articles, no copula.** Goodwin & Lillo-Martin's comparison table lists "No articles",
  "No auxiliaries", "No copula" for ASL against English.
- **Topic**: raised brows (+ slight backward head tilt, hold, then a break) over the fronted
  constituent.
- **Yes/no question**: **raised brows** over the questioned proposition, eyes widened, head forward,
  direct gaze, final sign held. Measured at ~100% brow raise for ASL polar questions.
- **Wh-question**: **lowered/furrowed brows**, narrowed eyes, head forward, plus raised shoulders /
  head tilt in some descriptions; the marker scopes over the clause.
- **Negation**: a manual negative (`NOT`, `NEVER`, `NONE`, `NOT-YET`) plus a **headshake**. Unlike
  DGS, ASL permits the headshake on the negative sign itself. Negative incorporation exists
  (`DON'T-KNOW`, `DON'T-LIKE`).
- Beginner trap worth teaching explicitly: "What is your name?" is **`YOU NAME?` with a wh-face**,
  not `YOU NAME WHAT`. Naming this in the app prevents the single most common beginner calque.

Six patterns (ASL):

| # | Pattern | Gloss | Meaning |
| --- | --- | --- | --- |
| 1 | Statement, no copula | `PRO-1 HUNGRY` | "I'm hungry." |
| 2 | Topic + comment | `[br: DOG] PRO-1 LIKE` | "Dogs — I like them." |
| 3 | Possession | `POSS-1 MOTHER WORK` | "My mother works." |
| 4 | Negation | `[neg: PRO-1 COFFEE LIKE NOT]` | "I don't like coffee." |
| 5 | Yes/no question | `[br: PRO-2 HUNGRY]` | "Are you hungry?" |
| 6 | Wh-question | `[wh: PRO-2 GO WHERE]` | "Where are you going?" |

Note on 4: placement of `NOT` relative to the predicate varies with predicate type and emphasis;
confirm the chosen order with the reviewer rather than treating one order as the rule. Note on 6:
`WHERE` may equally appear clause-initially — the eyebrow lowering, not the position, is what makes
it a question.

## 5. Licensing and attribution

| Source | What it is | Reusable? | Obligation / risk |
| --- | --- | --- | --- |
| **DW-DGS / DGS-Korpus (IDGS, U. Hamburg)** | corpus-based DGS dictionary + 50 h public corpus | **Partly.** Private and non-commercial use of the site is allowed; downloading videos/images to embed elsewhere is limited to **teaching purposes** | Cite the dataset DOI (`10.25592/dgs.corpus-3.0`) and link via `meine-dgs.de/details/<ID>.html`. **Shipping corpus video or frames in an app needs a licence agreement.** Maps and dictionary text: treat as reference, do not copy. |
| **Lifeprint / ASL University** | ASL lessons + dictionary, Bill Vicars | **No.** "All rights reserved". The permission page explicitly forbids using the material in any app, including free apps, and forbids embedding videos/images | Linking to pages is allowed. **Do not scrape it to build content.** Fine as a *reading reference* for the reviewer, not as a data source. |
| **ASL-LEX** | lexical database, 2,723 signs | **Yes, conditionally.** Download page states **CC BY 4.0** excluding sign reference videos; the GitHub repo and the SIGN-HUB compendium state **CC BY-NC 4.0** | **Conflict — treat as CC BY-NC 4.0** until confirmed in writing. Attribution: cite both ASL-LEX papers (2021, 2017). Videos are *not* covered. |
| **SignDict** | community DGS dictionary | **Per video.** Each video carries its own CC licence, some **NC** | Must name author + licence + link to source for every video, and mirror files rather than hotlink. Project-level licence is described inconsistently (CC-BY-SA vs CC-BY-NC-SA) — check each entry. |
| **Spread the Sign** | EU project, DGS + ASL + ~40 others | **No.** "All the content … is only for personal use"; research or commercial use needs permission from the European Sign Language Centre | Useful for *comparing variants* during review; not a content source. |
| **SignWriting** | notation system | Notation itself is openly specified; **glyph fonts/images have their own terms** | Only relevant if we adopt SignWriting as a form-encoding; do not lift glyph images without checking. |
| **Published dictionaries/lexicons generally** | e.g. university press dictionaries | **No** | Dictionary *senses* are editorial content. Copying a sense list is a copyright issue; using a dictionary to *verify* a sign is not. |

**The rule that follows:** the 60-sign tables below are **selection decisions plus pointers**, not
licensed content. Illustrations must be **commissioned originals from a Deaf illustrator** — a drawing
traced from any of the above videos is a derivative work and inherits the restriction.

## 6. Candidate 60-sign vocabulary

Proposal only. Columns: gloss used in the app (capitals = gloss label, not translation), the everyday
meaning, the source I checked the item against, and a variation/ambiguity flag.

### DGS — 60 items

Source key: **DW-DGS** = Digitales Wörterbuch der Deutschen Gebärdensprache, look up via the
Deutsch-Index (`korpusdict/overview/index-de.html`). I cite entries as **s.v. <headword>** because the
index page is too large to load programmatically here and I will not invent entry IDs; each headword
must be resolved to an entry ID during content build.

| # | Gloss | Meaning | Source | Flag |
| --- | --- | --- | --- | --- |
| 1 | HALLO | hello | DW-DGS s.v. hallo | — |
| 2 | TSCHÜSS | goodbye | DW-DGS s.v. tschüss | regional alternatives common |
| 3 | BITTE | please / you're welcome | DW-DGS s.v. bitte | two senses, one sign |
| 4 | DANKE | thank you | DW-DGS s.v. danke | — |
| 5 | ENTSCHULDIGUNG | excuse me / sorry | DW-DGS s.v. Entschuldigung | — |
| 6 | JA | yes | DW-DGS s.v. ja | nod is lexical part |
| 7 | NEIN | no | DW-DGS s.v. nein | headshake is lexical part |
| 8 | GUT | good / fine | DW-DGS s.v. gut | — |
| 9 | NAME | name | DW-DGS s.v. Name | — |
| 10 | KENNEN | to know (a person) | DW-DGS s.v. kennen | contrast with WISSEN |
| 11 | MUTTER | mother | DW-DGS s.v. Mutter | — |
| 12 | VATER | father | DW-DGS s.v. Vater | — |
| 13 | SCHWESTER | sister | DW-DGS s.v. Schwester | age-ordered variants exist |
| 14 | BRUDER | brother | DW-DGS s.v. Bruder | age-ordered variants exist |
| 15 | FAMILIE | family | DW-DGS s.v. Familie | — |
| 16 | BABY | baby | DW-DGS s.v. Baby | — |
| 17 | FREUND | friend | DW-DGS s.v. Freund | gender/region variants |
| 18 | MANN | man | DW-DGS s.v. Mann | **known variation hotspot** |
| 19 | FRAU | woman | DW-DGS s.v. Frau | **known variation hotspot** |
| 20 | KIND | child | DW-DGS s.v. Kind | — |
| 21 | WASSER | water | DW-DGS s.v. Wasser | **known variation hotspot** |
| 22 | MILCH | milk | DW-DGS s.v. Milch | — |
| 23 | KAFFEE | coffee | DW-DGS s.v. Kaffee | — |
| 24 | TEE | tea | DW-DGS s.v. Tee | — |
| 25 | BROT | bread | DW-DGS s.v. Brot | **known variation hotspot** |
| 26 | APFEL | apple | DW-DGS s.v. Apfel | — |
| 27 | ESSEN | to eat / food | DW-DGS s.v. essen | noun vs verb senses |
| 28 | TRINKEN | to drink | DW-DGS s.v. trinken | — |
| 29 | HUNGER | hungry | DW-DGS s.v. Hunger | — |
| 30 | MEHR | more | DW-DGS s.v. mehr | — |
| 31–40 | EINS … ZEHN | one … ten | DW-DGS number entries | **numerals vary regionally; no published variant map found — flag as unverified** |
| 41 | ZEIT | time | DW-DGS s.v. Zeit | — |
| 42 | JETZT | now | DW-DGS s.v. jetzt | — |
| 43 | HEUTE | today | DW-DGS s.v. heute | — |
| 44 | MORGEN | tomorrow | DW-DGS s.v. morgen | **homograph with 'morning'** — needs distinct entry |
| 45 | GESTERN | yesterday | DW-DGS s.v. gestern | — |
| 46 | FRÜH | early / morning | DW-DGS s.v. früh | use instead of MORGEN for 'morning' |
| 47 | ABEND | evening | DW-DGS s.v. Abend | — |
| 48 | WOCHE | week | DW-DGS s.v. Woche | — |
| 49 | MONAT | month | DW-DGS s.v. Monat | — |
| 50 | JAHR | year | DW-DGS s.v. Jahr | — |
| 51 | HELFEN | to help | DW-DGS s.v. helfen | — |
| 52 | WOLLEN | to want | DW-DGS s.v. wollen | — |
| 53 | BRAUCHEN | to need | DW-DGS s.v. brauchen | — |
| 54 | MÖGEN | to like | DW-DGS s.v. mögen | — |
| 55 | VERSTEHEN | to understand | DW-DGS s.v. verstehen | — |
| 56 | WISSEN | to know (a fact) | DW-DGS s.v. wissen | contrast with KENNEN |
| 57 | GEHEN | to go | DW-DGS s.v. gehen | — |
| 58 | KOMMEN | to come | DW-DGS s.v. kommen | — |
| 59 | TOILETTE | toilet | DW-DGS s.v. Toilette | etiquette variant common |
| 60 | MÜDE | tired | DW-DGS s.v. müde | — |

### ASL — 60 items

Source key: **LP** = Lifeprint sign page; every URL below was fetched and returned a page titled for
that sign (not the site's 404 page), so the link is real. Lifeprint is a **checking reference only** —
see §5, it cannot be a content or image source.

| # | Gloss | Meaning | Source | Flag |
| --- | --- | --- | --- | --- |
| 1 | HELLO | hello | LP `/h/hello.htm` | waving variant regional |
| 2 | GOODBYE | goodbye | LP `/g/goodbye.htm` | — |
| 3 | PLEASE | please | LP `/p/please.htm` | — |
| 4 | THANK-YOU | thank you | LP `/t/thank-you.htm` | — |
| 5 | SORRY | sorry | LP `/s/sorry.htm` | — |
| 6 | YES | yes | LP `/y/yes.htm` | nod is lexical part |
| 7 | NO | no | LP `/n/no.htm` | headshake is lexical part |
| 8 | GOOD | good | LP `/g/good.htm` | — |
| 9 | FINE | fine | LP `/f/fine.htm` | sense overlaps GOOD |
| 10 | NAME | name | LP `/n/name.htm` | — |
| 11 | MOTHER | mother | LP `/m/mother.htm` | — |
| 12 | FATHER | father | LP `/f/father.htm` | — |
| 13 | SISTER | sister | LP `/s/sister.htm` | — |
| 14 | BROTHER | brother | LP `/b/brother.htm` | — |
| 15 | FAMILY | family | LP `/f/family.htm` | — |
| 16 | BABY | baby | LP `/b/baby.htm` | — |
| 17 | FRIEND | friend | LP `/f/friend.htm` | — |
| 18 | MAN | man | LP `/m/man.htm` | — |
| 19 | WOMAN | woman | LP `/w/woman.htm` | — |
| 20 | CHILD | child | LP `/c/child.htm` | — |
| 21 | WATER | water | LP `/w/water.htm` | — |
| 22 | MILK | milk | LP `/m/milk.htm` | — |
| 23 | COFFEE | coffee | LP `/c/coffee.htm` | — |
| 24 | TEA | tea | LP `/t/tea.htm` | — |
| 25 | BREAD | bread | LP `/b/bread.htm` | — |
| 26 | APPLE | apple | LP `/a/apple.htm` | — |
| 27 | EAT | eat | LP `/e/eat.htm` | FOOD is a related sign |
| 28 | DRINK | drink | LP `/d/drink.htm` | — |
| 29 | HUNGRY | hungry | LP `/h/hungry.htm` | — |
| 30 | MORE | more | LP `/m/more.htm` | — |
| 31–40 | ONE … TEN | one … ten | LP `/o/one.htm` … `/t/ten.htm` | numerals vary by region and by counting context |
| 41 | TIME | time | LP `/t/time.htm` | — |
| 42 | NOW | now | LP `/n/now.htm` | — |
| 43 | TODAY | today | LP `/t/today.htm` | — |
| 44 | TOMORROW | tomorrow | LP `/t/tomorrow.htm` | — |
| 45 | YESTERDAY | yesterday | LP `/y/yesterday.htm` | — |
| 46 | MORNING | morning | LP `/m/morning.htm` | — |
| 47 | NIGHT | night | LP `/n/night.htm` | — |
| 48 | WEEK | week | LP `/w/week.htm` | — |
| 49 | MONTH | month | LP `/m/month.htm` | — |
| 50 | YEAR | year | LP `/y/year.htm` | — |
| 51 | HELP | help | LP `/h/help.htm` | — |
| 52 | WANT | want | LP `/w/want.htm` | — |
| 53 | NEED | need | LP `/n/need.htm` | — |
| 54 | LIKE | like | LP `/l/like.htm` | — |
| 55 | UNDERSTAND | understand | LP `/u/understand.htm` | — |
| 56 | KNOW | know | LP `/k/know.htm` | contrast KNOW vs KNOW-THAT |
| 57 | GO | go | LP `/g/go.htm` | — |
| 58 | COME | come | LP `/c/come.htm` | — |
| 59 | BATHROOM | bathroom / toilet | LP `/b/bathroom.htm` | etiquette variant common |
| 60 | TIRED | tired | LP `/t/tired.htm` | — |

**Deliberate exclusions:** body-part and pointing signs (I/you), profanity, and culture-specific items.
`I`/`YOU` are pointing, not lexical signs in either language, and should be taught as grammar, not
vocabulary.

## 7. Review checklist for the Deaf signer

1. Confirm or replace each DGS headword with the DW-DGS entry ID and the **variant used in the
   reviewer's region**.
2. Confirm the six glossed sentence patterns, especially: DGS negation scope, DGS wh-position,
   ASL `NOT` placement.
3. Confirm number signs 1–10 against the reviewer's own usage (the weakest-sourced block).
4. Confirm `MORGEN`/`FRÜH` split and `KENNEN`/`WISSEN` split are taught as minimal pairs, not synonyms.
5. Decide the named reference variety wording for the store listing ("citation forms per DW-DGS" /
   "reviewed by a signer from …").

## 8. Explicit uncertainties

- **The brief's DGS two-handed premise is wrong** (§0). Needs a decision, not a silent fix.
- **No single standard variety exists** for either language. "Reference variety" is a product
  decision + a named reviewer, not a linguistic fact.
- **DW-DGS entry IDs are not cited** — the German index page exceeds my fetch limits, and inventing
  IDs would be worse than omitting them. Resolve during content build.
- **DGS numeral variation** is widely reported by signers but I found no published variant map; the
  corpus variation studies I read covered colours, months/weekdays and 34 everyday nouns, not numerals.
- **ASL-LEX licence is contradictory** across its own pages (CC BY 4.0 vs CC BY-NC 4.0). Treated
  conservatively as NC. Get written confirmation before relying on it.
- **SignDict's project-level licence** is described as CC-BY-SA in one place and CC-BY-NC-SA in
  another; only the per-video licence is authoritative.
- **DGS glossing conventions** are less standardised than ASL's; the notation in §2 is my proposal,
  consistent with the sources, not a published standard.
- The **wh-position** statements for both languages describe what is attested and variable; a fixed
  "rule" would be a teaching simplification the sources do not support.
- I did **not** verify sign forms visually. No sign in this document has been checked against video by
  me; that is precisely the reviewer's job.

## 9. Sources

All accessed 2026-11-10.

**DGS fingerspelling**
- IDGS, Universität Hamburg — *Glossar linguistischer Fachbegriffe* (Fingeralphabet: one-handed; `sch` handshape): https://www.sign-lang.uni-hamburg.de/glex/intro/glossar.html
- IDGS, Universität Hamburg — *Fingeralphabet in DGS* (Goldschmidt 2023): https://www.idgs.uni-hamburg.de/taubwissen/sprache-kultur/dgs/fingeralphabet-in-dgs.html
- IDGS — *Fingeralphabet: Funktion und Verwendung*: https://www.idgs.uni-hamburg.de/taubwissen/sprache-kultur/dgs/funktion-und-verwendung-des-deutschen-fingeralphabets.html
- Bundesarbeitsgemeinschaft Taubblinden (BAT) — *Gebärdensprache* (German vs American one-hand; British two-hand): https://bundesarbeitsgemeinschaft-taubblinden.de/infothek/gebaerdensprache/
- DSGS Handbuch, Kap. 13 — *Fingeralphabet* (Ä/Ö/Ü/CH/SCH handshapes; fluent vs clear spelling; lexicalisation): https://dsgs-handbuch.ch/kapitel-13-fingeralphabet-fa/
- Deutscher Gehörlosenbund — *Die Deutsche Gebärdensprache* (flyer): https://gehoerlosenbund.de/browser/4160/druckdaten_flyer_2_dgb.pdf

**DGS grammar**
- Bross, F. (2020) — *Encoding different types of topics and foci in DGS*, Glossa (SOV; two topic markings; non-manual line notation): https://doi.org/10.5334/gjgl.1094
- *The clausal syntax of German Sign Language* (2019), Zenodo (glossing of non-manuals): https://doi.org/10.5281/zenodo.3560717
- Sentence-reproduction study of DGS word order (2022), Göttingen (64.7% (S)OV; verb-type effects; yes/no and wh non-manuals; wh-position variation): https://doi.org/10.53846/goediss-9407
- Pfau, R. — *On the syntax of negation and modals in LSC and DGS* (UvA) (NICHT follows verb; headshake obligatory; headshake on NICHT alone ungrammatical in DGS): https://www.uva.nl/binaries/content/documents/personalpages/p/f/r.pfau/profile-en/profile-en/uva%3Afoldout%5B3%5D/cpitem%5B34%5D/asset
- Pfau, R. (2008) — *The grammar of headshake* (DGS negation): https://dare.uva.nl/personal/pure/en/publications/the-grammar-of-headshake-a-typological-perspective-on-german-sign-language-negation(6e2a713c-c3e3-41c6-bc07-cc06bb06e755).html
- Steinbach et al. — *Word order, word order and morphological case* (SOV; no copula; determiners `da`/`dort`; no articles): https://ebrary.net/111112/language_literature/word_order
- SIGN-HUB — *A Grammar of German Sign Language (DGS)* (PDF): https://thesignhub.eu/assets/grammar/332/signhub_grammar_dgs.pdf

**DGS dictionaries, corpus and variation**
- DW-DGS — *Wörterbuch* overview (corpus-based, German index, regional distribution maps): https://www.sign-lang.uni-hamburg.de/dgs-korpus/woerterbuch.html
- DW-DGS — Deutsch-Index: https://www.sign-lang.uni-hamburg.de/korpusdict/overview/index-de.html
- DW-DGS — entry 22 (`nicht/kein/…`, four senses): https://www.sign-lang.uni-hamburg.de/korpusdict/bags/bag22.html
- DW-DGS — entry 16 (BLUE, regional variants linked): https://www.sign-lang.uni-hamburg.de/korpusdict/bags/bag16.html
- DGS-Korpus — *Data Statement for the Public DGS Corpus* (13 regions; criteria incl. school catchment areas and East/West border): https://www.sign-lang.uni-hamburg.de/dgs-korpus/arbeitspapiere/DGS-Korpus_AP06-2020-01v03_en.pdf
- Langer et al. — *A Colorful First Glance at Data on Regional Variation* (variation in colours; isoglosses; caveats): https://www.sign-lang.uni-hamburg.de/dgs-korpus/files/inhalt_pdf/LREC_2012_Colours.pdf
- Hanke et al. — *Elicitation methods in the DGS Corpus Project* (the 34 variation-prone concepts: bread, egg, water, man, woman, birthday, satisfied, mistake …): https://www.sign-lang.uni-hamburg.de/lrec/pub/10026.pdf
- *Detecting Regional and Age Variation in a Growing Corpus of DGS* (2017): https://doi.org/10.25592/uhhfdm.1900
- MEINE DGS — landing page and DOIs: https://www.sign-lang.uni-hamburg.de/meinedgs/landing/meinedgs.html

**DGS licensing**
- MEINE DGS — *Lizenzbedingungen* (private/non-commercial use; download for teaching only; link URL pattern): https://www.sign-lang.uni-hamburg.de/meinedgs/release2/overview/license_de.html
- Hanke et al. — *Publishing DGS corpus data* (conditions of use; restrictive by design): https://www.sign-lang.uni-hamburg.de/lrec/pub/18018.pdf

**ASL gloss and fingerspelling**
- Lifeprint / ASL University — *Glossing in ASL* (no universal standard; gloss ≠ translation; fs- vs #; NMM scope): https://www.lifeprint.com/asl101/topics/gloss.htm
- Gallaudet/UConn BIBIBI — *ASL Annotation Conventions* (ID glosses, IX(referent), POSS, FS(), NS()): https://bslcorpusproject.org/wp-content/uploads/Bibibi_Digging_Handout.pdf
- Georgetown HSLDB — *Category Key* (corpus gloss symbol inventory): https://hsldb.georgetown.edu/symbols/gloss-category.php
- *American manual alphabet* (one-handed; handshape pairs; double letters): https://en.wikipedia.org/wiki/American_manual_alphabet
- ASL.Land — *Finger Spelling 101* (double-letter slide vs bounce; receptive difficulty): https://asl.land/deaf/fschart.php
- Signing Online — *Fingerspelling* (dominant hand, 45° palm, no arm movement, double letters): https://legacy.signingonline.com/references/fingerspelling

**ASL grammar**
- Goodwin & Lillo-Martin (LSA 2020) — English/ASL morpheme comparison table ("No articles", "No copula"): https://slla.lab.uconn.edu/wp-content/uploads/sites/1793/2020/01/LSA_2020_Goodwin_Lillo-Martin.pdf
- Dachkovsky, Healy & Sandler — *Visual intonation in two sign languages* (ASL yes/no brow raise 100%; wh brow furrow, cheek raise): https://signlab.haifa.ac.il/wp-content/uploads/2013/01/Visual_Intonation_in_two_sign_languages.pdf
- Kimmelman & Pfau — *Information Structure in Sign Languages* (topic brow raise + prosodic break; wh furrowed brows): https://vadimkimmelman.com/papers/Kimmelman%20Pfau%202016%20IS%20in%20SL.pdf
- *Wh-movement and the position of Spec-CP* (ASL wh non-manuals; topic-comment origin of final wh-elements): https://pmc.ncbi.nlm.nih.gov/articles/PMC11225928/
- Wilbur & Patschke (1999) — *Syntactic correlates of brow raise in ASL*: https://www.researchgate.net/publication/233695148_Syntactic_Correlates_of_Brow_Raise_in_ASL
- Pfau — *Negation in LSC and DGS* (contrast with ASL's headshake distribution): see DGS grammar entry above

**ASL variation**
- ASL-LEX 2.0 — *Instructions* (glosses are identifiers, "may not be" translations): https://asl-lex.org/instructions.html
- Lifeprint — *Glossing in ASL* (warning against "ASL always uses topic-comment" / "wh always last"): URL above

**Licensing**
- Lifeprint — *Permission rules* (no app use, no embedding, all rights reserved): https://www.lifeprint.com/asl101/pages-layout/permission.htm
- ASL-LEX — *Download Data* (CC BY 4.0 excluding videos): https://asl-lex.org/download.html
- ASL-LEX GitHub (CC BY-NC 4.0): https://github.com/ASL-LEX/asl-lex
- SIGN-HUB — *Lexical Resource: ASL-LEX* (licence listed as CC BY-NC 4.0): https://www.sign-lang.uni-hamburg.de/lr/compendium/lex/asllex.html
- Spread the Sign — *About* ("not allowed to download or use our videos or data without permission"): https://www.spreadthesign.com/en.gb/about/
- SignDict — *FAQ* (per-video CC licence, attribution required): https://docs.signdict.org/faq/
- SignDict — *API* (licence display requirement, mirror don't hotlink): https://docs.signdict.org/api/
- Open Source Observatory — *Co-creation in open source sign language databases* (SignDict CC BY-NC-SA description): https://interoperable-europe.ec.europa.eu/collection/open-source-observatory-osor/news/co-creation-open-source-word-sign-language-databases
- ASCCC OERI — *Open Educational Resources and ASL* (Lifeprint listed as "all rights reserved"; few ASL resources are openly licensed): https://asccc-oeri.org/open-educational-resources-and-american-sign-language/
