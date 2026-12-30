"""Gets the base model a recipe names, and checks that it is exactly that one."""

import shutil
import urllib.request
from email.utils import parsedate_to_datetime
from pathlib import Path

from .places import DOWNLOAD, sha256


def fetch(url: str, to: Path, expected: str = "", why: str = "") -> str:
    """Downloads one file, and keeps it only if it is the expected one. Returns the day the server says it was made."""
    to.parent.mkdir(parents=True, exist_ok=True)
    part = to.with_name(f"{to.name}.part")
    with urllib.request.urlopen(url, timeout=60) as answer, part.open("wb") as file:
        shutil.copyfileobj(answer, file)
        size, made = answer.headers["Content-Length"], answer.headers["Last-Modified"]
    whole = answer.headers["Content-Encoding"] or not size or part.stat().st_size == int(size)
    if not whole or (expected and sha256(part) != expected):
        part.unlink()
        raise SystemExit(f"{to.name} is not the expected file. Nothing was kept. {why}".strip())
    part.replace(to)
    return str(parsedate_to_datetime(made).date()) if made else ""


def folder_of(recipe: dict) -> Path:
    """Recipes with the same base model can share one folder."""
    return DOWNLOAD / recipe["base"].get("folder", recipe["name"])


def base(recipe: dict) -> Path:
    """The folder with the base model. Does not download."""
    folder = folder_of(recipe)
    for name, expected in recipe["base"]["files"].items():
        if not (folder / name).is_file():
            raise SystemExit(f"{name} is missing. First run: python ML/lexi.py download")
        if sha256(folder / name) != expected:
            raise SystemExit(f"{folder / name} is not the file the recipe names. Delete it and download it again.")
    return folder


def download(recipe: dict) -> Path:
    source, folder = recipe["base"], folder_of(recipe)
    for name, expected in source["files"].items():
        if (folder / name).is_file() and sha256(folder / name) == expected:
            continue
        print(f"{source['from']}: {name}")
        fetch(f"https://huggingface.co/{source['from']}/resolve/{source['revision']}/{name}", folder / name, expected)
    return base(recipe)
