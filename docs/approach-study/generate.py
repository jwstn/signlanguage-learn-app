#!/usr/bin/env python3
"""Ten illustration approaches for one sign, DGS HUNGER.

Not colour variants: each file uses a different construction (storyboard, motion trail,
technical plate, continuous line, low-poly, isometric, halftone, woodcut, rendered, pictogram).
The sign: flat hand at the belly, up to the chest, back down, once.
"""

from pathlib import Path

OUT = Path(__file__).parent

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
HAND = (
    '<path d="M118,292 L198,292 L222,292 Q230,292 230,300 Q230,308 222,308 L200,308 '
    'L200,312 L226,312 Q234,312 234,320 Q234,328 226,328 L200,328 '
    'L200,332 L224,332 Q232,332 232,340 Q232,348 224,348 L200,348 '
    'L200,352 L218,352 Q226,352 226,360 Q226,368 218,368 L200,368 '
    'L118,368 Q106,368 106,356 L106,304 Q106,292 118,292 Z"/>'
)
THUMB = "M116,350 Q112,376 136,380 Q156,384 160,360"


def head_up(x, y, colour):
    return f'<polygon points="{x},{y - 13} {x - 9},{y + 2} {x + 9},{y + 2}" fill="{colour}"/>'


def head_down(x, y, colour):
    return f'<polygon points="{x},{y + 13} {x - 9},{y - 2} {x + 9},{y - 2}" fill="{colour}"/>'


def bust(ink, *, hand_fill="none", hand_stroke=None, body_fill="none", body_w=2.5,
         hand_w=3.5, hand_y=0, face=True, ghost=False):
    hand_stroke = hand_stroke or ink
    dash = ' stroke-dasharray="7 6"' if ghost else ""
    face_mark = FACE if face else ""
    return (
        f'<g fill="{body_fill}" stroke="{ink}" stroke-width="{body_w}" '
        f'stroke-linecap="round" stroke-linejoin="round">'
        f"{HEAD}{NECK}{face_mark}<path d=\"{BODY}\"/>"
        f'<path d="{COLLAR}" stroke-width="{body_w * 0.6}"/></g>'
        f'<g transform="translate(0,{hand_y})"{dash}>'
        f'<g fill="{hand_fill}" stroke="{hand_stroke}" stroke-width="{hand_w}" '
        f'stroke-linejoin="round">{HAND}</g>'
        f'<path d="{THUMB}" fill="none" stroke="{hand_stroke}" stroke-width="{hand_w * 4}" '
        f'stroke-linecap="round"/></g>'
    )


def arrow(colour, *, width=4, up_x=278, down_x=250, dash=""):
    return (
        f'<g fill="none" stroke="{colour}" stroke-width="{width}" stroke-linecap="round"{dash}>'
        f'<path d="M{up_x},332 L{up_x},246"/><path d="M{down_x},246 L{down_x},332"/></g>'
        f"{head_up(up_x, 246, colour)}{head_down(down_x, 332, colour)}"
    )


def label(x, y, colour, text="1×", size=16, family="DejaVu Sans, sans-serif"):
    return (
        f'<text x="{x}" y="{y}" font-family="{family}" font-size="{size}" '
        f'font-weight="600" text-anchor="middle" fill="{colour}">{text}</text>'
    )


def frame(w, h, bg, parts, defs=""):
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}" '
        f'role="img" aria-label="DGS Hunger: flat hand at the belly, up to the chest, back down">'
        f"<defs>{defs}</defs><rect width=\"{w}\" height=\"{h}\" fill=\"{bg}\"/>"
        + "".join(parts)
        + "</svg>"
    )


STYLES = {}

# 1 — Storyboard: three separate panels, the sequence itself is the illustration.
panel_w, panel_h, gap, top = 300, 460, 24, 34
story = []
for i, hy in enumerate((0, -92, 0)):
    x = 20 + i * (panel_w + gap)
    story.append(
        f'<rect x="{x}" y="{top}" width="{panel_w}" height="{panel_h}" rx="18" fill="#191b21"/>'
        f'<g transform="translate({x + 12},{top + 40}) scale(0.69)">{bust("#9aa0aa", hand_y=hy)}</g>'
        f'<circle cx="{x + 34}" cy="{top + 34}" r="15" fill="#2c3039"/>'
        f'{label(x + 34, top + 40, "#f4f4f5", str(i + 1), 18)}'
    )
    if i < 2:
        ax = x + panel_w + gap / 2
        if i == 0:
            story.append(f'<path d="M{ax},{top + 250} L{ax},{top + 180}" stroke="#4b9bff" '
                         f'stroke-width="4" stroke-linecap="round"/>'
                         f'{head_up(ax, top + 180, "#4b9bff")}')
        else:
            story.append(f'<path d="M{ax},{top + 180} L{ax},{top + 250}" stroke="#4b9bff" '
                         f'stroke-width="4" stroke-linecap="round"/>'
                         f'{head_down(ax, top + 250, "#4b9bff")}')
