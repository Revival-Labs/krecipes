# INVESTIGATION-KRE-005 — Source-Preservation Method and Destination Options

- **Record status:** `OWNER DECISION RECORDED — AUTH-KRE-0002 EXECUTED; CAPTURE COMPLETE`
- **Decision date:** `2026-12-13`
- **Project:** KRecipes
- **Human Project Owner:** Nikolay Iankovich (`NYankovich`; `n.yankovich@mail.ru`), self-identified and recorded in `docs/governance/intake.md`; GitHub account-to-person linkage was not independently verified
- **Related issues:** `KRE-003`, `KRE-004`, `KRE-005`
- **Working-copy archive:** `krecipes(4).zip`
- **Working-copy archive SHA-256:** `59bb69afea807759c5d4107a7142c1caa78b67ca8e1ac558a8591f3ecd05c46b`
- **Working-copy branch/ref:** `main` points to `35e27dcb5223f57ac2c4e9f502d06c63597da4ffb46aea527fd76cc20cf50579` in the supplied SHA-256-format Git repository.
- **Change category:** `DOCUMENTATION`
- **Capture performed:** `YES` — owner-completed capture `20261213T123713Z`; see [EVIDENCE-0013](../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md)

## 1. Question and authorization boundary

This investigation compares source-preservation methods and records the Human Project Owner's decision. The owner approved Option A and expressly delegated selection of the exact absolute destination path. The path selected under that instruction and the narrow capture authorization are recorded in [AUTH-KRE-0002](../governance/task-authorizations/AUTH-KRE-0002-KRE-005-source-preservation.md).

This authorization is specific to one private preservation capture from KDE Invent. It does not reuse or expand `AUTH-KRE-0001`, which remains limited to KRE-004 read-only source-lineage inspection. It does not change G1, G2, G3, or G4, and it does not authorize implementation, redistribution, publication, or release.

At the time the initial analysis was written, capture had not been performed. The owner subsequently completed the one-time capture under AUTH-KRE-0002; the current completion state is recorded in section 11 and [EVIDENCE-0013](../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md). AI execution of source capture was not authorized and was not performed.

## 2. Source and rights facts at the time of the initial options analysis

| Item | Current finding | Status |
|---|---|---|
| Official source locator | <https://invent.kde.org/unmaintained/krecipes> | `CONFIRMED` as the KDE Applications source link |
| Official Git clone URL | Not retrieved from the KDE Invent repository UI/API | `UNKNOWN` |
| KDE Invent default branch, HEAD, tree, branches, and tags | Not retrieved | `UNKNOWN` |
| GitHub reference copy | <https://github.com/KDE/krecipes> | `CONFIRMED` as a separate public reference copy |
| GitHub relation to KDE Invent | Not established | `UNKNOWN` |
| SourceForge release listing | Latest visible version folder is `2.0-beta2`; archive bytes and digest were not retrieved | `CONFIRMED` as listing metadata; archive equivalence `UNKNOWN` |
| Debian source package | `2.1.0` source archive is listed; bytes and digest were not retrieved | `CONFIRMED` as archive metadata; equivalence to the GitHub tag `UNKNOWN` |
| License coverage | KDE catalogue says GPL-2.0+; the GitHub reference copy contains GPLv2 and LGPLv2.1 license texts; file-level scope and official Invent correspondence remain unresolved | `CONFIRMED` indicators; complete scope `UNKNOWN` |
| Redistribution | Not approved | `CONFIRMED` from the project intake restrictions |

See [UPSTREAM.md](../../UPSTREAM.md), [EVIDENCE-0005](../evidence/EVIDENCE-0005-license-material.md), [EVIDENCE-0006](../evidence/EVIDENCE-0006-kde-invent-source-identity.md), [EVIDENCE-0009](../evidence/EVIDENCE-0009-github-history-tree-comparison.md), and [EVIDENCE-0011](../evidence/EVIDENCE-0011-release-archive-metadata.md).

## 3. Preservation options considered

