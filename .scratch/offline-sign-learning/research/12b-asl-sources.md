# ASL lexical sources for the remaining 54 signs

Research for ticket `12-remaining-signs`, ASL half. Access date for every URL: **2026-11-16**.
DGS is out of scope here; the DGS source problem is in `02-reference-vocabulary.md` §5 and ticket 09.

Method: I fetched the rights holders' own pages for every licence statement and every attestation
below, and read the ASL-LEX 2.0 data file the project publishes (2,723 records). No dictionary text or
media is reproduced. Where a row says `[i]`, the value is **my inference** and is not in the source;
where it says `[!]`, a Deaf signer or ASL teacher must confirm before anything is drawn.

**Headline:** no ASL lexicon may be bundled in this app. The best *verification* pair is **ASL Signbank**
(ID glosses, citation-form video, phonology, regional dialect — non-commercial reuse) plus **ASL-LEX 2.0**
(machine-readable phonological coding — licence contradictory). **ASLLRP Sign Bank** is the third
attestation and the only one that carries example counts. All three are citation-only for us. Reading
them to verify a sign is permitted; shipping their text, images or video is not, and nothing here
licenses a traced drawing.

---

## 0. Summary

1. **Source settled: ASL Signbank for the lexeme, ASL-LEX 2.0 for the parameters.** ASL Signbank is the
   only ASL resource that is at once current, dictionary-shaped rather than corpus-shaped, built around
   ID glosses for annotation, and published with a stated licence and a fixed citation. ASL-LEX is the
   only ASL resource that publishes per-sign phonological coding as data. Neither may be bundled.
2. **No openly licensed ASL lexical source permits bundling.** ASL-LEX's *metadata* is the only
   candidate: its download page and its OSF deposit say CC BY 4.0, while the footer of the same page,
   the About page footer, the GitHub README, the Hamburg compendium and the 2021 paper's Crossref
   record say CC BY-NC (or CC BY-NC-ND) 4.0. Three CC licences in play, none reconciled. Treat as
   non-commercial and citation-only until the rights holders answer in writing. No ASL
   Signbank-style dataset exists under a permissive licence: Global Signbank hosts NGT, Kata Kolok
   and EmblemsNL only.
3. **Attestation: 60/60 have a primary attestation; 58/60 have ASL-LEX coding; 57/60 carry an ASL
   Signbank ID gloss in the ASL-LEX cross-reference; 0/60 were checked against video by a human.**
   Every one of the 54 remaining signs therefore still needs the reviewer the ticket already requires.
4. **Numerals: a static frame set can honestly teach one form in one context.** Palm orientation for
   ONE–FIVE flips between counting and informational use; TEN has more than one production; SIXTEEN–
   NINETEEN have several attested productions and differ dialectally. What is *not* documented is a
   region-by-region map of ONE–TEN of the kind the DGS corpus publishes. Draw the counting form, label
   the context on the card, and do not claim it is "the" number.
5. **One entry I would drop:** `FINE` (two ASL-LEX records with identical coding, sense covered by
   `GOOD`). `BATHROOM` should be relabelled `TOILET`, and `GOODBYE` and `HUNGRY` need `variant_note`s
   because each is the same sign as another gloss we already teach or list.

---

## 1. What counts as "primary" here

Three kinds of source are in play, and they answer different questions:

| Question | Source type | Example |
|---|---|---|
| Is this a lexical sign at all, and what is its ID? | lexicon / ID-gloss list | ASL Signbank, ASLLRP Sign Bank |
| What are its phonological parameters? | coded lexical database | ASL-LEX 2.0 |
| Is this form used in this region/context? | corpus or variation study | ASLLRP (multi-signer), Power & Meier (2026), Purdue report |

A dictionary's *own* entry page and its *own* licence page are the primary evidence for that
dictionary. A third-party summary (the Hamburg compendium, an OER lesson, a blog) is used here only to
locate a source or to corroborate a licence conflict — never as the sole attestation of a sign.

I did not use memory as evidence. Where the only support for a form detail is my own knowledge of ASL,
the cell says `[i]` and is listed in §8.

---

## 2. The source landscape

### 2.1 ASL Signbank — the lexeme of record

- Home page: <https://aslsignbank.com/>. Describes itself as "a collection of ASL signs linked with ID
  glosses", an annotation tool for ELAN/SLAAASh, developed at the University of Connecticut and
  Gallaudet University; entry data includes "phonology, semantic field, regional dialect, and
  relations to other signs".
- Size: 3,702 signs, of which 2,848 are publicly browsable; fuller phonological detail needs a
  (manually approved) account — <https://www.sign-lang.uni-hamburg.de/lr/compendium/lex/aslsignbank.html>,
  last modified 2025-08-14.
- Licence: **CC BY-NC-SA 4.0**, stated on <https://aslsignbank.com/about/copyright/>.
- Reuse: <https://aslsignbank.com/about/conditions/> is unusually explicit — "You are welcome to
  re-use and share the images and videos on this website", with in-text citation, the full reference,
  watermarked images, a direct link for videos, and a 5–10 % allowance for for-profit print. Draft
  (non-teal-background) media may not be disseminated.
- Why it is the lexeme of record: the ID glosses it defines are the same strings ASL-LEX
  cross-references (`SignBankAnnotationID`), so an ASL-LEX row and an ASL Signbank entry can be tied
  together without guesswork.

**Verdict:** best attestation source; **no bundling** (NC + SA). Its SA clause is the sharper problem:
embedding NC-SA media would force share-alike onto the combined work and contradict what MIT promises
downstream.

### 2.2 ASL-LEX 2.0 — the parameter data, with a licence that contradicts itself

- Project: <https://asl-lex.org/>; contents and coding: <https://asl-lex.org/about.html>.
- Data: <https://asl-lex.org/download.html> → OSF node <https://osf.io/zpha4/>. 2,723 signs, 60+
  properties, cross-references to ASL Signbank, SLAAASh and ASL-CDI 2.0.
- ID glosses: <https://asl-lex.org/instructions.html> — "The primary purposes of the glosses … are to
  uniquely identify each sign … they may not be accurate translations". This is the sentence that lets
  us use their gloss as an identifier and our own English as the meaning.
- Licence evidence, all fetched today:

