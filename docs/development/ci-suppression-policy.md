# CI Baseline and Suppression Policy

**Initial baseline:** empty. No pre-existing findings are accepted or hidden by this policy.

## Principles

Required checks fail closed. A failure is not made non-blocking by `continue-on-error`, `|| true`, an empty allowlist, or a broad path exclusion. Do not generate a suppression file automatically from the first scan. Record the original tool output in an owner-approved internal review context; do not copy exposed credentials or unredacted secret values into the public repository.

## Allowed exception record

Every proposed exception must identify:

1. The tool and exact rule/advisory/licence/source identifier.
2. The exact package and version, file/path or narrowly scoped match.
3. The affected target and reachable dependency path, where applicable.
4. A technical explanation supported by reproducible evidence.
5. The impact assessment and compensating control.
6. A linked issue and the Human Project Owner's explicit approval reference.
7. An absolute expiry date and the reviewer responsible for removing or renewing it.

An exception is valid only for the exact identifier and scope approved. A new package version, new path, changed match, or new advisory requires a new review. Expired exceptions fail CI and must not silently renew.

## Tool-specific rules

### cargo-deny

- `advisories.ignore` starts empty. Never ignore a vulnerability, unsound advisory or yanked crate without the complete exception record above.
- `licenses.allow` is an allowlist of reviewed SPDX expressions, not a list of convenient values. New expressions require package/version provenance review and owner approval.
- `sources.allow-git` and `sources.allow-registry` must remain narrow. Do not allow arbitrary GitHub repositories, registries or wildcard sources.
- Duplicate-version warnings are review items. Do not add `skip` or `skip-tree` entries without identifying the exact dependency path and approved reason.

### Gitleaks

- No baseline report or allowlist is configured.
- A suspected real secret must be treated as exposed: rotate/revoke it through the owner-approved channel and investigate its history. Do not publish the value or include an unredacted report in the issue.
- A false-positive rule exception must be as narrow as the tool supports. Do not exclude a whole directory, file class, or repository history to suppress one finding.

### Build and compiler checks

- Do not downgrade warnings, remove `-Werror`, turn off a job, or broaden compiler exclusions to make a failing change pass.
- Any toolchain/platform exception requires an explicit owner decision and must not result in an unsupported platform being reported as passing.

## Review and expiry

Exceptions are reviewed whenever the affected dependency, tool, source file, platform or rule changes and at least once before their expiry. Removing an exception is preferred to extending it. An AI agent or CI workflow cannot approve its own exception. The Human Project Owner must record approval before a suppression is merged or published.

## Current baseline

- cargo-deny advisory ignore list: empty.
- cargo-deny licence exceptions: empty.
- cargo-deny source exceptions: empty beyond the default crates.io registry.
- Gitleaks baseline and allowlist: none.
- Compiler warning suppressions added by this issue: none.
