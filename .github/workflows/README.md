# Workflow ownership

Runnable workflows stay in this directory when
[`docs/legacy-ci-dispositions.md`](../../docs/legacy-ci-dispositions.md) names
`alexwelcing/lupine` as their canonical repository, gives a KEEP-BOTH reason,
or records a fail-closed safety hold that prevents removing the lupine copy yet.

## Cross-repository pointers

The following historical `lupine` copies were removed. Their runnable canonical
copies are in `alexwelcing/lupine-rhizo`:

```text
# Canonical copy: alexwelcing/lupine-rhizo/.github/workflows/deploy-glim-compute.yml — do not edit here
# Canonical copy: alexwelcing/lupine-rhizo/.github/workflows/deploy-glim-think.yml — do not edit here
# Canonical copy: alexwelcing/lupine-rhizo/.github/workflows/glim-m3-ab-generate.yml — do not edit here
# Canonical copy: alexwelcing/lupine-rhizo/.github/workflows/glim-think-evals.yml — do not edit here
```

Three duplicate pairs remain temporarily runnable in both repositories because
the disposition table's fail-closed preconditions are not yet satisfied:

- `deploy-glim-eval.yml`: the canonical repository does not expose all secrets
  required by its own preflight (`PHOENIX_API_KEY`,
  `PHOENIX_COLLECTOR_ENDPOINT`, and `OPENAI_API_KEY`).
- `deploy-otlp-relay.yml`: the canonical repository does not expose the
  `PHOENIX_OTLP_URL`, `PHOENIX_API_KEY`, or `PHOENIX_RELAY_TOKEN` secrets that
  its own preflight requires.
- `glim-think-evolver.yml`: `EVOLVER_ENABLED=1` exists in this repository, but
  the canonical repository does not expose that variable. Removing this copy
  would silently change an active scheduled workflow into plan-only mode.

Do not remove those safety-held copies until the missing canonical-repository
configuration is verified. No workflow in this repository should be manually
dispatched to test that configuration as part of CI cleanup.

## Retired workflows

The table records the dead-target evidence for the removed viewer deploy,
legacy Library reader deploy, and legacy site-router deploy. They have no
canonical pointer because they must not be resurrected or dispatched.