STYLES["01-storyboard"] = frame(20 * 2 + panel_w * 3 + gap * 2, 528, "#0f1014", story)

# 2 — Motion trail: one body, the hand caught at five points on its path.
def hand_only(stroke, *, width=3.0, y=0, fill="none", opacity=1.0, dash=""):
    return (
        f'<g transform="translate(0,{y})" opacity="{opacity}"{dash}>'
        f'<g fill="{fill}" stroke="{stroke}" stroke-width="{width}" '
        f'stroke-linejoin="round">{HAND}</g>'
        f'<path d="{THUMB}" fill="none" stroke="{stroke}" stroke-width="{width * 4}" '
        f'stroke-linecap="round"/></g>'
    )


trail = [
    '<g opacity=".35">' + bust("#9a958a", body_w=1.4, hand_y=-92, ghost=True) + "</g>",
    bust("#1d1d1b", body_w=2.2),
    hand_only("#8c2f39", width=2.4, y=-18, opacity=0.55),
    hand_only("#8c2f39", width=2.4, y=-38, opacity=0.42),
    hand_only("#8c2f39", width=2.4, y=-58, opacity=0.3),
    hand_only("#8c2f39", width=2.4, y=-78, opacity=0.2),
    hand_only("#1d1d1b", width=3.2, y=-92, opacity=1.0),
    '<path d="M276,346 C338,310 338,258 276,226" fill="none" stroke="#8c2f39" '
    'stroke-width="4" stroke-linecap="round"/>',
    f"{head_up(276, 226, '#8c2f39')}{label(306, 378, '#8c2f39')}",
]
STYLES["02-motion-trail"] = frame(400, 480, "#f6f1e7", trail)

# 3 — Technical plate: body map, enlarged hand inset, trajectory and callouts.
plate = [
    bust("#2b2b2b", body_w=1.8, hand_w=2),
    '<circle cx="172" cy="330" r="9" fill="none" stroke="#2b6cb0" stroke-width="2"/>',
    '<path d="M181,324 L330,250" stroke="#2b6cb0" stroke-width="1" stroke-dasharray="4 4"/>',
    '<path d="M181,336 L330,320" stroke="#2b6cb0" stroke-width="1" stroke-dasharray="4 4"/>',
    '<rect x="330" y="150" width="250" height="240" rx="12" fill="#ffffff" stroke="#2b6cb0" '
    'stroke-width="1.5"/>',
    '<g transform="translate(165,-340) scale(1.7)">'
    + hand_only("#2b2b2b", width=3.0) + "</g>",
    '<path d="M172,246 L330,246" stroke="#c53030" stroke-width="1" stroke-dasharray="4 4"/>',
    '<path d="M172,330 L172,246" stroke="#c53030" stroke-width="2.5"/>',
    f'{head_up(172, 246, "#c53030")}',
    '<circle cx="172" cy="330" r="6" fill="#c53030"/>',
    '<circle cx="172" cy="246" r="6" fill="#c53030"/>',
    label(150, 336, "#c53030", "1", 13),
    label(150, 244, "#c53030", "2", 13),
]
STYLES["03-plate"] = frame(610, 480, "#f4f4f2", plate)

# 4 — Continuous line: body and hand drawn as unbroken contours.
one = [
    '<path d="M200,44 C164,44 158,88 158,106 C158,120 164,130 174,136 '
    'L184,150 L150,180 C112,196 96,230 92,272 L84,470 '
    'M316,470 L308,272 C304,230 288,196 250,180 L216,150 L226,136 '
    'C236,130 242,120 242,106 C242,88 236,44 200,44" '
    'fill="none" stroke="#141414" stroke-width="2.4" stroke-linecap="round"/>',
    '<path d="M184,74 L194,74 M206,74 L216,74 M190,98 L210,98" '
    'fill="none" stroke="#141414" stroke-width="2.4" stroke-linecap="round"/>',
    '<g transform="translate(0,0)"><path d="M118,292 L198,292 L222,292 '
    'Q230,292 230,300 Q230,308 222,308 L200,308 L200,312 L226,312 Q234,312 234,320 '
    'Q234,328 226,328 L200,328 L200,332 L224,332 Q232,332 232,340 Q232,348 224,348 '
    'L200,348 L200,352 L218,352 Q226,352 226,360 Q226,368 218,368 L200,368 L118,368 '
    'Q106,368 106,356 L106,304 Q106,292 118,292" fill="none" stroke="#141414" '
    'stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>'
    f'<path d="{THUMB}" fill="none" stroke="#141414" stroke-width="9" stroke-linecap="round"/></g>',
    f'{arrow("#141414", width=2.6)}',
]
STYLES["04-continuous-line"] = frame(400, 480, "#fbfaf6", one)

