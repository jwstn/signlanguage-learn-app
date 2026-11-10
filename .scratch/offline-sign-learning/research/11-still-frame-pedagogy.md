# Teaching sign language from still frames and arrows

Research ticket: `issues/11-still-frame-pedagogy.md`. Access date for every URL below: **2026-11-10**.
Scope: evidence about learning sign languages from limited, non-video visuals (line-art stills plus
arrows), for an offline beginner app teaching DGS and ASL. See `research/02-reference-vocabulary.md`
for what DGS and ASL actually are; this document does not restate it.

Evidence is separated from inference throughout. Anything under **Design implications** (§7) is my
reading of the evidence, not a finding of the cited studies. Where I could not verify a claim against
a primary source it is either omitted or explicitly flagged in §8.

---

## 0. Summary

1. **The two hardest parameters are hard for opposite reasons.** In *production*, hearing adult
   learners are least accurate at handshape, then movement, then orientation, with location most
   accurate (Ortega & Morgan 2015). In *perception/discrimination*, movement contrasts are hardest
   and location easiest, with handshape and orientation in between (Bochner et al. 2011). Handshape
   is easy to see and hard to do; movement is hard to see and comparatively easier to do. A still-frame
   medium is strongest exactly where learners are weakest (handshape) and weakest where the evidence
   says perception already fails (movement).
2. **Movement is not merely "missing" from a still; it is actively misread.** Movement is described in
   the literature as ephemeral in perception (Ortega & Morgan 2015), and the printed-lexicon convention
   is to encode it with a separate notational layer — arrows, dashed/solid positions, numbering —
   defined ad hoc by each book (Bonvillian et al. 2021, ch. 10). Arrow shape encodes path shape, arrow
   ends encode start/end point, arrow size encodes movement size, arrow count encodes repetitions.
   Nothing in that convention encodes speed, timing, or duration.
3. **Viewpoint is the single most error-prone property of a drawing.** Hearing adults default to a
   *mirroring* strategy when copying signs and only shift to the correct "reversal" strategy (reproduce
   what the model would see) with sign language exposure (Shield & Meier 2018). Mirroring produces
   lateral movement reversals; "visual matching" produces palm-orientation and inward/outward reversals
   (same source; Rosen 2004 calls the perception-driven errors *mirrorization* and *parallelization*).
   Printed lexicons already document switching to non-frontal viewpoints to make movement legible, and
   warn that this does not mean the signer should stand that way (Bonvillian et al. 2021).
4. **Iconicity is a trap for beginners, not a shortcut.** Highly iconic signs are recognised with little
   or no learning (Bilingualism 2023), while in production iconic signs are articulated *less*
   accurately than arbitrary signs, because learners attend to meaning rather than exact form
   (Ortega & Morgan 2015). An app that leads with transparent signs produces early success that does
   not reflect form accuracy.
5. **Production practice beats observation, with a measured mechanism.** Signs learned by producing them
   (even with eyes closed) were recalled more accurately than signs learned by observation, and the
   benefit was largest for low-iconicity signs (Feeling signs, 2024). Conversely, the common assumption
   that receptive training must precede expressive training has little empirical support, and some
   evidence favours the reverse or simultaneous order (JABA 2011 review).
6. **Corrective feedback in real sign classes is overwhelmingly "show it again correctly".** Deaf ASL
   teachers' feedback was dominated by direct correction and recasts, with students frequently repeating
   the reformulation; elicitation prompts and recourse to written/spoken English were rare (Sign Language
   Studies 2022). A self-study app cannot recast, which is the dominant human feedback move.
7. **The evidence base has a hole exactly where this product lives.** No study I could find compares
   line-art-plus-arrows against video for sign learning outcomes, and no peer-reviewed study of learner
   complaints about illustrated sign apps surfaced. §5 and §8 say so explicitly rather than substituting
   inference for evidence.

---

## 1. The four parameters, and how hard each one is

Signs are standardly decomposed into handshape, location, movement and orientation (plus non-manual
features); Gu et al. 2022 give the standard definition and minimal-pair examples (KNOW/THINK differ only
in handshape; DISAPPOINT/THINK only in location).

