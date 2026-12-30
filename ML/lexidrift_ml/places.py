"""Where everything is, and the one version number."""

import hashlib
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ML = ROOT / "ML"
DOWNLOAD = ML / "model" / "download"
CHECKPOINTS = ML / "model" / "checkpoints"
RELEASED = ML / "model" / "released"
TEXTS = ML / "texts"
TEXTS_KEPT = ROOT / "data" / "download"
SYNTHETIC = ROOT / "data" / "synthetic"


def version() -> str:
    """The version of the app. `Cargo.toml` is the only place that has it."""
    return tomllib.loads((ROOT / "Cargo.toml").read_text("utf-8"))["workspace"]["package"]["version"]


def recipe(name: str) -> dict:
    return tomllib.loads((ML / "recipes" / f"{name}.toml").read_text("utf-8"))


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def in_repo(path: Path) -> bool:
    return path.resolve().is_relative_to(ROOT)