| Page | Statement |
|---|---|
| `download.html`, body | "ASL-LEX database and the ASL-LEX visualization (excluding sign reference videos)" are **CC BY 4.0**; videos © ASL-LEX.org |
| `download.html`, footer | "ASL-LEX database and visualization **CC BY-NC 4.0**" |
| `about.html`, footer | **CC BY-NC 4.0** |
| GitHub `ASL-LEX/asl-lex` README | **CC BY-NC 4.0** |
| OSF API for node `zpha4` (`node_license` → licence `563c1cf88c5e4a3877f9e96a`) | **CC BY 4.0** |
| Hamburg compendium, ASL-LEX entry (modified 2025-04-11) | **CC BY-NC 4.0** |
| Crossref, DOI `10.1093/deafed/enaa038` (the 2021 paper) | **CC BY-NC-ND 4.0** |

So the *database* is claimed as both BY and BY-NC by the same rights holder on the same day, and the
*paper* is a third licence again. This is not a case where a conservative reading loses much: we do not
need to redistribute the data, only to read it.

- What the published file actually codes (from `visualization/data/sign_props.json`, 2,723 records):
  handshape, non-dominant handshape, selected fingers, major/minor/second minor location, movement,
  repeated movement, contact, spread, flexion, thumb position, ulnar rotation, sign type, number of
  morphemes, compound flag, initialized flag, lexical class, English translations, SignBank IDs.
- **What it does not code: palm orientation, and non-manual markers.** There is no orientation field and
  no face field. Every orientation and every face statement in §5 is therefore mine (`[i]`). This is the
  single most important limitation for turning this data into drawings.
- The coding also contains at least one evident error and several blind spots: `EIGHT` carries
  handshape `1` where the contact finger is the middle finger (selected finger `m`); `UNDERSTAND` is
  coded with a single static handshape although the sign's whole point is a handshape change; the
  compound signs SISTER, BROTHER, MAN and WOMAN are coded with only one of their two morphemes. Number
  coverage is fragmentary: the `Number` class contains only zero, one, two, three, four, six, seven,
  eight, nine, eleven and hundred. **FIVE, TEN and 12–19 are simply absent.**

**Verdict:** best parameter source, citation-only, and not drawable without video.

### 2.3 ASLLRP Sign Bank / ASLLVD — existence in citation form, with counts

- Overview: <https://www.bu.edu/asllrp/ASL-SignBank-and-other-Resources.html>. As of 2025-11-03 the
  Sign Bank holds almost 48,300 examples, including citation-form signs from the BU American Sign
  Language Lexicon Video Dataset (ASLLVD), an RIT collection and a DawnSignPress collection, plus signs
  segmented from continuous signing.
- Sign Bank: <https://dai.cs.rutgers.edu/dai/s/signbank>. The public index lists primary entries with
  example counts (e.g. `MOTHER (115)`, `NO (92)`, `GOODBYE` appears as `WAVE-GOODBYE (9)`).
- Terms: <https://www.bu.edu/asllrp/signbank-terms.pdf> — access "for research purposes"; **no
  commercial use** without written permission; **no redistribution** of the video data; attribution
  required: "Carol Neidle and Dimitris Metaxas, American Sign Language Linguistic Research Project
  (ASLLRP) Sign Bank © 2022, Boston and Rutgers Universities".
- Its lemmatisation is corpus-driven and sometimes coarser than a dictionary's: `HUNGRY` shares an entry
  with `WISH`, `PLEASE` with `ENJOY`, and everyday `TODAY`, `NEED` and `BATHROOM` do not appear as
  primary entries at all. That is why it is the *third* source, not the first.

**Verdict:** good for "this sign exists, produced by several signers, n examples"; useless as a
dictionary and not bundleable.

### 2.4 Sources that cannot carry the job

| Source | Why not |
|---|---|
| **Lifeprint / ASLU** (Bill Vicars) | "All rights reserved"; the permission page of 2026 says "Do NOT use my materials to create an app" and "even if it is a free app", forbids making "electronic study cards", and forbids converting videos or pictures "to other formats or likenesses" and posting them. Reading a page to check a fact is lawful, but the project should not depend on it and should not cite it as a content source. Note: `src/content.rs` currently cites `ASLU` for six shipped signs — those citation strings should move to ASL Signbank/ASL-LEX when the entries are reviewed. |
| **Gallaudet Dictionary of ASL** | © Gallaudet University Press; permissions by written request to gupress@gallaudet.edu, "allow six to eight weeks for processing". No reuse without a signed grant. |
| **Spread the Sign** | European Sign Language Centre: personal use only; research or commercial use needs a licence. Good only for eyeballing variants during review. |
| **WLASL / MS-ASL** | Recognition corpora, not lexicons: gloss lists whose clips are harvested from third-party sites (the WLASL paper names ASLU and ASL-LEX as sources), under C-UDA "academic and computational use only". The underlying video rights do not travel with the dataset. |
| **SignStudy** | Compendium entry: 4,500 signs with parameters and semantic categories, but "Licence: information not available" and "Temporarily unavailable". Unusable. |
| **Global Signbank** (Radboud/UvA) | Successor to NGT Signbank; hosts **Kata Kolok, NGT and EmblemsNL only** — no ASL dataset. Its code is BSD-3, its data per-dataset; nothing here helps ASL. |
| **SIGN-HUB** | Grammar and compendium work; its ASL lexical entry points at ASL-LEX. Not an independent ASL lexicon. |
| **Wikimedia Commons** | Per-file PD/CC; the ASL categories are thin and mostly alphabet or historical plates. Usable only file by file, not as a 54-sign source. |
| **Purdue RVL-SLLL database** | Signed agreement, research only, no redistribution, and only 39 motion primitives. Its *report* is citable for number variation (see §6). |
| **ASL-LEX reference videos** | © ASL-LEX.org, expressly excluded from the CC grant. Never embed, never trace. |

---

## 3. Licence table

`Bundle?` asks only one question: may the material (or a derivative of it) ship inside an offline MIT
desktop app? "Free to view" is not "free to reuse".

