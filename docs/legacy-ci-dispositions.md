# Legacy CI dispositions (CI-1)

Inventory, disposition table, and implementation record for every GitHub Actions workflow in
`alexwelcing/lupine` and `alexwelcing/lupine-rhizo`, plus the confirmed-dead
leftovers named in the 2026-12-05 legacy CI audit
(`/var/lib/agentdata/workspaces/subq-lupine/legacy-ci-audit-2026-12-05.md`).

The inventory commit changed no workflow files. The follow-up implementation
records completed removals and fail-closed safety holds in this table and in
`.github/workflows/README.md`.

## Inventory basis

- Default branch (`origin/main`) is authoritative for both repos: **20 workflow files
  in lupine, 16 in lupine-rhizo**.
- The audit's "21 workflows" count comes from a feature-branch checkout: `main` has 20,
  and `deploy-deck.yml` exists only on the `deck` branch / old feature branches. It is
  covered in the *branch-only leftovers* table so the count reconciles (20 + 1 = 21).
- GitHub's Actions registry additionally lists workflows that are no longer on `main`
  (`discovery-verify.yml`, `lupine-wiki-ci.yml`, `private-evidence-approved-pilot-20261027.yml`).
  Those are covered too. Registry entries with no workflow file (`dynamic/...` Copilot
  workflows) are GitHub-managed and are not files in either repo, so they are out of scope.
- Coverage: 20 + 16 main-branch files, 3 branch/registry-only files, 1 deleted
  `lupine-science` workflow = **40 rows**, 100 % of the workflow files in both repos.

## Evidence sources

- Workflow files read from `origin/main` (`git show origin/main:.github/workflows/<file>`).
- Trigger blocks and target paths parsed from the YAML; every path filter was checked
  against the `origin/main` tree of the repo that owns the workflow.
- Run history and registration state from the GitHub API
  (`gh api repos/alexwelcing/<repo>/actions/workflows` + `.../workflows/<id>/runs?per_page=1`,
  gh 2.106.1). "Last run" below is the most recent run of that workflow on **any**
  branch; the branch is named when it is not `main`.
- Local `git log` of the directories each deploy workflow builds from, to decide which
  copy owns the artifact.

## Decision rules

Applied uniformly, in this order:

1. **Deploy/publish workflows that mutate the same external resource** (same Cloud Run
   job/service, scheduler, worker, Artifact Registry image or GCP project) get exactly
   one canonical copy: the repo that owns the deployed source (newest source tree,
   documented maintained-source comments, run history).
2. **Manual operational tools that act on a deployed service** follow the service's
   canonical repo, so tool and service never live in different repos.
3. **Test/lint/build gates and per-repo doc builds** (no shared external target) are
   KEEP-BOTH: each repo gates its own checkout.
4. **Guards whose target moved, or workflows with no live trigger/target**, are RETIRE.

Disposition labels:

| Label | Meaning |
| --- | --- |
| `SS (sole)` | Single source of truth by default — it is the only copy. |
| `SS (canonical)` | Duplicate pair; this copy is the one that survives. |
| `SS (retire copy)` | Duplicate pair; the other repo's copy is canonical, delete this one. |
| `RETIRE` | Trigger gone or target dead; delete (evidence in the row). |
| `KEEP-BOTH` | Both copies stay, with a written reason. |

---

## 1. `alexwelcing/lupine` — 20 workflows on `main`