| Option | History completeness | Integrity and verification | Licensing and privacy implications | Access, retention, and operational implications |
|---|---|---|---|---|
| **A. Full Git bundle of all advertised refs, generated from a temporary mirror** | Captures commits and objects reachable from every ref advertised by the canonical repository at capture time. Does not include server-hidden/unadvertised refs, unreachable objects, server reflogs, Git LFS payloads, or separate submodule repositories. | A saved ref manifest, `git fsck --full`, `git bundle list-heads`, `git bundle verify`, a round-trip clone, and SHA-256 digests provide repeatable integrity checks. | Preserves published commit metadata and license/copyright files in the captured objects. The unresolved file-level license audit remains a blocker for import or redistribution. Contributor names and email addresses in commit metadata require private access controls. | Produces a portable offline artifact. A temporary mirror is discarded after successful verification; the bundle and manifests are retained in a private local directory on the owner's encrypted home filesystem. |
| **B. Persistent bare mirror (`git clone --mirror`)** | Same advertised-ref/reachable-history boundary as option A when fetched at the same time. It does not reveal hidden server refs or preserve server reflogs. | `git fsck --full`, captured ref/object manifests, and checksums can verify the local copy. | Same copyright, notice, contributor-metadata, and redistribution restrictions as option A. | Convenient for future local inspection, but it remains a mutable Git repository. Later fetch/update operations can change the stored refs, so it requires stricter write controls and ongoing integrity management. |
| **C. Release-archive capture** | Preserves selected release snapshots only. It does not preserve branches, tags not represented by the archive, intermediate commits, or complete source history. | Record the exact download URL, file name, publisher metadata, byte size, SHA-256, and any detached signature/checksum file. Archive-to-Git equivalence requires a separate content comparison. | Preserve original notices and packaging metadata. Existing rights uncertainty still prohibits assuming public redistribution. Archives may contain generated or bundled third-party material that needs separate inspection. | Simple immutable files and suitable for offline storage, but multiple archives are needed to represent multiple releases. Current SourceForge and Debian listings are not proof that the archives match Git refs. |
| **D. Defer capture** | No new history or source snapshot is obtained. | No new capture integrity claim is created. | Avoids copying source before storage and rights questions are settled. | No storage destination or retention burden. The project remains documentation-only. |