| Source | Rights holder | What it is | Reuse allowed | Attribution line required | Bundle? |
|---|---|---|---|---|---|
| **ASL Signbank** | J. A. Hochgesang, O. Crasborn, D. Lillo-Martin (UConn / Gallaudet) | ID glosses, citation-form video, phonology, regional dialect | **CC BY-NC-SA 4.0**; images/videos may be reused with attribution and watermark; 5–10 % allowance for for-profit print; drafts excluded | In-text "(ASL Signbank, 2026)" + full reference: Hochgesang, J. A., Crasborn, O., & Lillo-Martin, D. (2026). *ASL Signbank*. <https://aslsignbank.com>. <https://doi.org/10.6084/m9.figshare.9741788> | **No** (NC + SA) |
| **ASL-LEX 2.0** | K. Emmorey, N. Caselli, Z. Sevcikova Sehyr, A. Cohen-Goldberg (SDSU / BU / Tufts) | 2,723 signs × 60+ properties; reference videos | Contradictory: CC BY 4.0 (download page body, OSF) vs CC BY-NC 4.0 (footers, GitHub, compendium) vs CC BY-NC-ND 4.0 (paper). Videos reserved | Sevcikova Sehyr, Caselli, Cohen-Goldberg & Emmorey (2021), *JDSDE* 26(2):263–277, doi:10.1093/deafed/enaa038; Caselli, Sevcikova Sehyr, Cohen-Goldberg & Emmorey (2017), *Behav Res Methods* 49(2):784–801, doi:10.3758/s13428-016-0742-0 | **No**, pending written clarification |
| **ASLLRP Sign Bank / ASLLVD** | C. Neidle & D. Metaxas (Boston University / Rutgers) | ~48,300 annotated examples, citation form + continuous | Research/education access; **no commercial use**, **no redistribution**, no patents derived | "Carol Neidle and Dimitris Metaxas, American Sign Language Linguistic Research Project (ASLLRP) Sign Bank © 2022, Boston and Rutgers Universities: dai.cs.rutgers.edu/dai/s/signbank" | **No** |
| **Lifeprint / ASLU** | William Vicars | Lessons, dictionary, ~12k clips | None for apps, free or paid; no format conversion or "likenesses"; linking only | "Copyright © Dr. Bill Vicars, Lifeprint.com" | **No** |
| **Gallaudet Dictionary of ASL** | Gallaudet University Press | 3,000+ illustrations | Written permission only (gupress@gallaudet.edu; 6–8 weeks) | n/a | **No** |
| **Spread the Sign** | European Sign Language Centre | 40+ languages incl. ASL | Personal use only | n/a | **No** |
| **WLASL** | D. Li et al. | 2,000 glosses, ~21k clips | C-UDA: academic/computational only, no commercial; source-video rights unclear | Paper citation | **No** |
| **Purdue RVL-SLLL** | R. Wilbur & A. Kak (Purdue) | 3,576 videos, 14 signers, 39 primitives | Signed agreement; research only; no copying, no web posting, no profit | R. B. Wilbur and A. C. Kak, "Purdue RVL-SLLL American Sign Language Database," TR-06-12, Purdue University, 2006 | **No** |
| **ASDC number chart** | American Society for Deaf Children | 1-page 0–20 chart | Free to view; no open licence stated | "ASL Numbers, American Society for Deaf Children, deafchildren.org" | **No** (read only) |
| **Global Signbank** | Radboud University / University of Amsterdam | NGT, Kata Kolok, EmblemsNL | Per dataset (NGT lexical items CC BY 4.0) | "© Radboud University & University of Amsterdam" | n/a — **no ASL data** |
| **Wikimedia Commons, ASL files** | per uploader | Mostly alphabet, some signs | Per file: PD / CC0 / CC BY / CC BY-SA | Per file page | **Yes, per file** |
| **Long, *The Sign Language* (1918) plates** | public domain | Historical line art | PD | none | **Yes** — but 1918 forms, not modern citation forms |
| **Hamburg Sign Language Dataset Compendium** | IDGS, Universität Hamburg | Metadata about resources | No reuse statement found on imprint/about/credit pages; treated as **read-only finding aid** | Cite as compendium v1.5.0 | **No** (not needed) |

---

## 4. Can we author form descriptions from a citation-only source?

**Yes, and the distinction matters.** Copyright protects the *expression* — the wording of an entry,
the frames of a video, the arrangement of a database. It does not protect the linguistic fact that ASL
MOTHER is made with a 5 handshape at the chin with contact and repetition. Writing "5 hand, thumb at
the chin, tap twice" after watching or reading an entry is analysis, not reproduction; it is what any
linguist does with any dictionary. The line is crossed by:

- copying or closely paraphrasing the entry's prose;
- extracting frames, GIFs or clips, or tracing/rotoscoping them into the app's line art;
- shipping the database's rows or the site's images;
- implying the rights holder endorses the app.

Three practical rules for this project:

1. **Verify in ASL Signbank / ASL-LEX / ASLLRP; write the description from scratch; keep the source ID
   in the entry** (that is what `Sign::source()` is for). A source ID is a citation, not a licence.
2. **Never draw from a still you did not licence.** The existing art is schematic and code-generated;
   it must stay visibly schematic, not become a traced derivative of any of the above.
3. **Do not put Lifeprint in the content chain at all.** It is the one source whose terms explicitly
   refuse app use, and there is no reason to rely on it when ASL Signbank exists.

**What a source can never settle, and a Deaf/ASL-teacher reviewer must:**

- **Which variant is the reference form** for this app, and in which region/community it is used.
- **Palm orientation and handshape transition**, which ASL-LEX does not code and which decide whether
  a drawing reads as the intended sign.
- **Non-manual markers**: brow position, mouthing/mouth morphemes, head movement, eye gaze. None of the
  three lexicons codes these in the data we can read.
- **Lexical choice**: whether the English translation the app shows is the sense a Deaf signer would
  attach to that sign (HUNGRY/DESIRE, FINE/GOOD, BATHROOM/TOILET all fail this test on the evidence
  above).
- **Numerals**: which counting register to teach and whether the drawn form is the one local learners
  will meet.
- **Anything cultural**: name signs, politeness, taboo, Deaf community norms.

---

## 5. The 60 signs

Source keys used in the `Attestation` column:

- `ALX` — ASL-LEX 2.0, cited as `EntryID` / `SignBankAnnotationID`; data file
  <https://raw.githubusercontent.com/ASL-LEX/asl-lex/master/visualization/data/sign_props.json>;
  project <https://asl-lex.org/visualization/>.
- `ASB` — ASL Signbank ID gloss, <https://aslsignbank.com/> (search by gloss).
- `ASLLRP` — ASLLRP Sign Bank, <https://dai.cs.rutgers.edu/dai/s/signbank>, `s.v. GLOSS (n examples)`.

Marks: `[c]` read from ASL-LEX coding · `[i]` inferred by me (orientation, face, transition) · `[!]`
reviewer must confirm before drawing. "Shipped" = already in `src/content.rs`.

Code vocabulary, for reading the cells: HS 1 / V / 3 / 4 / 5 / W / 7 / 8 / F / S / A / T / C / O /
baby-O / B (flat) / open-B (thumb out) / closed-B (thumb in) / H / L / Y / open-E / bent-1 (X) /
curved-1 (hooked index) / curved-5 (claw). LOC: forehead, chin, cheek-nose, mouth, torso, clavicle,
neutral space, non-dominant hand/wrist.

