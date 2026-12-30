"""Gets the base model a recipe names, and checks that it is exactly that one."""

import urllib.request
from pathlib import Path

from .places import DOWNLOAD, sha256


def base(recipe: dict) -> Path:
    """The folder with the base model. Does not download."""
    folder = DOWNLOAD / recipe["name"]
    for name, expected in recipe["base"]["files"].items():
        if not (folder / name).is_file():
            raise SystemExit(f"{name} is missing. First run: python ML/lexi.py download")
        if sha256(folder / name) != expected:
            raise SystemExit(f"{folder / name} is not the file the recipe names. Delete it and download it again.")
    return folder


def download(recipe: dict) -> Path:
    source, folder = recipe["base"], DOWNLOAD / recipe["name"]
    folder.mkdir(parents=True, exist_ok=True)
    for name, expected in source["files"].items():
        if (folder / name).is_file() and sha256(folder / name) == expected:
            continue
        print(f"{source['from']}: {name}")
        url = f"https://huggingface.co/{source['from']}/resolve/{source['revision']}/{name}"
        part = folder / f"{name}.part"
        urllib.request.urlretrieve(url, part)
        if sha256(part) != expected:
            part.unlink()
            raise SystemExit(f"{name} is not the file the recipe names. Nothing was kept.")
        part.replace(folder / name)
    return base(recipe)
