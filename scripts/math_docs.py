"""Build the model notes or open the published PDF with the system viewer."""

import argparse
import os
from pathlib import Path
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
DOCS = ROOT / "docs"
PDF = DOCS / "math.pdf"
BUILD = ROOT / "target" / "math"


def build():
    # Allow portable Windows tools without changing the user's PATH.
    if os.name == "nt":
        tools = ROOT / "target" / "doc-tools"
        paths = [*tools.glob("pandoc-*"), tools / "TinyTeX/bin/windows"]
        os.environ["PATH"] = os.pathsep.join([*map(str, paths), os.environ["PATH"]])

    for name in ("pandoc", "pdflatex"):
        if not shutil.which(name):
            sys.exit(f"Install {name} on PATH to rebuild the notes. See README.md.")

    BUILD.mkdir(parents=True, exist_ok=True)
    subprocess.run([
        "pandoc", str(DOCS / "math.md"), "--from=markdown+tex_math_dollars",
        "--to=latex", "--standalone", "--wrap=none", "--shift-heading-level-by=-1",
        "--columns=200", "--template", str(ROOT / "scripts/math-template.tex"), "-o", "math.tex",
    ], cwd=BUILD, check=True)
    # Resolve bookmarks and table widths on the second pass.
    for _ in range(2):
        subprocess.run([
            "pdflatex", "-no-shell-escape", "-interaction=nonstopmode",
            "-halt-on-error", "-file-line-error", "math.tex",
        ], cwd=BUILD, check=True)

    for name in ("math.tex", "math.pdf"):
        shutil.copyfile(BUILD / name, DOCS / name)
    print(f"Built {PDF}")


def view():
    if not PDF.exists():
        build()
    if os.name == "nt":
        os.startfile(str(PDF))
    else:
        opener = "open" if sys.platform == "darwin" else "xdg-open"
        subprocess.run([opener, str(PDF)], check=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["build", "view"])
    args = parser.parse_args()
    try:
        if args.action == "build":
            build()
        else:
            view()
    except (OSError, subprocess.CalledProcessError) as error:
        sys.exit(str(error))
