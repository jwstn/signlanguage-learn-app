# DGS source verification for the 60-sign list

Research for issue `12-remaining-signs`. All URLs accessed **2026-11-16**.
Scope: resolve every DGS headword in `research/02-reference-vocabulary.md` §6 (plus OMA/OPA, which
the app ships but the table lacked) to a real DW-DGS entry, source or drop the issue's "nine gaps",
and state what may legally enter an MIT app. Read-only: no app content was changed.

This file is a **pointer table plus original prose**, not a content licence. Nothing here may be
pasted into the app: form descriptions are mine, written from the dictionary's HamNoSys coding and,
for sixteen entries, from the dictionary's own poster frame. Every sign still needs review by a
Deaf signer (repo rule).

---

## 0. Headline

| Question | Answer |
| --- | --- |
| Headwords checked | 62 (the 60-item DGS table plus OMA, OPA) |
| Resolved to an entry number + reading | **61 / 62** |
| Resolved to a **curated** DW-DGS entry | **54 / 62** |
| Resolved only to an **automatic preliminary entry** (`Vorabeintrag`) | **7** (`TSCHÜSS`, `JA`, `NEIN`, `BABY`, `MORGEN`, `GESTERN`, `KOMMEN`) |
| Not resourced — recommended drop | **1** (`TRINKEN`) |
| Gap headwords checked | **10**: JA, TRINKEN, EINS, ZWEI, DREI, VIER, FÜNF, ZEHN, WOCHE, KRANK (the issue says "nine"; counting ZEHN makes ten) |
| Gaps sourced | **9** (JA, EINS–FÜNF, ZEHN, WOCHE, KRANK); JA only as a preliminary entry |
| Gaps dropped | **1** (TRINKEN) |
| Signs that share one dictionary form with another listed sign | **3 pairs**: HALLO/DANKE, SCHWESTER/BRUDER, JETZT/HEUTE |
| Remaining signs still to illustrate | **51**, not 54 — the app now ships 9 of the 60, five of them still flagged `draft` (issue text is stale) |

Three things make this list weaker than it looks:

1. **Some pairs are one sign in the dictionary, separated only by mouthing.** 1349#1 `DANKE!` and
   1349#4 `HALLO!` are the same raised flat hand; 164#1 `SCHWESTER` and 164#2 `BRUDER` are the same
   two-index-finger contact; 892#1 `JETZT` and 892#2 `HEUTE` are the same form. The list may be
   counting signs twice.
2. **Seven everyday items exist only as automatically generated preliminary entries.** The sense
   labels are machine-assigned; the forms are corpus-attested, the meanings are not editorially
   checked.
3. **Several drawings the app already ships do not match the entry they cite** (§5). The citation is
   real; the picture is not the cited form.

---

## 1. Method, and how to read a DW-DGS citation

**What I did.** Downloaded the DW-DGS German index
(`https://www.sign-lang.uni-hamburg.de/korpusdict/overview/index-de.html`, 5.5 MB; 6,228 table rows,
4,539 headword groups) and parsed its table rows. Every sign in the index carries the dictionary's entry number, its
reading (`#n`), a HamNoSys string in the micon `alt` attribute, and — where one exists — a link to a
regional distribution map. I then fetched the 200 entry pages behind the candidate list, plus the
nine regional cluster tables used for the hotspot signs. This is the same
data the site renders; no ID in this file is guessed.

**Citation form.** `ENTRY#READING`, e.g. `329#3` = entry 329, third meaning ("Mutter, Mama").
The working URL is always

```
https://www.sign-lang.uni-hamburg.de/korpusdict/bags/bag<ENTRY>.html#reading<READING>
```

and the entry page itself is `.../bags/bag<ENTRY>.html`. All 200 entry pages used here returned
HTTP 200 on 2026-11-16. The `#readingN` anchor is the site's own link form; the page exposes
`readingNopen`/`readingNclosed` elements, so the anchor is decorative but resolves on the page.

**Correction to `research/02` §5 and `research/14` §3.** `https://meine-dgs.de/details/<ID>.html`
does **not** resolve a dictionary entry. It 301-redirects to
`https://www.sign-lang.uni-hamburg.de/meinedgs/details/<ID>.html`, which returns **404** for entry
numbers (tested 1, 12, 100, 329, 1349, 2001). The `details/` pattern addresses **corpus video
documents**, not DW-DGS entries, and the two ID spaces are unrelated. Use the `korpusdict/bags/`
URL for entries and reserve `details/<ID>` for citing a specific corpus video.

**Terms used below.**

| Term | Meaning on the site |
| --- | --- |
| `Vorabeintrag` ("preliminary entry") | Automatically generated entry; the page is stamped *Automatisch generierter Vorabeintrag* and the *Erklärung* says *Automatischer Eintrag*. Real corpus video and HamNoSys, machine-assigned meaning. |
| `X.Y` (e.g. `329.1`) | Form variant of entry X — a small difference in handshape or orientation, listed under **Form**. |
| `X#n` | Meaning (reading) of entry X, listed as **Bedeutung #n**. |
| **Beleglage** | Attestation band: □□□ <25 tokens, ■□□ 25–49, ■■□ 50–99, ■■■ 100+. (DW-DGS Intro, *Beleglage*.) |
| **Mundbild** | Mouthing printed with the sign; part of the lexical entry, not decoration. |
| **Regional** | Dictionary statement that a form or meaning is regionally concentrated, sometimes with a map. |
| `num0` styling in the index | Only means the entry is linked from MEINE DGS (red border); it is **not** a "lead variant" marker. |

**Region names.** DW-DGS map tooltips use codes (`koe1`, `hh1`, `mue2` …): the region is the
letter part, the digit is the sub-region. The 13 region codes are documented in the DGS-Korpus Data
Statement, Figure 1: `sh` Schleswig-Holstein, `mvp` Mecklenburg-Vorpommern (Rostock), `hh` Hamburg,
`hb` Bremen, `ber` Berlin, `goe` Göttingen, `mst` Münster, `lei` Leipzig, `koe` Köln, `fra`
Frankfurt, `nue` Nürnberg, `stu` Stuttgart, `mue` München. Counts are **persons**, not percentages,
and the regions have different population weights, so "most attestations from X" is not "X% of
signers".

**Form descriptions.** The HamNoSys column is the dictionary's own notation string (symbol names as
used by the DW-DGS index and the HamNoSys4TeX package). My English sentence is a decoding of that
string; where I also looked at the dictionary's poster frame I say *(poster)*. Poster frames are one
moment of a moving sign and are not a substitute for watching video — treat them as a second
notation, not as verification.

---

## 2. The 62-item table

Status: **C** = curated entry, **P** = preliminary (`Vorabeintrag`). "Variant note?" = whether the
app's `variant_note` field (CONTEXT.md: text only, naming an attested regional form and where it is
used) is warranted.

