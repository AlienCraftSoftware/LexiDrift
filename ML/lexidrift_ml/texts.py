"""Gets the texts of others that `ML/texts/sources.toml` names, and checks that they are exactly those."""

import re
import tomllib
from datetime import date
from pathlib import Path

from .download import fetch
from .places import TEXTS, TEXTS_KEPT, sha256

SOURCES = TEXTS / "sources.toml"


def sources(file: Path = SOURCES) -> dict:
    return tomllib.loads(file.read_text("utf-8"))


def text(name: str, file: Path = SOURCES, kept: Path = TEXTS_KEPT) -> Path:
    """The folder with one source, checked. Does not download."""
    folder = kept / name
    for each, expected in sources(file)[name]["files"].items():
        if not (folder / each).is_file():
            raise SystemExit(f"{name}/{each} is missing. First run: python ML/lexi.py texts")
        if sha256(folder / each) != expected:
            raise SystemExit(f"{folder / each} is not the file sources.toml names.")
    return folder


def get(name: str, file: Path = SOURCES, kept: Path = TEXTS_KEPT) -> Path:
    """Downloads what is missing. Never replaces a file that is there."""
    source, folder = sources(file)[name], kept / name
    for each, expected in source["files"].items():
        if (folder / each).is_file():
            continue
        if not expected:
            raise SystemExit(f"{name} was never downloaded. Run: python ML/lexi.py texts --new {name}")
        print(f"{name}: {each}")
        why = f"It is replaced now and then, and ours is of {source['made']}. Use a kept copy, or take today's: --new {name}"
        fetch(source["from"] + each, folder / each, expected, why if source["changes"] else "")
    return text(name, file, kept)


def renew(name: str, file: Path = SOURCES, kept: Path = TEXTS_KEPT) -> Path:
    """Takes the files as they are today, and writes down which they are. Results made with older ones do not count for these."""
    source, folder = sources(file)[name], kept / name
    if any((folder / each).exists() for each in source["files"]):
        raise SystemExit(f"{folder} has files. Move them somewhere safe first: they may be impossible to get again.")
    before, made = file.read_text("utf-8"), ""
    start = before.index(f"[{name}]")
    end = before.find("\n[", before.index(f"[{name}.files]")) % (len(before) + 1)
    part = before[start:end]
    for each in source["files"]:
        print(f"{name}: {each}")
        made = max(made, fetch(source["from"] + each, folder / each))
        part = re.sub(rf'^"{re.escape(each)}" = ".*"', f'"{each}" = "{sha256(folder / each)}"', part, flags=re.M)
    part = re.sub(r'^got = ".*"', f'got = "{date.today()}"', part, flags=re.M)
    part = re.sub(r'^made = ".*"', f'made = "{made}"', part, flags=re.M)
    file.write_text(before[:start] + part + before[end:], "utf-8", newline="\n")
    return text(name, file, kept)