### 5.1 Greetings and politeness (1–9)

| # | Gloss | Meaning | Attestation | Form (HS · LOC · MOV · ORI; NMM) | Variant note? |
|---|---|---|---|---|---|
| 1 | HELLO | hello, hi, greeting | ALX `hello`/`HELLO`; ASB `HELLO`; ASLLRP HELLO (16) | closed-B, forehead/temple, short straight outward move, contact at temple [c]; palm out, small repeated wave [i]. No NMM [i]. **Shipped** | **Yes** — waved away from the temple without contact is common; ASL-LEX records contact = 1 |
| 2 | GOODBYE | goodbye, bye | ALX `bye`/`BYE-BYE` (no GOODBYE entry); ASB `BYE-BYE`; ASLLRP `WAVE-GOODBYE` (9) | 5 hand, neutral space, no contact, repeated movement [c]; palm out, fingers up, two side-to-side waves [i] | **Yes** — same wave as HELLO; context and repetition separate them; ASLLRP files it as WAVE-GOODBYE |
| 3 | PLEASE | please, you're welcome | ALX `please`/`PLEASE`; ASB `PLEASE`; ASLLRP `ENJOY/PLEASE` (14) | open-B, upper torso, circular, repeated, contact [c]; palm to chest [i] | No |
| 4 | THANK-YOU | thank you, thanks | ALX `thank_you`/`THANK-YOU`; ASB `THANK-YOU`; ASLLRP THANK-YOU (51) | open-B, mouth, curved outward/down, contact, no repetition [c]; palm toward face at start [i] | No |
| 5 | SORRY | sorry, apology | ALX `sorry`/`SORRY`; ASB `SORRY`; ASLLRP SORRY (16) | A fist, upper torso, circular, repeated, contact [c]; palm to chest [i]; apologetic face [i] | No |
| 6 | YES | yes | ALX `yes`/`YES`; ASB `YES`; ASLLRP YES (12) | S fist, neutral, straight, repeated [c]; wrist nods down twice; head nod is part of the sign [i]. **Shipped** | No — but draw the nod, not just the hand |
| 7 | NO | no | ALX `no`/`NO`; ASB `NO`; ASLLRP NO (92) | flat-H (index + middle), neutral, repeated, no contact [c]; two fingers close onto the thumb; headshake accompanies [i]. **Shipped** | No |
| 8 | GOOD | good | ALX `good`/`GOOD`; ASB `GOOD`; ASLLRP GOOD (2) | open-B, chin, straight forward/down, contact [c]; palm toward signer [i] | No |
| 9 | FINE | fine, okay, all right | ALX `fine_1`, `fine_2` / `FINE`; ASB `FINE`; ASLLRP FINE (34) | 5 hand, upper torso, straight, repeated, contact, fingers spread [c]; fingertips tap the chest twice, palm to chest [i] | **Drop candidate** — the two ALX records carry identical codes, and the sense is covered by GOOD |

### 5.2 People and family (10–20)

| # | Gloss | Meaning | Attestation | Form (HS · LOC · MOV · ORI; NMM) | Variant note? |
|---|---|---|---|---|---|
| 10 | NAME | name, be called | ALX `name`/`NAME`; ASB `NAME`; ASLLRP NAME (31) | H, on the non-dominant H (finger edge), contact, repeated, initialized [c]; dominant H taps down twice, palms down/side [i] | No |
| 11 | MOTHER | mother, mom | ALX `mother`/`MOTHERstr`; ASB `MOTHERstr`; ASLLRP MOTHER (115) | 5 hand, chin, straight, repeated, contact, spread [c]; thumb/fingers at the chin, two taps, palm toward the face [i] | No — but the `str` variant code must be resolved with video |
| 12 | FATHER | father, dad | ALX `father`/`FATHERstr`; ASB `FATHERstr`; ASLLRP FATHER (4) | 5 hand, forehead, straight, repeated, contact, spread [c]; same as MOTHER one location higher [i] | No |
| 13 | SISTER | sister | ALX `sister`/`SISTERix`; ASB `SISTERix`; ASLLRP SISTER (38) | L at cheek-nose, contact, **compound of 2 morphemes** but only one handshape/location coded [c] | **No** — the second element is not recoverable from the data; `[!]` |
| 14 | BROTHER | brother | ALX `brother`/`BROTHERal`; ASB `BROTHERal`; ASLLRP BROTHER (19) | A at forehead, contact, compound of 2 morphemes, only one element coded [c] | **No** — same problem; `[!]` |
| 15 | FAMILY | family | ALX `family`/`FAMILY`; ASB `FAMILY`; ASLLRP FAMILY (48) | F both hands, neutral, curved, contact, ulnar rotation, initialized [c]; palms facing, circle from together to apart [i] | No |
| 16 | BABY | baby, infant | ALX `baby`/`BABY`; ASB `BABY`; ASLLRP BABY (18) | open-B both hands, neutral, straight, repeated, contact [c]; flat hands rock side to side like a cradle [i] | **Yes** — ALX also records `baby_2`, one-handed on the upper torso |
| 17 | FRIEND | friend | ALX `friend`/`FRIEND`; ASB `FRIEND`; ASLLRP FRIEND (9) | curved-1 both hands, neutral, movement "Other", contact [c]; hooked index fingers link, then reverse [i] | No |
| 18 | MAN | man, male | ALX `man`/`MAN5`; ASB `MAN5`; ASLLRP MAN (16) | 5 hand, forehead, contact, compound of 2 morphemes, no movement [c]; `[!]` — compound's full form needs video | **No** — but `[!]` |
| 19 | WOMAN | woman, female | ALX `woman`/`WOMAN5`; ASB `WOMAN5`; ASLLRP WOMAN (8) | 5 hand, chin, straight, contact, compound of 2 [c]; `[!]` | **Yes** — ALX `woman_2` is an A-hand form at the chin; the two are the classic older/regional pair |
| 20 | CHILD | child, kid | ALX `child`/`CHILD`; ASB `CHILD`; ASLLRP CHILD (3) | flat-B, neutral, straight, repeated, no contact [c]; flat hand pats downward at two heights, palm down [i] | No |

### 5.3 Food and drink (21–30)

