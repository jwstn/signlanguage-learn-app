#!/usr/bin/env python3
"""Generate ten styled SVGs of the same sign: DGS HUNGER.

Flat hand at the belly, up to the chest and back, one repetition. Every style keeps the
same geometry so only the visual treatment changes.
"""

from pathlib import Path

OUT = Path(__file__).parent

W, H = 400, 480

BODY = (
    "M84,470 L92,272 Q96,208 146,190 L200,174 L254,190 "
    "Q304,208 308,272 L316,470 Z"
)
COLLAR = "M152,194 Q200,222 248,194"
HEAD = '<circle cx="200" cy="82" r="38"/>'
NECK = '<path d="M186,120 L184,150"/><path d="M214,120 L216,150"/>'
FACE = (
    '<path d="M184,74 L194,74"/><path d="M206,74 L216,74"/>'
    '<path d="M190,98 L210,98"/>'
)
# Back of the signing hand, palm toward the body, four fingers to the right.
HAND = (
    '<path d="M118,292 L198,292 L222,292 Q230,292 230,300 Q230,308 222,308 L200,308 '
    'L200,312 L226,312 Q234,312 234,320 Q234,328 226,328 L200,328 '
    'L200,332 L224,332 Q232,332 232,340 Q232,348 224,348 L200,348 '
    'L200,352 L218,352 Q226,352 226,360 Q226,368 218,368 L200,368 '
    'L118,368 Q106,368 106,356 L106,304 Q106,292 118,292 Z"/>'
)
THUMB = "M116,350 Q112,376 136,380 Q156,384 160,360"
HAND_AT = "translate(0,-92)"

UP = "M278,332 L278,246"
DOWN = "M250,246 L250,332"


def arrowhead(x, y, up, colour):
    if up:
        pts = f"{x},{y - 13} {x - 9},{y + 2} {x + 9},{y + 2}"
    else:
        pts = f"{x},{y + 13} {x - 9},{y - 2} {x + 9},{y - 2}"
    return f'<polygon points="{pts}" fill="{colour}"/>'


def badge(x, y, n, fill, ink):
    return (
        f'<circle cx="{x}" cy="{y}" r="11" fill="{fill}"/>'
        f'<text x="{x}" y="{y + 4.5}" font-family="DejaVu Sans, sans-serif" '
        f'font-size="14" font-weight="700" text-anchor="middle" fill="{ink}">{n}</text>'
    )


def frame(bg, defs, parts):
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}" '
        f'width="{W}" height="{H}" role="img" '
        f'aria-label="DGS Hunger: flat hand at the belly, up to the chest, back down, once">'
        f"<defs>{defs}</defs>"
        f'<rect width="{W}" height="{H}" fill="{bg}"/>'
        + "".join(parts)
        + "</svg>"
    )


def outline_style(
    bg,
    body,
    ink,
    hand,
    motion,
    *,
    body_w=3.0,
    hand_w=3.5,
    motion_w=4.0,
    ghost=0.35,
    grid="",
    construction="",
    hatch="",
    extra="",
    font="DejaVu Sans, sans-serif",
    text_ink=None,
):
    text_ink = text_ink or ink
    parts = [
        grid,
        construction,
        f'<g fill="none" stroke="{body}" stroke-width="{body_w}" '
        f'stroke-linecap="round" stroke-linejoin="round">'
        f"{HEAD}{NECK}{FACE}"
        f'<path d="{BODY}"/><path d="{COLLAR}" stroke-width="{body_w * 0.55}"/>'
        f"</g>",
        hatch,
        f'<g fill="none" stroke="{hand}" stroke-width="{hand_w}" '
        f'stroke-linecap="round" stroke-linejoin="round">{HAND}</g>'
        f'<path d="{THUMB}" fill="none" stroke="{hand}" stroke-width="{hand_w * 4}" '
        f'stroke-linecap="round"/>',
        f'<g transform="{HAND_AT}" opacity="{ghost}" stroke-dasharray="7 6">'
        f'<g fill="none" stroke="{hand}" stroke-width="{hand_w}" '
        f'stroke-linecap="round" stroke-linejoin="round">{HAND}</g>'
        f'<path d="{THUMB}" fill="none" stroke="{hand}" stroke-width="{hand_w * 4}" '
        f'stroke-linecap="round"/></g>',
        f'<g fill="none" stroke="{motion}" stroke-width="{motion_w}" '
        f'stroke-linecap="round"><path d="{UP}"/><path d="{DOWN}"/></g>'
        f"{arrowhead(278, 246, True, motion)}{arrowhead(250, 332, False, motion)}"
        f'<text x="264" y="392" font-family="{font}" font-size="15" '
        f'font-weight="600" text-anchor="middle" fill="{text_ink}">1×</text>',
        extra,
    ]
    return frame(bg, "", parts)


