"""Generation regression checks with real Lean and the ledger's actual schema."""
from __future__ import annotations

import json
import os
import shutil
import sqlite3
from pathlib import Path

import pytest

import mlip_distill_atlas
import regime_gate_flywheel

REPO = Path(__file__).resolve().parents[1]
PACKAGES = json.loads((REPO / "lean-spec/lake-manifest.json").read_text(encoding="utf-8"))["packages"]
ATLAS = next(p["rev"] for p in PACKAGES if p["name"] == "atlas")
MATHLIB = next(p["rev"] for p in PACKAGES if p["name"] == "mathlib")
HISTORICAL_ATLAS = "c5a10f1a95de31e5476484c8bb3856ee7f164ea0"


@pytest.fixture(params=[mlip_distill_atlas, regime_gate_flywheel])
def writer(request, tmp_path, monkeypatch):
    module = request.param
    monkeypatch.setattr(module, "_REPO", tmp_path)
    monkeypatch.setattr(module, "LEAN_OUT", tmp_path / "proofs")
    monkeypatch.setattr(module, "REPORT", tmp_path / "report.md")
    monkeypatch.setattr(module, "SEED", tmp_path / "seed.sql")
    # A neutral comparison gives the regime gate a true certificate without
    # needing a fitted reference family. A small change still gives the atlas
    # distinct integer errors and hence a theorem to put in its seed.
    for variant, error in (("baseline", 1.0), ("distill_accuracy", 0.995)):
        cell = tmp_path / "cells" / variant / "energy_volume" / "model" / "cell_result.json"
        cell.parent.mkdir(parents=True)
        cell.write_text(json.dumps({"accuracy": {"error": error, "error_unit": "eV"}}))
    return module, [f"test={tmp_path / 'cells'}"]


def test_seed_uses_current_revision_and_preserves_historical_identity(writer):
    if shutil.which("lean") is None and os.environ.get("REQUIRE_LEAN") != "1":
        pytest.skip("lean toolchain not on PATH")
    module, args = writer
    assert module.main(args) == 0
    seed = module.SEED.read_text()
    assert ATLAS in seed
    assert MATHLIB in seed
    schema = (REPO / "glim-think/migrations/0010_atlas_theorems.sql").read_text()
    with sqlite3.connect(":memory:") as db:
        db.executescript(schema)
        db.executescript(seed.replace(ATLAS, HISTORICAL_ATLAS))
        db.executescript(seed)
        db.executescript(seed)
        counts = dict(db.execute("SELECT revision, count(*) FROM atlas_theorems GROUP BY revision"))
        assert counts.keys() == {HISTORICAL_ATLAS, ATLAS}
        assert counts[ATLAS] == counts[HISTORICAL_ATLAS] > 0
        assert db.execute("SELECT DISTINCT status FROM atlas_theorems").fetchall() == [("verified",)]


def test_unreadable_override_path_refuses_generation(writer, monkeypatch):
    module, args = writer
    lstat = Path.lstat

    def unreadable(path):
        if path.name == "package-overrides.json":
            raise PermissionError("cannot traverse .lake")
        return lstat(path)

    monkeypatch.setattr(Path, "lstat", unreadable)
    monkeypatch.setattr(module, "require_lean_toolchain", lambda _: pytest.fail("unchecked override accepted"))
    assert module.main(args) == 2
    assert not module.SEED.exists()


def test_missing_manifest_does_not_write_evidence(writer, tmp_path, monkeypatch):
    module, args = writer
    monkeypatch.setattr(module, "LEAN_SPEC", tmp_path)
    assert module.main(args) == 2
    assert not module.SEED.exists()
    assert not module.REPORT.exists()
    assert not module.LEAN_OUT.exists()


@pytest.mark.parametrize("invalid", [
    "stale", "duplicate", "malformed", "missing_mathlib", "path", "shadow",
    "override", "missing_version", "unsupported_version",
])
def test_bad_manifest_does_not_write_evidence(invalid, writer, tmp_path, monkeypatch):
    module, args = writer
    source = REPO / "lean-spec"
    config = (source / "lakefile.toml").read_text(encoding="utf-8")
    data = json.loads((source / "lake-manifest.json").read_text(encoding="utf-8"))
    atlas = next(p for p in data["packages"] if p["name"] == "atlas")
    if invalid == "stale":
        atlas["rev"] = atlas["inputRev"] = HISTORICAL_ATLAS
    elif invalid == "duplicate":
        data["packages"].append({**atlas, "name": "Atlas"})
    elif invalid == "malformed":
        atlas["rev"] = "main"
    elif invalid == "missing_mathlib":
        data["packages"] = [p for p in data["packages"] if p["name"] != "mathlib"]
    elif invalid == "path":
        config = config.replace('name = "atlas"', 'name = "atlas"\npath = "../atlas-dev"')
    elif invalid == "shadow":
        (tmp_path / "lakefile.lean").write_text("import Lake\n", encoding="utf-8")
    elif invalid == "override":
        overrides = tmp_path / ".lake" / "package-overrides.json"
        overrides.parent.mkdir()
        overrides.write_text("{}", encoding="utf-8")
    elif invalid == "missing_version":
        del data["version"]
    else:
        data["version"] = "99.0.0"
    (tmp_path / "lakefile.toml").write_text(config, encoding="utf-8")
    (tmp_path / "lake-manifest.json").write_text(json.dumps(data), encoding="utf-8")
    monkeypatch.setattr(module, "LEAN_SPEC", tmp_path)
    monkeypatch.setattr(module, "require_lean_toolchain", lambda _: pytest.fail("invalid pins accepted"))
    assert module.main(args) == 2
    assert not module.SEED.exists()
    assert not module.LEAN_OUT.exists()


def test_toolchain_mismatch_does_not_write_evidence(writer, monkeypatch):
    module, args = writer
    # Simulate only the version probe so CI needs just one Lean installation.
    import lean_evidence

    run = lean_evidence.subprocess.run

    def mismatched_version(command, **kwargs):
        if command == ["lean", "--version"]:
            return lean_evidence.subprocess.CompletedProcess(command, 0, "Lean (version 0.0.0, Release)", "")
        return run(command, **kwargs)

    monkeypatch.setattr(lean_evidence.subprocess, "run", mismatched_version)
    assert module.main(args) == 2
    assert not module.SEED.exists()
    assert not module.LEAN_OUT.exists()


def test_failed_atlas_proof_preserves_previous_artifacts(tmp_path, monkeypatch):
    module = mlip_distill_atlas
    monkeypatch.setattr(module, "LEAN_OUT", tmp_path / "proofs")
    monkeypatch.setattr(module, "SEED", tmp_path / "seed.sql")
    monkeypatch.setattr(module, "REPORT", tmp_path / "report.md")
    module.LEAN_OUT.mkdir()
    old_files = [module.LEAN_OUT / "test.lean", module.SEED, module.REPORT]
    for path in old_files:
        path.write_text("previous evidence", encoding="utf-8")
    cells = [module.Cell("test", "baseline", "row", "model", 1.0, "eV", None, None, 0, 0),
             module.Cell("test", "distill_accuracy", "row", "model", 0.5, "eV", None, None, 0, 0)]
    monkeypatch.setattr(module, "_load", lambda *_: cells)
    monkeypatch.setattr(module, "require_lean_toolchain", lambda _: None)
    monkeypatch.setattr(module.subprocess, "run", lambda cmd, **_: module.subprocess.CompletedProcess(cmd, 1, "", "failure"))
    assert module.main(["test=unused"]) == 1
    assert all(path.read_text(encoding="utf-8") == "previous evidence" for path in old_files)