| # | Gloss | Meaning | Attestation | Form (HS · LOC · MOV · ORI; NMM) | Variant note? |
|---|---|---|---|---|---|
| 21 | WATER | water | ALX `water`/`WATER`; ASB `WATER`; ASLLRP WATER (15) | W, chin, straight, repeated, contact, initialized [c]; W hand taps the chin twice, palm to the face [i] | No |
| 22 | MILK | milk | ALX `milk`/`MILKasym`; ASB `MILKasym`; ASLLRP MILK (14) | S, neutral, repeated, no movement coded [c]; squeeze twice [i] | **Yes** — ALX separately codes `milk_2` as a symmetrical two-handed curved-5 "milking" form; the one-handed S form and the two-handed form are both attested |
| 23 | COFFEE | coffee | ALX `coffee`/`COFFEE`; ASB `COFFEE`; ASLLRP COFFEE (11) | S both hands, non-dominant hand, circular, repeated, contact [c]; dominant fist circles over the other fist [i] | No |
| 24 | TEA | tea | ALX `tea`/`TEA`; ASB `TEA`; ASLLRP TEA (4) | F dominant, C non-dominant, on the non-dominant hand, circular, repeated, contact [c]; F hand stirs inside the C [i] | No |
| 25 | BREAD | bread | ALX `bread`/`BREAD`; ASB `BREAD`; ASLLRP BREAD (11) | open-E dominant, flat-B non-dominant palm-back, contact, repeated, straight, ulnar rotation [c]; slicing across the back of the other hand [i] | No |
| 26 | APPLE | apple | ALX `apple`/`APPLEx`; ASB `APPLEx`; ASLLRP APPLE (23) | bent-1, cheek-nose, repeated, contact, ulnar rotation [c]; knuckle twists at the cheek [i] | No |
| 27 | EAT | eat, food | ALX `eat_1`/`EAT`; ASB `EAT`; ASLLRP EAT (45) | O, mouth, straight, repeated, contact [c]; O hand tips to the mouth twice [i] | **Yes** — EAT and FOOD overlap; ALX carries two EAT records and the noun sense is not distinguished |
| 28 | DRINK | drink | ALX `drink`/`DRINKc`; ASB `DRINKc`; ASLLRP DRINK (15) | C, mouth side, straight, no repetition, ulnar rotation [c]; C hand tips toward the mouth [i] | No — ALX `drink_2` (`DRINKy`) is a different, alcohol-related form |
| 29 | HUNGRY | hungry | ALX `hungry`/`DESIRE`; ASB `DESIRE`; ASLLRP `HUNGRY/WISH` (15) | C, upper torso to mid torso, straight, contact [c]; C hand moves down the chest [i]. **Shipped** | **Yes** — same sign as WISH/DESIRE; and the shipped drawing (flat hand circling) does not match the coded form |
| 30 | MORE | more | ALX `more`/`MORE`; ASB `MORE`; ASLLRP MORE (1) | O both hands, neutral, straight, repeated, contact [c]; O hands tap together twice [i] | No |

### 5.4 Numbers ONE–TEN (31–40)

| # | Gloss | Meaning | Attestation | Form (HS · LOC · MOV · ORI; NMM) | Variant note? |
|---|---|---|---|---|---|
| 31 | ONE | one | ALX `one`/`ONE`; ASB `ONE`; ASLLRP ONE (4) | 1, neutral, straight, no repetition, thumb closed [c]; index up, palm toward signer in counting [i] | **Yes** — see §6: palm orientation depends on counting vs informational use |
| 32 | TWO | two | ALX `two`/`TWO`; ASB `TWO`; ASLLRP TWO (5) | V, neutral, straight, spread [c]; palm toward signer in counting [i] | as above |
| 33 | THREE | three | ALX `three`/`THREE`; ASB `THREE`; ASLLRP THREE (1) | 3, neutral, straight, thumb open, spread [c] | as above |
| 34 | FOUR | four | ALX `four`/`FOUR`; ASB `FOUR`; ASLLRP FOUR (5) | 4, neutral, straight, thumb closed, spread [c] | as above |
| 35 | FIVE | five | **not in ALX**; ASLLRP FIVE (5); ASL Signbank entry not read | 5 hand, neutral, no movement [i from the chart sources]; palm toward signer in counting, outward for emphasis/series | as above; `[!]` — no ASL-LEX coding exists |
| 36 | SIX | six | ALX `six`/`SIX`; ASB `SIX`; ASLLRP SIX (6) | W (index/middle/ring up, thumb–pinky contact), neutral, straight [c]; palm out [i] | as above |
| 37 | SEVEN | seven | ALX `seven`/`SEVEN`; ASB `SEVEN`; ASLLRP SEVEN (5) | 7 (ring finger contacts thumb), neutral, straight [c]; palm out [i] | as above |
| 38 | EIGHT | eight | ALX `eight`/`EIGHT`; ASB `EIGHT`; ASLLRP EIGHT (9) | coded HS `1` with selected finger `m` and repeated movement [c] — **the handshape code contradicts the selected finger; treat as a coding error**; middle finger touches thumb, others up, palm out [i] | as above; `[!]` |
| 39 | NINE | nine | ALX `nine`/`NINE`; ASB `NINE`; ASLLRP NINE (7) | F (thumb–index contact, three fingers up), neutral, repeated [c]; palm out [i] | as above |
| 40 | TEN | ten | **not in ALX**; ASLLRP TEN (9); ASL Signbank entry not read | A fist, thumb up, small side-to-side shake [i from the chart sources] | as above; `[!]` — no ASL-LEX coding exists |

### 5.5 Time (41–50)

