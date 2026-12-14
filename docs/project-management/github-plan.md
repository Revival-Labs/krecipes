# GitHub Milestones and Issues

The machine-readable source of truth is [`.github/project-plan/plan.json`](../../.github/project-plan/plan.json). It contains the historical M0–M3 work, the redesigned M4–M16 delivery roadmap, 67 active issue records and 8 explicitly superseded records, and explicit supersession mappings for KRE-018–KRE-025.

## Strategic structure

- M0–M3 preserve completed intake, source preservation, archaeology and the now-accepted G1 As-Is baseline.
- M4–M5 establish the approved product scope and obtain G2 decisions.
- M6–M12 deliver the modern desktop reconstruction in functional slices.
- M13 ships the first usable `0.1.0` vertical slice and continues incremental modern 0.x releases.
- M14 audits parity and gates the first stable 1.0.0 release.
- M15 contains only post-1.0 evolution proposals (1.x).
- M16 is the separately gated historical branch/Release lane; it remains blocked while legacy rights or import approval are unresolved.

The `main` branch is the modern product line. `legacy` is an immutable historical line, created/populated only after path-level rights clearance and a separate import authorization. Modern releases use `v0.x.x` then `v1.x.x`; legacy releases use `legacy-v<verified-upstream-version>`. No legacy/modern branch merge is permitted. KRE-073 builds the fail-closed legacy release workflow; KRE-074 publishes only after rights/provenance clearance and per-release G4, otherwise it records why no legacy release can be published.

The Human Project Owner approved the [KRE-028 NFR baseline](../product/non-functional-requirements.md) and [platform matrix](../product/supported-platforms.md) on `2026-12-14`. KRE-028 still depends on KRE-027, which remains `PLANNED` in the supplied machine-readable plan; do not close or resynchronize KRE-028 as completed until its dependency is resolved. The plan manifest and remote GitHub state are intentionally unchanged by the KRE-028 documentation task.

## Superseded recovery-era backlog

KRE-018 through KRE-025 are superseded by the new product/architecture/implementation/release decomposition. They are retained in `plan.json` under `superseded_issues`, mapped to their replacement KRE IDs. They should be closed as `not_planned` only after a human has reviewed the mapping and remote issue state. Their original history should remain visible.

## Preview and synchronization

The importer is dry-run by default and matches milestones/issues by stable `M#` / `[KRE-###]` IDs, not title alone.

Preview:

```bash
python3 scripts/sync-github-plan.py --repo revival-engineering/krecipes
```

Create missing labels, milestones and planned issues without modifying existing issue metadata. Missing issues whose manifest status is `COMPLETED` are intentionally skipped:

```bash
python3 scripts/sync-github-plan.py --repo revival-engineering/krecipes --apply
```

Reconcile existing labels, milestone names/descriptions, issue titles/bodies/labels/milestones:

```bash
python3 scripts/sync-github-plan.py --repo revival-engineering/krecipes --apply --sync
```


Completed issue state is never changed silently. Existing remote issues marked `COMPLETED` in the manifest remain in their current remote state unless the owner explicitly requests `--close-completed`:

```bash
python3 scripts/sync-github-plan.py --repo revival-engineering/krecipes --apply --sync --close-completed
```

That flag comments on and closes only existing issues whose plan status is `COMPLETED`, using GitHub's `completed` close reason. Review the exact remote issue mapping and state before using it. A planned issue that is already closed is left closed; the importer never reopens issues automatically.

Only after manually reviewing the supersession map and confirming those remote issues are genuinely obsolete, comment on and close KRE-018–KRE-025:

```bash
python3 scripts/sync-github-plan.py --repo revival-engineering/krecipes --apply --sync --close-superseded
```

`--close-superseded` is deliberately opt-in. The importer does not close completed or superseded issues automatically, change other existing issue state, reopen issues, assign people, set due dates, create branches, alter branch protection, create tags or publish Releases. Do not run `--apply` until the repository, authentication, existing issue state and intended remote changes have been reviewed.

## Governance

A milestone or issue describes work; it does not authorize it. G2 is required for architecture decisions, G3 for each implementation task, and G4 for every merge/public release.


The first usable modern `0.1.0` vertical slice is tracked by KRE-075; it is deliberately not gated on completion of later search, nutrition, interchange or migration features.

KRE-076 provides the privacy/local-data security baseline required before KRE-075 can ship.
