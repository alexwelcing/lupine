# Workflow ownership

See the [cross-repo disposition table](../../docs/legacy-ci-dispositions.md)
for the evidence and the proposed removals in [Lupine PR #266][pr].

## Cross-repository pointers

Only the removed Lupine Think deploy has a canonical Rhizo replacement. Do
not edit or recreate it here; the replacement remains manual only.

- Canonical copy: [alexwelcing/lupine-rhizo/.github/workflows/deploy-glim-think.yml][think]

## Temporary keep-both holds

These seven pairs stay unchanged. The external cutover work is tracked by
`t_acc974bc`; no workflow should be dispatched to establish readiness.

- **Distill** (`build-atlas-distill.yml` / [Rhizo `build-distill.yml`][distill]):
  deployed ownership and replacement access are unverified, and bucket env
  names differ. Green push tests and the [Rhizo #165 test change][verify] do
  not prove ownership or deploy parity. Keep both manual deploy paths.
- [`deploy-glim-compute.yml`](deploy-glim-compute.yml): keep the existing
  Lupine path and keep Rhizo manual only. [Rhizo's only run][compute] failed
  before cloud auth. Registered secret names do not prove WIF or permissions;
  do not arm a second automatic trigger.
- [`deploy-glim-eval.yml`](deploy-glim-eval.yml): the Rhizo deploy lacks the
  required Phoenix/OpenAI repository secret names.
- [`glim-think-evals.yml`](glim-think-evals.yml): retain the manual Phoenix
  fallback; Rhizo lacks the required Phoenix/OpenAI repository secret names
  ([review finding][eval-review]). Do not re-enable its cron.
- [`deploy-otlp-relay.yml`](deploy-otlp-relay.yml): Rhizo lacks the Phoenix
  repository secret names required by its preflight.
- [`glim-m3-ab-generate.yml`](glim-m3-ab-generate.yml): the Rhizo copy is
  identical but has no recorded run. Keep the Lupine manual path until
  effective Rhizo access to the generation endpoint is independently verified.
- [`glim-think-evolver.yml`](glim-think-evolver.yml): the scheduled Lupine run
  is enabled; Rhizo is plan-only with `EVOLVER_ENABLED` unset. Keep both
  schedules and variable configuration unchanged until a mode handoff is agreed.

The separate per-repo `glim-think.yml`, `lean-spec.yml`, `paper-build.yml`, and
`verify.yml` are intentional keep-both paths, not temporary holds.

## Library rollback and retired guards

[`deploy-library-site.yml`](deploy-library-site.yml) remains a gated manual
Cloud Run rollback, distinct from current Library publishing in
[Ledger][ledger]. Keep the Actions path unless the owner confirms retirement;
retained Cloud Build YAML alone does not replace it.

The removed viewer and site-router workflows were unconditional retirement
guards, not working deploy paths. Do not resurrect them.

[pr]: https://github.com/alexwelcing/lupine/pull/266
[think]: https://github.com/alexwelcing/lupine-rhizo/blob/main/.github/workflows/deploy-glim-think.yml
[distill]: https://github.com/alexwelcing/lupine-rhizo/blob/main/.github/workflows/build-distill.yml
[verify]: https://github.com/alexwelcing/lupine-rhizo/pull/165
[compute]: https://github.com/alexwelcing/lupine-rhizo/actions/runs/27733663604
[eval-review]: https://github.com/alexwelcing/lupine/pull/266#discussion_r4814585328
[ledger]: https://github.com/alexwelcing/lupine-ledger
