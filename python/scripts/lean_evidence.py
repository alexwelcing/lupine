"""Load the Lean evidence pins from this checkout (never from the caller's cwd)."""
from __future__ import annotations

import json
import re
import subprocess
from dataclasses import dataclass
from pathlib import Path

LEAN_SPEC = Path(__file__).resolve().parents[2] / "lean-spec"
GIT_SHA = r"[0-9a-f]{40}"
_REPOS = {
    "atlas": "https://github.com/facebookresearch/atlas-lean",
    "mathlib": "https://github.com/leanprover-community/mathlib4",
}


class ProvenanceError(ValueError):
    """The build inputs do not establish the requested evidence provenance."""


@dataclass(frozen=True)
class LeanEvidencePins:
    atlas_revision: str
    mathlib_revision: str

    def seed_header(self) -> str:
        # The ledger's revision column is the ATLAS revision. Keep the paired
        # Mathlib pin with the new seed without changing historical identities.
        return f"-- atlas_revision: {self.atlas_revision}\n-- mathlib_revision: {self.mathlib_revision}\n"


def _unique_keys(pairs: list[tuple[str, object]]) -> dict[str, object]:
    result: dict[str, object] = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"duplicate Lake manifest key: {key}")
        result[key] = value
    return result


def _require_absent(path: Path) -> None:
    # exists() can suppress lookup errors; only a missing entry is safe here.
    try:
        path.lstat()
    except FileNotFoundError:
        return
    except OSError as exc:
        raise ProvenanceError(f"cannot inspect Lake override path {path}: {exc}") from exc
    raise ProvenanceError(f"unsupported Lake override: {path}")


def load_pins(lean_spec: Path = LEAN_SPEC) -> LeanEvidencePins:
    """Require the resolved manifest to match both direct Lake declarations."""
    _require_absent(lean_spec / "lakefile.lean")
    _require_absent(lean_spec / ".lake" / "package-overrides.json")
    try:
        try:
            import tomllib
        except ImportError:
            import tomli as tomllib  # Python 3.10
        manifest = json.loads((lean_spec / "lake-manifest.json").read_text(encoding="utf-8"),
                              object_pairs_hook=_unique_keys)
        if manifest["version"] not in ("1.2.0", "1.3.0"):
            raise ValueError("unsupported Lake manifest version")
        config = tomllib.loads((lean_spec / "lakefile.toml").read_text(encoding="utf-8"))
        packages = manifest["packages"]
        requires = config["require"]
        if not all(isinstance(items, list) and all(isinstance(p, dict) for p in items)
                   for items in (packages, requires)):
            raise TypeError("expected arrays of Lake packages and requirements")
    except (OSError, ValueError, KeyError, TypeError, ImportError) as exc:
        raise ProvenanceError(f"cannot read reviewed Lake pins from {lean_spec}: {exc}") from exc

    revisions = {}
    for name, url in _REPOS.items():
        # Lake called the package `Atlas` before the 4.35 upgrade.
        aliases = ("Atlas", "atlas") if name == "atlas" else (name,)
        resolved = [p for p in packages if p.get("name") in aliases or p.get("url") == url]
        declared = [p for p in requires if p.get("name") in aliases or p.get("git") == url]
        if len(resolved) != 1 or len(declared) != 1:
            raise ProvenanceError(f"expected exactly one {name} pin in Lake manifest and config")
        pkg, requirement = resolved[0], declared[0]
        rev = pkg.get("rev")
        if (not isinstance(rev, str) or not re.fullmatch(GIT_SHA, rev)
                or pkg.get("type") != "git" or pkg.get("url") != url
                or pkg.get("inputRev") != rev or pkg.get("inherited") is not False
                or "path" in requirement
                or pkg.get("subDir") is not None or requirement.get("subDir") is not None
                or pkg.get("name") not in aliases or requirement.get("name") != pkg.get("name")
                or requirement.get("git") != url or requirement.get("rev") != rev):
            raise ProvenanceError(f"{name} manifest pin does not match the direct git pin in lakefile.toml")
        revisions[name] = rev
    return LeanEvidencePins(revisions["atlas"], revisions["mathlib"])


def require_lean_toolchain(lean_spec: Path) -> None:
    """Do not certify evidence with an overridden or missing Lean release."""
    try:
        toolchain = (lean_spec / "lean-toolchain").read_text(encoding="utf-8").strip()
        expected = re.fullmatch(r"leanprover/lean4:v([0-9]+\.[0-9]+\.[0-9]+)", toolchain)
        if not expected:
            raise ProvenanceError(f"expected a pinned Lean release in {lean_spec / 'lean-toolchain'}")
        result = subprocess.run(["lean", "--version"], cwd=lean_spec, check=True,
                                capture_output=True, text=True, timeout=30)
    except (OSError, UnicodeError, subprocess.SubprocessError) as exc:
        raise ProvenanceError(f"cannot confirm the pinned Lean toolchain: {exc}") from exc
    if not result.stdout.startswith(f"Lean (version {expected[1]},"):
        raise ProvenanceError(f"Lean toolchain mismatch: expected {toolchain}, got {result.stdout.strip()}")