| # | Gloss | Translation (app) | Entry | St | Attested form (dictionary notation decoded) | Attested variants / region | VN |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | HALLO | Hallo | 1349#4 | C | Flat hand beside the head at shoulder height, fingers up, palm out; small repeated outward movement. Entry comment: can be one- or two-handed. *(poster: one raised flat hand)* | — (1349#3 is the same form for "Begrüßung/Gruß") | no |
| 2 | TSCHÜSS | Tschüss | 201#3 | P | Open hand, four fingers + thumb, at shoulder height, palm down, swung sideways | — | no |
| 3 | BITTE | Bitte | 703#1 | C | Flat hand at the cheek, palm toward the face, small downward movement *(poster: hand at the side of the face)* | — (app currently cites 1018#1, see §5) | no |
| 4 | DANKE | Danke | 1349#1 | C | Same raised flat hand as HALLO, moved outward; distinguished by mouthing `danke` *(poster: raised hand beside the head)* | — | no |
| 5 | ENTSCHULDIGUNG | Entschuldigung | 34#1 | C | Two flat hands, palms down, one hand's back brushes/circles over the other, repeated | — | no |
| 6 | JA | Ja | 1284#1 | P | Index + little finger + thumb in front of the body, palm down, moved down-out, hand replaced by extended finger, alternating | Three preliminary entries for `ja` (1284, 1285, 1286); 1285#2 also covers "Interessant!" | yes — say the form is preliminary |
| 7 | NEIN | Nein | 1311#2 | P | Flat hand in front of the body, palm right/down, moved sideways with a hand replacement | Four preliminary `nein` entries (152, 153, 1311, 1513) | yes — preliminary |
| 8 | GUT | Gut | 998#1 | C | Thumb–index pinch in neutral space, palm down, moved down-out with a small movement | 998#2 = evaluative "gut, schön, prima"; 987#1 = "gut, schön" with mouthing `schön` | no |
| 9 | NAME | Name | 155#2 | C | Index + middle finger at the cheek, closed and replaced, then brushing the cheek, repeated | 155#3 is the question form ("Name, heißen") used in *Wie heißt du?* | no |
| 10 | KENNEN | Kennen | 678#1 | C | Flat hand at the forehead, palm down, moved toward the body and touched, repeated | 1374#1 = same meaning, different orientation; 1121/835 = `wissen` | no |
| 11 | MUTTER | Mutter | 329#3 | C | Index finger at the cheek, palm down, touch + small downward movement, repeated *(poster)* | Deutschlandweit, esp. Saxony, Hamburg, Ruhrgebiet. 855#1 south Germany; 425#1 NRW/S. Hesse/W. Berlin; 392#1 Saxony/Saxony-Anhalt/Thuringia; 1134#1 Bavaria; 385#1 nationwide | **yes** |
| 12 | VATER | Vater | 79#1 | C | Flat hand at the forehead, palm down, moved in an arc down to the chin and touched *(poster)* | 79#1 widely attested across regions (cluster 112); 1086#1 Saxony/Thuringia; 1797#1 NRW; 425#3 southern Hesse | yes |
| 13 | SCHWESTER | Schwester | 164#1 | C | Two hands, index fingers extended, palms down, index fingers brought together along their sides, small repeated movement *(poster)* | Entry 164 has two form variants (164.1/.2); comment: angle and contact point of the index fingers vary | yes — the entry also covers BRUDER |
| 14 | BRUDER | Bruder | 164#2 | C | Same form as SCHWESTER; distinguished by mouthing `bruder` | see 13 | yes |
| 15 | FAMILIE | Familie | 30#1 | C | Two hands, one all-finger pinch/O and one flat, palms down/up, drawn apart in a circle | Deutschlandweit, especially the eastern states. Alternatives 122#1, 950#4 | yes |
| 16 | BABY | Baby | 1256#1 | P | Two flat hands, palms up, held in front of the body, small repeated rocking | — | yes — preliminary |
| 17 | FREUND | Freund | 718#2 | C | Two hands, index fingers hooked, palms left, moved toward each other until they touch, repeated | Cluster 66 has one variant only, attested nationwide | no |
| 18 | MANN | Mann | 95#1 | C | C-hand at the forehead, thumb open, palm down, touch, move out and replace with a pinch | 95#1 widely attested (cluster 77); 1741#2 northern (NRW/Berlin/Brandenburg); 366#1 southern Bavaria; 660#1 Hesse; 792#1 SW Germany; 1157#1 MV/East Berlin | **yes** |
| 19 | FRAU | Frau | 127#1 | C | Two flat hands, palms down: dominant hand touches the opposite shoulder, then moves down across chest/stomach to the other side | 127#1 widely attested (cluster 74); 156#2/3 south+west, not SH/Nds/Saxony; 327#1/2 Berlin; 328#1/2 south, esp. Bavaria; 330#3/4 Saxony; 329#1 northern | **yes** |
| 20 | KIND | Kind | 810#1 | C | Two flat hands, palms down, moved down a little | — | no |
| 21 | WASSER | Wasser | 12#1 | C | Flat hand at the chin, palm left, closed and moved toward the body, touched, repeated | 10 entries share the map: 12 nationwide (281 signers), 651 Bavaria, 636 NRW, 665 Berlin/Brandenburg, 666 Saxony/Saxony-Anhalt/Thuringia/MV, 175 southern Lower Saxony, 382 BW/RP, 267 RP/Hesse, 178 Hesse, 123 northern Bavaria/Hesse. Entry 12 also states the only attested regional form variant is in SH/HH/HB/southern Nds | **yes** |
| 22 | MILCH | Milch | 1#1 | C | Two hands, one fist and one large flat hand, palm left, short down-up sequence, repeated | Dictionary: no clear regional distribution; form 1.4 somewhat more NRW | yes (form) |
| 23 | KAFFEE | Kaffee | 711#1 | C | Two fists, palms left/right, thumbs touching, small circle up, repeated | — (711#2 = beans/powder) | no |
| 24 | TEE | Tee | 222#1 | C | Pinch/C hand + C hand, palms down/right, thumb between index, closed with a small downward movement, repeated | — | no |
| 25 | BROT | Brot | 232#3 | C | Flat hand, palm down, edge on the other palm, moved in and replaced by a flat cutting movement, repeated in reverse | Western states, mainly NRW and RP. Alternatives: 956#2 (Berlin/Nds/Hamburg, "no particular region"), 424#1 (Bavaria/Hesse), 844#1 (Nds/Hesse/NRW/Bremen) | **yes** |
| 26 | APFEL | Apfel | 707#2 | C | Four fingers bent at the chin, palm left, closed and replaced, then extended finger up, palm up | 726#1 and 1853#1 are preliminary variants | yes |
| 27 | ESSEN | Essen | 80#1 | C | Index finger hooked at the lips, palm left, moved toward the body, closed, repeated | 176#1 is a second curated form; 80 covers eat/food/meal senses | no |
| 28 | TRINKEN | trinken | — | — | **No lexical entry.** Only 1159#4, a preliminary entry whose sense is *Getränke* (beverages), not the verb | — | dropped |
| 29 | HUNGER | Hunger | 93#3 | C | Thumb–index pinch at the neck, palm left, touched, moved down-out *(poster: hand at chest/upper stomach)* | 93#4 = famine ("Hunger leiden") | no |
| 30 | MEHR | mehr | 633#1 | C | Flat hand over the other hand's four fingers, palms down, moved up and replaced, repeated | 633#2 = "more often"; 923/1536/1538 are preliminary | yes (sense) |
| 31 | EINS | eins | 2001#1 | C | Fist with thumb extended, thumb up/out-left, short forward movement *(poster: thumbs-up handshape)* | Form variants 2001.1/.2 (handshape); no regional map | yes (form variants) |
| 32 | ZWEI | zwei | 2002#1 | C | Index + middle + thumb extended, up, palm left, short forward movement *(poster: two fingers)* | Form variants 2002.1/.2; no regional map | yes |
| 33 | DREI | drei | 2003#1 | C | Index + middle spread + thumb, up, palm left, short forward movement | Handshape variants `f`/`w` are distinguished in the corpus annotation, not in DW-DGS | yes |
| 34 | VIER | vier | 2004#1 | C | Four fingers + thumb across the palm, up, palm left | Counting vs citation form differ for 4 (numerals note below) | yes |
| 35 | FÜNF | fünf | 2005#1 | C | Open hand, all five fingers, up, palm left/in, short forward movement *(poster)* | — | no |
| 36 | SECHS | sechs | 2006#1 | C | Two hands: passive open hand (5) + active fist with thumb up (1), palms left/right, short forward movement *(poster)* | — | no |
| 37 | SIEBEN | sieben | 2007#1 | C | Passive open hand (5) + active index + thumb (2) | — | no |
| 38 | ACHT | acht | 2008#1 | C | Passive open hand (5) + active index + middle spread + thumb (3) | Single-handed 8 looks like 3; differs only in mouthing (DW-DGS Intro) | yes |
| 39 | NEUN | neun | 2009#1 | C | Passive open hand (5) + active four fingers + thumb across (4) | Handshape differs between counting and citation (numerals note below) | yes |
| 40 | ZEHN | zehn | 2010#1 | C | Both hands open (5 + 5), palms toward the viewer, short forward movement *(poster)* | — | no |
| 41 | ZEIT | Zeit | 354#2 | C | Two hands, index fingers, palms down: one index drawn along/across the other, then wrist/back turn, repeated | 354#1 = duration, 354#2 = period, 354#3 = fixed point; entry 360 is a second sign for period/epoch | **yes** (sense split) |
| 42 | JETZT | jetzt | 892#1 | C | Two hands, index + thumb + little finger, palms up, small downward movement | Same form as HEUTE (892#2); 893#1 and 395#2 are further entries | **yes** |
| 43 | HEUTE | heute | 892#2 | C | Same form as JETZT; mouthing `heute` | see 42 | **yes** |
| 44 | MORGEN | morgen | 1647#2 | P | Index at the cheek, palm down, touch + outward/up arc, replaced by index up, palm up | Morning (not tomorrow) is curated: 319#1, 1103#1 | yes — preliminary |
| 45 | GESTERN | gestern | 1364#2 | P | Index bent at the top of the shoulder, palm up, closed, moved down-in, replaced | 1648#1 is a second preliminary entry | yes — preliminary |
| 46 | FRÜH | früh | 1484#2 | C | Two hands, fist + flat, palm down, circle left, repeated; mouthing `morgen früh` | 1484#2 = "early morning"; 5#1 = "already, early" (mouthing `schon`); 1001#3 preliminary | **yes** (FRÜH is not one sign) |
| 47 | ABEND | Abend | 19#1 | C | Two hands, four fingers + thumb open, palms down, at the eyes, closed, moved down-left, replaced by a fist, thumb side touching | — | no |
| 48 | WOCHE | Woche | 151#1 | C | Index finger, up-out, palm down-left, moved right and replaced by index up-out-right | 151#2 = "… weeks" duration; 1831#2 = "in … weeks"; 1525#1 preliminary | yes |
| 49 | MONAT | Monat | 502#1 | C | Index up, palm down, moved down and replaced by index out | 502#2 = "… months" duration | no |
| 50 | JAHR | Jahr | 750#1 | C | Index up at the shoulder, palm up, moved down-left in an arc, replaced by index left, palm left | 750#2 = calendar year; 1831#1/1830#1 = in/vor … Jahren | no |
| 51 | HELFEN | helfen | 630#1 | C | Two hands, fist + flat hand, palms down, flat hand under the fist, moved up a little | 843#1/843#4 are preliminary | no |
| 52 | WOLLEN | wollen | 1812#4 | C | Flat hand over the other hand's four fingers at the chest, palm left, moved toward the body and touched | 907#1 "keine Lust haben"; 136#3/237#2 "nicht mehr wollen"; 412/631/646/1678 preliminary | no |
| 53 | BRAUCHEN | brauchen | 85#2 | C | Thumb–index pinch at the chest, palm up, moved down-left | 85#1 = need a resource/tool; 85#3 = need time | no |
| 54 | MÖGEN | mögen | 824#2 | C | Four fingers at the shoulder, palm left, touched, moved down | 1239#1 = "gefallen"; 920#6/#9 preliminary | no |
| 55 | VERSTEHEN | verstehen | 173#1 | C | Four fingers + thumb open, bent, at the forehead, closed, moved down-left, replaced by a fist | 173#2 = understand a language; 160#2, 1094#1/2 | yes (sense) |
| 56 | WISSEN | wissen | 1121#1 | C | Index at the forehead, palm right, touched, moved up-out, then out-right | 835#1 = second form; 384#1/1528#1 = "nicht wissen" | no |
| 57 | GEHEN | gehen | 1010#1 | C | Index + middle spread, bent, palm down, moved forward with finger play | 1544#1, 1545#1 = further forms; 1010#2 = change of location | no |
| 58 | KOMMEN | kommen | 1399#1 | P | Index straight + thumb across, up-out, palm up, at the shoulder, moved in-left | Three further preliminary entries (698, 886, 138) | yes — preliminary |
| 59 | TOILETTE | Toilette | 189#2 | C | Index hooked, palm down-left, at the eyes/cheek, closed, small circle/stir, repeated | 189#1 = "need the toilet" | no |
| 60 | MÜDE | müde | 450#6 | C | Flat hand at the shoulder, palm up-left, touched, moved down | Dictionary: mainly Berlin | yes |
| 61 | OMA | Oma | 264#1 | C | Four fingers bent + thumb out at the side/back of the head, touched *(poster)* | 264#1 widely attested (cluster 100); 329#4 Saxony/Berlin/Brandenburg/Frankfurt; 392#2 Saxony/Saxony-Anhalt/Thuringia | **yes** |
| 62 | OPA | Opa | 98#1 | C | C-hand at the nostrils/upper lip, moved in an up-right arc down, replaced by a pinch *(poster)* | 98#1 widely attested (cluster 99); 1741#1 northern, esp. NRW/Berlin/Brandenburg; 1716#1 MV/southern Germany | **yes** |