# 5 — Low-poly: faceted polygons, no curves.
facets = (
    '<polygon points="84,470 92,272 146,190 200,174 254,190 308,272 316,470" fill="#15343a"/>'
    '<polygon points="84,470 92,272 146,190 200,174 200,470" fill="#1b4850"/>'
    '<polygon points="200,174 254,190 308,272 316,470 200,470" fill="#0f272c"/>'
    '<polygon points="200,174 146,190 92,272 152,300 200,260" fill="#20565f"/>'
    '<polygon points="152,300 200,260 236,330 200,470 120,470" fill="#123037"/>'
)
head_poly = (
    '<polygon points="164,82 176,48 206,40 230,58 236,86 224,112 196,120 172,108" fill="#d9a066"/>'
    '<polygon points="164,82 176,48 206,40 206,82 180,96" fill="#e7b47c"/>'
    '<polygon points="206,40 230,58 236,86 206,82" fill="#c08450"/>'
    '<polygon points="186,116 214,116 216,154 184,154" fill="#c98555"/>'
)
hand_poly = (
    '<polygon points="106,292 198,292 198,368 106,368" fill="#e0a06a"/>'
    '<polygon points="198,292 230,300 222,308 200,308 200,368 198,368" fill="#f0b98a"/>'
    '<polygon points="200,312 234,320 226,328 200,328" fill="#f0b98a"/>'
    '<polygon points="200,332 232,340 224,348 200,348" fill="#d18c5c"/>'
    '<polygon points="200,352 226,360 218,368 200,368" fill="#c47f52"/>'
    '<polygon points="106,292 150,300 150,360 106,368" fill="#c98555"/>'
    '<polygon points="116,350 116,380 136,384 160,360 150,344" fill="#e7b47c"/>'
    '<polygon points="106,292 118,292 118,368 106,368" fill="#b47145"/>'
)
low = [facets, head_poly, hand_poly, arrow("#fbbf24", width=4.5), label(300, 372, "#fbbf24")]
STYLES["05-low-poly"] = frame(400, 480, "#0e1b1f", low)

# 6 — Isometric: extruded body and hand, one head.
iso = [
    '<ellipse cx="200" cy="466" rx="150" ry="12" fill="#000" opacity=".12"/>',
    f'<path d="{BODY}" transform="translate(-18,-18)" fill="#0d262a"/>',
    f'<path d="{BODY}" transform="translate(-9,-9)" fill="#12353a"/>',
    f'<path d="{BODY}" fill="#20565f"/>',
    '<circle cx="182" cy="64" r="38" fill="#0d262a"/>',
    '<circle cx="200" cy="82" r="38" fill="#e3a06b"/>',
    '<g stroke="#8a5230" stroke-width="3" stroke-linecap="round">'
    '<path d="M184,74 L194,74"/><path d="M206,74 L216,74"/><path d="M190,98 L210,98"/></g>',
    '<path d="M186,120 L176,150 M214,120 L222,150" stroke="#8a5230" stroke-width="3"/>',
    f'<path d="{COLLAR}" transform="translate(0,0)" fill="none" stroke="#0d2a29" stroke-width="3"/>',
    '<g transform="translate(-14,-14)" opacity=".85">'
    + hand_only("#7a4426", width=3, fill="#b47145") + "</g>",
    hand_only("#7a4426", width=3, fill="#e3a06b"),
    arrow("#b45309", width=5),
]
STYLES["06-isometric"] = frame(400, 480, "#eae4d8", iso)