| Parameter | Perception difficulty (learners) | Production accuracy (learners) | Notes from the sources |
|---|---|---|---|
| Location | Easiest (Bochner 2011) | Most accurate (Ortega & Morgan 2015) | Body-anchored locations are produced more accurately than locations in neutral signing space, attributed to proprioceptive feedback (Ortega & Morgan 2015, discussion) |
| Handshape | Intermediate (Bochner 2011) | **Least accurate**, and still least accurate after 22 h of instruction (Ortega & Morgan 2015) | Hardest to *articulate*: needs fine motor control; handshape complexity predicts error (Gu et al. 2022) |
| Movement | **Hardest** (Bochner 2011) | Intermediate (Ortega & Morgan 2015) | "Ephemeral" in perception; movement sequences and simultaneous movement types lower accuracy (Gu et al. 2022) |
| Orientation | Intermediate (Bochner 2011) | Intermediate (Ortega & Morgan 2015) | In *depicting* signs by L2 learners, orientation and movement were the weak parameters, not handshape (Ferrara 2017) |

Two independent findings complicate any simple "teach in order of difficulty" plan:

- **Instruction helps, and helps handshape most, without closing the gap.** Over 11 weeks / 22 contact
  hours, accuracy improved for all four parameters and the ordering stayed the same; handshape showed
  the largest instructional gain (Ortega & Morgan 2015).
- **Complexity compounds.** More phonological components per sign (two hands, two distinct handshapes,
  more simultaneous movements) means lower accuracy (Ortega & Morgan 2015; Gu et al. 2022). Gu et al.
  found movement *sequences* (two successive movements) depressed accuracy more than two-handedness per se
  in child L1 signers.

---

## 2. What stills plus arrows can and cannot carry

### 2.1 What the printed-lexicon convention actually encodes

Bonvillian et al. (2021, ch. 10) is the most explicit published statement of the drawing convention used
by illustrated sign lexicons:

- initial/intermediate positions drawn with dashes or dotted lines, final position solid;
- positions numbered where needed, sometimes as separate numbered drawings;
- both initial and final handshape drawn when the handshape changes;
- arrows for movement: straight = linear, humped = hopping, circular = circular, wavy/twisting = arcing;
  arrow start and end mark where the movement starts and stops; arrow size = size of movement; single vs
  double arrowhead = one direction vs both; number of arrows = number of repetitions;
- quote marks / small lines = wiggle or shake; short lines at contact points = forceful contact;
- most drawings frontal, but side, top-down or rear views used when needed for legibility.

They also supply a prose description of handshape, location, movement, palm orientation and finger
orientation for every entry. That is the honest measure of how much the drawings alone carry: a
commercial-quality illustrated lexicon pairs each drawing with a written parameter-by-parameter
description.

### 2.2 Per parameter

