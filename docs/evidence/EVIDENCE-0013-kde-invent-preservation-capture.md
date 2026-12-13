# EVIDENCE-0013 — KDE Invent KRecipes private preservation capture

- **Evidence ID:** `EVIDENCE-0013`
- **Type:** `PRESERVATION / HISTORY / INTEGRITY`
- **Capture timestamp:** `2026-12-13T12:37:13Z` (as recorded by the capture metadata and log)
- **Responsible operator:** Human Project Owner; operator account recorded as `nikolay`
- **Authorization:** [AUTH-KRE-0002](../governance/task-authorizations/AUTH-KRE-0002-KRE-005-source-preservation.md)
- **Canonical source:** <https://invent.kde.org/unmaintained/krecipes>
- **Exact clone URL:** `https://invent.kde.org/unmaintained/krecipes.git`
- **Capture ID:** `20261213T123713Z`

## Artifact and provenance

The owner supplied the capture metadata, logs, manifests, verification output, checksum file, and the resulting bundle in `20261213T12.7z`. The final bundle is retained outside this repository at:

`/home/nikolay/.local/share/revival-engineering/private/krecipes-preservation/krecipes/kde-invent/20261213T123713Z/krecipes-kde-invent-all-refs.bundle`

| Field | Recorded value |
|---|---|
| Bundle size | `30,796,255` bytes |
| Bundle SHA-256 | `16061652ed3cc0c2d5046c1eb6536ff67b12a72ba437bca00827434e0409396c` |
| `SHA256SUMS` size | `6,640` bytes |
| `SHA256SUMS` SHA-256 | `7c565553c03a48620930239296c47da4d479014580096c202f889aabdadfee08` |
| Source/ref manifest SHA-256 | `70e87c7bdfa853bfbf6cfa76ed6bf16f0a29413cddcf0d26177cc7e7f0a0489e` |
| Git version | `git version 2.55.0` |
| Python version | `3.14.8` |
| Capture script | `kre006_capture.py`, version `1.3.1` |
| Capture script SHA-256 | `d610178e775462a1dc4fea64fa6a25998d6c9642a2fa5fa825334c02e70a0165` |
| Temporary staging | Removed after the final verification sequence |

The bundle SHA-256 was recalculated from the bundle bytes contained in the supplied archive and matched the corresponding `SHA256SUMS` entry. This check read the bundle as data; no upstream program or build script was executed.

## Captured source identity and refs

- Symbolic `HEAD`: `refs/heads/master`.
- Captured `HEAD` commit: `d67998d70c2544d4d869b636558d9283215757ad`.
- Advertised refs before and after the mirror clone: `43` in each snapshot.
- Captured advertised refs: `12` branches, `27` tags, and `4` backup refs (`43` total).
- The bundle verification output lists those 43 refs plus `HEAD` (44 entries).
- The tree SHA is not separately recorded in the supplied capture manifest and remains `UNKNOWN` in this record.

The captured `HEAD` commit object ID exactly matches the previously observed `KDE/krecipes` GitHub `master` object ID. This confirms a common tip commit object; it does not prove that every ref, the full server-side history, or any unadvertised object is identical between the repositories.

## Integrity checks recorded in the capture

| Check | Result |
|---|---|
| Pre-clone vs post-clone advertised refs | Identical; `advertised-before-after.diff` is empty |
| Pre-clone vs post-clone symbolic `HEAD` | Identical; `head-before-after.diff` is empty |
| Advertised refs vs captured mirror refs | Identical; `advertised-vs-captured.diff` is empty |
| Captured refs vs bundle refs | Identical; `captured-vs-bundle.diff` is empty |
| Captured refs vs bundle round-trip clone refs | Identical; `captured-vs-roundtrip.diff` is empty |
| Captured mirror `git fsck --full` | Exit code `0`; no diagnostic output recorded |
| `git bundle verify` in a fresh bare repository | Exit code `0`; bundle reported valid and history complete for the bundle's refs |
| Bundle round-trip mirror clone | Exit code `0` |
| Round-trip clone `git fsck --full` | Exit code `0`; no diagnostic output recorded |
| Captured, bundle, and round-trip `HEAD` | Same commit `d67998d70c2544d4d869b636558d9283215757ad` |
| Temporary staging cleanup | Completed after checks passed |

These checks establish integrity relative to the 43 refs advertised by KDE Invent during this capture. They do not prove that the server advertises every ref/object it stores.

## Storage and network notes

The capture preflight records `/home` on an `ext4` filesystem and explicitly records the Human Project Owner's waiver of the LUKS/dm-crypt-at-rest requirement. The owner accepted the unencrypted-at-rest storage risk for this private capture. This is a recorded risk waiver, not evidence that the filesystem is encrypted.

The preflight also records the owner's confirmation that the destination is local, private, not synchronized/shared, and has sufficient free space. The network policy states that outbound HTTPS/TCP 443 was restricted to `invent.kde.org` by the operator; the capture script itself does not independently prove host-level egress filtering. Git HTTP redirects were enabled for redirects returned by KDE Invent.

## Explicit omissions and unresolved limits

The capture's `omitted-unavailable.txt` records the following exclusions or limits:

- GitHub `KDE/krecipes` refs/history and SourceForge/Debian release archives were not captured.
- Hidden or unadvertised refs, unreachable objects, and server-side reflogs cannot be enumerated by this method.
- Git LFS payload objects stored outside Git were not captured. Reachable LFS pointer blobs, if present, remain ordinary Git objects; LFS presence was not separately audited.
- Separate submodule repositories were not fetched or inspected. Reachable gitlink entries and referenced commit IDs, if present, remain in the captured Git objects.
- Credentials, private recipe collections, user databases, and other non-public application data were excluded.
- The file-level license audit and redistribution permission remain unresolved. The private preservation capture does not authorize source import, redistribution, republication, or public hosting.

## Claim status

- `CONFIRMED` — owner-supplied capture records identify KDE Invent as the clone source, the exact capture ID, the captured `HEAD`, the 43 advertised refs, and successful integrity-check results.
- `CONFIRMED` — the supplied bundle bytes match the bundle SHA-256 recorded in `SHA256SUMS`.
- `CONFIRMED` — the captured `HEAD` object ID equals the previously recorded GitHub `master` object ID.
- `UNKNOWN` — KDE Invent tree SHA is not separately recorded in the supplied capture files.
- `UNKNOWN` — hidden/unadvertised refs, unreachable server objects, LFS payload availability, and separate submodule contents.
- `UNKNOWN` — complete file-level license coverage and redistribution obligations.

## Related records

- [Source manifest](../provenance/source-manifest.md)
- [UPSTREAM.md](../../UPSTREAM.md)
- [KRE-005 preservation-method investigation](../investigations/INVESTIGATION-KRE-005-source-preservation-options.md)
- [Git preservation command semantics](EVIDENCE-0012-git-preservation-command-semantics.md)