def filled_style(
    bg,
    skin,
    cloth,
    detail,
    motion,
    *,
    hand_fill=None,
    hand_stroke="none",
    hand_w=0.0,
    ghost=0.5,
    shadow="",
    extra="",
):
    hand_fill = hand_fill or skin
    parts = [
        shadow,
        f'<path d="{BODY}" fill="{cloth}"/>',
        f'<circle cx="200" cy="82" r="38" fill="{skin}"/>',
        f'<g stroke="{detail}" stroke-width="2.5" stroke-linecap="round">'
        f'<path d="M186,120 L184,150"/><path d="M214,120 L216,150"/>'
        f'<path d="M184,74 L194,74"/><path d="M206,74 L216,74"/>'
        f'<path d="M190,98 L210,98"/></g>',
        f'<path d="{COLLAR}" fill="none" stroke="{detail}" stroke-width="2" opacity=".5"/>',
        f'<g transform="{HAND_AT}" opacity="{ghost}" fill="none" stroke="{detail}" '
        f'stroke-width="2" stroke-dasharray="7 6">{HAND}</g>'
        f'<path d="{THUMB}" transform="{HAND_AT}" opacity="{ghost}" fill="none" '
        f'stroke="{detail}" stroke-width="2" stroke-linecap="round"/>',
        f'<g fill="{hand_fill}" stroke="{hand_stroke}" stroke-width="{hand_w}" '
        f'stroke-linejoin="round">{HAND}</g>'
        f'<path d="{THUMB}" fill="none" stroke="{hand_stroke if hand_stroke != "none" else detail}" stroke-width="20" '
        f'stroke-linecap="round"/>'
        f'<path d="{THUMB}" fill="none" stroke="{hand_fill}" stroke-width="16" '
        f'stroke-linecap="round"/>',
        f'<g fill="none" stroke="{motion}" stroke-width="5" stroke-linecap="round">'
        f'<path d="{UP}"/><path d="{DOWN}"/></g>'
        f"{arrowhead(278, 246, True, motion)}{arrowhead(250, 332, False, motion)}"
        f'<text x="264" y="392" font-family="DejaVu Sans, sans-serif" font-size="15" '
        f'font-weight="600" text-anchor="middle" fill="{motion}">1×</text>',
        extra,
    ]
    return frame(bg, "", parts)


STYLES = {}

# 1 — Clean line art, the app's current language refined.
STYLES["01-line"] = outline_style(
    "#121316", "#8b8f98", "#f4f4f5", "#f4f4f5", "#4b9bff"
)

# 2 — Blueprint: construction lines and a dashed motion path.
grid = "".join(
    f'<path d="M{x},0 L{x},480" stroke="#14304f" stroke-width="1"/>' for x in range(0, W, 20)
) + "".join(
    f'<path d="M0,{y} L400,{y}" stroke="#14304f" stroke-width="1"/>' for y in range(0, H, 20)
)
construction = (
    '<circle cx="172" cy="330" r="78" fill="none" stroke="#7dd3fc" '
    'stroke-width="1" stroke-dasharray="4 7" opacity=".45"/>'
    '<path d="M172,252 L172,408 M94,330 L250,330" stroke="#7dd3fc" '
    'stroke-width="1" stroke-dasharray="2 8" opacity=".35"/>'
)
STYLES["02-blueprint"] = outline_style(
    "#0a1c30",
    "#7dd3fc",
    "#e0f2fe",
    "#e0f2fe",
    "#38bdf8",
    grid=grid,
    construction=construction,
    ghost=0.3,
)

# 3 — Flat colour blocks, no outlines.
STYLES["03-flat"] = filled_style(
    "#f3ede3",
    "#d9a066",
    "#35605a",
    "#b07b4f",
    "#c8553d",
    hand_stroke="#b07b4f",
    hand_w=1.5,
)

