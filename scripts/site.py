"""Add TermWiz downloads, screenshots and the feature guide to the BuildWiz website."""
from html import escape
import os
from pathlib import Path
import re
import shutil
import subprocess
import tomllib

root = Path(__file__).resolve().parents[1]
out = Path(os.environ["SITE"])
version = tomllib.loads((root / "Cargo.toml").read_text())["package"]["version"]
# A merge runs before its tag has published the new archives.
if os.environ.get("PUBLISH") == "true":
    tag = subprocess.check_output(["gh", "release", "view", "--json", "tagName", "--jq", ".tagName"], text=True).strip()
    if not re.fullmatch(r"v[0-9]+\.[0-9]+\.[0-9]+", tag):
        raise ValueError(f"Unexpected release tag {tag!r}")
    version = tag[1:]
notes = (root / f"docs/releases/{version}.md").read_text(encoding="utf-8")
assert (out / "assets/termwiz.svg").read_text() == (root / "assets/termwiz.svg").read_text()
for path in ("docs/workspace.png", "docs/colors.png", "docs/frame.png"):
    shutil.copy(root / path, out / "assets")

# Keep the existing TermWiz policy for both the homepage and the error page.
for path in out.rglob("*.html"):
    lines = path.read_text(encoding="utf-8").splitlines()
    path.write_text("\n".join(line for line in lines if "wiz-analytics." not in line) + "\n", encoding="utf-8")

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
