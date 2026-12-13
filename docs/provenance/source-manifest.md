# Source Manifest

## Canonical source identity — KDE Invent

| Field | Value | Claim status |
|---|---|---|
| Project | KRecipes | `CONFIRMED` |
| KDE application page | <https://apps.kde.org/krecipes/> | `CONFIRMED` |
| Official source link | `Browse source code` → <https://invent.kde.org/unmaintained/krecipes> | `CONFIRMED` |
| Repository path | `unmaintained/krecipes` | `CONFIRMED` as the exact linked path |
| Namespace path segment | `unmaintained` | `CONFIRMED` literally; GitLab namespace object metadata `UNKNOWN` |
| KDE catalogue status | `Unmaintained` / no longer released by KDE | `CONFIRMED` |
| Live repository reachability | `UNKNOWN` | No upstream HTTP/API response received from this inspection environment |
| Default branch | `UNKNOWN` | Not retrieved |
| Current commit SHA | `UNKNOWN` | Not retrieved |
| Current tree SHA | `UNKNOWN` | Not retrieved |
| Branch refs | `UNKNOWN` | Canonical branches endpoint not retrieved |
| Tag refs | `UNKNOWN` | Canonical tags endpoint not retrieved |
| Accessible commit/history metadata | `UNKNOWN` | No canonical commit/history response retrieved |
| Observation timestamp | `2026-12-13T02:59:45+02:00` (Europe/Helsinki) | — |

The KDE Applications page is the direct basis for the official source identity: its `Browse source code` action links to the repository URL above, and the same page marks KRecipes `Unmaintained`. See [EVIDENCE-0006](../evidence/EVIDENCE-0006-kde-invent-source-identity.md) and the captured page at <https://apps.kde.org/krecipes/>.

`UNKNOWN` reachability must not be read as a failed upstream health check. The Invent browser/API returned an internal access error through the web retrieval channel; direct HTTPS requests from this execution environment failed at DNS resolution (`Could not resolve host: invent.kde.org`). Neither attempt returned an HTTP status or GitLab response. This establishes only that canonical metadata could not be retrieved from this environment at the observation time. It does not establish that the repository is deleted, private, empty, or unavailable to other clients.

### Canonical GitLab API locators attempted

| Purpose | Exact endpoint | Result |
|---|---|---|
| Project metadata | <https://invent.kde.org/api/v4/projects/unmaintained%2Fkrecipes> | No response; `UNKNOWN` |
| Branch refs | <https://invent.kde.org/api/v4/projects/unmaintained%2Fkrecipes/repository/branches?per_page=100> | No response; `UNKNOWN` |
| Tag refs | <https://invent.kde.org/api/v4/projects/unmaintained%2Fkrecipes/repository/tags?per_page=100> | No response; `UNKNOWN` |
| Recent commit history | <https://invent.kde.org/api/v4/projects/unmaintained%2Fkrecipes/repository/commits?per_page=5> | No response; `UNKNOWN` |

No canonical refs or history elements are reported as absent. No clone, mirror, archive download, or source retrieval was performed.

## Secondary GitHub reference copy — separate lineage, not canonical

| Field | Value |
| Repository | <https://github.com/KDE/krecipes> |
| Repository ID | `42729866` |
| Default branch | `master` |
| Commit SHA | `d67998d70c2544d4d869b636558d9283215757ad` |
| Commit date | `2018-12-29T11:21:40Z` |
| Git tree SHA | `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17` |
| Repository visibility | `public` at observation time |
| GitHub `archived` flag | `false` at observation time |
| Recheck date | `2026-12-13` |

The GitHub reference branch and tag inventory is recorded in [EVIDENCE-0007](../evidence/EVIDENCE-0007-github-reference-copy-refs.md). This data is expressly secondary. Its commit/tree values must not be copied into the canonical KDE Invent fields, and the relationship between the two repositories remains `UNKNOWN` until a direct comparison is possible.

The GitHub `archived=false` property is GitHub repository metadata only. It does not override KDE's separate application-catalogue `Unmaintained` classification.

## Capture state

`OFFICIAL_SOURCE_LOCATOR_CONFIRMED — CANONICAL_REVISION_UNKNOWN — SOURCE_CAPTURE_NOT_AUTHORIZED`

This project bootstrap contains no full clone, bundle, archive, or source checksum. The current task does not authorize cloning or mirroring, and no such action was attempted. Do not describe the original source as preserved until a separately authorized capture has been completed and verified.

## Pending provenance work

- [ ] From a network environment that can access KDE Invent, retrieve the project metadata and independently verify the project path and namespace metadata.
- [ ] Record the default branch, immutable HEAD commit SHA, and its Git tree SHA.
- [ ] Enumerate canonical branches and tags; record exact ref names and immutable object/commit SHAs.
- [ ] Retrieve and characterize accessible history metadata; state pagination limits, shallow-history indicators, or access restrictions if returned.
- [ ] Compare KDE Invent history with the GitHub reference copy and historical KDE anongit pointer; record matches and divergences without assuming equivalence.
- [ ] Determine whether submodules, LFS objects, generated assets, or external objects are required from canonical metadata/source inspection.
- [ ] Obtain a separate human authorization before any full source capture, clone, mirror, or redistribution activity.
- [ ] If capture is authorized, calculate SHA-256 digests and record file sizes, capture method, date, and custody.

## Selected immutable secondary references

The following links identify the GitHub reference copy at its observed commit. They are not verified against KDE Invent:

- `README`: <https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/README>
- Root `CMakeLists.txt`: <https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/CMakeLists.txt>
- `src/CMakeLists.txt`: <https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/CMakeLists.txt>
- `AUTHORS`: <https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/AUTHORS>
- `COPYING`: <https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/COPYING>
- `COPYING.LIB`: <https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/COPYING.LIB>

## Integrity and custody log

| Timestamp | Artifact / source | Action | Result | Performed by |
|---|---|---|---|---|
| `2026-12-13` | KDE application page | Read-only page inspection | Official `Browse source code` target and `Unmaintained` catalogue status observed; see EVIDENCE-0006 | Revival project investigation |
| `2026-12-13T02:59:45+02:00` | KDE Invent project page and GitLab API endpoints | Read-only retrieval attempt | No upstream response; canonical reachability and repository metadata remain `UNKNOWN`; no clone or mirror attempted | Revival project investigation |
| `2026-12-13` | GitHub reference repository and refs APIs | Read-only metadata inspection | Secondary `master` commit/tree and GitHub refs recorded separately; see EVIDENCE-0007 | Revival project investigation |