# 4 — Ink silhouette: solid figure, white hand.
STYLES["04-silhouette"] = filled_style(
    "#f5f5f2",
    "#141414",
    "#141414",
    "#bdbdbd",
    "#e4572e",
    hand_fill="#f5f5f2",
    hand_stroke="#141414",
    hand_w=3.0,
    ghost=0.55,
)

# 5 — Ink drawing with hatching.
hatch = "".join(
    f'<path d="M{90 + i * 14},{470} L{140 + i * 14},{210}" stroke="#1b1b1b" '
    f'stroke-width="1" opacity=".14"/>'
    for i in range(14)
)
STYLES["05-ink"] = outline_style(
    "#f7f1e3",
    "#1b1b1b",
    "#1b1b1b",
    "#1b1b1b",
    "#8c2f39",
    body_w=3.4,
    hand_w=4.0,
    ghost=0.2,
    hatch=hatch,
    font="DejaVu Serif, serif",
    text_ink="#1b1b1b",
)

# 6 — Duotone: yellow and black, white keyline around the arrows.
STYLES["06-duotone"] = filled_style(
    "#ffd400",
    "#101010",
    "#101010",
    "#6b6b6b",
    "#101010",
    hand_fill="#ffd400",
    hand_stroke="#101010",
    hand_w=3.0,
    ghost=0.6,
    extra="",
)

# 7 — Paper cut-out with soft shadow.
shadow_defs = (
    '<filter id="cut" x="-30%" y="-30%" width="160%" height="160%">'
    '<feDropShadow dx="0" dy="6" stdDeviation="6" flood-color="#000" flood-opacity=".28"/>'
    "</filter>"
)
paper = [
    f'<g filter="url(#cut)"><path d="{BODY}" fill="#6b705c"/></g>',
    f'<g filter="url(#cut)"><circle cx="200" cy="82" r="38" fill="#e8b48a"/></g>',
    '<g stroke="#8d5524" stroke-width="2.5" stroke-linecap="round">'
    '<path d="M186,120 L184,150"/><path d="M214,120 L216,150"/>'
    '<path d="M184,74 L194,74"/><path d="M206,74 L216,74"/>'
    '<path d="M190,98 L210,98"/></g>',
    f'<path d="{COLLAR}" fill="none" stroke="#4a4e43" stroke-width="2" opacity=".5"/>',
    f'<g transform="{HAND_AT}" opacity=".5" fill="none" stroke="#8d5524" stroke-width="2" stroke-dasharray="7 6">{HAND}</g>'
    f'<path d="{THUMB}" transform="{HAND_AT}" opacity=".5" fill="none" stroke="#8d5524" '
    'stroke-width="2" stroke-linecap="round"/>',
    f'<g filter="url(#cut)" fill="#e8b48a" stroke="#8d5524" stroke-width="2">{HAND}</g>'
    f'<path d="{THUMB}" filter="url(#cut)" fill="none" stroke="#8d5524" stroke-width="20" '
    'stroke-linecap="round"/>'
    f'<path d="{THUMB}" filter="url(#cut)" fill="none" stroke="#e8b48a" stroke-width="16" '
    'stroke-linecap="round"/>',
    '<g fill="none" stroke="#a44a3f" stroke-width="5" stroke-linecap="round">'
    f'<path d="{UP}"/><path d="{DOWN}"/></g>'
    f'{arrowhead(278, 246, True, "#a44a3f")}{arrowhead(250, 332, False, "#a44a3f")}'
    '<text x="264" y="392" font-family="DejaVu Sans, sans-serif" font-size="15" '
    'font-weight="600" text-anchor="middle" fill="#a44a3f">1×</text>',
]
STYLES["07-paper"] = frame("#e9e3d6", shadow_defs, paper)