| Parameter | Encoded well by a still + arrow | Lost or ambiguous in a still |
|---|---|---|
| Handshape | Selected fingers, joint position, thumb, once drawn large and unoccluded (cf. Gu et al.'s scoring features) | Depth/occlusion in 3D configurations; whether a difference is contrastive (see §2.3) |
| Location | Contact point and body landmark, if the body is drawn; height relative to landmarks | Height in neutral space, which is *not* lexically contrastive in ASL (Gu et al. 2022); distance from body |
| Movement | Path shape, direction, start/end, size, repetition count (Bonvillian et al. 2021) | Speed, duration, timing, rhythm, co-occurrence of path + internal movement, handshape change during the sign; anything requiring motion parallax |
| Orientation | Palm facing and fingertip facing, if drawn from a viewpoint that exposes the palm | Which way the palm faces when the hand is edge-on; orientation *change* over time |

### 2.3 Not every visible difference is an error

Two sources independently show that expert signers tolerate variation that a naive rater would call
wrong:

- Bonvillian et al. state that thumb position in several handshapes "is not specified" and variants do
  not affect meaning.
- Gu et al. 2022 report that their Deaf consultants judged slight thumb opposition, raised/lowered
  neutral-space height, and some non-dominant-hand fingertip deviations as acceptable, but were
  "especially sensitive to differences in movement, particularly path movement", and judged
  inward-pointing fingertips and failure to alternate fingers as clear errors.

### 2.4 Viewpoint and the mirror problem

Shield & Meier (2018) enumerate four imitation strategies available to a sign learner:

| Strategy | What the learner does | Characteristic error |
|---|---|---|
| Anatomical | Activates the same muscles as the model | Uses the wrong hand in two-handed signs |
| Mirroring | Produces a mirror image of the model | Lateral movement reversals; wrong hand |
| Visual matching | Reproduces what they see from their own viewpoint | Inward/outward movement and palm-orientation reversals |
| Reversing | Reproduces what the model would see | None — the only strategy that always yields correct forms |

Typical adults default to mirroring and shift to reversing with sign language exposure (ibid.).
Rosen (2004) independently lists *mirrorization* and *parallelization* among perception-driven L2
production errors, alongside motor-driven errors (substitutions, displacements, switches, additions,
deletions, incompletions). A drawing has a viewpoint whether or not the app declares one; the learner
supplies the strategy.

### 2.5 Timing and non-manual information

- Movement timing is invisible in stills, and mouth actions were the least accurately produced element
  in a Swedish Sign Language L2 repetition test — worse than any manual parameter (Holmström et al. 2024).
- Non-manual marking is grammatical, not decoration: brow and head marking distinguishes question types
  (e.g. the emergence of wh-question non-manual markers in Nicaraguan Sign Language, PMC12356509).
  Line-art can draw a face, but a static face cannot show the *contour* of a brow raise.

---

## 3. Beginner errors a frames-and-arrows representation should pre-empt

Grouped by cause, with the source that documents each:

**Perceptual / strategic**
1. Mirroring the model (lateral reversals, wrong hand) — Shield & Meier 2018; Rosen 2004.
2. Palm-orientation reversal and inward/outward movement reversal from "visual matching" — Shield & Meier 2018.
3. Parallelization: the non-dominant hand copies the dominant hand's handshape or movement when it should
   not — Rosen 2004; Gu et al. 2022 (assimilation of non-dominant hand).
4. Reading a movement as a single event when it is repeated, or vice versa — implied by the arrow-count
   convention in Bonvillian et al. 2021.

**Motor**
5. Handshape substitution in finger selection, joint position or thumb position — Gu et al. 2022; Rosen 2004.
6. Proximalization: moving from elbow/shoulder where the sign requires wrist/knuckle movement — Mirus et
   al. 2001, summarised in Gu et al. 2022.
7. Location drift: replacing small or unlabelled locations (temple, neck) with larger adjacent ones
   (cheek, chest); omitting body contact; substituting ipsilateral for contralateral — Gu et al. 2022.
8. Midline avoidance: not crossing the body midline where the sign requires it (e.g. BEAR) — Bonvillian &
   Siedlecki and Conlin et al., summarised in Gu et al. 2022.
9. Omitting the second movement, or producing two simultaneous movements sequentially — Gu et al. 2022.
10. Dropping handshape change that co-occurs with a path movement — Gu et al. 2022.

**Overcorrection (the error an app can create)**
11. Treating allophonic variation as error: over-fixing thumb position, neutral-space height, or
   non-dominant fingertip angle — the deviations Deaf consultants accepted (Gu et al. 2022; Bonvillian
   et al. 2021). Ortega & Morgan also note evidence that L2 learners are *oversensitive* to phonetic
   detail relative to native signers, who collapse allophonic variants.

---

## 4. Exercise formats with evidence of transfer

### 4.1 Production vs recognition

- **Production practice improves recall.** Signs learned by producing them (repetition with eyes closed)
  were recalled more accurately than signs learned by observation alone; the motor/somatosensory encoding
  is the proposed mechanism, and the advantage was strongest for low-iconicity signs (Feeling signs, 2024).
- **Recognition is where beginners start, but it is not where difficulty lies.** Discrimination of
  minimal pairs in sentence context is hard for learners specifically on movement (Bochner et al. 2011) —
  so recognition drills are informative mainly when they contrast movement, not handshape.
- **Receptive-first sequencing is not evidence-based.** A review of recommendations for sequencing
  receptive and expressive objectives found "little empirical support" for completing receptive training
  before expressive, some evidence the reverse is more efficient, and recommended teaching them
  simultaneously (JABA 2011).

### 4.2 Self-assessment and feedback honesty

- Human sign classes rely on **direct correction and recasts**, with learners repeating the corrected
  form; elicitation prompts and English explanations were rare (Sign Language Studies 2022). This is the
  benchmark a self-check has to approximate without a teacher.
- Learners' own judgements are not a reliable accuracy signal: iconic signs feel learned long before
  their form is accurate (Bilingualism 2023; Ortega & Morgan 2015). A "did you get it right?" button
  therefore measures confidence, not accuracy.
- Automated parameter-level feedback on isolated signs is technically demonstrated for DGS (handshape,
  location, movement, hand position) at CEFR A1 vocabulary level (iJET 2022) — evidence that parameter
  decomposition is a workable unit of assessment, not that it works offline on a desktop.

### 4.3 Sentence-order tasks

- Sign languages are not word-order-free, and "topic-comment" is not a licence to drill one order: see
  `research/02-reference-vocabulary.md` §4 for DGS (SOV) vs ASL (SVO) and the marked status of
  topicalisation. My independent reading of the sources above adds one constraint: sentence-level
  production depends on non-manual marking and on spatial/body reference that a still-frame exercise
  cannot display or verify, and L2 learners specifically struggle to coordinate depicting signs with
  signing space and their own body (Ferrara 2017).
- The honest unit for a frames-only app is therefore **sign order within a sentence with the non-manual
  layer stated in text**, not sentence production.

---

## 5. Prior art: illustrated books and apps, and what learners complain about

**Verified prior art (print).** Bonvillian et al. 2021 (Open Book Publishers, CC BY) is a complete,
inspectable example of the exact format: 1000 signs, line drawings with the arrow conventions in §2.1,
plus written parameter descriptions and mnemonic notes. Its own structure is instructive: alphabetical
by English gloss with a cross-reference index, related meanings grouped under one sign, and explicit
notes where a sign is modified (repetition for plurality, reversal for antonyms). It is designed for
sign-*teaching* to people with communication disabilities rather than for L2 beginners, and it
deliberately restricts its handshape inventory to "very common" and "common" shapes for learnability.

**Textbook/curriculum norm.** Mainstream L2 sign curricula are video-first and function-first; the
research literature treats the classroom (teacher, peers, live model) as the normal learning setting and
notes that for many students it is "the only face-to-face contact they have with the language"
(Carleton thesis 2022, on ASL). I found no peer-reviewed description of a commercial
illustration-only sign course's lesson structure.

**What I could not verify — stated as a gap, not filled with inference.**
- No peer-reviewed study of learner complaints specifically about illustrated/offline sign apps was
  found in the searches run (OpenAlex, Europe PMC, general web). App-review studies that do exist
  aggregate general language-learning apps, not sign ones.
- The nearest systematic review of sign language mobile apps (Evolving Systems 2023,
  doi:10.1007/s12530-023-09494-0) is paywalled and its full text could not be retrieved; I draw no
  claims from it.
- Complaints visible in retail reviews of illustrated sign books (drawings ambiguous, arrows unclear,
  signs not matching local usage) are anecdotal and were not collected in a way I can cite.

One documented, citable structural fact stands in for the missing complaint data: **the vectors of
difficulty are known** (§1–§3), and they are exactly the properties a still cannot show — movement,
timing, viewpoint, non-manual contour. Any complaint list about illustrated materials would be a
restatement of those.

---

## 6. Accessibility and deaf-first considerations

- **Text is a second language for many Deaf users.** WCAG's own rationale for requiring sign language
  interpretation states that written text in captions "is often a second language" and that people who
  communicate extensively in sign language "sometimes have limited reading ability"
  (W3C WCAG 2.2, Understanding SC 1.2.6). This is normative-adjacent guidance from the standards body,
  not a study of the app's users, but it is the strongest citable statement that a text-heavy UI is an
  accessibility risk rather than a neutral default.
- **Reading outcomes vary enormously.** US norming of the Stanford Achievement Test on deaf and
  hard-of-hearing students, and the subsequent literature on large-scale achievement testing, document
  reading achievement well below hearing peers on average with very wide variance (Traxler 2000;
  Qi & Mitchell 2011). Treat any specific "grade level" figure with caution: it describes English print
  literacy, not sign competence, and the norming samples are old.
- **No audio dependency is a correctness requirement, not a nicety.** An app whose instruction or
  feedback is carried by sound excludes its own subject matter's native users. WCAG's model — captions
  for audio, sign language for audio, text alternatives — presumes audio exists; a sign-learning app can
  simply not have any.
- **Deaf-first authorship and review.** The one thing every source in §2.3 converges on is that
  acceptability judgements (which deviations are errors) are made by fluent Deaf signers, not derivable
  from the drawing. Gu et al. explicitly convened Deaf researchers to set their scoring criteria.
- **Honest self-check.** Given §4.2, an app cannot claim to have verified a learner's production. The
  defensible claim is narrower: "compare your hand to the drawing on these named features."

---

## 7. Design implications

Clearly inference, not evidence. Each line names the evidence it rests on.

1. **Declare the viewpoint on every frame and keep it constant** (e.g. always "as the signer sees their
   own hands" or always "as a viewer facing the signer"), because adults default to mirroring
   (§2.4). If a frame must switch viewpoint for legibility, mark it as an exception, as print lexicons do.
2. **Draw the body, not just hands.** Location accuracy depends on body landmarks, and body-anchored
   locations are produced more accurately than neutral space (§1). A hand floating in space removes the
   parameter that is otherwise easiest.
3. **Use arrows for path only, and state repetition in a separate, countable way.** Arrow shape/size/ends
   already carry path, extent and direction; nothing carries speed. If speed matters for a sign, say so in
   words rather than inventing an arrow convention (§2.1).
4. **Give handshape its own enlarged inset when it changes mid-sign.** Handshape is the parameter learners
   fail most, and handshape change co-occurring with movement is commonly dropped (§3.10). Bonvillian et
   al. draw both initial and final handshape for this reason.
5. **Grade movement strictly, thumb and neutral-space height leniently.** This is the calibration Deaf
   consultants applied: path movement errors are salient, small thumb/fingertip/height deviations are
   acceptable (§2.3). Getting this backwards teaches overcorrection.
6. **Test production, not confidence.** Offer a "produce it, then compare against the listed features"
   step, and do not ask learners to rate their own correctness as if that were measurement (§4.2).
   Production practice has the better transfer evidence anyway (§4.1).
7. **Interleave iconic and non-iconic signs from the start.** Iconic signs are recognised without
   learning and articulated less accurately; leading with them inflates early success (§4.1, §0.4).
8. **Contrast movement minimally in recognition drills.** Minimal-pair recognition is hardest on
   movement, so that is where recognition practice carries information (§4.1).
9. **Keep instructions in the target sign language's own terms, not prose-heavy English/German.** WCAG's
   rationale for sign interpretation is directly about print literacy as a second language (§6); the
   cheapest honest response in a text-only app is short, concrete, non-idiomatic text plus the drawing.
10. **Do not build sentence-production exercises on stills.** Sentence order can be taught as ordering
    signs; the non-manual and spatial layer that makes a sentence grammatical cannot be shown or checked
    in this medium (§4.3).
11. **Fingerspelling is the best fit for stills and should be treated as its own track.** Letters are
    static handshapes (DGS adds movement only for Ä/Ö/Ü/SCH), so the medium's main weakness — motion —
    barely applies. See `research/02-reference-vocabulary.md` §1.

---

## 8. Open questions / evidence gaps

- **No head-to-head comparison** of line-art-plus-arrows versus video for sign learning was found. The
  closest evidence is parameter-level accuracy and imitation-strategy research. Any claim that
  illustrations "work as well as" video is unsupported in either direction.
- **No data on how learners read arrow conventions** specifically (comprehension of arrow shape, size,
  count). The conventions are documented (§2.1); their learnability is not.
- **No peer-reviewed data on learner complaints** about illustrated sign materials (§5).
- **No data on DGS-specific still-frame pedagogy**; most of the parameter research above is ASL, BSL,
  Swedish SL or NGT.
- **Nothing here establishes a lesson sequence for 60 signs.** The sequencing evidence (receptive vs
  expressive, §4.1) is about order of *skill*, not order of *vocabulary*.

---

## Sources

All accessed **2026-11-10**.

1. Ortega, G. & Morgan, G. (2015). Phonological development in hearing learners of a sign language: the
   influence of phonological parameters, sign complexity, and iconicity. *Language Learning* 65(3),
   660–688. doi:10.1111/lang.12123 — author copy: https://www.staff.city.ac.uk/g.morgan/l2%20phonology.pdf
2. Bochner, J. H., Christie, K., Hauser, P. C. & Searls, J. M. (2011). When is a difference really
   different? Learners' discrimination of linguistic contrasts in American Sign Language.
   *Language Learning* 61, 1302–1327. https://doi.org/10.1111/j.1467-9922.2011.00671.x
3. Gu, S., Chen Pichler, D., Kozak, L. V. & Lillo-Martin, D. (2022). Phonological development in American
   Sign Language-signing children: insights from pseudosign repetition tasks. *Frontiers in Psychology*
   13:921047. https://pmc.ncbi.nlm.nih.gov/articles/PMC9496651/
4. Shield, A. & Meier, R. P. (2018). Learning an embodied visual language: four imitation strategies
   available to sign learners. *Frontiers in Psychology* 9:811.
   https://pmc.ncbi.nlm.nih.gov/articles/PMC5988899/
5. Rosen, R. S. (2004). Beginning L2 production errors in ASL lexical phonology: a cognitive phonology
   model. *Sign Language & Linguistics* 7(1), 31–61. https://doi.org/10.1075/sll.7.1.04beg
6. Holmström, I. et al. (2024). Development of a sign repetition task for novice L2 signers.
   *Language Assessment Quarterly*. https://doi.org/10.1080/15434303.2023.2256320
7. Ferrara, L. (2017). Describing spatial layouts as an L2M2 signed language learner.
   *Sign Language & Linguistics* 20(1). https://doi.org/10.1075/sll.20.1.01fer
8. Feeling signs: motor encoding enhances sign language learning in hearing adults (2024).
   *Studies in Second Language Acquisition*. https://doi.org/10.1017/s0272263124000196
9. Neural effects differ for learning highly iconic versus non-iconic signs in hearing adults (2023).
   *Bilingualism: Language and Cognition*. https://doi.org/10.1017/s1366728923000809
10. Corrective feedback to second language learners of American Sign Language (2022).
    *Sign Language Studies*. https://doi.org/10.1353/sls.2022.0009
11. A review of recommendations for sequencing receptive and expressive language instruction (2011).
    *Journal of Applied Behavior Analysis* 44, 859ff. https://doi.org/10.1901/jaba.2011.44-859
12. Bonvillian, J. D., Kissane Lee, N., Dooley, T. T. & Loncke, F. T. (2021). *Simplified Signs: A Manual
    Sign System for Children, Adults and Professionals*, ch. 10 "Introduction to the Simplified Sign
    System". Open Book Publishers, CC BY 4.0.
    https://books.openbookpublishers.com/10.11647/obp.0220/ch10.xhtml
13. W3C (2026). Understanding SC 1.2.6: Sign Language (Prerecorded), WCAG 2.2.
    https://www.w3.org/WAI/WCAG22/Understanding/sign-language-prerecorded.html
14. Traxler, C. B. (2000). The Stanford Achievement Test, 9th edition: national norming and performance
    standards for deaf and hard-of-hearing students. *JDSDE* 5(4), 337–348.
    https://doi.org/10.1093/deafed/5.4.337
15. Qi, S. & Mitchell, R. E. (2011). Large-scale academic achievement testing of deaf and hard-of-hearing
    students: past, present, and future. *JDSDE*. https://doi.org/10.1093/deafed/enr028
16. How are signed languages learned as second languages? (2020). *Language and Linguistics Compass*.
    https://doi.org/10.1111/lnc3.12403
17. From seed to system: the emergence of non-manual markers for wh-questions in Nicaraguan Sign
    Language (2022). *Languages* 7. https://pmc.ncbi.nlm.nih.gov/articles/PMC12356509/
18. Development of a technology-assisted assessment for sign language learning (2022). *iJET* 17(6).
    https://doi.org/10.3991/ijet.v17i06.26959
19. Assessing the impact of gesture instruction on hearing adult university students learning American
    Sign Language as a foreign language (2022). Carleton University thesis.
    https://repository.library.carleton.ca/downloads/db78td17q
