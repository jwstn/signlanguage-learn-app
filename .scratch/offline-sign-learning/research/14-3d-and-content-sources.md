# 3D sign rendering and external sign-language sources

Research ticket: `issues/14-3d-and-sources.md`. Access date for every URL: **2026-11-10**.
Scope: whether a 3D view is worth building for an offline MIT app that draws original line art, and
which external sign-language sources may legally enter the bundle. `research/11-still-frame-pedagogy.md`
covers whether stills teach well; this covers how they are made and what may be reused.

Licence statements below are paraphrased from the rights holder's own page. Anything marked
**Inference** is my judgement, not a licensed fact. §5 lists what I could not verify.

---

## 0. Summary

1. **Rune cannot draw 3D, and offers no supported way to add it.** The pinned revision has no camera,
   projection or depth API; `Shape` is a list of 2D points (`crates/rune/src/shape.rs:62-121`). It renders
   through `wgpu` ~30 internally (`crates/rune/Cargo.toml:70`) but never hands an app the live device.
2. **Pre-rendered 3D is the only low-risk 3D route, and the assets are the easy part.** A CC0 body with a
   hand exists (Blender), and MakeHuman's meshes *and exports* are CC0. What is missing is a rig whose
   hands can hold a sign-language handshape — that, not rendering, is the cost.
3. **The best 3D motion data is licensed in a way that forbids this app.** SignAvatars, SMPL-X, MANO and
   most sign-language-production work sit on Max Planck non-commercial research licences that also forbid
   redistribution and commercial artefacts.
4. **Pose estimation is the clean authoring route, if you film the source yourself.** MediaPipe and
   RTMPose/MMPose are Apache-2.0; OpenPose is not. Output inherits the *video's* licence, not the
   estimator's.
5. **Almost every dictionary and corpus is citation-only or forbidden.** Exceptions are narrow:
   SignWriting symbols (OFL), Global Signbank's NGT dataset (CC BY 4.0), public-domain 1918 plates on
   Wikimedia Commons, and per-video CC items in SignDict.
6. **Recommendation:** stay 2D for v1; if 3D, pre-render 3–4 frames from a rig you own and animate, and
   keep every corpus citation-only (§3).

---

## 1. What Rune supports today

Verified against the pinned checkout `b73010b85b451ad687a7189d347dd8875fb91e24` (`Cargo.toml:14-15`):