Git command semantics are supported by [EVIDENCE-0012](../evidence/EVIDENCE-0012-git-preservation-command-semantics.md), based on the official Git manuals for [`git clone`](https://git-scm.com/docs/git-clone), [`git bundle`](https://git-scm.com/docs/git-bundle), and [`git fsck`](https://git-scm.com/docs/git-fsck).

## 4. Owner decision — Option A approved

**Selected and approved: Option A — one full Git bundle of all refs advertised by the official KDE Invent KRecipes repository, generated from a temporary, full, non-shallow, non-filtered mirror clone.**

The owner approved Option A in the project conversation dated `2026-12-13` and instructed the agent to choose the most appropriate exact absolute destination. The selected path is recorded in AUTH-KRE-0002. This is a private preservation snapshot, not an ongoing mirror.

Reasons for selecting Option A:

1. It preserves all commits and Git objects reachable from the refs the canonical server advertises at capture time.
2. The bundle is a single portable, self-contained artifact suitable for offline verification and retention.
3. The captured ref list and symbolic default `HEAD` can be stored separately and compared with the bundle's refs.
4. The mirror is used only as staging; it is not updated after capture and is not retained as a live remote mirror.
5. The GitHub reference copy and SourceForge/Debian archives remain separate sources and are not silently merged into the canonical capture.

This decision does not establish that the GitHub reference copy matches KDE Invent. A Git bundle does not include hidden server refs, reflogs, Git LFS payloads, or submodule contents.

## 5. Authorized source scope and exact ref rule

**Primary source locator:** <https://invent.kde.org/unmaintained/krecipes>

**Exact Git transport URL at authorization time:** `UNKNOWN`; the human operator was required to copy the exact HTTPS clone URL from the official KDE Invent project page immediately before capture. The owner-provided capture record later confirmed `https://invent.kde.org/unmaintained/krecipes.git`; see [EVIDENCE-0013](../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md).

The authorized ref set is dynamic and defined as:

- The symbolic default `HEAD` and its target branch reported by the official repository at capture time.
- Every Git ref advertised by the official repository immediately before capture, including all advertised `refs/heads/*`, `refs/tags/*`, and any other advertised `refs/*`.
- Every advertised ref name and full object ID, plus the raw `git ls-remote --symref` output, must be saved in the capture manifest.
- The advertised list, mirror refs, bundle refs, and round-trip clone refs must reconcile exactly. Re-query the remote after the mirror clone and stop if its refs or symbolic `HEAD` changed during capture.

Excluded from this authorization: the GitHub reference copy; SourceForge and Debian archives; server-hidden or unadvertised refs; unreachable objects and reflogs; Git LFS payloads; submodule repositories; any source import into this project; and any public or private remote hosting.

## 6. Selected destination, access model, and retention

**Exact absolute destination root:**

`/home/nikolay/.local/share/revival-engineering/private/krecipes-preservation`

This path was selected under the owner's explicit instruction to choose the path. The earlier owner-supplied terminal prompt identified the local Linux account as `nikolay`. The location is under that user's local application-data directory, outside the project working tree, and does not rely on an external host or public repository.

| Field | Authorized value / condition |
|---|---|
| Storage | Initial authorization required LUKS/dm-crypt encryption at rest; the owner later waived this condition at preflight and accepted the unencrypted-at-rest risk. The recorded `/home` filesystem is `ext4` and is not represented as encrypted; see [EVIDENCE-0013](../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md). |
| Capture directory | `/home/nikolay/.local/share/revival-engineering/private/krecipes-preservation/krecipes/kde-invent/<capture-id>/` |
| Temporary staging | `/home/nikolay/.local/share/revival-engineering/private/krecipes-preservation/.staging/<capture-id>/` |
| Final bundle | `krecipes-kde-invent-all-refs.bundle` |
| Access | Owner-only; directories `0700`, files `0600`; verify ownership by `nikolay`. |
| Synchronization | No cloud sync, shared drive, network share, public bucket, web root, or automatic remote backup. |
| Retention | Indefinite until the Human Project Owner explicitly authorizes disposal; no automatic expiry. |
| Public visibility | None. |
| Redistribution / republication | Not authorized; prohibited by this task authorization. |
| Upstream contact | Not included. Applicable notice obligations remain to be followed; this is not a legal conclusion. |

**Mandatory destination preflight:** The selected path was exact. At authorization time, encryption status was `UNKNOWN` pending preflight; the owner later waived the LUKS/dm-crypt requirement and accepted the unencrypted-at-rest risk. The recorded `/home` filesystem was `ext4` and is not represented as encrypted. See the owner-supplied outcome in [EVIDENCE-0013](../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md).

## 7. Procedure and command authority

The complete command allowlist, environment constraints, network policy, checksums, and stop conditions are recorded in [AUTH-KRE-0002](../governance/task-authorizations/AUTH-KRE-0002-KRE-005-source-preservation.md). Only the Human Project Owner may run that procedure under this authorization. It is not permission for an AI agent to clone, mirror, bundle, or otherwise capture source bytes.

The procedure requires:

1. Read-only preflight of the destination filesystem, encryption, ownership, permissions, available space, and synchronization status.
2. Confirmation of the exact HTTPS clone URL from the official KDE Invent project UI and a restricted outbound network path to `invent.kde.org:443` only.
3. Capture of pre- and post-clone advertised refs and symbolic `HEAD`.
4. A temporary `git clone --mirror --no-recurse-submodules` without shallow or filter options.
5. Ref reconciliation, `git fsck --full`, `git bundle create --all`, `git bundle verify` in a fresh bare repository, and a round-trip clone with a second full integrity check.
6. SHA-256 checksums for the bundle and saved manifests/logs, retained with the artifact.
7. Deletion of only the explicitly named temporary staging directory after every check succeeds.

A failed, changed, incomplete, or unverifiable check is a stop condition. Do not repair or rewrite upstream history, retry against a changed ref set, or broaden the operation under this authorization.

## 8. Licensing, privacy, and redistribution restrictions

- Keep all original copyright, license, attribution, and third-party notices intact in the bundle.
- `RISK-0001` remains `HIGH`; the file-level license audit is incomplete. This authorization permits only the explicitly described private preservation copy, subject to applicable law and license conditions.
- If a legal or license condition is unclear or appears to require additional permission, stop before capture and obtain the appropriate review.
- Permission to make this private copy does not authorize import into this repository, redistribution, republication, public mirroring, sharing, or release.
- Keep the capture owner-only because public commit metadata may contain contributor names and email addresses.
- No recipe databases, personal recipe collections, credentials, secrets, or non-public KRecipes data are in scope.
- No upstream notification/contact is included. This does not claim that all license or legal notice obligations have been exhaustively assessed.

## 9. Stop conditions

Do not start or continue capture if any of the following occurs:

1. The local account is not `nikolay` or the selected absolute destination cannot be used exactly as recorded.
2. LUKS/dm-crypt encryption of the filesystem containing the destination cannot be verified.
3. The directory is not owner-only, is automatically synchronized, is shared, or lacks sufficient free space.
4. The exact official HTTPS clone URL cannot be confirmed from the KDE Invent project page.
5. Outbound access cannot be restricted to `invent.kde.org:443`, or a redirect/connection leaves the approved host.
6. The source locator resolves to a different project, the advertised refs cannot be listed, or refs/`HEAD` change between pre- and post-clone checks.
7. The mirror is shallow, partial, filtered, or omits any advertised ref.
8. Git reports missing/corrupt objects, the bundle cannot be independently verified, or round-trip refs do not match.
9. LFS objects, submodules, secrets, personal data, or licensing issues require actions outside this authorization.
10. Anyone proposes public hosting, redistribution, republication, or an archive download.

## 10. Decision and resulting state

- **Human Project Owner:** Nikolay Iankovich.
- **Decision date:** `2026-12-13`.
- **Approved method:** `A — full Git bundle of all advertised official KDE Invent refs, created from a temporary mirror`.
- **Destination selected under owner delegation:** `/home/nikolay/.local/share/revival-engineering/private/krecipes-preservation`.
- **Authorization record:** [AUTH-KRE-0002](../governance/task-authorizations/AUTH-KRE-0002-KRE-005-source-preservation.md), state `EXECUTED — ONE-TIME AUTHORIZATION CONSUMED`.
- **Capture status:** `COMPLETE` — capture `20261213T123713Z`; outcome and qualifications are in [EVIDENCE-0013](../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md).
- **AI source-capture execution:** `NOT AUTHORIZED` and not performed.
- **G1/G2/G3/G4:** remain `NOT GRANTED`; this preservation authorization does not change them.

The Human Project Owner may revoke this authorization by explicit recorded instruction. Stop immediately and retain the audit record.

## 11. Post-authorization capture outcome

The Human Project Owner completed the approved one-time capture as `20261213T123713Z` using `https://invent.kde.org/unmaintained/krecipes.git`. The capture contains all 43 refs advertised at capture time (12 branches, 27 tags, and 4 backup refs) and the `master` HEAD commit `d67998d70c2544d4d869b636558d9283215757ad`. The bundle SHA-256 is `16061652ed3cc0c2d5046c1eb6536ff67b12a72ba437bca00827434e0409396c`; the bundle was verified and a round-trip clone passed the recorded integrity checks.

The preflight records the owner's waiver of the original LUKS/dm-crypt requirement and acceptance of the unencrypted-at-rest risk. This qualification, the owner-attested network restriction, the checksum, and explicit source omissions are retained in [EVIDENCE-0013](../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md). The bundle remains private and outside the project repository. The capture does not authorize source import, redistribution, or a G1 baseline decision.

## 12. Related records

- [Intake record](../governance/intake.md)
- [Gate status](../governance/gate-status.md)
- [Task authorization register](../governance/task-authorizations/README.md)
- [AUTH-KRE-0002 — KRE-005 private source-preservation authorization](../governance/task-authorizations/AUTH-KRE-0002-KRE-005-source-preservation.md)
- [Existing KRE-004 authorization — AUTH-KRE-0001](../governance/task-authorizations/AUTH-KRE-0001-KRE-004-source-lineage.md)
- [KRE-004 source-lineage investigation](INVESTIGATION-KRE-004-source-lineage.md)
- [UPSTREAM.md](../../UPSTREAM.md)
- [EVIDENCE-0005 — License material](../evidence/EVIDENCE-0005-license-material.md)
- [EVIDENCE-0011 — Release archive metadata](../evidence/EVIDENCE-0011-release-archive-metadata.md)
- [EVIDENCE-0012 — Git preservation command semantics](../evidence/EVIDENCE-0012-git-preservation-command-semantics.md)
- [EVIDENCE-0013 — KDE Invent preservation capture](../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md)