| # | Gloss | Meaning | Attestation | Form (HS · LOC · MOV · ORI; NMM) | Variant note? |
|---|---|---|---|---|---|
| 41 | TIME | time | ALX `time`/`TIME`; ASB `TIME`; ASLLRP TIME (1) | bent-1, back of the non-dominant wrist, straight, repeated, contact [c]; taps where a watch sits [i] | No |
| 42 | NOW | now | ALX `now`/`NOW`; ASB `NOW`; ASLLRP NOW (108) | Y both hands, neutral, straight, no repetition [c]; palms up, small downward movement [i] | No |
| 43 | TODAY | today | ALX `today`/`TODAY`; ASB `TODAY`; **not an ASLLRP primary entry** | Y both hands, neutral, straight, repeated [c]; NOW with two downward beats [i] | No |
| 44 | TOMORROW | tomorrow | ALX `tomorrow`/`TOMORROW`; ASB `TOMORROW`; ASLLRP TOMORROW (47) | A, cheek-nose, curved, no contact [c]; thumb at the cheek, arcs forward, palm back [i] | No |
| 45 | YESTERDAY | yesterday | ALX `yesterday`/`YESTERDAYth`; ASB `YESTERDAYth`; ASLLRP YESTERDAY (12) | A, chin to cheek-nose, curved, contact [c]; thumb at the chin, arcs back to the cheek [i] | No |
| 46 | MORNING | morning | ALX `morning`/`MORNING`; ASB `MORNING`; ASLLRP MORNING (1) | open-B, neutral, curved, no contact [c]; flat hand rises from horizontal, palm up [i] | No |
| 47 | NIGHT | night, evening | ALX `night`/`NIGHT` (also `evening`/`NIGHT`); ASB `NIGHT`; ASLLRP NIGHT (17) | flat-B both hands, on the non-dominant hand, straight, repeated, contact [c]; one flat hand chops across the back of the other, twice [i] | No |
| 48 | WEEK | week | ALX `week`/`WEEK`; ASB `WEEK`; ASLLRP WEEK (13) | 1 dominant, B non-dominant, on the palm, straight, contact, no repetition [c]; index slides forward along the palm [i] | No |
| 49 | MONTH | month | ALX `month`/`MONTH`; ASB `MONTH`; ASLLRP MONTH (13) | 1 on 1, finger-back, contact [c]; dominant index slides down the back of the other index [i] | No |
| 50 | YEAR | year | ALX `year`/`YEARs`; ASB `YEARs`; ASLLRP YEAR (21) | S both hands, neutral, circular, contact [c]; dominant fist circles around the other [i] | No |

### 5.6 Verbs and states (51–60)

| # | Gloss | Meaning | Attestation | Form (HS · LOC · MOV · ORI; NMM) | Variant note? |
|---|---|---|---|---|---|
| 51 | HELP | help, assist | ALX `help`/`HELPpa`; ASB `HELPpa`; ASLLRP HELP (12) | A dominant on the flat-B non-dominant palm, straight, repeated, contact [c]; A hand lifts up from the palm [i] | No |
| 52 | WANT | want | ALX `want`/`WANT`; ASB `WANT`; ASLLRP WANT (32) | 5 both hands, neutral, straight, spread, no contact [c]; palms up, drawn toward the body, fingers curve [i] | No |
| 53 | NEED | need, must | ALX `need`/`NEED` (also `should`/`NEED`); ASB `NEED`; **not an ASLLRP primary entry** | bent-1, neutral, curved, repeated [c]; X hand bends down twice [i] | No |
| 54 | LIKE | like | ALX `like`/"`LIKE `" (trailing space, no lemma); ASB `LIKE`; ASLLRP LIKE (95) | 8 (middle finger), upper torso, contact, straight [c]; middle finger touches the chest [i] | No — but ALX's cross-reference is malformed; `[!]` |
| 55 | UNDERSTAND | understand | ALX `understand`/`UNDERSTAND`; ASB `UNDERSTAND`; ASLLRP UNDERSTAND (20) | baby-O at the head, flexion bent, no movement coded [c]; the sign turns on a handshape change from closed to 1 at the forehead, which the coding does not represent [i] | **`[!]` high risk** — do not draw from this row |
| 56 | KNOW | know | ALX `know`/`KNOWb`; ASB `KNOWb`; ASLLRP KNOW (58) | open-B, forehead, straight, repeated, contact [c]; fingertips tap the forehead twice [i] | No |
| 57 | GO | go | ALX `go`/`GOix`; ASB `GOix`; ASLLRP GO (71) | 1 both hands, neutral, curved [c]; index points then arcs away from the body [i] | No |
| 58 | COME | come | ALX `come` — **no SignBankAnnotationID, no lemma**; ASLLRP COME (15) | open-B, neutral, curved, no contact [c]; the coded handshape conflicts with the everyday index-finger beckon [i] | **`[!]` high risk** — the ALX record is unlinked; verify against ASL Signbank/video before drawing |
| 59 | BATHROOM | bathroom, toilet | ALX `bathroom`/`BATHROOM` (T hand) **and** `toilet`/`BATHROOM` (baby-O); ASB `BATHROOM`; **not an ASLLRP primary entry** | T hand, neutral, repeated, no contact [c] for `bathroom`; baby-O, neutral, repeated [c] for `toilet` | **Yes** — two distinct signs share the gloss, plus the BATH+ROOM compound; pick one and name the others |
| 60 | TIRED | tired, exhausted | ALX `tired`/`TIRED`; ASB `TIRED`; ASLLRP TIRED (14) | C both hands, clavicle, curved, contact [c]; fingertips at the collarbone, wrists bend down/out [i] | No |

---

## 6. Numerals ONE–TEN: what is actually documented

### 6.1 Documented

1. **ASL does not have one set of number signs; it has several systems, and the same value changes
   form with the system.** The Purdue RVL-SLLL database report states it plainly: "There is enormous
   variation in how the numbers are signed, especially 16, 17, 18 and 19, which differ dialectally.
   Also numbers for different purposes (e.g. counting, keeping score, telling time, talking about ages,
   etc) vary in their palm and finger orientation. The numbers presented here are from counting in
   Indiana." (Wilbur & Kak 2006). That single sentence gives both facts we need: context-driven
   variation, and dialect variation that forced a dataset to name its source region.
2. **ONE–FIVE flip palm orientation between counting and informational use.** The American Society for
   Deaf Children's number chart: "For the numbers 1-5, it's best practice to sign them with your palm
   facing your body. However, it's acceptable to sign 1-5 with your palm facing forward … if you're
   emphasizing the number, signing a two-digit number such as 64, or if you're signing a series of
   numbers such as a phone number, time, date, or age." ASDC is a Deaf-led organisation, so this is
   community guidance, not a linguist's coding decision.
3. **SIX–NINE are contact handshapes.** ASL-LEX codes SIX as `w` (thumb–pinky contact), SEVEN as `7`,
   EIGHT with the middle finger selected, and NINE as `f` (thumb–index contact), i.e. a different
   finger in contact for each digit. The 6-vs-66 contrast is carried by movement, not handshape; the
   sources I could read show the single-digit forms but do not state that contrast, so the 6/66 point
   is `[i]` and belongs on the reviewer's list. TEN is an A fist with the thumb extended, shaken.
4. **The numeral system is an object of historical study in its own right.** Power & Meier (2026,
   *Diachronica* 43(2)) present five case studies covering "two subsystems of ASL, (i) the
   fingerspelling alphabet and (ii) the numeral system", and argue for bottom-up
   (biomechanical/perceptual) plus top-down (school-driven) change. That is the primary linguistic
   framing for saying that number forms change and are not arbitrary.
