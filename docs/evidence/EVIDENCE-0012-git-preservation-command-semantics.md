# EVIDENCE-0012 — Official Git Preservation Command Semantics

- **Type:** `DOCUMENTATION` / `TOOLING`
- **Observed on:** `2026-12-13`
- **Responsible capture tool:** Opened the official Git documentation pages listed below; no Git command was executed for this evidence entry.
- **Scope:** Documentation of Git mirror, bundle, and object-integrity command semantics. This is not evidence that any KRecipes source was captured.

## Source locators

- `git clone` manual: <https://git-scm.com/docs/git-clone>
- `git bundle` manual: <https://git-scm.com/docs/git-bundle>
- `git fsck` manual: <https://git-scm.com/docs/git-fsck>
- Git LFS overview: <https://github.com/git-lfs/git-lfs/blob/main/docs/man/git-lfs.adoc>
- `git lfs fetch` manual: <https://github.com/git-lfs/git-lfs/blob/main/docs/man/git-lfs-fetch.adoc>

## Direct observations

1. The `git clone --mirror` option implies `--bare`, maps all refs (including remote-tracking refs and notes) into the target, and configures a refspec that can overwrite those refs during a later remote update. A mirror is therefore a snapshot of refs advertised and fetched at capture time, not evidence of server-side hidden or unadvertised refs.
2. `git bundle create` accepts `--all` to package all refs. A bundle stores Git objects and refs for offline transfer; `git bundle list-heads` lists the refs stored in it.
3. `git bundle verify` checks the bundle format and whether prerequisite commits are available in the repository in which verification runs.
4. `git fsck` checks the connectivity and validity of Git objects. Its documentation distinguishes full checks from connectivity-only checks.

## Interpretation and limitations

- These command semantics support a reproducible procedure for capturing the complete object history reachable from the selected, advertised refs.
- They do not prove that the remote server advertises every ref it stores, that unreachable objects or server reflogs are captured, or that a mirror is identical to an upstream server's internal storage.
- The Git bundle contains Git LFS pointer blobs when present, not the associated LFS payloads stored on a separate LFS server. Capturing those payloads requires a separate `git lfs fetch` operation and separate network/destination authorization.
- The proposed clone uses `--no-recurse-submodules`; submodule gitlink entries, if present, remain references only. The contents of separate submodule repositories require separate discovery and authorization.
- A successful `git fsck` or `git bundle verify` is an integrity check for the captured Git data; it is not a license review, security audit, content-equivalence proof against another source, or proof of historical completeness.
- No KRecipes source bytes were cloned, mirrored, bundled, or downloaded as part of this observation.

## Related records

- [KRE-005 preservation-options investigation](../investigations/INVESTIGATION-KRE-005-source-preservation-options.md)
- [EVIDENCE-0005 — GitHub reference-copy license material](EVIDENCE-0005-license-material.md)
- [EVIDENCE-0009 — GitHub history/tree comparison](EVIDENCE-0009-github-history-tree-comparison.md)
- [EVIDENCE-0011 — Release archive metadata](EVIDENCE-0011-release-archive-metadata.md)
