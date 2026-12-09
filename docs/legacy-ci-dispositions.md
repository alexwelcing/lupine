# Legacy CI dispositions (CI-1)

Inventory, disposition table, and implementation record for every GitHub Actions workflow in
`alexwelcing/lupine` and `alexwelcing/lupine-rhizo`, plus the confirmed-dead
leftovers named in the 2026-12-05 legacy CI audit
(`/var/lib/agentdata/workspaces/subq-lupine/legacy-ci-audit-2026-12-05.md`).

This is the inventory and disposition record for [Lupine PR #266][lupine-pr].
Removals described here are proposed by that PR, not changes already on `main`.
See the [workflow pointers](../.github/workflows/README.md), the [review packet][packet],
and the [Rhizo implementation notes][rhizo-notes]. Rhizo PRs [#165][rhizo-verify]
and [#164][rhizo-pilot] are separate, unmerged candidates, not deploy cutovers.
This table governs the cross-repo dispositions; the Rhizo notes describe their
effect on Rhizo, including the holds on Distill, Compute, and the M3 generator.

## Inventory basis

- The baseline is `main`: **20 workflow files in Lupine, 16 in Rhizo**.
- The audit's "21 workflows" count comes from a feature-branch checkout: `main` has 20,
  and `deploy-deck.yml` exists only on the `deck` branch / old feature branches. It is
  covered in the *branch-only leftovers* table so the count reconciles (20 + 1 = 21).
- GitHub's Actions registry additionally lists workflows that are no longer on `main`
  (`discovery-verify.yml`, `lupine-wiki-ci.yml`, `private-evidence-approved-pilot-20261027.yml`).
  Those are covered too. Registry entries with no workflow file (`dynamic/...` Copilot
  workflows) are GitHub-managed and are not files in either repo, so they are out of scope.
- Coverage: 20 + 16 main-branch files, 4 branch/registry-only files, and 1 deleted
  `lupine-science` workflow = **41 inventory rows**.

## Evidence sources

- Workflow files read from `origin/main` (`git show origin/main:.github/workflows/<file>`).
- Trigger blocks and target paths parsed from the YAML; every path filter was checked
  against the `origin/main` tree of the repo that owns the workflow.
- Run history and registration state from the GitHub API
  (`gh api repos/alexwelcing/<repo>/actions/workflows` + `.../workflows/<id>/runs?per_page=1`,
  gh 2.106.1). Run counts and "last run" are audit snapshots across branches,
  not a live feed or proof that a deploy job executed.
- Local `git log` of the directories each deploy workflow builds from, to decide which
  copy owns the artifact.

## Decision rules

Use these ownership rules subject to the safety holds below:

1. **Deploy/publish workflows that mutate the same external resource** (same Cloud Run
   job/service, scheduler, worker, Artifact Registry image or GCP project) get exactly
   one canonical copy: the repo that owns the deployed source (newest source tree,
   documented maintained-source comments, run history). Source ownership alone
   is not deployment readiness. Keep both paths when replacement is unverified.
2. **Manual operational tools that act on a deployed service** follow the service's
   canonical repo, so tool and service never live in different repos.
3. **Test/lint/build gates and per-repo doc builds** (no shared external target) are
   KEEP-BOTH: each repo gates its own checkout.
4. **Guards with no live trigger/target** are RETIRE. A production move alone
   does not retire a distinct rollback to an existing target.

Disposition labels:

| Label | Meaning |
| --- | --- |
| `SS (sole)` | Single source of truth by default — it is the only copy. |
| `SS (canonical)` | Duplicate pair; this copy is the one that survives. |
| `SS (retire copy)` | Duplicate pair; the other repo's copy is canonical, delete this one. |
| `RETIRE` | Trigger gone or target dead; delete (evidence in the row). |
| `KEEP-BOTH` | Both copies stay, with a written reason. |
| `KEEP-BOTH (hold)` | Both copies stay unchanged pending the external decision and evidence tracked by `t_acc974bc`. |
| `KEEP (rollback)` | Retain the manual rollback; retirement requires owner confirmation. |
| `KEEP (branch)` | Keep the gate on its owning branch. |

---

## 1. `alexwelcing/lupine` — 20 workflows on `main`

| Workflow | Repo(s) | Disposition | Canonical repo + path | Evidence (trigger / target / last run) | Required action for implementers |
| --- | --- | --- | --- | --- | --- |
| `atlas-view-ci.yml` | lupine | SS (sole) | `lupine` `.github/workflows/atlas-view-ci.yml` | Push to `main` and PRs watch `atlas/atlas-view/**` and the workflow itself; only PRs also watch `atlas/nist_ipr/**`. 211 runs; last 2026-11-13 success (main). | None. |
| `build-atlas-distill.yml` | lupine + lupine-rhizo (`build-distill.yml`) | KEEP-BOTH (hold) | Deployed ownership unverified | Both manual deploy jobs target the same `atlas-distill` Cloud Run job and image repository. The Lupine workflow calls Rhizo's Distill the maintained engine. The workflows use different bucket env names; last successes were [Lupine][distill-lupine-run] and [Rhizo][distill-rhizo-run] push tests, not deploys. Neither has a recorded manual dispatch in the audit. | Retain both pending owner-confirmed ownership and read-only image provenance, runtime env parity and replacement access. The test change in [Rhizo #165][rhizo-verify] does not authorize either deletion. |
| `deploy-functions.yml` | lupine | SS (sole) | `lupine` `.github/workflows/deploy-functions.yml` | Trigger: push main on `atlas/atlas-view/functions/**`, `firebase.json`, `firestore.rules`, `firestore.indexes.json` (all exist). Target: Firebase project `shed-489901`. 8 runs; last 2026-06-18 success (main). | None. |
| `deploy-glim-compute.yml` | lupine + lupine-rhizo | KEEP-BOTH (hold) | Rhizo maintained source; deploy handoff unverified | Both target Cloud Run job `glim-compute` and scheduler `glim-compute-drain`. Lupine has its existing path-filtered `main` push trigger and manual dispatch; Rhizo builds `gcp/compute/` and is manual only. Lupine had 10 runs (last 2026-05-17 success); [Rhizo's only run][compute-run] failed preflight before cloud auth. | Retain the Lupine workflow unchanged. Registered secret names do not prove WIF or permissions. Keep Rhizo manual; any later automatic handoff must retire the old trigger before arming a replacement. |
| `deploy-glim-eval.yml` | lupine + lupine-rhizo | KEEP-BOTH (hold) | Rhizo maintained source; deploy handoff unverified | Both are manual and target Cloud Run job `glim-eval` and scheduler `glim-eval-hourly`. Runs: Lupine 6 (last 2026-06-12 success), Rhizo 1 (2026-06-18 failure). | Keep both unchanged: Rhizo is missing registered `PHOENIX_API_KEY`, `PHOENIX_COLLECTOR_ENDPOINT`, and `OPENAI_API_KEY` repository secret names; effective replacement readiness is unverified. |
| `deploy-glim-think.yml` | lupine + lupine-rhizo | SS (retire copy) | `lupine-rhizo` `.github/workflows/deploy-glim-think.yml` | Same target: Cloudflare worker `glim-think-v1`. Lupine workflow ID `266698117` recorded 110 runs across branches. The [latest run][think-lupine-latest] (2026-08-26, manual on `ops/glim-ledger-d1-maintenance`) skipped `deploy`. The [latest successful `main` run][think-lupine-main] (2026-08-04, push) did deploy, before [Lupine made its `main` copy manual-only][think-manual-only]. Rhizo is the maintained source and has a [successful manual deploy][think-run]. | #266 proposes removing the now-manual Lupine copy; keep canonical Rhizo manual and unchanged. See the workflow pointer. |
| `deploy-glim-viewer.yml` | lupine | RETIRE | — | Trigger: `workflow_dispatch` only. Target dead: job body unconditionally reports *"This monorepo workflow no longer deploys the viewer. Production viewer deploys now run from alexwelcing/Lupi"* and `exit 1`. Last run 2026-06-18 success (229 runs, predates the guard). | **Implemented:** deleted the dead guard workflow. |
| `deploy-library-proxy.yml` | lupine | SS (sole) | `lupine` `.github/workflows/deploy-library-proxy.yml` | Trigger: push main on `cloudflare/library-proxy/**` (exists) + manual. Target: Cloudflare worker via `wrangler-action`. 5 runs; last 2026-06-28 success (main). | None. |
| `deploy-library-site.yml` | lupine | KEEP (rollback) | Lupine legacy rollback only; current publishing is in Ledger | Manual `workflow_dispatch`; the deploy job requires `rollback_confirmed == true`. Current releases publish from `alexwelcing/lupine-ledger` to Cloudflare Pages, a separate path. The [last legacy run][library-run] was a failed push before narrowing to manual. | Keep the gated Cloud Run rollback unchanged unless the owner confirms retirement. Retained `library-site/cloudbuild.yaml` is not a substitute for the Actions path. |
| `deploy-lupine-site-router.yml` | lupine | RETIRE | — | Trigger: `workflow_dispatch` only. Target dead: guard body says *"lupine.science deploys from alexwelcing/lupine-science (Cloudflare Pages). The old start-router copy is archived at archive/lupine-site-router/ and is not deployable from here"* and `exit 1`. Last run 2026-08-04 success (10 runs, predates the guard). | **Implemented:** deleted the dead guard workflow. |
| `deploy-otlp-relay.yml` | lupine + lupine-rhizo | KEEP-BOTH (hold) | Newer source in Rhizo; deploy handoff unverified | Both target the Phoenix OTLP relay Cloud Run service. Lupine has an existing path-filtered `main` push trigger and manual dispatch; Rhizo is manual only. Runs: Lupine 1 (2026-05-16 success), Rhizo 1 (2026-06-18 failure). | Keep both unchanged: Rhizo preflight needs `PHOENIX_OTLP_URL`, `PHOENIX_API_KEY`, and `PHOENIX_RELAY_TOKEN`, whose repository secret names are absent. |
| `glim-m3-ab-generate.yml` | lupine + lupine-rhizo | KEEP-BOTH (hold) | Rhizo maintained Glim source; generator access unverified | Identical manual workflows call the worker's experiment generation endpoint. [Lupine ran successfully][m3-run]; Rhizo has no recorded run. | Keep both: a registered `INTERNAL_TASK_TOKEN` name does not prove effective Rhizo access. |
| `glim-think-evals.yml` | lupine + lupine-rhizo | KEEP-BOTH (hold) | Rhizo maintained Glim source; fallback readiness unverified | Byte-identical, manual fallback only; hourly cron remains commented out. Runs: Lupine 35 (last 2026-05-17), Rhizo 0. | Retain the Lupine Phoenix fallback unchanged. Rhizo lacks the required Phoenix/OpenAI repository secret names; see the [review finding][eval-review]. |
| `glim-think-evolver.yml` | lupine + lupine-rhizo | KEEP-BOTH (hold) | Mode handoff unverified | Byte-identical YAML, with manual dispatch and weekly schedules (`0 6 * * 1`); both ran 2026-11-30 (06:18 and 06:19). | Retain both without changing schedules or variables. Lupine's `EVOLVER_ENABLED` enables active mode; Rhizo's variable is unset and its scheduled run stays plan-only. Require explicit mode handoff. |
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
| `build-distill.yml` | lupine-rhizo (+ lupine `build-atlas-distill.yml`) | KEEP-BOTH (hold) | Deployed ownership unverified | Renamed from `build-atlas-distill.yml` in Rhizo (b8301a5). Same deploy target, but different bucket env contract. Its [latest audit success][distill-rhizo-run] was a push test. | Retain the manual deploy path and its candidate-order tests. [Rhizo #165][rhizo-verify] adds those tests to `verify.yml` separately; ownership and effective access are unresolved. |
| `deploy-glim-compute.yml` | lupine-rhizo (+ lupine) | KEEP-BOTH (hold) | Rhizo maintained source; deploy handoff unverified | Manual only; builds `gcp/compute/` for the same Cloud Run job and scheduler. [Only run][compute-run] failed preflight before auth. | Keep both as-is; no second automatic trigger. |
| `deploy-glim-eval.yml` | lupine-rhizo (+ lupine) | KEEP-BOTH (hold) | Rhizo maintained source; deploy handoff unverified | Manual only; `glim-eval` job and `glim-eval-hourly` scheduler. 1 run; 2026-06-18 failure. | Keep both as-is; Phoenix/OpenAI readiness is unverified. |
| `deploy-glim-think.yml` | lupine-rhizo (+ lupine) | SS (canonical) | `lupine-rhizo` `.github/workflows/deploy-glim-think.yml` | Manual only; worker `glim-think-v1`. [Successful historical deploy][think-run]. | Keep Rhizo as-is; Lupine copy removed in #266. |
| `deploy-otlp-relay.yml` | lupine-rhizo (+ lupine) | KEEP-BOTH (hold) | Newer source in Rhizo; deploy handoff unverified | Manual only; OTLP relay Cloud Run service. 1 run; 2026-06-18 failure. | Keep both as-is; required Phoenix configuration is missing. |
| `evidence-index.yml` | lupine-rhizo | SS (sole) | `lupine-rhizo` `.github/workflows/evidence-index.yml` | Trigger: push/PR on `cocoindex/**` (exists) + manual. 19 runs; last 2026-11-13 success (main). | None. |
| `evidence-nightly.yml` | lupine-rhizo | SS (sole) | `lupine-rhizo` `.github/workflows/evidence-nightly.yml` | Trigger: schedule `0 8 * * *` + manual inputs. 163 runs; last 2026-12-05 success (main). 27 KB monolith (audit finding 5). | None here; split is CI-3. |
| `glim-m3-ab-generate.yml` | lupine-rhizo (+ lupine) | KEEP-BOTH (hold) | Rhizo maintained Glim source; generator access unverified | Byte-identical, manual only. Rhizo has no recorded run. | Keep both pending independent evidence of effective Rhizo access to the generator. |
| `glim-think-evals.yml` | lupine-rhizo (+ lupine) | KEEP-BOTH (hold) | Rhizo maintained Glim source; fallback readiness unverified | Byte-identical; manual fallback (cron commented out). 0 runs. | Keep both as-is; the [review finding][eval-review] identifies missing Phoenix/OpenAI configuration. |
| `glim-think-evolver.yml` | lupine-rhizo (+ lupine) | KEEP-BOTH (hold) | Mode handoff unverified | Byte-identical YAML; scheduled weekly and manually dispatchable. 24 runs; last audit success 2026-11-30. | Keep both as-is; Rhizo stays plan-only for scheduled runs while its variable is unset. |
| `glim-think.yml` | lupine-rhizo (+ lupine) | KEEP-BOTH | each repo's own `.github/workflows/glim-think.yml` | Test gate on `glim-think/**`, no external target. 243 runs; last 2026-11-13 success. | Keep. |
| `lean-spec.yml` | lupine-rhizo (+ lupine) | KEEP-BOTH | each repo's own `.github/workflows/lean-spec.yml` | Gates rhizo's Lean tree + evidence manifest (paths exist only here). 135 runs; last 2026-11-13 success. | Keep. |
| `paper-build.yml` | lupine-rhizo (+ lupine) | KEEP-BOTH | each repo's own `.github/workflows/paper-build.yml` | Manual, different output from lupine's copy (`commit_latest`). 0 runs. | Keep. |
| `publish-mlip-catalog-policies.yml` | lupine-rhizo | SS (sole) | `lupine-rhizo` `.github/workflows/publish-mlip-catalog-policies.yml` | Manual or push to `main` on `backend_catalog.json`, `policies/nightly-baseline.yml`, `policies/on-proof-complete.yml`, or `policies/cost-basis.json` under `gcp/mlip-cell-runner/`. 1 run; 2026-08-01 success (main). | None. |
| `verify.yml` | lupine-rhizo (+ lupine) | KEEP-BOTH | each repo's own `.github/workflows/verify.yml` | Push/PR to main; verifies its own checkout. 609 runs; last 2026-11-13 success (main). | Keep. |

## 3. Branch-only / registry-only leftovers (covered for 100 % inventory)

These files are registered in GitHub Actions or exist on side branches but are **not on
`main`** in either repo.

| Workflow | Repo(s) | Disposition | Canonical repo + path | Evidence (trigger / target / last run) | Required action for implementers |
| --- | --- | --- | --- | --- | --- |
| `deploy-deck.yml` | lupine (`deck` branch, old feature branches) | RETIRE | — | Trigger: push to branch `deck` on `deck/**` + manual. Never registered in Actions — **last run: none (0 runs)**; deleted from `main` in d9459aea ("Remove superseded investor and fundraising drafts"); `deck/` is absent from `main`. | Delete from the `deck` branch, or document it as a branch-only deploy if the deck is still wanted. |
| `discovery-verify.yml` | lupine (`research/lupine-discovery`) | KEEP (branch) | `research/lupine-discovery` | Push/PR gate; `discovery/` is present on its owning branch, not on `main`. 117 runs; last audit run 2026-10-16 success (PR branch). | Keep on its owning branch. No branch changes in #266. |
| `lupine-wiki-ci.yml` | lupine | RETIRE | — | Trigger: push/PR on wiki paths. The file was **deleted** in 9bc08f99 and its checks folded into `verify.yml`; it survives only in the Actions registry. 1 run; 2026-09-29 success. | Nothing to delete in git; the registry entry disappears once no branch references it. |
| `private-evidence-approved-pilot-20261027.yml` | lupine-rhizo (`codex/cloud-research-evidence`) | RETIRE | — | Trigger: push to its own branch filtered on **its own file**. Its only job was disabled; [last run][pilot-run] skipped. | [Rhizo #164][rhizo-pilot] proposes deletion from the owning branch only; no change on `main`. |

## 4. Confirmed-dead outside the two repos

| Workflow | Repo(s) | Disposition | Canonical repo + path | Evidence (trigger / target / last run) | Required action for implementers |
| --- | --- | --- | --- | --- | --- |
| Deleted experimental engine workflow | lupine-science (deleted) | RETIRE | — | Trigger was push (path filters gone with the file). Target dead: the file is **not on `origin/main`** (only `ci.yml`, `media-review.yml`, `purge-cache.yml` are); it survives only as an Actions registry entry. 11 runs, **all failures, all on 2026-11-28** on `claude/eager-einstein-zx562c` (latest 14:42:42Z). | Nothing to delete in git; ignore the registry entry. Do not resurrect it. The obsolete path name is intentionally omitted so repository-wide dead-path checks remain empty. |

Related notes from the same audit, tracked by other cards: `lupine-ledger/deploy.yml`
(last run 2026-11-13 failure, missing Cloudflare secrets → CI-2) and
`lupine-science/purge-cache.yml` (last run 2026-08-26 failure).

## 5. Drift record for the duplicated workflows

Baseline diff of the two `main` copies (`+n/−n` is Rhizo relative to Lupine,
excluding blank lines):

| Workflow | Drift | What actually differs | Disposition and why |
| --- | --- | --- | --- |
| `build-atlas-distill.yml` ↔ `build-distill.yml` | renamed + rewritten | Rhizo adds candidate-order tests; manual deploy jobs share a target but use different bucket env names | KEEP-BOTH (hold): push-test history does not establish deployed ownership. |
| `deploy-glim-compute.yml` | +6 / −14 | Rhizo builds `gcp/compute` and is manual only; Lupine builds `atlas/compute` and retains its existing push trigger | KEEP-BOTH (hold): no effective replacement access receipt. |
| `deploy-glim-eval.yml` | +1 / −4 | trigger block/comments; both effectively manual | KEEP-BOTH (hold): missing Rhizo Phoenix/OpenAI configuration. |
| `deploy-glim-think.yml` | +62 / −6 | Rhizo adds `npm ci`, a workspace check, and additional Wrangler steps. Both `main` copies are manual-only since [Lupine removed its push trigger][think-manual-only]. | **Rhizo canonical**: maintained source and a [successful manual deploy][think-run]. Lupine's 110-run history includes a [successful push deploy][think-lupine-main] before that trigger change; the [latest run across branches][think-lupine-latest] was manual maintenance and skipped `deploy`. |
| `deploy-otlp-relay.yml` | +1 / −7 | trigger block; Lupine retains a push trigger | KEEP-BOTH (hold): newer Rhizo source does not replace missing Phoenix configuration. |
| `glim-m3-ab-generate.yml` | 0 / 0 | identical YAML | KEEP-BOTH (hold): effective Rhizo generator access is unverified. |
| `glim-think-evals.yml` | 0 / 0 | identical YAML | KEEP-BOTH (hold): Rhizo fallback readiness is unverified. |
| `glim-think-evolver.yml` | 0 / 0 | identical YAML, different Actions variable configuration | KEEP-BOTH (hold): scheduled run modes are not equivalent. |
| `glim-think.yml` | +12 / −1 | rhizo adds fixture filters, timeout, workspace check | KEEP-BOTH — test gate, no shared target. |
| `lean-spec.yml` | +53 / −4 | rhizo adds evidence-manifest filters, storage reserve, timeouts | KEEP-BOTH — each gates its own Lean tree. |
| `paper-build.yml` | +21 / −37 | different inputs and outputs (historical PDFs vs latest PDF) | KEEP-BOTH — different behaviour per repo, both manual. |
| `verify.yml` | +152 / −5 | rhizo adds repo-specific jobs | KEEP-BOTH — each verifies its own checkout. |

## 6. Summary

| Metric | Count |
| --- | --- |
| Workflow files inventoried (main) | 36 (lupine 20, lupine-rhizo 16) |
| Branch/registry-only files inventoried | 4 |
| Deleted external workflow covered | 1 (obsolete path intentionally omitted) |
| Duplicated workflow names | 12 pairs (11 same-name + `build-atlas-distill`↔`build-distill`) |
| Duplicate pairs with one runnable copy after #266 | 1 (Think deploy) |
| Intentional repository-specific keep-both pairs | 4 |
| Temporary keep-both pairs | 7 (Distill, Compute, Eval deploy, OTLP relay, M3 generator, manual Phoenix eval, Evolver) |
| RETIRE rows | 6 (2 main guards, 3 branch/registry-only, 1 deleted external) |
| Lupine workflow files removed in #266 | 3 (2 dead guards, 1 duplicate); 17 retained, including the Library rollback |

## 7. Guardrails for the implementation card

1. Keep every implementation change traceable to a row and link only removed
   duplicates as canonical replacements in the [workflow pointers](../.github/workflows/README.md).
2. No deploy, workflow dispatch, approval, merge, secret/variable, trigger, or
   schedule change in this correction. `t_acc974bc` owns external cutover decisions.
   Require independent read-only evidence of effective identity/access and runtime
   parity before replacing a live path. Registered names and green CI are not
   proof of readiness. Never arm a replacement while the old automatic trigger is live.
3. Both `main` branches already have required status checks, as verified through
   GitHub's branch-protection API. Lupine requires five `Verify` contexts bound
   to GitHub Actions (app `15368`); Pitch validation is separate, not required.
   Rhizo requires ten `Verify` contexts without an explicit app binding. Admin
   enforcement is enabled in both repos; neither requires the head to be up to
   date via strict status checks. Keep protection unchanged and verify every
   required context against the exact PR head, then obtain independent exact-head
   review. A green floor does not clear any external hold.

[lupine-pr]: https://github.com/alexwelcing/lupine/pull/266
[packet]: https://github.com/alexwelcing/lupine/pull/266#issuecomment-7503671391
[rhizo-notes]: https://github.com/alexwelcing/lupine-rhizo/blob/ci/rhizo-workflow-dispositions-t_86dbf7bb/docs/legacy-ci-dispositions.md
[rhizo-verify]: https://github.com/alexwelcing/lupine-rhizo/pull/165
[rhizo-pilot]: https://github.com/alexwelcing/lupine-rhizo/pull/164
[distill-lupine-run]: https://github.com/alexwelcing/lupine/actions/runs/43456190957
[distill-rhizo-run]: https://github.com/alexwelcing/lupine-rhizo/actions/runs/43455968073
[compute-run]: https://github.com/alexwelcing/lupine-rhizo/actions/runs/27733663604
[library-run]: https://github.com/alexwelcing/lupine/actions/runs/32987148410
[think-run]: https://github.com/alexwelcing/lupine-rhizo/actions/runs/39058685479
[think-lupine-latest]: https://github.com/alexwelcing/lupine/actions/runs/32988698243
[think-lupine-main]: https://github.com/alexwelcing/lupine/actions/runs/30879329773
[think-manual-only]: https://github.com/alexwelcing/lupine/commit/278740bc40ea732d53f2aca62ed90f81046b9a19
[m3-run]: https://github.com/alexwelcing/lupine/actions/runs/27283587717
[eval-review]: https://github.com/alexwelcing/lupine/pull/266#discussion_r4814585328
[pilot-run]: https://github.com/alexwelcing/lupine-rhizo/actions/runs/40462195990
