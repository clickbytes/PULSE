"""The fonts of the program (ui/assets/fonts), as the @font-face rules a mockup page carries.

A page that carries them is drawn as the window of the program is, whatever fonts the machine has.
The program has no face heavier than Medium, so Medium stands for every weight above 450.
"""
from __future__ import annotations

import base64
from pathlib import Path

FONTS = Path(__file__).resolve().parent.parent / "ui" / "assets" / "fonts"

# (family, file, the weights it stands for)
FACES = [
    ("Inter", "Inter-Regular.ttf", "100 450"),
    ("Inter", "Inter-Medium.ttf", "451 900"),
    ("JetBrains Mono", "JetBrainsMonoNL-Regular.ttf", "100 900"),
]


def face_css() -> str:
    """One rule per face, each on its own line, so a rebuild changes only the lines of changed fonts."""
    rules = []
    for family, name, weights in FACES:
        data = base64.b64encode((FONTS / name).read_bytes()).decode("ascii")
        rules.append(
            f"@font-face{{font-family:'{family}';font-weight:{weights};"
            f"src:url(data:font/ttf;base64,{data}) format('truetype');}}"
        )
    return "\n".join(rules)


def with_faces(page: str) -> str:
    """The page with the faces; a page that already carries them is returned as it is."""
    css = face_css()
    if css in page:
        return page
    at = page.index("<style>")
    return page[:at] + "<style>" + css + "</style>\n" + page[at:]