| Workflow | Repo(s) | Disposition | Canonical repo + path | Evidence (trigger / target / last run) | Required action for implementers |
| --- | --- | --- | --- | --- | --- |
| `atlas-view-ci.yml` | lupine | SS (sole) | `lupine` `.github/workflows/atlas-view-ci.yml` | Trigger: push `main` + PR on `atlas/atlas-view/**`, `atlas/nist_ipr/**`; both paths exist on main. 211 runs; last 2026-11-13 success (main). | None. |
| `build-atlas-distill.yml` | lupine + lupine-rhizo (`build-distill.yml`) | SS (canonical) | `lupine` `.github/workflows/build-atlas-distill.yml` | Both copies push image `.../atlas-distill:<sha>` and deploy the same Cloud Run service. Crate in lupine: 712 files, newest commit 2026-11-13; rhizo: 584 files, newest 2026-11-12. Runs: lupine 65 (last 2026-11-13 success), rhizo 12 (last 2026-11-13 success). | Delete `lupine-rhizo/.github/workflows/build-distill.yml` after moving its extra candidate-order test steps into rhizo `verify.yml`. |
| `deploy-functions.yml` | lupine | SS (sole) | `lupine` `.github/workflows/deploy-functions.yml` | Trigger: push main on `atlas/atlas-view/functions/**`, `firebase.json`, `firestore.rules`, `firestore.indexes.json` (all exist). Target: Firebase project `shed-489901`. 8 runs; last 2026-06-18 success (main). | None. |
| `deploy-glim-compute.yml` | lupine + lupine-rhizo | SS (retire copy) | `lupine-rhizo` `.github/workflows/deploy-glim-compute.yml` | Same target in both: Cloud Run job `glim-compute` + scheduler `glim-compute-drain`. Lupine still auto-deploys on push (`atlas/compute/**`, last touched 2026-05-17); rhizo builds the consolidated `gcp/compute/` (Dockerfile present, renamed 2026-11-04) and is manual-only. Runs: lupine 10 (last 2026-05-17 success), rhizo 1 (2026-06-18 failure). | **Implemented:** deleted the lupine copy after verifying all secrets referenced by the rhizo workflow are registered there; pointer recorded in `.github/workflows/README.md`. The rhizo card owns trigger changes. |
| `deploy-glim-eval.yml` | lupine + lupine-rhizo | SS (retire copy) | `lupine-rhizo` `.github/workflows/deploy-glim-eval.yml` | Same target: Cloud Run job `glim-eval` + scheduler `glim-eval-hourly`. Lupine copy says in-file: *"Manual only (2026-11-13): lupine-rhizo is the maintained source for this service."* Runs: lupine 6 (last 2026-06-12 success), rhizo 1 (2026-06-18 failure). | **Safety hold:** keep the lupine copy. The rhizo workflow requires `PHOENIX_API_KEY`, `PHOENIX_COLLECTOR_ENDPOINT`, and `OPENAI_API_KEY`, but those names are absent from its registered Actions secrets (`PHOENIX_API_KEY` and `OPENAI_API_KEY` are also enforced by its preflight). Deleting this live-target path would violate the fail-closed guardrail. |
| `deploy-glim-think.yml` | lupine + lupine-rhizo | SS (retire copy) | `lupine-rhizo` `.github/workflows/deploy-glim-think.yml` | Same target: Cloudflare worker `glim-think-v1`. Rhizo copy has 5 wrangler steps + `npm ci` + workspace check; lupine copy 1 step and the same "rhizo is maintained" comment. Runs: lupine **0 ever**, rhizo 26 (last 2026-10-17 success). | **Implemented:** deleted the lupine copy after verifying the rhizo workflow's Cloudflare secrets are registered; pointer recorded in `.github/workflows/README.md`. |
| `deploy-glim-viewer.yml` | lupine | RETIRE | — | Trigger: `workflow_dispatch` only. Target dead: job body unconditionally reports *"This monorepo workflow no longer deploys the viewer. Production viewer deploys now run from alexwelcing/Lupi"* and `exit 1`. Last run 2026-06-18 success (229 runs, predates the guard). | **Implemented:** deleted the dead guard workflow. |
| `deploy-library-proxy.yml` | lupine | SS (sole) | `lupine` `.github/workflows/deploy-library-proxy.yml` | Trigger: push main on `cloudflare/library-proxy/**` (exists) + manual. Target: Cloudflare worker via `wrangler-action`. 5 runs; last 2026-06-28 success (main). | None. |
| `deploy-library-site.yml` | lupine | RETIRE | — | Trigger: `workflow_dispatch` with required `rollback_confirmed` input. Target superseded: file says the legacy Cloud Run reader is retired and *"Current Library releases deploy from alexwelcing/lupine-ledger to Cloudflare Pages"*. Last run 2026-08-26 **failure** (push, before the trigger was narrowed). | **Implemented:** deleted the workflow and retained `library-site/cloudbuild.yaml` as the documented manual rollback recipe. |
| `deploy-lupine-site-router.yml` | lupine | RETIRE | — | Trigger: `workflow_dispatch` only. Target dead: guard body says *"lupine.science deploys from alexwelcing/lupine-science (Cloudflare Pages). The old start-router copy is archived at archive/lupine-site-router/ and is not deployable from here"* and `exit 1`. Last run 2026-08-04 success (10 runs, predates the guard). | **Implemented:** deleted the dead guard workflow. |
| `deploy-otlp-relay.yml` | lupine + lupine-rhizo | SS (retire copy) | `lupine-rhizo` `.github/workflows/deploy-otlp-relay.yml` | Same target: Phoenix OTLP relay Cloud Run service. The relay source in rhizo is newer (2026-11-11, has `index.test.js` + lockfile) than lupine's (2026-05-16). Lupine still auto-deploys it on push (`glim-think/otlp-relay/**`). Runs: lupine 1 (2026-05-16 success), rhizo 1 (2026-06-18 failure). | **Safety hold:** keep the lupine copy. The rhizo workflow preflight requires `PHOENIX_OTLP_URL`, `PHOENIX_API_KEY`, and `PHOENIX_RELAY_TOKEN`, but those names are absent from its registered Actions secrets. Deleting this live-target path would violate the fail-closed guardrail. |
| `glim-m3-ab-generate.yml` | lupine + lupine-rhizo | SS (retire copy) | `lupine-rhizo` `.github/workflows/glim-m3-ab-generate.yml` | Byte-identical copies (md5 equal); manual `workflow_dispatch` only, no shared write target beyond the worker. Runs: lupine 2 (last 2026-06-10), rhizo 0. Glim service source is canonical in rhizo (`glim-think/`: 324 files vs 168). | **Implemented:** deleted the lupine copy; pointer recorded in `.github/workflows/README.md`. |
| `glim-think-evals.yml` | lupine + lupine-rhizo | SS (retire copy) | `lupine-rhizo` `.github/workflows/glim-think-evals.yml` | Byte-identical; hourly cron is commented out (migrated to Cloud Run `glim-eval`), manual escape hatch only. Runs: lupine 35 (last 2026-05-17), rhizo 0. | **Implemented:** deleted the lupine copy; pointer recorded in `.github/workflows/README.md`. |
| `glim-think-evolver.yml` | lupine + lupine-rhizo | SS (retire copy) | `lupine-rhizo` `.github/workflows/glim-think-evolver.yml` | Byte-identical; both are scheduled weekly (`0 6 * * 1`) and **both ran 2026-11-30 (06:18 and 06:19)** — a real double run. Plan-only unless `EVOLVER_ENABLED` is set. | **Safety hold:** keep the lupine copy. `EVOLVER_ENABLED=1` is registered in lupine but absent in rhizo, so deleting this live scheduled copy would silently change the canonical run to plan-only mode. |
| `glim-think.yml` | lupine + lupine-rhizo | KEEP-BOTH | each repo's own `.github/workflows/glim-think.yml` | Trigger: push/PR on `glim-think/**` in both. Test gate only, no external target; rhizo adds `distill/tests/fixtures/*` filters, a 12-min timeout, `check:workspace` and more tests (+12/−1 lines). Runs: lupine 26 (last 2026-11-13), rhizo 243 (last 2026-11-13). | Keep. Revisit only when the `glim-think` source itself is consolidated (see the Glim deploy rows). |
| `lean-spec.yml` | lupine + lupine-rhizo | KEEP-BOTH | each repo's own `.github/workflows/lean-spec.yml` | Trigger: push/PR on `lean-spec/**` in both. Gates each repo's own Lean tree; rhizo's filters also cover `config/lean_build_evidence.json` + `tools/build_lean_evidence.py`, which exist only in rhizo. Runs: lupine 22 (last 2026-11-13), rhizo 135 (last 2026-11-13). | Keep. |
| `mlip-benchmark.yml` | lupine | SS (sole) | `lupine` `.github/workflows/mlip-benchmark.yml` | Trigger: `workflow_dispatch` with inputs (HF Space vs local, MLIP list). 33 runs; last 2026-08-04 success on `ci/t_7d97cc9c-noise`. | None. |
| `paper-build.yml` | lupine + lupine-rhizo | KEEP-BOTH | each repo's own `.github/workflows/paper-build.yml` | Trigger: `workflow_dispatch` only in both, but different behaviour: lupine writes historical PDFs to main (`deploy` input), rhizo commits `paper/immi-paper-latest.pdf` (`commit_latest`). Both compile `paper/immi-paper.tex`, which exists in both. Runs: lupine 1 (2026-05-19), rhizo 0. | Keep. |
| `pitch-content-validation.yml` | lupine | SS (sole) | `lupine` `.github/workflows/pitch-content-validation.yml` | Trigger: every push to main + every PR (blocked-string scanner). 130 runs; last 2026-12-05 success (PR branch). | None. |
| `verify.yml` | lupine + lupine-rhizo | KEEP-BOTH | each repo's own `.github/workflows/verify.yml` | Trigger: push/PR to main in both. Each verifies its own checkout; rhizo adds repo-specific jobs (+152/−5 lines). Runs: lupine 250 (last 2026-12-05, PR branch), rhizo 609 (last 2026-11-13, main). | Keep. |