The full HamNoSys string for every row is in Appendix A.

---

## 3. The gap items

| Gap | Verdict | Evidence |
| --- | --- | --- |
| **JA** | **Source, but only as a preliminary entry.** `1284#1` (`ja`, `Vorabeintrag`). The one curated candidate, `831#1`, is *Stimmt! / korrekt / mit Gewissheit* — an affirmative response, not the word "ja". | DW-DGS index s.v. *ja*: 831, 1284, 1285, 1286; only 831 is curated. |
| **TRINKEN** | **Drop as a verb.** The German index has exactly one hit for *trinken*: `1159#4`, a preliminary entry labelled *Getränke* (beverages), not the verb. The only nearby entry is `1662#1` *sich besaufen* ("get drunk"), itself a preliminary entry and a different meaning. | Index s.v. *trinken* / *Getränke*; entry pages 1159, 1662. |
| **EINS** | Source: `2001#1`, curated, ■■■. | Entry 2001; DW-DGS Intro *Das Zahlensystem der DGS*. |
| **ZWEI** | Source: `2002#1`, curated, ■■■. | Entry 2002. |
| **DREI** | Source: `2003#1`, curated, ■■■. | Entry 2003. |
| **VIER** | Source: `2004#1`, curated, ■■■. | Entry 2004. |
| **FÜNF** | Source: `2005#1`, curated, ■■■. | Entry 2005. |
| **ZEHN** | Source: `2010#1`, curated, ■■■. | Entry 2010. |
| **WOCHE** | Source: `151#1` ("Woche, Kalenderwoche"), curated. The bare index hit `1525#1` is preliminary; `1831#2` is the "in … weeks" construction, not the noun. | Entries 151, 1525, 1831. |
| **KRANK** | **Include.** `441#1` ("nicht gesund sein, krank"), curated, ■■■, with five further senses (illness, sick person, flu …). It is not in the current table but it is one of the best-attested signs in this whole list and fits a "how are you / I'm ill" lesson. | Entry 441. |

