"""Check the portable distribution using only its packaged runtime and documents."""

from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import zipfile


def check(archive):
    with tempfile.TemporaryDirectory(prefix="TermWiz archive ") as tmp:
        root = Path(tmp)
        if archive.suffix == ".zip":
            with zipfile.ZipFile(archive) as package:
                package.extractall(root)
        else:
            with tarfile.open(archive, "r:gz") as package:
                package.extractall(root, filter="data")
        for document in ("LICENSE", "NOTICE", "README.md", "THIRD-PARTY-NOTICES.txt"):
            if not any(path.stat().st_size for path in root.rglob(document)):
                raise ValueError(f"{document} missing from {archive}")
        program = "termwiz.exe" if sys.platform == "win32" else "termwiz"
        binaries = [p for p in root.rglob(program) if p.is_file()]
        if len(binaries) != 1:
            raise ValueError(f"Expected one {program} in {archive}")
        version = tomllib.loads((Path(__file__).resolve().parents[1] / "Cargo.toml").read_text())["package"]["version"]
        for flag, expected in (("--version", f"termwiz {version}".encode()), ("--list-profiles", b"\t")):
            output = subprocess.check_output([binaries[0], flag], cwd=root, timeout=30)
            if expected not in output:
                raise ValueError(f"Unexpected {flag} output")


if __name__ == "__main__":
    system = sys.argv[1]
    if system != "macos-universal":
        # The universal DMG and PKG come from the two tested Mac archives.
        suffix = ".zip" if system.startswith("windows-") else ".tar.gz"
        check(Path("dist") / f"termwiz-{system}{suffix}")
