#!/usr/bin/env python3
"""Keep retired local-agent inventory out of the public repository.

The local-installation scanner and its Atlas gallery were removed after they
published operational path inventory. This check makes that removal a durable
boundary: reintroducing the scanner, its generated public assets, or its build
helpers fails CI instead of silently republishing local state.
"""
from __future__ import annotations

import subprocess
from pathlib import Path
from typing import Iterable

ROOT = Path(__file__).resolve().parents[2]

RETIRED_PREFIXES = (
    "lupine-wiki/",
    "atlas/atlas-view/apps/web/public/generated/lupine-wiki/",
    "atlas/atlas-view/apps/web/public/sphere-grid.",
)
RETIRED_PATHS = frozenset(
    {
        "atlas/atlas-view/apps/web/public/gallery/snapshots/lupine_sphere_grid.jpg",
        "atlas/atlas-view/tools/generate-sphere-grid-gallery.mjs",
        "atlas/atlas-view/tools/verify-sphere-grid-gallery.mjs",
        "atlas/atlas-view/tools/sphere-grid-label-policy.mjs",
        "atlas/atlas-view/tools/sphere-grid-label-policy.test.mjs",
    }
)


def _normalized(path: str) -> str:
    return path.replace("\\", "/").casefold()


def find_violations(paths: Iterable[str]) -> list[str]:
    """Return tracked paths that cross the retired agent-artifact boundary."""
    violations: list[str] = []
    for path in paths:
        normalized = _normalized(path)
        components = normalized.split("/")
        if (
            ".worktrees" in components
            or normalized in RETIRED_PATHS
            or normalized.startswith(RETIRED_PREFIXES)
        ):
            violations.append(path)
    return violations


def tracked_paths(root: Path = ROOT) -> list[str]:
    output = subprocess.run(
        ["git", "ls-files", "-z"], cwd=root, check=True, capture_output=True
    ).stdout
    return [
        path
        for path in output.decode("utf-8", errors="surrogateescape").split("\0")
        if path
    ]


def main() -> int:
    violations = find_violations(tracked_paths())
    if violations:
        print("Retired local-agent inventory artifacts are tracked:")
        for path in violations:
            print(f"  {path}")
        return 1
    print("Public agent-artifact boundary: OK")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