So: **9 sourced (of which JA only as a preliminary entry), 1 dropped.** The issue calls these
"nine gaps"; the list I verified has ten headwords once ZEHN is counted separately from 1–5. The
TRINKEN drop has a consequence — the sentence pattern `[neg: IX-1 KAFFEE TRINKEN NICHT]` in
`research/02` §4 has no verb to stand on. Either rephrase it around a verb that exists (`ESSEN`,
`MÖGEN`, `BRAUCHEN`) or keep the pattern as a grammar illustration without shipping TRINKEN as
vocabulary.

### Numerals: what is actually published

The earlier note said numerals "vary regionally; no published variant map found — flag as
unverified". Half of that still holds, half does not:

- **Still true:** DW-DGS publishes **no regional distribution map for any numeral**. I checked
  entries 2001–2010: none has a `Regional` section or a cluster/map link, unlike `MUTTER`, `FRAU`,
  `MANN`, `WASSER`, `BROT`, `OMA`, `OPA`.
- **No longer true that nothing is published about numeral variation.** Three primary sources
  describe it:
  1. **DW-DGS Intro, *Das Zahlensystem der DGS*** (`.../korpusdict/overview/intro.html#Zahlensystem`):
     1–10 are simple numeral signs; 1–5 are one-handed; 6–10 are normally two-handed with the
     passive hand holding 5 and the active hand adding the remainder; the passive hand can drop in
     fluent signing, so one-handed 8 looks like 3 and they differ only in mouthing; palm
     orientation may face toward or away from the body; **1 and 2 have handshape form variants**
     (2001.1/.2, 2002.1/.2).
  2. **DGS-Korpus annotation conventions** (AP03-2018, §*Zahlgebärden*): "Da es bekanntlich eine
     große Variation bei den Zahlgebärden der DGS gibt …" — every numeral token is annotated
     separately; handshape variants are marked `d` (thumb used for the digit), `f` (F-handshape for
     3), `w` (W-handshape for 3).
  3. **"Is 4 the same as 4?" (ICL 2024)**: six deaf L1 signers of DGS; counting handshapes differ
     from lexical/montring handshapes especially for **4 and 9**.
