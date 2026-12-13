# Upstream Project Identity

## Canonical source — KDE Invent

| Field | Observation | Status |
|---|---|---|
| Project | KRecipes (also styled Krecipes) | `CONFIRMED` |
| KDE application page | <https://apps.kde.org/krecipes/> | `CONFIRMED` |
| Official source link label | `Browse source code` | `CONFIRMED` |
| Official repository URL | <https://invent.kde.org/unmaintained/krecipes> | `CONFIRMED` |
| Repository path | `unmaintained/krecipes` | `CONFIRMED` as the path linked by KDE |
| Namespace path segment | `unmaintained` | `CONFIRMED` as a literal URL component; namespace metadata itself not retrieved |
| KDE catalogue maintenance classification | `Unmaintained`; page says it is no longer released by KDE | `CONFIRMED` |
| Repository reachability at observation time | `UNKNOWN` — inspection clients could not retrieve the Invent host; this is not evidence that the remote repository is deleted or unavailable to other clients | `UNKNOWN` |
| Default branch | `UNKNOWN` | `UNKNOWN` |
| Default branch HEAD commit | `UNKNOWN` | `UNKNOWN` |
| HEAD tree SHA | `UNKNOWN` | `UNKNOWN` |
| Branch refs | `UNKNOWN` — canonical refs endpoint did not return data | `UNKNOWN` |
| Tag refs | `UNKNOWN` — canonical refs endpoint did not return data | `UNKNOWN` |
| Accessible history metadata | `UNKNOWN` — no canonical commit/history response was obtained | `UNKNOWN` |
| Observation timestamp | `2026-12-13T02:59:45+02:00` (Europe/Helsinki) | — |

The identity of the official source locator is directly verified from the KDE Applications page: its `Browse source code` link points to `https://invent.kde.org/unmaintained/krecipes`. The same page categorizes KRecipes as `Unmaintained` and states that it is no longer released by the KDE community. See [EVIDENCE-0006](docs/evidence/EVIDENCE-0006-kde-invent-source-identity.md).

The path component `unmaintained` is directly observable. It is consistent with the KDE catalogue's `Unmaintained` classification. The GitLab namespace/group metadata was not retrieved, so no additional claim is made about the namespace object's current configuration.

### Canonical metadata retrieval limitation

Read-only retrieval of the repository page and GitLab API did not produce an upstream response in this inspection environment:

- Repository page: <https://invent.kde.org/unmaintained/krecipes>
- Project metadata: <https://invent.kde.org/api/v4/projects/unmaintained%2Fkrecipes>
- Branches: <https://invent.kde.org/api/v4/projects/unmaintained%2Fkrecipes/repository/branches?per_page=100>
- Tags: <https://invent.kde.org/api/v4/projects/unmaintained%2Fkrecipes/repository/tags?per_page=100>
- Recent commits: <https://invent.kde.org/api/v4/projects/unmaintained%2Fkrecipes/repository/commits?per_page=5>

The web retrieval returned an internal access error for the Invent page/API. Direct HTTPS requests from the execution environment failed during DNS resolution (`Could not resolve host: invent.kde.org`). No HTTP status or GitLab API payload was received. Therefore repository reachability, the default branch, HEAD commit/tree, refs, and accessible history remain `UNKNOWN`; they are not reported as absent, empty, deleted, private, or unreachable.

No clone, mirror, archive, source fetch, or history rewrite was attempted. The next provenance step is a read-only metadata retrieval from an environment that can resolve and access `invent.kde.org`, followed by recording the returned immutable commit and tree identities. Until then, no canonical source baseline can be selected.

## Secondary GitHub reference copy — not canonical

| Field | Value |
|---|---|
| Repository | <https://github.com/KDE/krecipes> |
| Repository owner | `KDE` |
| Repository visibility | `public` at observation time |
| GitHub default branch | `master` |
| Observed branch head | `d67998d70c2544d4d869b636558d9283215757ad` |
| Branch-head commit date | `2018-12-29T11:21:40Z` |
| Branch-head tree | `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17` |
| GitHub metadata `archived` | `false` at observation time |
| Metadata observation date | `2026-12-13` |

The GitHub API recheck confirms the same `master` commit and tree previously recorded in [EVIDENCE-0002](docs/evidence/EVIDENCE-0002-github-reference-copy.md). The reference copy's observed branch and tag refs are recorded separately in [EVIDENCE-0007](docs/evidence/EVIDENCE-0007-github-reference-copy-refs.md). These are GitHub-only observations; they do not fill any `UNKNOWN` KDE Invent field.

The relationship between this GitHub repository and the official KDE Invent repository remains `UNKNOWN`. The GitHub commit above is pinned only as a **secondary reference snapshot**, not as the authoritative KRecipes baseline or proof of complete history. GitHub's `archived=false` metadata is distinct from KDE's application maintenance classification.

## Historical source pointer

The README in the GitHub reference copy refers to `git://anongit.kde.org/krecipes` as the historical development source location. The relationship among the former anongit service, the KDE Invent repository, and the GitHub copy remains unverified. The historical pointer is not substituted for the current official source link.

## Maintenance status

The KDE application catalogue labels KRecipes **Unmaintained** and states that the application is no longer released by the KDE community. This official application status is distinct from GitHub's repository `archived` flag and does not establish that the GitLab project is reachable or formally archived.

## Historical technical references from the GitHub copy

The GitHub reference copy's README states that KRecipes requires KDE 4.4 or newer and Qt 4. Its top-level `CMakeLists.txt` requires KDE4. Its `src/CMakeLists.txt` references Qt 4 and KDE 4 build helpers, including `QT3_SUPPORT` definitions. These are preliminary observations from the GitHub copy only; compare them with KDE Invent before treating them as canonical. They are not a modernization recommendation.

## Baseline and preservation policy

Before a canonical baseline can be selected:

1. Retrieve the official KDE Invent project metadata and record its default branch, HEAD commit, and tree SHAs from a successful read-only response.
2. Record the canonical branch and tag refs and the accessible history boundary; preserve explicit unknowns and errors rather than inferring missing history.
3. Compare the KDE Invent history with the GitHub reference copy and the historical anongit pointer.
4. Identify submodules, large-file objects, external inputs, and release artifacts where metadata makes them applicable.
5. Select the baseline with human approval; preserve competing or incomplete histories without rewriting them.
6. Capture the complete approved source and required artifacts only under a separate, explicit preservation authorization.
7. Record archive or bundle SHA-256 digests, sizes, capture method, and date after an authorized capture.

No complete source archive, local mirror, canonical commit pin, or checksum is included in this repository bootstrap.

## External references

- KDE application catalogue: <https://apps.kde.org/krecipes/>
-Official source browser linked by KDE: <https://invent.kde.org/unmaintained/krecipes>
- KDE Invent project metadata endpoint: <https://invent.kde.org/api/v4/projects/unmaintained%2Fkrecipes>
- GitHub reference copy: <https://github.com/KDE/krecipes>
- GitHub reference README at its observed commit: <https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/README>
- GitHub reference top-level build configuration: <https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/CMakeLists.txt>
- GitHub reference source build configuration: <https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/CMakeLists.txt>
- Historical SourceForge files: <https://sourceforge.net/projects/krecipes/files/>