# 8 — Neon glow on near-black.
neon_defs = (
    '<filter id="glow"><feGaussianBlur stdDeviation="4" result="b"/>'
    '<feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge></filter>'
)
neon = [
    '<g fill="none" stroke="#22d3ee" stroke-width="10" opacity=".22" filter="url(#glow)" '
    'stroke-linecap="round">'
    f'{HEAD}{NECK}<path d="{BODY}"/></g>',
    '<g fill="none" stroke="#67e8f9" stroke-width="2.4" stroke-linecap="round">'
    f'{HEAD}{NECK}{FACE}<path d="{BODY}"/><path d="{COLLAR}" opacity=".6"/></g>',
    f'<g transform="{HAND_AT}" opacity=".35" fill="none" stroke="#f0abfc" '
    f'stroke-width="2.5" stroke-linejoin="round" stroke-dasharray="7 6">{HAND}</g>'
    f'<path d="{THUMB}" transform="{HAND_AT}" opacity=".35" fill="none" stroke="#f0abfc" '
    'stroke-width="2" stroke-linecap="round"/>',
    '<g fill="none" stroke="#f0abfc" stroke-width="3" stroke-linecap="round">'
    f'{HAND}</g>'
    f'<path d="{THUMB}" fill="none" stroke="#f0abfc" stroke-width="18" '
    'stroke-linecap="round"/>',
    '<g fill="none" stroke="#a3e635" stroke-width="9" opacity=".25" filter="url(#glow)">'
    f'<path d="{UP}"/><path d="{DOWN}"/></g>',
    '<g fill="none" stroke="#a3e635" stroke-width="3.5" stroke-linecap="round">'
    f'<path d="{UP}"/><path d="{DOWN}"/></g>'
    f'{arrowhead(278, 246, True, "#a3e635")}{arrowhead(250, 332, False, "#a3e635")}'
    '<text x="264" y="392" font-family="DejaVu Sans, sans-serif" font-size="15" '
    'font-weight="600" text-anchor="middle" fill="#a3e635">1×</text>',
]
STYLES["08-neon"] = frame("#05060a", neon_defs, neon)

# 9 — Landmark / skeleton view.
landmark = [
    '<g fill="none" stroke="#64748b" stroke-width="1.6" stroke-linecap="round" opacity=".7">'
    f'{HEAD}{NECK}<path d="{BODY}"/><path d="{COLLAR}"/></g>',
    f'<g transform="{HAND_AT}" opacity=".22" fill="none" stroke="#94a3b8" '
    f'stroke-width="1.6" stroke-linejoin="round" stroke-dasharray="7 6">{HAND}</g>'
    f'<path d="{THUMB}" transform="{HAND_AT}" opacity=".22" fill="none" stroke="#94a3b8" '
    'stroke-width="2" stroke-linecap="round"/>',
    '<g fill="none" stroke="#e2e8f0" stroke-width="2" stroke-linejoin="round" '
    f'opacity=".9">{HAND}</g>'
    f'<path d="{THUMB}" fill="none" stroke="#e2e8f0" stroke-width="14" '
    'stroke-linecap="round" opacity=".9"/>',
    '<g fill="none" stroke="#f59e0b" stroke-width="3" stroke-linecap="round">'
    '<path d="M270,206 L286,268 L230,306"/></g>',
    '<g fill="#fbbf24" stroke="#0f1419" stroke-width="2">'
    '<circle cx="270" cy="206" r="7"/><circle cx="286" cy="268" r="7"/>'
    '<circle cx="230" cy="306" r="7"/><circle cx="204" cy="296" r="5"/>'
    '<circle cx="208" cy="316" r="5"/><circle cx="208" cy="336" r="5"/>'
    '<circle cx="200" cy="354" r="5"/></g>',
    '<g fill="none" stroke="#f59e0b" stroke-width="3.5" stroke-linecap="round" '
    'stroke-dasharray="7 6">'
    f'<path d="{UP}"/><path d="{DOWN}"/></g>'
    f'{arrowhead(278, 246, True, "#f59e0b")}{arrowhead(250, 332, False, "#f59e0b")}'
    '<text x="264" y="392" font-family="DejaVu Sans, sans-serif" font-size="15" '
    'font-weight="600" text-anchor="middle" fill="#f59e0b">1×</text>',
]
STYLES["09-landmark"] = frame("#0f1419", "", landmark)

# 10 — Engraved: cream lines and fine hatching on deep green.
fine_hatch = "".join(
    f'<path d="M{100 + i * 10},{470} L{150 + i * 10},{220}" stroke="#f3e9d2" '
    f'stroke-width=".8" opacity=".2"/>'
    for i in range(16)
)
STYLES["10-engraved"] = outline_style(
    "#0f2a24",
    "#f3e9d2",
    "#f3e9d2",
    "#f3e9d2",
    "#f3e9d2",
    body_w=2.0,
    hand_w=2.6,
    motion_w=2.6,
    ghost=0.28,
    hatch=fine_hatch,
    font="DejaVu Serif, serif",
)

for name, svg in STYLES.items():
    (OUT / f"{name}.svg").write_text(svg, encoding="utf-8")

print("\n".join(sorted(STYLES)))
