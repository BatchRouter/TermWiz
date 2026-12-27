"""Assemble the static site from the release notes, screenshots and feature guide."""
from html import escape
from pathlib import Path
import re
import shutil
import tomllib

root = Path(__file__).resolve().parents[1]
out = root / "out" / "site"
version = tomllib.loads((root / "Cargo.toml").read_text())["package"]["version"]
notes = (root / f"docs/releases/{version}.md").read_text(encoding="utf-8")
shutil.copytree(root / "site", out, dirs_exist_ok=True)
for path in ("assets/termwiz.svg", "docs/workspace.png", "docs/colors.png"):
    shutil.copy(root / path, out / "assets")

groups = []
count = 0
for line in (root / "docs/features.md").read_text(encoding="utf-8").splitlines():
    if line.startswith("## "):
        groups.append((line[3:], []))
    if match := re.fullmatch(r"(\d+)\. (.+)", line):
        count += 1
        assert int(match[1]) == count
        groups[-1][1].append(f'<li value="{count}">{escape(match[2])}</li>')
assert count == 100
features = "\n".join(
    f'<details><summary>{escape(name)} <span>{len(items)}</span></summary>'
    f'<ol>{"".join(items)}</ol></details>' for name, items in groups if items
)
page = out / "index.html"
html = page.read_text(encoding="utf-8").replace("@FEATURES@", features).replace("@VERSION@", version)
base = f"https://github.com/BatchRouter/TermWiz/releases/download/v{version}/"
html = html.replace("@ASSET@", base)
for href in re.findall('href="([^"]+)"', html):
    if href.startswith(base):
        assert f"({href})" in notes, href
    elif href.startswith("#"):
        assert f'id="{href[1:]}"' in html, href
page.write_text(html, encoding="utf-8")
print(f"Built TermWiz {version} with {count} features in {out}")
