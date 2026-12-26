"""Check the static landing page, then stage only public assets next to MkDocs."""

from html.parser import HTMLParser
from pathlib import Path
import re
import shutil
from urllib.parse import urlsplit
from xml.etree import ElementTree

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "web"
OUT = ROOT / "target/pages"
ASSETS = ("index.html", "site.css", "mark.svg", "mummy.svg")


class Page(HTMLParser):
    def __init__(self):
        super().__init__()
        self.urls = []
        self.ids = set()
        self.csp = {}

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        if tag == "meta" and attrs.get("http-equiv") == "Content-Security-Policy":
            self.csp = dict(rule.strip().split(" ", 1) for rule in attrs["content"].split(";"))
        if tag in {"script", "style", "iframe", "form", "base"} or any(
            key.startswith("on") or key == "style" for key in attrs
        ):
            raise ValueError(f"Unexpected active content in {tag}")
        if "id" in attrs:
            self.ids.add(attrs["id"])
        for attr in ("href", "src"):
            if attr in attrs and attrs.get("rel") != "canonical":
                self.urls.append((tag, attrs[attr]))


def main():
    page = Page()
    page.feed((SOURCE / "index.html").read_text(encoding="utf-8"))
    for rule, value in {
        "default-src": "'none'", "style-src": "'self'", "img-src": "'self'",
        "base-uri": "'none'", "form-action": "'none'", "object-src": "'none'",
    }.items():
        if page.csp.get(rule) != value:
            raise ValueError(f"Check the landing page CSP directive {rule}")

    for tag, url in page.urls:
        link = urlsplit(url)
        if link.scheme == "https" and tag == "a":
            continue
        if link.scheme or link.netloc or link.path.startswith("/") or ".." in link.path:
            raise ValueError(f"Expected a project-relative URL, got {url}")
        if not link.path:
            if link.fragment not in page.ids:
                raise ValueError(f"Missing section {url}")
        elif link.path.startswith("guide/"):
            dest = OUT / link.path
            if not (dest / "index.html" if dest.is_dir() else dest).is_file():
                raise ValueError(f"Missing {url}. Run make docs first.")
        elif link.path != "./" and link.path not in ASSETS:
            raise ValueError(f"Unknown file {url}")

    for name in ASSETS:
        if name.endswith(".svg"):
            ElementTree.parse(SOURCE / name)
        shutil.copyfile(SOURCE / name, OUT / name)

    math = (OUT / "guide/math/index.html").read_text(encoding="utf-8")
    if "<math " not in math or "arithmatex" in math or "<merror" in math:
        raise ValueError("Check the MathML in the guide")
    for equation in re.findall(r"<math .*?</math>", math, flags=re.S):
        ElementTree.fromstring(equation)
    print(f"Checked and staged the site in {OUT}")


if __name__ == "__main__":
    main()
