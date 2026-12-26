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
        math = convert(html.unescape(expression[2:-2]), display=display)
        return f'<{tag} class="equation">{math}</{tag}>'

    return re.sub(r'<(div|span) class="arithmatex">(.*?)</\1>', render, html_content, flags=re.S)