# 7 — Halftone comic: dots, speed lines and a burst.
dots = (
    '<pattern id="dots" width="8" height="8" patternUnits="userSpaceOnUse">'
    '<circle cx="2" cy="2" r="1.6" fill="#ffffff" opacity=".2"/></pattern>'
)
speed = "".join(
    f'<path d="M{140 + i * 12},370 L{120 + i * 16},470" stroke="#111" stroke-width="2" opacity=".25"/>'
    for i in range(12)
)
comic = [
    speed,
    '<g fill="#111" stroke="#111" stroke-width="4" stroke-linejoin="round">'
    f'<path d="{BODY}"/></g>',
    f'<circle cx="200" cy="82" r="38" fill="#ffe14d" stroke="#111" stroke-width="4"/>',
    '<g stroke="#111" stroke-width="3" stroke-linecap="round">'
    '<path d="M184,74 L194,74"/><path d="M206,74 L216,74"/><path d="M190,98 L210,98"/></g>',
    '<path d="M92,272 Q96,208 146,190 L200,174 L254,190 Q304,208 308,272 L316,470 L84,470 Z" '
    'fill="url(#dots)"/>',
    '<path d="M118,292 L198,292 L222,292 Q230,292 230,300 Q230,308 222,308 L200,308 '
    'L200,312 L226,312 Q234,312 234,320 Q234,328 226,328 L200,328 L200,332 L224,332 '
    'Q232,332 232,340 Q232,348 224,348 L200,348 L200,352 L218,352 Q226,352 226,360 '
    'Q226,368 218,368 L200,368 L118,368 Q106,368 106,356 L106,304 Q106,292 118,292 Z" '
    'fill="#ffe14d" stroke="#111" stroke-width="5" stroke-linejoin="round"/>',
    f'<path d="{THUMB}" fill="none" stroke="#111" stroke-width="22" stroke-linecap="round"/>'
    f'<path d="{THUMB}" fill="none" stroke="#ffe14d" stroke-width="15" stroke-linecap="round"/>',
    f'{arrow("#ff2d2d", width=6)}',
    '<polygon points="330,366 342,388 366,382 350,402 366,420 342,416 330,438 318,416 '
    '294,420 310,402 294,382 318,388" fill="#ff2d2d"/>',
    label(330, 408, "#ffe14d", "1×", 20),
]
STYLES["07-halftone"] = frame(400, 480, "#ffe14d", comic, dots)

# 8 — Woodcut: carved black shapes with white gouge lines.
gouges = "".join(
    f'<path d="M{108 + i * 14},{462} Q{120 + i * 14},{360} {150 + i * 14},{300}" '
    f'stroke="#f1e7d0" stroke-width="1.6" opacity=".5"/>'
    for i in range(12)
)
knife = "".join(
    f'<path d="M{130 + i * 12},{300} L{130 + i * 12},{358}" stroke="#f1e7d0" '
    f'stroke-width="1.6" opacity=".55"/>'
    for i in range(6)
)
wood_defs = f'<clipPath id="bodyclip"><path d="{BODY}"/></clipPath>'
wood = [
    f'<path d="{BODY}" fill="#141210"/>',
    '<circle cx="200" cy="82" r="38" fill="#141210"/>',
    '<g stroke="#f1e7d0" stroke-width="2.4" stroke-linecap="round">'
    '<path d="M184,74 L194,74"/><path d="M206,74 L216,74"/><path d="M190,98 L210,98"/>'
    '<path d="M186,120 L184,150"/><path d="M214,120 L216,150"/>'
    f'<path d="{COLLAR}"/></g>',
    f'<g clip-path="url(#bodyclip)">{gouges}</g>',
    '<path d="M118,292 L198,292 L222,292 Q230,292 230,300 Q230,308 222,308 L200,308 '
    'L200,312 L226,312 Q234,312 234,320 Q234,328 226,328 L200,328 L200,332 L224,332 '
    'Q232,332 232,340 Q232,348 224,348 L200,348 L200,352 L218,352 Q226,352 226,360 '
    'Q226,368 218,368 L200,368 L118,368 Q106,368 106,356 L106,304 Q106,292 118,292 Z" '
    'fill="#141210" stroke="#f1e7d0" stroke-width="2.2"/>',
    knife,
    f'<path d="{THUMB}" fill="none" stroke="#f1e7d0" stroke-width="2.2" stroke-linecap="round"/>',
    '<g opacity=".3">' + hand_only("#f1e7d0", width=2.2, y=-92, dash=' stroke-dasharray="6 5"') + "</g>",
    arrow("#f1e7d0", width=3),
    label(300, 372, "#f1e7d0"),
]
STYLES["08-woodcut"] = frame(400, 480, "#f1e7d0", wood, wood_defs)