- **What this means for the app:** ship one citation form per numeral, state in the entry that
  handshape variants exist for 1, 2 and 3, and do **not** claim a regional distribution. A
  `variant_note` for EINS/ZWEI/DREI/VIER/NEUN is honest ("other handshapes are attested; the
  dictionary does not map them to regions"); a regional note would be invented.

Poster frames for 2001, 2002, 2005, 2006 and 2010 confirm the published description: 1 is a
**thumb-up** handshape (not an index finger), 2 is index + middle, 5 is an open hand, 6 is passive 5
+ active thumb, 10 is two open hands.

---

## 4. Two structural findings the content model must absorb

**4.1 One form, several glosses.** The dictionary groups by form *and* meaning; these pairs are one
entry with one form, separated by Mundbild:

- `1349#1` DANKE and `1349#4` HALLO (plus `1349#3` greeting): identical HamNoSys, different
  mouthing (`danke` vs `guten tag`).
- `164#1` SCHWESTER and `164#2` BRUDER (plus Geschwister, Tante, Onkel): identical HamNoSys, different
  mouthing. The entry comment only discusses variation in the angle/contact of the index fingers.
- `892#1` JETZT and `892#2` HEUTE: identical HamNoSys, different mouthing.

If the app draws distinct pictures for these, it is asserting a form difference the dictionary does
not record. Either draw one form and teach the mouthing contrast, or cite the entry the reviewer
actually uses. This is the single most important thing for the Deaf signer to settle.

**4.2 Sense splits that look like separate signs.** ZEIT (354 duration / 354 period / 354 fixed
point, plus 360), GUT (998 quality vs 998/987 evaluation), MEHR (633 amount vs 633 frequency vs 1156
"more than"), VERSTEHEN (173 content vs 173 language). The app's one-gloss-one-picture model needs a
decision here, not a silent choice.

---

## 5. The 11 signs already shipped, checked against their cited entry

None of this replaces signer review; it is a comparison of the shipped `form` string in
`src/content.rs` with the cited entry's HamNoSys coding and, where noted, its poster frame.
The citation IDs all resolve — the problem is the drawings, not the pointers.

| Gloss | Cited | Resolves? | What the entry codes | What the app says | Flag |
| --- | --- | --- | --- | --- | --- |
| HALLO | 1349#4 | yes, C | Flat hand beside the head, palm out, small repeated outward movement | "Offene Hand am Kopf … zweimal leicht zur Seite winken" | consistent |
| DANKE | 1349#1 | yes, C | Same raised flat hand as HALLO | "Flache Hand am Kinn … vom Kinn nach unten" | **mismatch** — the app draws a chin-to-down form the cited entry does not code |
| BITTE | 1018#1 | yes, C, <25 tokens | 1018#1 is the "request" sense; the well-attested `bitte` is 703#1, flat hand at the cheek | "Flache Hand vor der Brust, Handfläche nach oben … Kreis" | **citation weak** — switch to 703#1 or justify 1018#1 |
| JA | 1284#1 | yes, P | Index + little finger + thumb, in front of the body, moved down-out | "Faust vor der Brust, Daumen an der Seite" | **preliminary source + handshape differs** |
| NEIN | 1311#2 | yes, P | Flat hand, palm right/down, moved sideways with replacement | "Flache Hand … einmal zur Seite" | preliminary source; form roughly consistent |
| HUNGER | 93#3 | yes, C | Pinch at the neck, moved down-out | "Flache Hand am Bauch … vom Bauch zur Brust" | **handshape + location differ** |
| MUTTER | 329#3 | yes, C | Index finger at the cheek, small downward movement | "Flache Hand an der Kinnseite" | **handshape differs** (flat hand vs index) |
| VATER | 79#1 | yes, C | Flat hand forehead → chin | "Offene Hand an der Stirn … zum Kinn" | consistent |
| SCHWESTER | 164#1 | yes, C | Two index fingers touching at the chest | "Flache Hand am Kinn … vom Kinn abwärts" | **wrong sign** — this is not the cited form |
| OMA | 264#1 | yes, C | Hand at the side/back of the head | "Offene Hand an der Stirn" | **location differs** (forehead vs side/back) |
| OPA | 98#1 | yes, C | C-hand at nose/upper lip, moving away/down | "Flache Hand vor der Brust … Brust → Kinn → Stirn" | **wrong movement** (upward vs away/down) |

The pattern is that the shipped strings read like generic family-sign descriptions rather than the
cited entries. They should be re-derived from the entry the project actually cites before the next
release; SCHWESTER, OPA, OMA and DANKE cannot be called "checked against DW-DGS" as they stand.

---

## 6. Licence and rights

DW-DGS and MEINE DGS are the same rights holder (Universität Hamburg / IDGS) but different terms.
What the pages actually say, and what follows for this project:

| Source | Rights holder | Reuse | What we may do | What we may **not** do |
| --- | --- | --- | --- | --- |
| **DW-DGS dictionary** (`korpusdict/`), DOI `10.25592/dgs.dwdgs` | Universität Hamburg, IDGS / DGS-Korpus | Intro *Lizenzen*: linking and citing permitted ("auf die Gefahr hin, dass sich die Inhalte ändern"); **downloading content, especially videos, only for private and teaching purposes**; no per-entry DOIs, URLs may change without notice | Link to `bags/bagX.html#readingN`; cite the dictionary with the project's own citation (Langer et al.); use entry IDs as pointers; state facts learned from it in our own words | Copy entry text, sense lists, mouthing strings as content, poster frames, micons or videos into the app or repo; present dictionary prose as app copy |
| **MEINE DGS corpus site** | Universität Hamburg, IDGS | Licence page: private and non-commercial use of the site; **right to download videos/images for integration elsewhere is limited to teaching purposes**; stable link pattern `meine-dgs.de/details/<ID>.html` for **videos** | Link to video pages; cite the corpus (Konrad et al., DOI `10.25592/dgs.corpus-3.0`) | Bundle corpus video or frames in an MIT app; assume `details/<ID>` addresses a dictionary entry (it does not) |
| **DGS-Korpus project notes** (AP03 annotation conventions, AP06 data statement) | Universität Hamburg, IDGS | Published PDFs, no explicit reuse licence | Cite; quote a sentence with attribution for a factual claim | Reuse figures or long passages |
| **HamNoSys 4 documentation** (Hanke 2018 PDF; HamNoSys4TeX package) | Universität Hamburg, IDGS | Notation system published for use; the LaTeX package is on CTAN/GitHub | Use HamNoSys symbol names/strings as notation; cite Hanke (2004/2018) | Copy the documentation's charts or figures into the app |
| **MDPI, *Numeral incorporation … DGS*** (2023) | authors / MDPI | Licence not verifiable: publisher page returned HTTP 403 to my fetch; do not assume CC BY | Cite as a reading reference for numeral incorporation | Rely on it for reuse until the licence is checked |
| **ICL 2024, *Is 4 the same as 4?*** | authors | No licence statement found | Cite as evidence that 4/9 handshapes differ by context | Reuse figures/text |
| **Benjamins chapter, *Exploring regional variation in the DGS Corpus*** (2023) | John Benjamins | Proprietary | Cite | Reuse |
| **SignDict** (only if a second form is ever needed) | per video | Per-video CC, some NC | Only BY/BY-SA items, with author + licence + link, re-hosted | NC items in an MIT bundle |

**The rule that follows, stated precisely.**

- An **entry ID and a link** are facts; they may be stored and shipped in an attribution list.
- A **form description written by us**, derived from HamNoSys symbols and/or a poster frame, is
  original prose and is ours to license — provided it is not a translation of the dictionary's
  *Erklärung* or a copy of its sense list.
- **Mundbild strings** (single words like `wasser`, `oma`) are lexical data, not creative text; a
  one-word mouthing used as a teaching cue is de minimis, but a table of them copied wholesale
  starts to look like extracting the entry. Keep at most the mouthing of signs we actually ship,
  and treat it as a cited fact.
- **No dictionary image, poster, micon or video may be embedded**, including in the repo's
  snapshots or test fixtures. The MIT licence covers code and original art only; borrowing NC or
  teaching-only material would make the combined distribution non-commercial and contradict what
  MIT promises downstream.
- **The app must not read like a dictionary.** Its translations are its own; its form prose is its
  own; the dictionary appears only as a "checked against" pointer and a short citation.

---

## 7. Verified today vs needs a Deaf signer

"Verified" here means **source-verified**: a real entry exists, its status (curated/preliminary) is
known, and its form is recorded in the dictionary's own notation. It does **not** mean
content-verified. Under the repo rule, content verification is zero signs until a Deaf signer has
reviewed them.

**Source-verified now (54 curated entries in the 62-item table, plus KRANK outside it).** These can
go to illustration with a pointer:
HALLO, BITTE, DANKE, ENTSCHULDIGUNG, GUT, NAME, KENNEN, MUTTER, VATER, SCHWESTER, BRUDER, FAMILIE,
FREUND, MANN, FRAU, KIND, WASSER, MILCH, KAFFEE, TEE, BROT, APFEL, ESSEN, HUNGER, MEHR, EINS–NEUN,
ZEHN, ZEIT, JETZT, HEUTE, FRÜH, ABEND, WOCHE, MONAT, JAHR, HELFEN, WOLLEN, BRAUCHEN, MÖGEN,
VERSTEHEN, WISSEN, GEHEN, TOILETTE, MÜDE, OMA, OPA — and KRANK (`441#1`) as an addition outside the
table.

Of the **51 still to illustrate**, 43 have curated entries and 8 do not (7 preliminary, plus TRINKEN
dropped). That is the list that can be drawn today on the strength of a source; the 43 are not
"verified" in the repo's sense until a Deaf signer has checked the produced frames.

**Source-verified only as preliminary (7).** Usable as a pointer to an attested form, not as an
authoritative meaning: **TSCHÜSS, JA, NEIN, BABY, MORGEN, GESTERN, KOMMEN**. For these the signer
should confirm the form *and* the sense; if the project wants only curated sources in a release,
they wait.

**Needs signer decision before drawing (not just review):**

1. The three shared-form pairs in §4.1 (HALLO/DANKE, SCHWESTER/BRUDER, JETZT/HEUTE).
2. The regional hotspots where the app must pick one form and write a note: WASSER, BROT, MUTTER,
   VATER, FRAU, MANN, OMA, OPA, FAMILIE, MÜDE (Berlin), MILCH (form 1.4, NRW).
3. The sense splits: ZEIT, GUT, MEHR, VERSTEHEN, NAME (noun vs question form).
4. FRÜH: the table's "early/morning" item is two signs (`5#1` already/early, `1484#2` early morning)
   plus a homograph MORGEN (`319#1`/`1103#1` morning vs `1647#2` tomorrow, preliminary). Recommend
   replacing FRÜH in the list with MORGEN (Tageszeit) and keeping "früh" out of v1, or defining it
   as "early morning" and glossing it `FRÜH-MORGENS`.
5. The seven shipped drawings flagged in §5.

**Highest risk if shipped unreviewed:** SCHWESTER (wrong sign), OPA (wrong movement), OMA (wrong
location), DANKE (form not in the cited entry), and numerals 1–5 if the app draws the German
hearing gesture (index finger for 1) instead of the DGS thumb.

---

## 8. What I could not verify

- **No video was watched.** Form statements come from the dictionary's HamNoSys coding; sixteen
  were cross-checked against a single poster frame (HALLO, DANKE, BITTE, JA, NEIN, HUNGER, MUTTER,
  VATER, SCHWESTER, OMA, OPA, and numerals 1, 2, 5, 6, 10). Movement paths, holds, repetition and
  non-manual behaviour beyond the printed Mundbild are unverified.
- **Non-manual markers beyond mouthing are not in DW-DGS.** No brow, head, gaze or torso annotation
  is published per entry; I did not infer any. Do not fill these in from memory.
- **The 164 entry's internal structure is unclear.** SCHWESTER and BRUDER share a HamNoSys string in
  the index; whether the two senses are distinguished by mouthing alone, by an unlisted movement
  difference, or by variant 164.1 vs 164.2, I could not determine from the page. This needs video.
- **Numeral handshape variant details.** The intro says 1 and 2 have form variants but describes
  neither; the entry page lists `2001.1/.2/.3` without prose. Which variant is the thumb, which the
  index finger, and whether the choice is regional or free, is unresolved.
- **MDPI licence** could not be checked (HTTP 403); treat that paper as citation-only.
- **Regional counts are raw person counts, not normalised rates**, and the corpus oversamples some
  regions by design. My "most attestations from X" statements report what the map data shows; they
  are not claims about prevalence among signers.
- **Some clusters aggregate senses.** A map labelled `12#1,2,3,4` covers four senses at once; the
  dictionary says map granularity is coarser than its sense divisions. Variant notes derived from
  those maps inherit that coarseness.
- **The "54 remaining" in the issue is stale**: nine of the 60 now ship, so 51 remain. Five of the
  nine (MUTTER, VATER, SCHWESTER, OMA, OPA) are still flagged `draft` in `src/content.rs`.
- **I did not check whether the app's German translations are the best rendering** of each sense —
  that is editorial and belongs to the signer/teacher review.

---

## 9. Sources

All accessed **2026-11-16**.

**Dictionary and corpus (primary)**

- DW-DGS German index: <https://www.sign-lang.uni-hamburg.de/korpusdict/overview/index-de.html>
- DW-DGS entry pages, pattern `https://www.sign-lang.uni-hamburg.de/korpusdict/bags/bag<ENTRY>.html`
  (200 pages fetched, HTTP 200)
- DW-DGS Intro, incl. *Beleglage*, *Regional*, *Verbreitungskarten*, *Ausführungsvarianten*,
  *Das Zahlensystem der DGS*, *Lizenzen*: <https://www.sign-lang.uni-hamburg.de/korpusdict/overview/intro.html>
- DW-DGS maps index: <https://www.sign-lang.uni-hamburg.de/korpusdict/overview/index-appendix.html>
- Regional cluster tables (entry × region person counts): pattern
  `https://www.sign-lang.uni-hamburg.de/korpusdict/clusters/cluster_table<N>.html`
  (used N = 1, 66, 74, 77, 99, 100, 101, 111, 112)
- MEINE DGS licence: <https://www.sign-lang.uni-hamburg.de/meinedgs/release2/overview/license_de.html>
- MEINE DGS landing page: <https://www.sign-lang.uni-hamburg.de/meinedgs/landing/meinedgs.html>
- DGS-Korpus Data Statement AP06 (13 regions and their codes, Figure 1):
  <https://www.sign-lang.uni-hamburg.de/dgs-korpus/arbeitspapiere/DGS-Korpus_AP06-2020-01v03_en.pdf>
- DGS-Korpus annotation conventions AP03, §*Zahlgebärden* (`$NUM`, handshape variants `d`/`f`/`w`,
  "große Variation"):
  <https://www.sign-lang.uni-hamburg.de/dgs-korpus/arbeitspapiere/DGS-Korpus_AP03-2018-01v04.1_de.pdf>
- DW-DGS citation (from the Intro): Langer, G., Müller, A., Wähl, S., Otte, F., Sepke, L., Hanke, T.
  *Digitales Wörterbuch der Deutschen Gebärdensprache …* Universität Hamburg,
  <https://doi.org/10.25592/dgs.dwdgs>

**Notation**

- HamNoSys 4 documentation (Hanke): <https://www.sign-lang.uni-hamburg.de/dgs-korpus/files/inhalt_pdf/HamNoSys_2018.pdf>
- HamNoSys overview page: <https://www.sign-lang.uni-hamburg.de/dgs-korpus/hamnosys-97.html>
- HamNoSys 4 for LaTeX (symbol-name list used by the dictionary's notation):
  <https://github.com/DGS-Korpus/HamNoSys4TeX>

**Numeral variation (secondary, citation-only)**

- *Numeral Incorporation as Grammaticalization? A Corpus Study on German Sign Language (DGS)*,
  Languages 8(2):153, 2023: <https://www.mdpi.com/2226-471X/8/2/153>
- *Is 4 the same as 4? Number signs and finger gestures in bimodal-bilingual settings*, ICL 2024:
  <https://ciplnet.com/archive/2024/S07%20Multimodal%20language,%20grammar%20and%20diversity/ICL_Paper_368.pdf>
- *Exploring regional variation in the DGS Corpus*, Benjamins 2023:
  <https://www.benjamins.com/catalog/scl.108.07han>
- *Variation lexikalischer Einheiten in der DGS* (poster):
  <https://www.sign-lang.uni-hamburg.de/pub/TISLR_poster_mixedmethods_21k_korr_DEUTSCH.pdf>

**Prior project research**

- `research/02-reference-vocabulary.md` §5–§9 (licensing, 60-sign table, uncertainties)
- `research/14-3d-and-content-sources.md` §3 (licence table; DW-DGS "cite" only)

---

## Appendix A — HamNoSys strings as published in the DW-DGS index

These are the dictionary's own notation strings, copied as data (not as content) so a reviewer can
check my English decoding character by character. Symbol names follow the HamNoSys4TeX vocabulary.

| Gloss | Entry | HamNoSys |
| --- | --- | --- |
| HALLO | 1349#4 | `hamflathand,hambetween,hamflathand,hamfingerstraightmod,hamextfingeruo,hampalmul,hamshoulders,hamlrat,hammoveo,hamsmallmod,hamrepeatfromstart` |
| TSCHÜSS | 201#3 | `hamfinger2345,hamthumboutmod,hamextfingeru,hampalmd,hamshoulders,hamlrat,hamswinging` |
| BITTE | 703#1 | `hamflathand,hamextfingeru,hampalmul,hamcheek,hamlrat,hamtouch,hammoved,hamsmallmod` |
| DANKE | 1349#1 | `hamflathand,hambetween,hamflathand,hamfingerstraightmod,hamextfingeruo,hampalmul,hamshoulders,hamlrat,hammoveo,hamsmallmod,hamrepeatfromstart` |
| ENTSCHULDIGUNG | 34#1 | `hamparbegin,hamflathand,hamextfingerol,hampalmd,hamplus,hamflathand,hamextfingeror,hampalmd,hamparend,hamhandback,hamtouch,hamcircleu,hamsmallmod,hamrepeatfromstart` |
| JA | 1284#1 | `hamfinger2,hamthumboutmod,hampinky,hamextfingeruo,hampalmdl,hamparbegin,hammovedo,hamreplace,hamextfingero,hampalmul,hamparend` |
| NEIN | 1311#2 | `hamflathand,hamextfingeruo,hamextfingerol,hampalmdr,hamparbegin,hammover,hamreplace,hamextfingeruo,hamextfingeror,hampalmdl,hamparend` |
| GUT | 998#1 | `hampinch12open,hamextfingeru,hampalmdl,hammovedo,hamsmallmod` |
| NAME | 155#2 | `hamfinger23,hamextfingerul,hampalmd,hamcheek,hamlrat,hamclose,hamreplace,hamfinger23,hamfingerstraightmod,hamseqbegin,hambrushing,hamcheek,hamlrat,hamtouch,hamseqend,hamrepeatfromstart` |
| KENNEN | 678#1 | `hamflathand,hamextfingerul,hampalmdl,hamforehead,hamlrbeside,hamclose,hammoveil,hamtouch,hamrepeatfromstart` |
| MUTTER | 329#3 | `hamfinger2,hamextfingeru,hampalmdl,hamcheek,hamlrat,hamtouch,hammoved,hamrepeatfromstart` |
| VATER | 79#1 | `hamflathand,hambetween,hamflathand,hamfingerstraightmod,hamextfingerul,hampalmd,hamforehead,hamtouch,hamparbegin,hammoved,hamarcu,hamreplace,hamextfingerl,hamparend,hamchin,hamtouch` |
| SCHWESTER | 164#1 | `hamsymmlr,hamfinger2,hamextfingero,hampalmd,hammovel,hamtouch,hamrepeatfromstart` |
| BRUDER | 164#2 | `hamsymmlr,hamfinger2,hamextfingero,hampalmd,hammovel,hamtouch,hamrepeatfromstart` |
| FAMILIE | 30#1 | `hamsymmlr,hamfingerstraightmod,hamlargemod,hampinchall,hamfingerstraightmod,hamextfingerol,hamparbegin,hampalmd,hamplus,hampalmu,hamparend,hampalm,hamclose,hamcircleu` |
| BABY | 1256#1 | `hamsymmpar,hamflathand,hamparbegin,hamextfingerl,hampalmu,hamplus,hamextfingerr,hampalmu,hamparend,hamwristback,hampalm,hamtouch,hamseqbegin,hammover,hamsmallmod,hammovel,hamsmallmod,hamseqend,hamrepeatfromstart` |
| FREUND | 718#2 | `hamsymmlr,hamfinger2,hamfingerhookmod,hamextfingerol,hampalml,hammovel,hamtouch,hamrepeatfromstart` |
| MANN | 95#1 | `hamceeall,hamfingerstraightmod,hamthumbopenmod,hamextfingerul,hampalmdl,hamforehead,hamlrat,hamtouch,hamparbegin,hammoveor,hamreplace,hampinchall,hamfingerstraightmod,hamparend` |
| FRAU | 127#1 | `hamflathand,hambetween,hamflathand,hamfingerbendmod,hamextfingerul,hampalmd,hamshoulders,hamlrat,hambetween,hamchest,hamlrat,hamseqbegin,hamtouch,hamthumbside,hamseqend,hamparbegin,hammoved,hamarcu,hamreplace,hamextfingerl,hambetween,hamextfingerdl,hampalmu,hamparend,hamchest,hamlrat,hambetween,hamstomach,hamlrat,hamseqbegin,hamtouch,hampinkyside,hamseqend` |
| KIND | 810#1 | `hamflathand,hambetween,hamflathand,hamfingerstraightmod,hamextfingero,hambetween,hamextfingerol,hampalmd,hammoved,hamsmallmod` |
| WASSER | 12#1 | `hamflathand,hamfingerstraightmod,hamextfingeru,hampalml,hamchin,hamclose,hammovei,hamtouch,hamrepeatfromstart` |
| MILCH | 1#1 | `hamsymmlr,hamfingerstraightmod,hamlargemod,hamfist,hamextfingerol,hampalml,hamseqbegin,hammoved,hamsmallmod,hammoveu,hamsmallmod,hamseqend,hamrepeatfromstart` |
| KAFFEE | 711#1 | `hamparbegin,hamfist,hamextfingerol,hampalml,hamplus,hamfist,hamextfingeror,hampalmr,hamparend,hamthumbside,hamtouch,hamcircleu,hamsmallmod,hamrepeatfromstart` |
| TEE | 222#1 | `hamparbegin,hampinch12open,hamextfingerol,hampalmd,hamplus,hamceeall,hamextfingeror,hampalmr,hamparend,hamthumb,hambetween,hamindexfinger,hamclose,hammoved,hamsmallmod,hamrepeatfromstart` |
| BROT | 232#3 | `hamflathand,hamparbegin,hamextfingerdo,hampalmd,hamplus,hamextfingeror,hampalmu,hamparend,hammiddlefinger,hamfingerpad,hamtouch,hamparbegin,hammoveil,hamsmallmod,hamreplace,hamflathand,hamfingerstraightmod,hamextfingerdl,hampalml,hamparend,hamthumbball,hamclose,hamrepeatreverse,hamrepeatcontinue` |
| APFEL | 707#2 | `hamfinger2345,hamfingerbendmod,hamextfingerl,hampalml,hamchin,hamclose,hamreplace,hamextfingerul,hampalmul` |
| ESSEN | 80#1 | `hamfinger2,hamfingerhookmod,hamextfingerul,hampalml,hamlips,hammovei,hamsmallmod,hamclose,hamrepeatfromstart` |
| HUNGER | 93#3 | `hampinch12open,hamextfingerul,hampalml,hamneck,hamtouch,hammovedo` |
| MEHR | 633#1 | `hamflathand,hambetween,hamfinger2345,hamthumboutmod,hamextfingerol,hampalmdl,hamparbegin,hammoveu,hamsmallmod,hamreplace,hamextfingeruo,hampalmd,hamparend` |
| EINS | 2001#1 | `hamfist,hamthumboutmod,hamextfingerol,hampalml,hammoveo,hamsmallmod` |
| ZWEI | 2002#1 | `hamfinger2,hamthumboutmod,hamextfingerul,hampalml,hammoveo,hamsmallmod` |
| DREI | 2003#1 | `hamfinger23spread,hamthumboutmod,hamextfingerul,hampalml,hammoveo,hamsmallmod` |
| VIER | 2004#1 | `hamfinger2345,hamthumbacrossmod,hamextfingerul,hampalml,hammoveo,hamsmallmod` |
| FÜNF | 2005#1 | `hamfinger2345,hamthumboutmod,hamextfingerul,hampalml,hammoveo,hamsmallmod` |
| SECHS | 2006#1 | `hamsymmlr,hamparbegin,hamfist,hamthumboutmod,hamextfingerl,hampalml,hamplus,hamfinger2345,hamthumboutmod,hamextfingerur,hampalmr,hamparend,hammoveo,hamsmallmod` |
| SIEBEN | 2007#1 | `hamsymmlr,hamparbegin,hamfinger2,hamthumboutmod,hamextfingerul,hampalml,hamplus,hamfinger2345,hamthumboutmod,hamextfingerur,hampalmr,hamparend,hammoveo,hamsmallmod` |
| ACHT | 2008#1 | `hamsymmlr,hamparbegin,hamfinger23spread,hamthumboutmod,hamplus,hamfinger2345,hamthumboutmod,hamparend,hamextfingerul,hampalml,hammoveo,hamsmallmod` |
| NEUN | 2009#1 | `hamsymmlr,hamparbegin,hamfinger2345,hamthumbacrossmod,hamplus,hamfinger2345,hamthumboutmod,hamparend,hamextfingerul,hampalml,hammoveo,hamsmallmod` |
| ZEHN | 2010#1 | `hamsymmlr,hamfinger2345,hamthumboutmod,hamextfingerul,hampalml,hammoveo,hamsmallmod` |
| ZEIT | 354#2 | `hamparbegin,hamfinger2,hambetween,hamfinger2,hamfingerbendmod,hamextfingerol,hampalmd,hamplus,hamnondominant,hametc,hamextfingeror,hampalmd,hamparend,hamparbegin,hamwristback,hamhandback,hamplus,hamindexfinger,hamfingerpad,hamparend,hamclose,hammoved,hamsmallmod,hamtouch,hamrepeatfromstart` |
| JETZT | 892#1 | `hamsymmlr,hamfinger2,hamthumboutmod,hampinky,hamextfingeruo,hampalmu,hambetween,hampalmul,hammoved,hamsmallmod` |
| HEUTE | 892#2 | `hamsymmlr,hamfinger2,hamthumboutmod,hampinky,hamextfingeruo,hampalmu,hambetween,hampalmul,hammoved,hamsmallmod` |
| MORGEN | 1647#2 | `hamfinger2,hambetween,hamfinger2,hamfingerbendmod,hamextfingerui,hampalmd,hamcheek,hamlrat,hamtouch,hamparbegin,hammoveo,hamarcu,hamsmallmod,hamreplace,hamfinger2,hamextfingeruo,hampalmu,hamparend` |
| GESTERN | 1364#2 | `hamfinger2,hamfingerbendmod,hamextfingeru,hampalmu,hamshouldertop,hamlrat,hamclose,hamparbegin,hammovedi,hamsmallmod,hamreplace,hamextfingerui,hampalmd,hamparend,hamtouch,hamrepeatfromstart` |
| FRÜH | 1484#2 | `hamsymmlr,hamfingerstraightmod,hamlargemod,hamfist,hamthumboutmod,hamextfingerol,hampalmd,hamcirclel,hamrepeatfromstart` |
| ABEND | 19#1 | `hamsymmlr,hamfinger2345,hamthumbopenmod,hambetween,hamfinger2345,hamfingerbendmod,hamthumbopenmod,hamextfingerul,hampalmd,hameyes,hamlrbeside,hamclose,hamparbegin,hammovedl,hamreplace,hamfist,hamthumbacrossmod,hamparend,hamthumbside,hamtouch` |
| WOCHE | 151#1 | `hamfinger2,hamextfingeruo,hamextfingerol,hampalmdl,hamparbegin,hammover,hamreplace,hamextfingeruo,hamextfingeror,hamparend` |
| MONAT | 502#1 | `hamfinger2,hamextfingeruo,hampalmd,hamparbegin,hammoved,hamreplace,hamextfingero,hamparend` |
| JAHR | 750#1 | `hamfinger2,hamextfingeru,hampalmu,hamshoulders,hamlrat,hamparbegin,hammovedl,hamarcu,hamreplace,hamextfingerl,hampalml,hamparend` |
| HELFEN | 630#1 | `hamsymmpar,hamparbegin,hamfist,hamextfingeru,hampalmdl,hamplus,hamflathand,hamextfingerr,hampalmd,hamparend,hampalm,hamtouch,hammoveu,hamsmallmod` |
| WOLLEN | 1812#4 | `hamflathand,hambetween,hamfinger2345,hamextfingerul,hampalml,hamchest,hammovei,hamsmallmod,hamtouch` |
| BRAUCHEN | 85#2 | `hampinch12open,hamextfingeruo,hampalmul,hamchest,hamlrat,hammovedl` |
| MÖGEN | 824#2 | `hamfinger2345,hamextfingerul,hampalml,hamshoulders,hamtouch,hammoved` |
| VERSTEHEN | 173#1 | `hamfinger2345,hamthumbopenmod,hambetween,hamfinger2345,hamfingerbendmod,hamthumbopenmod,hamextfingerul,hampalmd,hamforehead,hamlrat,hamclose,hamparbegin,hammovedl,hamreplace,hamfist,hamthumbacrossmod,hamparend` |
| WISSEN | 1121#1 | `hamfinger2,hamextfingerui,hamextfingeril,hampalmdr,hamforehead,hamlrbeside,hamtouch,hammoveuo,hambetween,hammoveor` |
| GEHEN | 1010#1 | `hamfinger23spread,hambetween,hamfinger23spread,hamfingerbendmod,hamextfingero,hampalmd,hamparbegin,hammoveo,hamfingerplay,hamparend` |
| KOMMEN | 1399#1 | `hamfinger2,hamfingerstraightmod,hamthumbacrossmod,hamextfingeruo,hamextfingeror,hampalmu,hamshoulders,hamlrat,hammoveil` |
| TOILETTE | 189#2 | `hamfinger2,hamfingerhookmod,hamextfingerl,hampalmdl,hameyes,hamlrbeside,hambetween,hamcheek,hamlrat,hamclose,hamparbegin,hamcirclel,hamsmallmod,hamstircw,hamparend,hamrepeatfromstart` |
| MÜDE | 450#6 | `hamflathand,hamfingerstraightmod,hamextfingerul,hampalmul,hamshoulders,hamlrat,hamtouch,hammoved` |
| OMA | 264#1 | `hamfinger2345,hamfingerbendmod,hamthumboutmod,hamextfingeru,hampalmdl,hamhead,hamlrat,hambehind,hamtouch` |
| OPA | 98#1 | `hamcee12,hamfingerstraightmod,hamextfingerul,hampalmd,hamnostrils,hambetween,hamlips,hamlrat,hamtouch,hamparbegin,hammoveur,hamarcd,hamreplace,hampinch12,hamfingerstraightmod,hamextfingeruo,hamextfingerol,hampalml,hamparend` |
| KRANK | 441#1 | `hamfinger2345,hamfingerbendmod,hamextfingerul,hampalml,hamchest,hamclose,hammovei,hamtouch,hamrepeatfromstart` |

## Appendix B — Entry IDs at a glance

```
HALLO 1349#4        TSCHÜSS 201#3      BITTE 703#1        DANKE 1349#1
ENTSCHULDIGUNG 34#1 JA 1284#1          NEIN 1311#2        GUT 998#1
NAME 155#2          KENNEN 678#1       MUTTER 329#3       VATER 79#1
SCHWESTER 164#1     BRUDER 164#2       FAMILIE 30#1       BABY 1256#1
FREUND 718#2        MANN 95#1          FRAU 127#1         KIND 810#1
WASSER 12#1         MILCH 1#1          KAFFEE 711#1       TEE 222#1
BROT 232#3          APFEL 707#2        ESSEN 80#1         HUNGER 93#3
MEHR 633#1          EINS 2001#1        ZWEI 2002#1        DREI 2003#1
VIER 2004#1         FÜNF 2005#1        SECHS 2006#1       SIEBEN 2007#1
ACHT 2008#1         NEUN 2009#1        ZEHN 2010#1        ZEIT 354#2
JETZT 892#1         HEUTE 892#2        MORGEN 1647#2      GESTERN 1364#2
FRÜH 1484#2         ABEND 19#1         WOCHE 151#1        MONAT 502#1
JAHR 750#1          HELFEN 630#1       WOLLEN 1812#4      BRAUCHEN 85#2
MÖGEN 824#2         VERSTEHEN 173#1    WISSEN 1121#1      GEHEN 1010#1
KOMMEN 1399#1       TOILETTE 189#2     MÜDE 450#6         OMA 264#1
OPA 98#1            KRANK 441#1
```
