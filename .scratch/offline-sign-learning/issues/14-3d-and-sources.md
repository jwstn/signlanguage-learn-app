# 3D sign rendering and external sign-language sources

Type: research
Status: resolved
Blocked by: —

## Question

Two fact-finding jobs for the offline learner:

1. **3D view.** Is a 3D sign view worth it, and how would it be made? Compare (a) pre-rendering an
   original rig offline to image/APNG frames that Rune already draws, (b) a runtime skeleton drawn
   as 2D projections, and (c) embedding a real 3D renderer. For each: effort, what Rune supports
   today, and what a sign's handshape/orientation/movement gains. Identify free-to-use rigs, hand
   models and animation data, with exact licences and attribution duties.
2. **APIs and datasets.** Which sign-language APIs, dictionaries or corpora exist per language
   (DGS, ASL, BSL, others), what each returns, whether it may be bundled in an offline MIT app,
   and what attribution is required. Cover dictionary APIs, corpora, SignWriting/notation data and
   openly licensed video/illustration sets.

Hard rule: no unlicensed material may be copied. Every candidate gets its licence, the rights
holder, what reuse is allowed, and the attribution line it requires. "Free to view" is not
"free to reuse".

Deliverable: `.scratch/offline-sign-learning/research/14-3d-and-content-sources.md` with a
recommendation and a licence table.

## Answer

Full findings and licence table:
[research/14-3d-and-content-sources.md](../research/14-3d-and-content-sources.md).

- Rune cannot draw 3D (2D `Shape`, no camera/depth, no public GPU device), so a runtime 3D view
  means embedding wgpu against undocumented internals. The only low-risk 3D route is pre-rendering
  frames from an original rig; the cost is rigging hands (4–8 weeks, then 2–4 h/sign), not rendering.
- The good motion datasets are non-commercial and non-redistributable: SMPL-X/MANO, SignAvatars,
  How2Sign, PHOENIX-2014T, CSL-Daily. Rendered images of posed SMPL/MANO meshes are legally
  unsettled at best — do not build on them.
- Free assets: Blender Human Base Meshes and MakeHuman are CC0; Poly Haven/Kenney CC0; Blender
  Studio Rain/Snow are CC-BY with the credit line "Rain Rig (CC) Blender Foundation | studio.blender.org".
  MediaPipe/RTMPose are Apache-2.0 (OpenPose is not); footage you film yourself is the clean source.
- APIs: SignDict GraphQL (per-video CC, rehost with attribution), SignWriting symbols (OFL),
  Global Signbank NGT glosses (CC BY 4.0), Wikimedia Commons per-file. DW-DGS, DGS-Korpus, Spread the
  Sign, ASLU, Gallaudet, BSL/Auslan Signbank and WLASL are citation-only or forbidden. Commercial:
  Hand Talk (no public price), Signapse (published per-minute/monthly), SignAll/KinTrans undocumented.
- Recommendation: stay 2D for v1, fix viewpoint/handedness/contact points; if 3D, pre-render 3–4
  frames from a self-rigged CC0 base, ship PNG/APNG, and keep all corpora citation-only. Never bundle
  NC content in an MIT distribution.