5. **ASL-LEX's own coverage is fragmentary.** Its `Number` class contains zero, one, two, three, four,
   six, seven, eight, nine, eleven and hundred. FIVE, TEN and 12–19 are absent from the database, so
   for two of our ten numbers there is no phonological coding at all.

### 6.2 Not documented (do not claim it)

- **No region-by-region map of ONE–TEN.** I found no published isogloss map or regional distribution
  study for ASL numerals comparable to the DGS corpus's variation maps. The variation is asserted by
  the sources above and by signers, but it is not mapped. Any statement of the form "form X is used in
  region Y" would be unsourced.
- **No exhaustive list of TEN variants.** The sources give "A fist, thumb up, shaken"; whether the
  alternative productions sometimes described (e.g. a wiggled thumb) are regional, generational or
  free variation is not settled by anything I could read.
- **No published account of which form Deaf schools teach.** The top-down story in Power & Meier is
  historical (19th century), not a current curriculum survey.

### 6.3 What a static frame set can honestly represent

- **One value, one context, one form.** Draw the counting form (palm toward signer for 1–5, palm out
  for 6–9, thumb-up fist for 10) and put the context on the card: "counting form". That is honest and
  teachable.
- **It cannot show the system switch.** A still cannot show that ONE–FIVE turn their palm for a phone
  number or an age. That must be a text note, or a second exercise later, not a second drawing in v1
  (CONTEXT.md: never two illustrations for one sense).
- **It cannot show the 6 vs 66 contrast** unless the arrow notation carries "repeat/bounce" explicitly.
  The illustration spec already asks for an arrow vocabulary; numerals are where it earns its keep.
- **It should not claim a region.** The reference-variety line for the ASL track can say "citation
  forms verified against ASL Signbank/ASL-LEX, counting forms for numerals, reviewed by a signer from
  …" — naming the reviewer is the only defensible regional claim.

**Recommendation:** ship ONE–TEN as ten counting forms with a single shared `variant_note` on each
number card (not ten different notes), stating that ASL number signs change with context and region and
that the app shows the counting form.

---

## 7. Verification status of the 54 remaining signs

### 7.1 Verifiable today, from the sources in this file

**51 of 54** have an ASL-LEX record with phonological coding *and* an ASL Signbank ID gloss:
GOOD, SORRY, NAME, MOTHER, FATHER, SISTER, BROTHER, FAMILY, BABY, FRIEND, MAN, WOMAN, CHILD, WATER,
MILK, COFFEE, TEA, BREAD, APPLE, EAT, DRINK, MORE, ONE, TWO, THREE, FOUR, SIX, SEVEN, EIGHT, NINE, TIME,
NOW, TODAY, TOMORROW, YESTERDAY, MORNING, NIGHT, WEEK, MONTH, YEAR, HELP, WANT, NEED, LIKE, UNDERSTAND,
KNOW, GO, BATHROOM, TIRED, GOODBYE (via `BYE-BYE`), FINE — i.e. all but FIVE, TEN and COME.

**Two are attested but not in ASL-LEX:** FIVE, TEN — ASLLRP has citation examples (`FIVE (5)`,
`TEN (9)`), but there is no ASL-LEX coding and I did not open their ASL Signbank entries, so their form
descriptions rest on the pedagogical chart sources and on inference.

**One is attested but unlinked:** COME — ASL-LEX has a record with coding but no ID gloss and no lemma;
ASLLRP has `COME (15)`. Verify the form against video before drawing.

### 7.2 Needing a Deaf / ASL-teacher reviewer before drawing (regardless of attestation)

All 54, because no row in §5 was checked against video. Within that, these are the rows where the
*source alone is insufficient* and a reviewer must actively decide something:

| Sign | Why the source is not enough |
|---|---|
| GOODBYE | the lexicon has no GOODBYE entry; the sign is the HELLO/BYE-BYE wave and the app already teaches HELLO |
| SISTER, BROTHER, MAN, WOMAN | coded as two-morpheme compounds with only one element described; WOMAN has two competing handshapes in ALX |
| MILK | one-handed S form vs two-handed curved-5 form both attested |
| UNDERSTAND | the sign is a handshape change; the coding is static |
| EIGHT | handshape code contradicts the selected-finger code |
| COME | ALX record is unlinked and its handshape looks wrong for the everyday verb |
| BATHROOM | two different signs and a compound share the English gloss |
| HUNGRY | lemmatised as DESIRE; the shipped drawing does not match the coded form |
| FINE | two ALX records, identical coding |
| ONE–TEN | register/context choice; no ALX coding for FIVE and TEN |
| MOTHER, FATHER | `str` variant suffix unresolved |

### 7.3 Entries I would drop or relabel

- **Drop `FINE`.** Two ASL-LEX records (`fine_1`, `fine_2`) with byte-identical phonological coding;
  the sense is already covered by `GOOD`. Keeping it adds a near-duplicate to a 60-sign beginner set
  and a drawing that cannot be distinguished from GOOD in this notation. Drop unless the reviewer
  demonstrates a minimal pair the app can teach.
- **Relabel `BATHROOM` → `TOILET`** (or teach `BATHROOM` as BATH+ROOM and drop the T-hand form). The
  T-hand sign and the baby-O sign are different lexical items; one gloss for both is a content bug.
- **Keep `GOODBYE` and `HUNGRY` but add `variant_note`s** naming the shared form (GOODBYE = the wave;
  HUNGRY = WISH/DESIRE) so the learner is not taught a false one-to-one mapping.
- **Do not add I / YOU.** Already excluded in `02-reference-vocabulary.md` §6: pointing is grammar,
  not vocabulary, and has no citation form to draw.

---

## 8. What I could not verify

1. **No sign was watched.** I did not view a single video on any of the three platforms. Every form
   description in §5 is a rendering of ASL-LEX codes (`[c]`) plus inference (`[i]`); the ASL Signbank
   and ASLLRP entries were used to confirm that the lexeme exists and has an ID/count, not to confirm
   its shape. That is the reviewer's job and the ticket already says so.
2. **Palm orientation and non-manual markers are not in the data.** ASL-LEX 2.0, as published, has no
   orientation field and no face field. Anything I say about palm direction, brow, mouth or head is
   inference. This is the biggest single gap between "verified" and "drawable".
3. **ASL-LEX's licence is unresolved.** Three different CC statements from the rights holder (CC BY
   4.0, CC BY-NC 4.0, CC BY-NC-ND 4.0 for the paper) plus a reservation of the videos. I did not write
   to the project. No clarification request was sent, so the conservative reading stands.