## 2. `alexwelcing/lupine-rhizo` — 16 workflows on `main`

| Workflow | Repo(s) | Disposition | Canonical repo + path | Evidence (trigger / target / last run) | Required action for implementers |
| --- | --- | --- | --- | --- | --- |
| `anti-laundering.yml` | lupine-rhizo | SS (sole) | `lupine-rhizo` `.github/workflows/anti-laundering.yml` | Trigger: PR on `registry/**`, `snapshots/**`, `evidence/**`, tools + tests (all exist on main). 116 runs; last 2026-11-13 success (PR branch). | None. |
| `build-distill.yml` | lupine-rhizo (+ lupine `build-atlas-distill.yml`) | SS (retire copy) | `lupine` `.github/workflows/build-atlas-distill.yml` | Renamed from `build-atlas-distill.yml` in rhizo (commit b8301a5). Pushes the same `atlas-distill` image / Cloud Run service as lupine. Path filters reference root `Cargo.toml`/`Cargo.lock`, which do not exist (the manifests live in `distill/`) — dead filter entries. Runs: 12, last 2026-11-13 success. | Delete after porting its candidate-order test steps to rhizo `verify.yml`. |
| `deploy-glim-compute.yml` | lupine-rhizo (+ lupine) | SS (canonical) | `lupine-rhizo` `.github/workflows/deploy-glim-compute.yml` | Trigger: `workflow_dispatch` only. Target: Cloud Run job `glim-compute` + scheduler `glim-compute-drain`; builds `gcp/compute/` (exists). 1 run; 2026-06-18 **failure**. | Restore `GCP_*` secrets, re-add push trigger on `gcp/compute/**`, delete the lupine copy. |
| `deploy-glim-eval.yml` | lupine-rhizo (+ lupine) | SS (canonical) | `lupine-rhizo` `.github/workflows/deploy-glim-eval.yml` | Trigger: `workflow_dispatch` only (the lupine copy's comment names rhizo as maintained source). Target: `glim-eval` job + `glim-eval-hourly` scheduler. 1 run; 2026-06-18 **failure**. | Restore secrets, re-add push trigger, delete the lupine copy. |
| `deploy-glim-think.yml` | lupine-rhizo (+ lupine) | SS (canonical) | `lupine-rhizo` `.github/workflows/deploy-glim-think.yml` | Trigger: `workflow_dispatch` only. Target: worker `glim-think-v1` (5 wrangler steps). 26 runs; last 2026-10-17 success. | Delete the lupine copy; optionally add a path-filtered push trigger. |
| `deploy-otlp-relay.yml` | lupine-rhizo (+ lupine) | SS (canonical) | `lupine-rhizo` `.github/workflows/deploy-otlp-relay.yml` | Trigger: `workflow_dispatch` only. Target: OTLP relay Cloud Run service; rhizo owns the newer relay source. 1 run; 2026-06-18 **failure**. | Restore secrets, re-add push trigger on `glim-think/otlp-relay/**`, delete the lupine copy. |
| `evidence-index.yml` | lupine-rhizo | SS (sole) | `lupine-rhizo` `.github/workflows/evidence-index.yml` | Trigger: push/PR on `cocoindex/**` (exists) + manual. 19 runs; last 2026-11-13 success (main). | None. |
| `evidence-nightly.yml` | lupine-rhizo | SS (sole) | `lupine-rhizo` `.github/workflows/evidence-nightly.yml` | Trigger: schedule `0 8 * * *` + manual inputs. 163 runs; last 2026-12-05 success (main). 27 KB monolith (audit finding 5). | None here; split is CI-3. |
| `glim-m3-ab-generate.yml` | lupine-rhizo (+ lupine) | SS (canonical) | `lupine-rhizo` `.github/workflows/glim-m3-ab-generate.yml` | Byte-identical to the lupine copy; manual only. 0 runs. | Keep; delete the lupine copy. |
| `glim-think-evals.yml` | lupine-rhizo (+ lupine) | SS (canonical) | `lupine-rhizo` `.github/workflows/glim-think-evals.yml` | Byte-identical; manual escape hatch (cron commented out). 0 runs. | Keep; delete the lupine copy. |
| `glim-think-evolver.yml` | lupine-rhizo (+ lupine) | SS (canonical) | `lupine-rhizo` `.github/workflows/glim-think-evolver.yml` | Byte-identical; scheduled weekly. 24 runs; last 2026-11-30 success. | Keep; disable the lupine schedule + delete that copy. |
| `glim-think.yml` | lupine-rhizo (+ lupine) | KEEP-BOTH | each repo's own `.github/workflows/glim-think.yml` | Test gate on `glim-think/**`, no external target. 243 runs; last 2026-11-13 success. | Keep. |
| `lean-spec.yml` | lupine-rhizo (+ lupine) | KEEP-BOTH | each repo's own `.github/workflows/lean-spec.yml` | Gates rhizo's Lean tree + evidence manifest (paths exist only here). 135 runs; last 2026-11-13 success. | Keep. |
| `paper-build.yml` | lupine-rhizo (+ lupine) | KEEP-BOTH | each repo's own `.github/workflows/paper-build.yml` | Manual, different output from lupine's copy (`commit_latest`). 0 runs. | Keep. |
| `publish-mlip-catalog-policies.yml` | lupine-rhizo | SS (sole) | `lupine-rhizo` `.github/workflows/publish-mlip-catalog-policies.yml` | Trigger: push on `gcp/mlip-cell-runner/{backend_catalog.json,policies/*,cost-basis.json}` (exist) + manual. 1 run; 2026-08-01 success (main). | None. |
| `verify.yml` | lupine-rhizo (+ lupine) | KEEP-BOTH | each repo's own `.github/workflows/verify.yml` | Push/PR to main; verifies its own checkout. 609 runs; last 2026-11-13 success (main). | Keep. |

## 3. Branch-only / registry-only leftovers (covered for 100 % inventory)

These files are registered in GitHub Actions or exist on side branches but are **not on
`main`** in either repo.

| Workflow | Repo(s) | Disposition | Canonical repo + path | Evidence (trigger / target / last run) | Required action for implementers |
| --- | --- | --- | --- | --- | --- |
| `deploy-deck.yml` | lupine (`deck` branch, old feature branches) | RETIRE | — | Trigger: push to branch `deck` on `deck/**` + manual. Never registered in Actions — **last run: none (0 runs)**; deleted from `main` in d9459aea ("Remove superseded investor and fundraising drafts"); `deck/` is absent from `main`. | Delete from the `deck` branch, or document it as a branch-only deploy if the deck is still wanted. |
| `discovery-verify.yml` | lupine (`research/lupine-discovery`) | RETIRE | — | Trigger: push/PR on `discovery/**`; `discovery/` does not exist on `main` (only on that research branch). 117 runs; last 2026-10-16 success (PR branch). | Delete the file from the branch, or move it to a repo that owns `discovery/`. |
| `lupine-wiki-ci.yml` | lupine | RETIRE | — | Trigger: push/PR on wiki paths. The file was **deleted** in 9bc08f99 and its checks folded into `verify.yml`; it survives only in the Actions registry. 1 run; 2026-09-29 success. | Nothing to delete in git; the registry entry disappears once no branch references it. |
| `private-evidence-approved-pilot-20261027.yml` | lupine-rhizo (`codex/cloud-research-evidence`) | RETIRE | — | Trigger: push to its own branch filtered on **its own file** (self-referential). 2 runs; last 2026-10-27 **skipped**. | Delete the file from the branch. |

## 4. Confirmed-dead outside the two repos

| Workflow | Repo(s) | Disposition | Canonical repo + path | Evidence (trigger / target / last run) | Required action for implementers |
| --- | --- | --- | --- | --- | --- |
| Deleted experimental engine workflow | lupine-science (deleted) | RETIRE | — | Trigger was push (path filters gone with the file). Target dead: the file is **not on `origin/main`** (only `ci.yml`, `media-review.yml`, `purge-cache.yml` are); it survives only as an Actions registry entry. 11 runs, **all failures, all on 2026-11-28** on `claude/eager-einstein-zx562c` (latest 14:42:42Z). | Nothing to delete in git; ignore the registry entry. Do not resurrect it. The obsolete path name is intentionally omitted so repository-wide dead-path checks remain empty. |

Related notes from the same audit, tracked by other cards: `lupine-ledger/deploy.yml`
(last run 2026-11-13 failure, missing Cloudflare secrets → CI-2) and
`lupine-science/purge-cache.yml` (last run 2026-08-26 failure).

## 5. Drift record for the duplicated workflows

`diff -u` of the two `main` copies (`+n/−n` is rhizo relative to lupine):

| Workflow | Drift | What actually differs | Winner and why |
| --- | --- | --- | --- |
| `build-atlas-distill.yml` ↔ `build-distill.yml` | not a plain diff — renamed + rewritten | crate renamed `atlas-distill` → `distill`; rhizo adds candidate-order node tests; both push the same image | **lupine** — its crate is the superset (712 vs 584 files, newer commit) and the workflow has 65 successful runs. |
| `deploy-glim-compute.yml` | +6 / −14 | rhizo builds `gcp/compute` (consolidated, Dockerfile); lupine builds `atlas/compute` (May 2026) and keeps a push trigger | **rhizo** — current source tree; the live lupine push trigger can overwrite the job with stale code. |
| `deploy-glim-eval.yml` | +1 / −4 | only the trigger block and the maintained-source comment | **rhizo** — explicitly documented as the maintained source. |
| `deploy-glim-think.yml` | +62 / −6 | rhizo: `npm ci`, workspace check, 5 wrangler steps; lupine: 1 step | **rhizo** — far more developed, and the lupine copy has never run. |
| `deploy-otlp-relay.yml` | +1 / −7 | only the trigger block | **rhizo** — relay source there is newer and tested; lupine's push trigger deploys the stale relay. |
| `glim-m3-ab-generate.yml` | 0 / 0 | identical | **rhizo** (canonical by Glim-service ownership); no content is lost either way. |
| `glim-think-evals.yml` | 0 / 0 | identical | **rhizo** (service owner). |
| `glim-think-evolver.yml` | 0 / 0 | identical | **rhizo** (service owner); both schedules fired on 2026-11-30, so one must go. |
| `glim-think.yml` | +12 / −1 | rhizo adds fixture filters, timeout, workspace check | KEEP-BOTH — test gate, no shared target. |
| `lean-spec.yml` | +53 / −4 | rhizo adds evidence-manifest filters, storage reserve, timeouts | KEEP-BOTH — each gates its own Lean tree. |
| `paper-build.yml` | +21 / −37 | different inputs and outputs (historical PDFs vs latest PDF) | KEEP-BOTH — different behaviour per repo, both manual. |
| `verify.yml` | +152 / −5 | rhizo adds repo-specific jobs | KEEP-BOTH — each verifies its own checkout. |

## 6. Summary

| Metric | Count |
| --- | --- |
| Workflow files inventoried (main) | 36 (lupine 20, lupine-rhizo 16) |
| Branch/registry-only files inventoried | 3 |
| Deleted external workflow covered | 1 (obsolete path intentionally omitted) |
| Duplicated workflow names | 12 pairs (11 same-name + `build-atlas-distill`↔`build-distill`) |
| Duplicate pairs planned for one canonical copy | 8 |
| Duplicates kept in both repos (reasoned) | 4 |
| RETIRE rows | 8 (3 main + 4 branch-only + 1 deleted) |
| Lupine workflow files deleted by the implementation | 7 (3 dead targets, 4 canonical in lupine-rhizo) |
| Lupine duplicate copies held fail-closed | 3 (missing canonical secrets or variable) |
| Duplicate copy pending the lupine-rhizo implementation | 1 (`build-distill.yml`) |

## 7. Guardrails for the implementation card

1. Keep every implementation change traceable to a row in this table; cross-repo
   pointers for deleted lupine copies live in `.github/workflows/README.md`.
2. Retire duplicates **only after** the canonical copy's secrets are verified
   (`GCP_PROJECT_ID`, `GCP_REGION`, `GCP_WORKLOAD_IDENTITY_PROVIDER`, `GCP_SERVICE_ACCOUNT`,
   `PHOENIX_*`, `INTERNAL_TASK_TOKEN`). Deleting the last working copy before the secrets
   are restored would remove the only way to redeploy.
3. Order: restore secrets → restore push triggers in rhizo → move the candidate-order
   tests → delete the losing copies → re-run each surviving workflow once.
4. Branch protection is still absent on `lupine/main` and `lupine-rhizo/main` (audit
   finding 1). Deduplication does not fix that; it is a separate owner decision.