| Question | Answer | Source |
|---|---|---|
| 3D scene, camera, depth? | None. `Shape` takes `[f32; 2]` points and a 2D `Path`; `view_box` is 2D. | `crates/rune/src/shape.rs:49-126`, `:243-320` |
| Renderer model | Instanced 2D primitives (SDF quads), glyph atlas, image quads; "3D perspective" appears only as a text/icon transform. | `research/04-language-gpu-renderer.md` |
| Backend | `wgpu` ~30.0.1, Metal fast path; `Gpu { device, queue }` exists. | `Cargo.toml:70`, `render.rs:391-396` |
| App access to that device | No public accessor; `native_surface::Source` (where a texture would enter) is `pub(crate)`. | `native_surface/mod.rs:62-71` |
| Custom image path that exists | `SurfaceRenderer::new(&wgpu::Device, wgpu::TextureFormat)`, fed by `ByteFrame` (CPU), macOS `IOSurface`, or Windows shared texture; 8-bit BGRA/NV12, no depth. | `native_surface/pipeline.rs:85-90`, `examples/video-tiles` |
| Images | `ImageCache` decodes PNG/JPEG/GIF/WebP/**APNG**; `include_bytes!` embedding works. | `research/01-rune-capabilities.md` |

**Inference.** Pre-rendered frames cost nothing: same `ImageCache` path the app already uses. A projected
skeleton is buildable today — projection is CPU arithmetic before points reach `Shape`.

---

## 2. Three ways to get 3D

### 2.1 Pre-rendered 3D

| Asset | Licence | Commercial / bundling | Attribution |
|---|---|---|---|
| Blender Studio *Rain* / *Snow* rigs | **CC-BY** | Yes | Required: "Rain Rig (CC) Blender Foundation \| studio.blender.org" |
| Blender *Human Base Meshes* v1.4.1 (has `Base Mesh - Hand`) | **CC0** | Yes | None |
| MakeHuman meshes, targets, **exports** | Assets **CC0**, code AGPL; project claims no rights over exports | Yes | None |
| Poly Haven | **CC0** | Yes, expressly including products you sell | Optional |
| Kenney | **CC0** | Yes | Optional |
| Quaternius | **Contested**: FAQ/pack pages say CC0, licence page says QAL v1.0 | Likely yes, no asset resale | Not required |
| Sketchfab free | Per model: CC0, CC-BY, or CC-BY-NC/ND | Only CC0/BY | Per model |

Sources: studio.blender.org/characters/rain/v3/; blender.org/download/demo-files; MakeHuman `LICENSE.md`
§C–D; polyhaven.com/license; kenney.nl support; quaternius.com licence page; Sketchfab download terms.

**Inference — is rigging hands feasible for one developer?** The body is not the obstacle; five
independently posed fingers, wrist orientation, contact point and face are. The free rigs are
animation-practice rigs: Rain and Snow advertise IK/FK, spine and "layered face controls", not
finger-level handshape authoring. MakeHuman ships a humanoid rig, but I did not verify its hand controls
reach sign handshapes. Honest estimate for one developer new to character rigging: **4–8 weeks** to a
body-and-hand rig that reliably holds the ~30 fingerspelling handshapes, then **2–4 hours per sign** to
pose, check and render — so 60 signs is another 6–12 weeks, plus Deaf-signer review of every pose.

Return is also narrower than it looks. What 3D adds is *orientation* and *continuity of a path*; it does
not add the timing and co-articulation that `11-still-frame-pedagogy.md` identifies as what stills lose,
and a convincing render that is wrong is worse than a schematic drawing that is wrong.

### 2.2 Runtime 3D as a projected skeleton

Store keyframes as 3D joints, project with a fixed camera on the CPU, draw bones with `Shape::line` /
`stroke`, sort by depth. Data is hand-authored or derived from §2.5. The visual is a stick figure: wrist
path, elbow, shoulder, and handshape only as a five-line fan. **Inference:** useful as an authoring and
consistency-check view for the existing 2D art; weak for learners, and a plausible way to spend weeks
producing something less legible than the current drawings.

### 2.3 Embedding wgpu

Rune already depends on `wgpu` 30, and `SurfaceRenderer` accepts a `wgpu::Device` and texture format, so
an app that created its own device could render 3D into a BGRA texture and submit frames through the
`native_surface` path. Three caveats: `ByteFrame` upload is CPU-side (readback per frame), the target is
8-bit with no depth, and every use is against undocumented internals on a moving `dev` branch.
**Inference:** justified only if the app later needs a general 3D engine; for sign illustrations it is
strictly more work than pre-rendering.

### 2.4 Avatar and animation datasets

| Dataset | Contents | Licence (rights holder) | Bundling |
|---|---|---|---|
| **SignAvatars** | 70k clips, 8.34M frames, SMPL-X + MANO, HamNoSys/word/text prompts | **CC BY-NC-SA**, request form, non-commercial research | No |
| **SMPL-X** | Body/hand/face model + poses | Max Planck **non-commercial research**; no redistribution; commercial only via Meshcapade | No |
| **MANO** | Hand model | Max Planck **non-commercial**; no distribution; derivatives owned by licensor | No |
| **How2Sign** | 80 h ASL, 3 h 3D subset | **CC BY-NC 4.0** | No |
| **RWTH-PHOENIX-2014T** | DGS weather, gloss + German | **CC BY-NC-SA 4.0**, request form, "not intended for commercial usage" | No |
| **CSL-Daily** | Chinese SL, 2k glosses | USTC **research-only** agreement: no commercial, no redistribution | No |

Sources: signavatars.github.io, arXiv 2310.20436 §E.2; smpl-x.is.tue.mpg.de/modellicense.html;
mano.is.tue.mpg.de/license.html; how2sign.github.io; RWTH benchmark database page; USTC CSL-Daily
release-agreement PDF.

**The SMPL/MANO trap.** The SMPL-X licence grants use "for the sole purpose of performing non-commercial
scientific research, non-commercial education, or non-commercial artistic projects", forbids "incorporation
in a commercial product" and "production of other artifacts for commercial purposes", and forbids making
the model "available in any form to any third party". Whether a *rendered image* of a posed mesh is a
derivative is legally unsettled; the conservative reading is yes, and the text gives no comfort. A dataset
like SignAvatars does not launder this — its annotations *are* SMPL-X/MANO parameters, with an NC-SA layer
on top.

### 2.5 Pose estimation

| Tool | Licence | Commercial | Output |
|---|---|---|---|
| **MediaPipe** Pose/Hand/Holistic Landmarker | **Apache-2.0**; maintainers state models are commercial-use under it | Yes | 33 pose + 21×2 hand + 468 face; 3D world landmarks |
| **RTMPose / MMPose** | **Apache-2.0**; maintainer confirms commercial use | Yes (checkpoints unverified) | 17/26/133 keypoints incl. hands |
| **OpenPose** | CMU "**NONCOMMERCIAL RESEARCH USE ONLY**" | **No** | 135 keypoints; DGS Corpus ships OpenPose data under the corpus licence |

Sources: mediapipe LICENSE + maintainer answer in mediapipe issue #5242; developers.google.com/mediapipe/solutions/guide
(legacy Solutions support ended 2023-03-01; Holistic is now the *Holistic Landmarker* task); mmpose
LICENSE + issue #2393; openpose LICENSE.

**Output is not automatically yours.** Landmarks are a derivative of the video. Your own footage plus
MediaPipe gives usable data; MediaPipe over How2Sign gives CC BY-NC landmarks, and the field already
treats it that way (WLASL landmark sets ship under the source C-UDA, not the estimator's licence). The
honest pipeline is: **own footage → Apache-2.0 estimator → your keyframes**.

---

## 3. Licence table

Legend for the last two columns: **Y** = may be embedded/sold; **cite** = informative use only, never
shipped; **No** = terms exclude this use.

| Language | Source | What it offers | Licence (rights holder) | Bundle? | Attribution required |
|---|---|---|---|---|---|
| DGS | **SignDict** | Web dictionary + **GraphQL API** (`search(word)`, `currentVideo { videoUrl, license, copyright }`) | Per-video CC (some **NC**); code MPL-2.0 (Bodo Tasche) | Y — only BY/BY-SA items | Copyright + licence link + backlink; re-host, do not hotlink |
| DGS | **DW-DGS** (dw-dgs.de) | Corpus-based entries, videos, regional maps | "DW-DGS Licence", IDGS Universität Hamburg | cite | Cite Langer et al. 2024 |
| DGS | **DGS-Korpus** | 50 h video, ELAN/iLex/SRT, OpenPose, translations | "DGS Corpus License": download "only for linguistic research"; embedding "limited to teaching purposes" | No | Konrad et al. 2020, doi:10.25592/dgs.corpus-3.0 |
| DGS/ASL | **Spread the Sign** | 500k+ videos, 40+ languages | European Sign Language Centre: "only for personal use"; research/commercial needs a licence | No | n/a |
| ASL | **ASL-LEX 2.0** | 2,723 signs × 60+ properties, CSV | **Contested**: site says CC BY 4.0 "excluding sign reference videos"; GitHub says CC BY-NC 4.0 | cite until clarified; videos reserved | Both 2021/2017 papers |
| ASL | **ASL Signbank** | ID glosses, phonological coding, videos/images | **CC BY-NC-SA 4.0** (Hochgesang, Crasborn, Lillo-Martin); 5–10 % rule for for-profit print | No | Full citation + watermarked image |
| ASL | **WLASL** | 2,000 glosses, ~12k clips | **C-UDA-1.0**: "academic and computational use only. No commercial usage" | No | Citation |
| ASL | **How2Sign** | 80 h continuous ASL, glosses | **CC BY-NC 4.0** | No | Citation |
| ASL | **ASLU / Lifeprint** | Lessons, 12k clips, images | © William Vicars; images for personal/classroom use, credit if reposted; app reuse refused | No | "Copyright © Dr. Bill Vicars, Lifeprint.com" |
| ASL | **Gallaudet Dictionary** | 3,000+ illustrations | © Gallaudet University Press; permissions via gupress@ | No | n/a |
| ASL | **Long 1918 plates** | Historical line art | US public domain (Commons category: 47 files) | Y | None |
| BSL | **BSL SignBank** | ~2,500 signs, phonology, videos | UCL DCAL: "**non-commercial use only**"; no scraping or direct MP4 links | No | Fenlon et al. 2014 |
| BSL | **Auslan Signbank** | Dictionary, classifiers, fingerspelling | Monash University: non-commercial/not-for-profit use, credit + terms link | No | Credit + terms link |
| NGT | **Global Signbank NGT** | 6,862 public glosses, citation videos | **CC BY 4.0** for lexical items; example sentences **CC BY-NC-SA 4.0** | Y (glosses + citation videos) | "© Radboud University & University of Amsterdam, 2025" |
| Multi | **SignWriting** | ISWA 2010 symbols, fonts, FSW strings, SignPuddle API | Symbols/fonts **OFL 1.1** (Center for Sutton Movement Writing); site docs **CC BY-SA 3.0**; server MIT | Y (symbols), BY-SA for documents | "© 1974–2018 Center for Sutton Movement Writing, OFL 1.1" |
| Multi | **Wikimedia Commons** | 198 files in `Sign languages`, 280 in `American Sign Language`, 8 BSL | Per file: PD/CC0/CC BY/CC BY-SA, sometimes NC | Y per file | Per file page |
| Multi | **sign.mt** | Translation app, SDK, avatar pipeline | **CC BY-NC-SA 4.0** (paper, repo); now Rylo | No | Citation |

**APIs that return data.** Public: SignDict GraphQL; SignWriting Server (`/svg/{fsw}`,
`/puddle/{code}/search`); Wikimedia/Wikidata. Commercial: **Hand Talk for Devs** — JS/WebGL SDK only,
Libras + ASL, 1,000-character limit, sales contact, no public price. **Signapse** — public prices:
SignStream API $2.00/min (≤200 min), $1.75 (≤1,000), $1.50 (≤4,000); SignStudio $390/month (400 min/yr)
or $780/month (1,200 min/yr), 12-month minimum. **SignAll**, **KinTrans**: no public API or price found.
None is usable offline, and their output is licensed to the subscriber, not redistributable.

---

## 4. Recommendation

**Stay 2D for v1.** The app's own evidence review finds movement is the weakest channel; a 3D still does
not encode timing either, and it multiplies the review burden that `AGENTS.md` already imposes — "no sign
illustration ships without review by a Deaf signer" — because a wrong render looks authoritative. Spend
the effort where the pedagogy note points: explicit viewpoint and handedness, thumb/finger selection,
contact points, and arrows taught as notation.

**If 3D is pursued, pre-render it.** Concretely:

1. Author in Blender from **CC0** assets — Human Base Meshes (includes a hand) or MakeHuman. Keep the
   `.blend` in the repo so the art is provably the project's.
2. Rig body, five fingers and face yourself. Do not use SMPL-X/MANO, and do not derive from SignAvatars.
3. Render 3–4 key frames at 2× (440×470 for the current 220×235 canvas), flat two-tone shading, shipped
   as PNG or APNG through `ImageCache`; the reduced-motion hold-a-still rule still applies.
4. If a third-party rig is used, Rain/Snow are the only well-documented CC-BY option, with the fixed
   credit line `Rain Rig (CC) Blender Foundation | studio.blender.org`.

**For content, in order of preference:** own writing and filming with MediaPipe/RTMPose over your own
footage; CC0/PD assets (SignWriting OFL symbols, 1918 plates as reference); CC BY data with attribution
(NGT glosses); everything else citation-only in a `REFERENCES.md` that never enters the bundle.

**Do not embed NC material**, even though the app is free. An MIT repository bundling CC BY-NC content
makes the combined distribution non-commercial, contradicting what MIT promises downstream. The clean
position: MIT covers code and original art; borrowed content is permissive or absent.

---

## 5. Uncertainty

- **DW-DGS licence text not read.** The compendium names a "DW-DGS Licence"; I found no page stating
  reuse rights. Treated as citation-only.
- **ASL-LEX is contradictory**: download page CC BY 4.0 (excluding videos), GitHub CC BY-NC 4.0, 2021
  paper CC BY-NC-ND. No reconciling statement found.
- **SignPuddle entry content** has no stated licence, though the symbols are OFL and site docs CC BY-SA
  3.0. I would not bundle entries.
- **Auslan terms** were read on a staging host (`uat.auslan.org.au/terms-and-conditions`); the
  non-commercial grant and credit clause are clear, the full prohibition list was truncated.
- **Blender/MakeHuman hand articulation** was not inspected by download; §2.1 rests on published feature
  lists.
- **Quaternius** licence conflict is unresolved by the publisher; the zip's own licence file governs.
- **Signapse prices** are from its public pages and may be region-specific; "no public API" for SignAll
  and KinTrans means none documented, not none existing.
- **Rune's `SurfaceRenderer`** accepting an app-owned device is verified only at the constructor
  signature; I did not build a 3D pass to prove it.