4. **ASL Signbank's per-entry phonology and "regional dialect" fields were not read.** The public site
   loads entry detail dynamically and full detail needs an approved account. The ID glosses quoted in
   §5 come from ASL-LEX's `SignBankAnnotationID` cross-reference, not from opening each ASL Signbank
   entry; for FIVE and TEN I did not confirm an ASL Signbank entry at all. The dialect field is exactly
   what would source a `variant_note`, so opening those entries is the next thing to do.
5. **ASLLRP's entry list is corpus-driven.** Its lemmatisation does not match a dictionary's
   (`HUNGRY/WISH`, `ENJOY/PLEASE`, no TODAY/NEED/BATHROOM primary entries), so absence from ASLLRP is
   not evidence that a sign does not exist.
6. **The Purdue quotation** (numeral variation, "counting in Indiana") comes from the report's full
   text as indexed by the Purdue e-Pubs repository; the PDF itself returned HTTP 403 to my fetch, so
   the surrounding page numbers were not checked against the printed report. The sentence is quoted
   verbatim from the indexed text.
7. **ASDC's chart** is community guidance from a Deaf-led organisation, not a linguistic study; it is
   the best current statement I found on ONE–FIVE palm orientation, and it is prescriptive ("best
   practice"), not descriptive of what all signers do.
8. **No regional map for numerals** exists that I could find; the absence is a finding, not proof that
   none exists outside the sources I could reach.
9. **SignStudy and SIGN-HUB** could not be assessed as ASL lexical sources: SignStudy is unavailable
   with no stated licence; SIGN-HUB's ASL lexical entry is a pointer to ASL-LEX.
10. **The compendium's own reuse terms** are not stated on its imprint, about or credit pages, so it is
    treated as a read-only finding aid rather than a citable data source.

---

## 9. Sources

All accessed **2026-11-16** unless stated.

**ASL Signbank**
- Home: <https://aslsignbank.com/>
- Copyright / licence (CC BY-NC-SA 4.0, citation, DOI): <https://aslsignbank.com/about/copyright/>
- Conditions of use (image/video reuse, watermark, 5–10 % rule, drafts): <https://aslsignbank.com/about/conditions/>
- Compendium entry (3,702 signs; 2,848 public; licence; citation): <https://www.sign-lang.uni-hamburg.de/lr/compendium/lex/aslsignbank.html>
- Archived copy of the pre-2025 site and its copyright page: <https://web.archive.org/web/20241230054036/https://aslsignbank.haskins.yale.edu/about/copyright/>

**ASL-LEX 2.0**
- Project: <https://asl-lex.org/>
- About / contents / footers: <https://asl-lex.org/about.html>
- Instructions (EntryID glosses are identifiers, not translations): <https://asl-lex.org/instructions.html>
- Download and licence (CC BY 4.0 body; CC BY-NC 4.0 footer): <https://asl-lex.org/download.html>
- OSF deposit: <https://osf.io/zpha4/>; licence metadata: <https://api.osf.io/v2/nodes/zpha4/> and <https://api.osf.io/v2/licenses/563c1cf88c5e4a3877f9e96a/>
- GitHub repository and README (CC BY-NC 4.0): <https://github.com/ASL-LEX/asl-lex>
- Data file used for §5: <https://raw.githubusercontent.com/ASL-LEX/asl-lex/master/visualization/data/sign_props.json>
- Compendium entry (CC BY-NC 4.0, modified 2025-04-11): <https://www.sign-lang.uni-hamburg.de/lr/compendium/lex/asllex.html>
- Crossref record for the 2021 paper (CC BY-NC-ND 4.0): <https://api.crossref.org/works/10.1093/deafed/enaa038>
- Sevcikova Sehyr, Caselli, Cohen-Goldberg & Emmorey (2021), *JDSDE* 26(2):263–277: <https://doi.org/10.1093/deafed/enaa038>
- Caselli, Sevcikova Sehyr, Cohen-Goldberg & Emmorey (2017), *Behav Res Methods* 49(2):784–801: <https://doi.org/10.3758/s13428-016-0742-0>

**ASLLRP / ASLLVD**
- Overview: <https://www.bu.edu/asllrp/ASL-SignBank-and-other-Resources.html>
- Sign Bank: <https://dai.cs.rutgers.edu/dai/s/signbank>
- Terms of use (no commercial, no redistribution): <https://www.bu.edu/asllrp/signbank-terms.pdf>
- Dataset description / download documentation: <https://www.bu.edu/asllrp/about-datasets.pdf>
- Continuous-signing terms: <https://www.bu.edu/asllrp/dai-terms.html>

**Numerals**
- Wilbur, R. B. & Kak, A. C. (2006), *Purdue RVL-SLLL American Sign Language Database*, TR-06-12: <https://docs.lib.purdue.edu/ecetr/338/> (PDF: <https://docs.lib.purdue.edu/cgi/viewcontent.cgi?article=1338&context=ecetr>)
- American Society for Deaf Children, *ASL Numbers*: <https://deafchildren.org/wp-content/uploads/2019/07/ASL-Numbers-ASDC.pdf>
- Power, J. M. & Meier, R. P. (2026), "New insights into nineteenth-century ASL", *Diachronica* 43(2):224–265: <https://doi.org/10.1075/dia.25020.pow>
- OER Commons, *ASL Numbers 16–19* (CC BY-SA teaching material; three attested productions): <https://oercommons.org/courseware/lesson/106921/overview>

**Other sources consulted (for the licence table and exclusions)**
- Lifeprint permission rules: <https://www.lifeprint.com/asl101/pages-layout/permission.htm>
- Spread the Sign, About: <https://www.spreadthesign.com/en.gb/about/>
- Gallaudet University Press, Rights and Permissions: <https://gupress.gallaudet.edu/Footer/Rights-and-Permissions>
- Global Signbank home and copyright: <https://signbank.cls.ru.nl/>, <https://signbank.cls.ru.nl/about/copyright/>
- Hamburg compendium, SignStudy entry (licence unavailable): <https://www.sign-lang.uni-hamburg.de/lr/compendium/lex/signstudy.html>
- Hamburg compendium, about and imprint (no reuse statement): <https://www.sign-lang.uni-hamburg.de/lr/compendium/about.html>, <https://www.sign-lang.uni-hamburg.de/lr/compendium/imprint.html>
- Li et al. (2020), WLASL (C-UDA; source sites named): <https://arxiv.org/html/1910.11006>
- Purdue RVL-SLLL database terms/agreement: <https://engineering.purdue.edu/RVL/Database/ASL/asl-database-front.htm>, <https://engineering.purdue.edu/RVL/Database/ASL/Agreement.pdf>
