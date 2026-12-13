# EVIDENCE-0006 — KDE Invent Source Identity and Metadata Retrieval Limits

- **Type:** `DOCUMENTATION` / `HISTORY`
- **Observed at:** `2026-12-13T02:59:45+02:00` (Europe/Helsinki)
- **Primary source:** <https://apps.kde.org/krecipes/>
- **Official source link target:** <https://invent.kde.org/unmaintained/krecipes>
- **GitLab project metadata endpoint:** <https://invent.kde.org/api/v4/projects/unmaintained%2Fkrecipes>
- **Immutable KDE Invent revision:** `UNKNOWN` — no commit response was obtained

## Direct observations — `CONFIRMED`

The KDE Applications page was opened and its rendered content directly showed:

- KRecipes as the page title;
- category `Unmaintained`;
- the statement that the app is unmaintained and no longer released by the KDE community;
- the `Browse source code` link, whose target is `https://invent.kde.org/unmaintained/krecipes`;
- the catalogue's `GPL-2.0+` label.

The browser evidence at capture time exposes the relevant page content at lines 5–18 of <https://apps.kde.org/krecipes/>. The link target is also represented by the exact official repository locator above.

The official repository path is therefore recorded as `unmaintained/krecipes`. The path component `unmaintained` is directly visible. The KDE catalogue independently uses the `Unmaintained` category. The live GitLab namespace/group object metadata was not retrieved; its configured name/type is not asserted beyond the exact linked path.

## Retrieval attempts and results — `UNKNOWN`

Read-only retrieval was attempted for the following canonical URLs:

| Purpose | URL | Result |
|---|---|---|
| Project page | <https://invent.kde.org/unmaintained/krecipes> | Web retrieval returned an internal access error; no HTTP status obtained |
| Project metadata | <https://invent.kde.org/api/v4/projects/unmaintained%2Fkrecipes> | No response; direct HTTPS request failed during DNS resolution |
| Branch list | <https://invent.kde.org/api/v4/projects/unmaintained%2Fkrecipes/repository/branches?per_page=100> | No response; direct HTTPS request failed during DNS resolution |
| Tag list | <https://invent.kde.org/api/v4/projects/unmaintained%2Fkrecipes/repository/tags?per_page=100> | No response; direct HTTPS request failed during DNS resolution |
| Recent commits | <https://invent.kde.org/api/v4/projects/unmaintained%2Fkrecipes/repository/commits?per_page=5> | No response; direct HTTPS request failed during DNS resolution |

The execution environment reported `Could not resolve host: invent.kde.org`. The browser retrieval channel returned an internal access error. Neither produced a GitLab HTTP status or API payload. These are failures of the inspection path from this environment, not evidence that the repository itself is deleted, private, empty, unreachable to all clients, or missing refs.

Accordingly, at the observation timestamp the following remain `UNKNOWN`:

- whether the repository page/API is reachable from a normal external client;
- the default branch;
- current branch HEAD commit SHA and tree SHA;
- canonical branch and tag names/object IDs;
- accessible commit-history metadata and its completeness boundary;
- namespace/group metadata beyond the path component in the official KDE link.

No field was filled from the GitHub reference copy. No clone, mirror, source archive, source-content fetch, or history rewrite was performed.

## Claim classification

| Claim | Status | Basis / limitation |
|---|---|---|
| KDE currently links KRecipes source browser to `invent.kde.org/unmaintained/krecipes` | `CONFIRMED` | Direct `Browse source code` target on KDE Applications page |
| Path component is `unmaintained` | `CONFIRMED` | Literal path segment in the official link target |
| KDE catalogue classifies KRecipes as `Unmaintained` | `CONFIRMED` | Direct category and explanatory statement on the page |
| GitLab namespace object is configured as an unmaintained group | `INFERRED` only | Consistent with path and catalogue category; GitLab namespace object metadata not retrieved |
| KDE Invent repository responded to this inspection environment | `UNKNOWN` | No HTTP response; DNS resolution failure and web access error |
| Canonical branch, commit, tree, refs, and history | `UNKNOWN` | No canonical GitLab metadata response |
| GitHub reference copy is identical to or descends from the current KDE Invent repository | `UNKNOWN` | No direct comparison possible |

## Immutable locator and limitations

The official KDE Applications page is mutable. Its exact URL and access timestamp are recorded above; no immutable KDE Invent commit/ref could be captured. The canonical GitLab API endpoints are recorded as exact attempted locators, not as successful evidence payloads. No upstream commit or tree SHA is fabricated.

## Related records

- [UPSTREAM.md](../../UPSTREAM.md)
- [Source manifest](../provenance/source-manifest.md)
- [EVIDENCE-0002 — GitHub reference copy](EVIDENCE-0002-github-reference-copy.md)
- [EVIDENCE-0007 — GitHub reference-copy refs](EVIDENCE-0007-github-reference-copy-refs.md)
