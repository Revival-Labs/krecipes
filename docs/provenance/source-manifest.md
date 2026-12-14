# Source Preservation Manifest — KRecipes

This manifest records the canonical source locator and the owner-completed private preservation capture. It does not publish or relicense upstream source.

## Canonical source

| Field | Value | Status |
|---|---|---|
| Project | KRecipes | `CONFIRMED` |
| Official source locator | <https://invent.kde.org/unmaintained/krecipes> | `CONFIRMED` |
| Exact Git clone URL used | `https://invent.kde.org/unmaintained/krecipes.git` | `CONFIRMED` by capture metadata |
| Default branch at capture | `master` | `CONFIRMED` |
| Symbolic `HEAD` | `refs/heads/master` | `CONFIRMED` |
| Captured `HEAD` commit | `d67998d70c2544d4d869b636558d9283215757ad` | `CONFIRMED` |
| Captured tree SHA | `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17` — recomputed from the captured bundle at `refs/heads/master` during KRE-008 | `CONFIRMED` by EVIDENCE-0014 |
| Advertised refs | `43`: 12 branches, 27 tags, 4 backup refs | `CONFIRMED` |
| Capture ID | `20261213T123713Z` | `CONFIRMED` by capture metadata |
| Capture time | `2026-12-13T12:37:13Z` | As recorded by capture metadata/log |
| Operator | Human Project Owner; account `nikolay` | `CONFIRMED` by capture metadata |
| Git version | `2.55.0` | `CONFIRMED` by tool-version record |
| Capture script | `kre006_capture.py` version `1.3.1` | `CONFIRMED` by capture metadata |

## Private preservation artifact

- **Artifact:** `krecipes-kde-invent-all-refs.bundle`
- **Location:** `/home/nikolay/.local/share/revival-engineering/private/krecipes-preservation/krecipes/kde-invent/20261213T123713Z/krecipes-kde-invent-all-refs.bundle`
- **Size:** `30,796,255` bytes
- **SHA-256:** `16061652ed3cc0c2d5046c1eb6536ff67b12a72ba437bca00827434e0409396c`
- **Checksum file:** `SHA256SUMS` (`6,640` bytes; SHA-256 `7c565553c03a48620930239296c47da4d479014580096c202f889aabdadfee08`)
- **Source/ref manifest SHA-256:** `70e87c7bdfa853bfbf6cfa76ed6bf16f0a29413cddcf0d26177cc7e7f0a0489e`
- **Access:** private local owner-controlled storage; no public repository copy was added.
- **Staging:** the temporary `.staging/20261213T123713Z` directory was removed after verification succeeded.

The supplied bundle bytes were hashed during review and matched the digest in `SHA256SUMS`. See [EVIDENCE-0013](../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md) for the recorded verification results and storage/network qualifications.

The owner capture records a successful full mirror clone and bundle creation. The before/after remote advertisements contained the same 43 refs and the same symbolic `HEAD`. The captured mirror refs, bundle refs, and round-trip clone refs matched exactly; all corresponding diff files are empty.

## Integrity verification

`git fsck --full` returned exit code `0` for both the captured mirror and the bundle round-trip clone. `git bundle verify`, run in a fresh bare repository, returned exit code `0` and reported that the bundle was valid and contained complete history for its refs. The captured, bundle, and round-trip `HEAD` values all equal `d67998d70c2544d4d869b636558d9283215757ad`.

This verifies the bundle against the advertised refs captured at that time. It does not claim that hidden refs, unreachable objects, server reflogs, or any data outside the authorized ref set were captured.

## Scope limits and omissions

The capture intentionally did not include:

- `KDE/krecipes` GitHub reference-copy refs/history;
- SourceForge and Debian release archives;
- refs not advertised by KDE Invent at capture time, unreachable Git objects, or server-side reflogs;
- external Git LFS payload objects (no Git LFS pointer file was found in the captured `master` tree during KRE-008; other refs and external payload availability were not exhaustively audited);
- contents of separate submodule repositories (no gitlink entry was found in captured `master`; other refs and any external submodule repositories were not separately audited);
- credentials, private recipe collections, user databases, or other non-public application data.

The capture preflight records `/home` as `ext4` and records the Human Project Owner's explicit waiver of the LUKS/dm-crypt requirement, accepting the unencrypted-at-rest risk for this private copy. The owner also confirmed that the destination was local, private, unsynchronized/unshared, and had sufficient free space. The network restriction to `invent.kde.org` was owner-attested; the capture script did not independently verify host-level egress filtering. These qualifications are preserved in [EVIDENCE-0013](../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md).

The file-level review of the captured `master` tree is recorded in [EVIDENCE-0014](../evidence/EVIDENCE-0014-kde-invent-file-level-license-inventory.md), including the exact tree SHA and per-path notices. Third-party rights and redistribution permission remain unresolved for multiple path groups. This private bundle does not authorize import into the public Revival repository, redistribution, republication, public mirroring, or release. Keep upstream source separate from Revival Engineering documentation and contributions.

## Current preservation state

`OFFICIAL_SOURCE_LOCATOR_CONFIRMED — HEAD_PINNED — PRIVATE_CAPTURE_COMPLETE — FILE_LEVEL_REVIEW_RECORDED — THIRD_PARTY_RIGHTS_OPEN`

KRE-006 now combines capture and integrity verification; a separate KRE-007 task is no longer required. The source remains in the approved private location. The project repository does not contain the upstream source tree.

## File-level rights review

- Captured `master` commit/tree: `d67998d70c2544d4d869b636558d9283215757ad` / `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`.
- The canonical tree matches the previously recorded GitHub reference-copy `master` tree by both commit and tree object ID; the comparison is limited to this snapshot.
- Full path list: [license-path-inventory.tsv](license-path-inventory.tsv).
- Findings and remaining rights questions: [license-inventory.md](license-inventory.md), [third-party material register](third-party-material-register.md), and [unresolved-rights.md](unresolved-rights.md).
- This update records a static inventory only. It does not authorize source import or redistribution and does not change any governance gate.
