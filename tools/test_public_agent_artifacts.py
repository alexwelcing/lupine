"""Tests for the retired public agent-artifact boundary."""
from __future__ import annotations

import contextlib
import importlib.util
import io
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / ".github" / "scripts" / "public_agent_artifact_check.py"
_spec = importlib.util.spec_from_file_location("public_agent_artifact_check", SCRIPT)
checker = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(checker)


class PathPolicyTests(unittest.TestCase):
    def test_retired_scanner_tree_is_rejected(self):
        paths = ["lupine-wiki/Cargo.toml", "lupine-wiki/src/scanner.rs"]
        self.assertEqual(checker.find_violations(paths), paths)

    def test_public_scanner_outputs_and_generators_are_rejected(self):
        paths = [
            "atlas/atlas-view/apps/web/public/generated/lupine-wiki/catalog.json",
            "atlas/atlas-view/apps/web/public/sphere-grid.labels.json",
            "atlas/atlas-view/tools/generate-sphere-grid-gallery.mjs",
            "atlas/atlas-view/tools/verify-sphere-grid-gallery.mjs",
            "atlas/atlas-view/tools/sphere-grid-label-policy.mjs",
        ]
        self.assertEqual(checker.find_violations(paths), paths)

    def test_worktree_components_are_rejected_even_for_binary_files(self):
        paths = [
            ".worktrees/task-123/output.json",
            "nested/.WORKTREES/task-456/blob.bin",
            r"nested\.worktrees\task-789\artifact.dat",
        ]
        self.assertEqual(checker.find_violations(paths), paths)

    def test_unrelated_atlas_and_research_paths_are_allowed(self):
        paths = [
            "atlas/atlas-view/apps/web/public/nist/catalog.json",
            "atlas/atlas-view/tools/verify-gallery.mjs",
            "lupine/README.md",
        ]
        self.assertEqual(checker.find_violations(paths), [])


class RepositoryTests(unittest.TestCase):
    def test_repository_head_passes(self):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = checker.main()
        self.assertEqual(code, 0, out.getvalue())


if __name__ == "__main__":
    unittest.main()