# 9 — Rendered: gradients, soft shading, nails and folds.
skin = (
    '<radialGradient id="skin" cx="35%" cy="30%" r="80%">'
    '<stop offset="0" stop-color="#f0bc8d"/><stop offset=".6" stop-color="#d79a63"/>'
    '<stop offset="1" stop-color="#b37243"/></radialGradient>'
    '<linearGradient id="shirt" x1="0" y1="0" x2="1" y2="1">'
    '<stop offset="0" stop-color="#2f6f6a"/><stop offset=".6" stop-color="#1f4f4c"/>'
    '<stop offset="1" stop-color="#143634"/></linearGradient>'
    '<filter id="soft" x="-30%" y="-30%" width="160%" height="160%">'
    '<feDropShadow dx="0" dy="5" stdDeviation="7" flood-opacity=".35"/></filter>'
)
rendered = [
    '<g filter="url(#soft)"><path d="M92,272 Q96,208 146,190 L200,174 L254,190 '
    'Q304,208 308,272 L316,470 L84,470 Z" fill="url(#shirt)"/></g>',
    '<circle cx="200" cy="82" r="38" fill="url(#skin)"/>',
    '<g stroke="#8a5230" stroke-width="2.6" stroke-linecap="round" opacity=".85">'
    '<path d="M184,74 L194,74"/><path d="M206,74 L216,74"/><path d="M190,98 L210,98"/>'
    '<path d="M186,120 L184,150"/><path d="M214,120 L216,150"/></g>',
    '<path d="M152,194 Q200,222 248,194" fill="none" stroke="#0d2a29" stroke-width="3" opacity=".6"/>',
    f'<g filter="url(#soft)" fill="url(#skin)" stroke="#9a5f38" stroke-width="2.4" '
    f'stroke-linejoin="round">{HAND}</g>'
    f'<path d="{THUMB}" fill="none" stroke="#9a5f38" stroke-width="20" stroke-linecap="round"/>'
    f'<path d="{THUMB}" fill="none" stroke="url(#skin)" stroke-width="16" stroke-linecap="round"/>',
    '<g fill="none" stroke="#a86a40" stroke-width="1.6" opacity=".7" stroke-linecap="round">'
    '<path d="M196,300 L150,300"/><path d="M200,318 L150,318"/>'
    '<path d="M198,338 L152,338"/><path d="M190,356 L154,356"/></g>',
    '<g fill="#f7d9bd" opacity=".55">'
    '<ellipse cx="222" cy="300" rx="4" ry="6"/><ellipse cx="226" cy="318" rx="4" ry="6"/>'
    '<ellipse cx="224" cy="338" rx="4" ry="6"/><ellipse cx="218" cy="356" rx="4" ry="6"/></g>',
    '<path d="M240,336 C300,312 306,258 250,228" fill="none" stroke="#f2b134" stroke-width="5" '
    'stroke-linecap="round" opacity=".95"/>',
    f"{head_up(250, 228, '#f2b134')}{label(296, 370, '#f2b134')}",
]
STYLES["09-rendered"] = frame(400, 480, "#1b1c20", rendered, skin)

# 10 — Pictogram: public-signage minimal, one colour, no face or cloth detail.
picto = [
    '<circle cx="200" cy="78" r="34" fill="#f7f7f5"/>',
    '<path d="M120,470 L128,286 Q130,236 170,210 L200,192 L230,210 Q270,236 272,286 '
    'L280,470 Z" fill="#f7f7f5"/>',
    f'<g fill="none" stroke="#0b6b4f" stroke-width="14">{HAND}</g>'
    f'<path d="{THUMB}" fill="none" stroke="#0b6b4f" stroke-width="28" stroke-linecap="round"/>',
    f'<g fill="#f7f7f5">{HAND}</g>',
    f'<path d="{THUMB}" fill="none" stroke="#f7f7f5" stroke-width="18" stroke-linecap="round"/>',
    '<g transform="translate(0,-92)" opacity=".28">'
    '<path d="M118,292 L198,292 L222,292 Q230,292 230,300 Q230,308 222,308 L200,308 '
    'L200,312 L226,312 Q234,312 234,320 Q234,328 226,328 L200,328 L200,332 L224,332 '
    'Q232,332 232,340 Q232,348 224,348 L200,348 L200,352 L218,352 Q226,352 226,360 '
    'Q226,368 218,368 L200,368 L118,368 Q106,368 106,356 L106,304 Q106,292 118,292 Z" '
    'fill="none" stroke="#f7f7f5" stroke-width="4" stroke-dasharray="8 7"/></g>',
    arrow("#f7f7f5", width=6),
]
STYLES["10-pictogram"] = frame(400, 480, "#0b6b4f", picto)

for name, svg in STYLES.items():
    (OUT / f"{name}.svg").write_text(svg, encoding="utf-8")
print("\n".join(sorted(STYLES)))
