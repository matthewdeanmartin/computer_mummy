"""Render the math notes as native MathML at build time, without a CDN."""

import html
import re

from latex2mathml.converter import convert


def on_page_content(html_content, page, **kwargs):
    if page.file.src_uri != "math.md":
        return html_content

    def render(match):
        tag, expression = match.groups()
        display = "block" if tag == "div" else "inline"
        tex = html.unescape(expression[2:-2]).strip()
        # latex2mathml treats the alignment markers in aligned as literal
        # ampersands. Give each equality its own display instead.
        if tex.startswith(r"\begin{aligned}"):
            tex = tex.removeprefix(r"\begin{aligned}").removesuffix(r"\end{aligned}")
            math = "".join(
                convert(row.replace("&=", "=").strip(), display=display)
                for row in tex.split(r"\\") if row.strip()
            )
        else:
            math = convert(tex, display=display)
        return f'<{tag} class="equation">{math}</{tag}>'

    return re.sub(r'<(div|span) class="arithmatex">(.*?)</\1>', render, html_content, flags=re.S)
