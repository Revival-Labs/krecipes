# INVESTIGATION-KRE-004 — Official and Secondary Source-Lineage Comparison

- **Investigation ID:** `INVESTIGATION-KRE-004`
- **Issue:** `KRE-004 — Compare official and secondary source histories`
- **Date:** `2026-12-13`
- **Investigator:** AI assistant operating under `AUTH-KRE-0001` (L0–L2; read-only public metadata and documentation only)
- **Project working-copy baseline:** `krecipes(3).zip`, SHA-256 `cf156f2c9db6364c4fb10c6778c2af0f82c82d5251d842aa3385478ab511666e`; configured branch `main`, no resolvable `HEAD` commit in the supplied archive
- **Canonical upstream baseline:** `UNKNOWN`; KDE Invent project refs were not accessible to this retrieval environment
- **Change category:** `DOCUMENTATION`
- **Risk:** `LOW`
- **Decision status:** investigation report only; no source baseline selected and no lifecycle gate changed
- **Observation time:** `2026-12-13T01:57:33+00:00` (UTC `2026-12-13T01:57:33Z`)

## 1. Question

What is the lineage relationship and relative completeness of the official KDE Invent source locator, the `KDE/krecipes` GitHub reference copy, the historical `anongit.kde.org` location, and the publicly listed source release archives? Which canonical baseline and fallback candidates are supportable without silently promoting a secondary copy?

## 2. Authorized method and boundaries

The comparison used only read-only public metadata and page inspection:

- GitHub repository, branch, tag, commit, compare, and recursive tree APIs.
- KDE Applications source locator and a public KDE Sysadmin infrastructure announcement reproduced in a mailing-list archive.
- SourceForge release directory and file metadata pages.
- Debian Sources version index and Debian archive directory metadata.
- Local inspection of the supplied project ZIP, its Git configuration, and Git status only.

The project archive SHA-256 is `cf156f2c9db6364c4fb10c6778c2af0f82c82d5251d842aa3385478ab511666e`. Its Git configuration names remote `origin` as <https://github.com/Revival-Engineering/krecipes.git> and configures branch `main`, but `git status` reports `No commits yet on main`; `HEAD` does not resolve to a commit in the supplied archive.

No upstream clone, mirror, Git transport request, source/archive download, binary download, source execution, dependency installation, build, test, database operation, or contact with upstream maintainers was performed.

## 3. Findings

### 3.1 Official KDE Invent source

- `CONFIRMED`: KDE's application catalogue links the `Browse source code` action to <https://invent.kde.org/unmaintained/krecipes> and classifies KRecipes as `Unmaintained` / no longer released by KDE. See [EVIDENCE-0006](../evidence/EVIDENCE-0006-kde-invent-source-identity.md).
- `UNKNOWN`: KDE Invent project metadata, default branch, HEAD commit, tree, branch refs, tag refs, and accessible commit history. The inspected clients returned no usable GitLab response.
- `UNKNOWN`: Any pairwise commit-graph or tree equivalence between KDE Invent and `KDE/krecipes`.

The official locator remains the only source locator directly linked by the KDE Applications page. Its actual current Git revision was not retrieved, so no canonical immutable baseline can be named.

### 3.2 KDE GitHub reference copy

- `CONFIRMED` for GitHub only: repository `KDE/krecipes`, public, default branch `master`, repository metadata `archived=false`, observed `master` commit `d67998d70c2544d4d869b636558d9283215757ad`, tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`.
- GitHub exposed 12 branches and 27 tag refs; the full GitHub-only ref list remains in [EVIDENCE-0007](../evidence/EVIDENCE-0007-github-reference-copy-refs.md).
- The selected `v2.0-beta2` and `v2.1.0` annotated tags resolve to commits and trees listed in [EVIDENCE-0009](../evidence/EVIDENCE-0009-github-history-tree-comparison.md).
- `CONFIRMED` within the GitHub graph: `v2.0-beta2` is an ancestor of `v2.1.0` (192 commits ahead, 0 behind); `v2.1.0` is an ancestor of branch `2.1` (8 ahead, 0 behind) and `master` (336 ahead, 0 behind); `master` is 528 commits ahead of `v2.0-beta2` (0 behind).
- GitHub UI reported 3,089 commits. API history boundary inspection showed a final page of 89 records (page 31 at 100/page) and an empty page 32. The earliest observed master-history commit is `0cf62a28790fd97e959beb227c08c49676b6e47e` (`2003-05-16T01:38:06Z`); the commit message carries an SVN path/revision marker `226097`.
- The selected trees have 525, 542, and 650 recursive entries. Path/object comparisons show material divergence from the earlier tags to `master`; details are in EVIDENCE-0009.
- No submodule gitlinks or root `.gitmodules` entry were seen in those snapshots. LFS pointer completeness remains `UNKNOWN` because no exhaustive blob/LFS scan was performed.

These observations establish a substantial and internally connected GitHub history. They do not establish its identity with, or completeness relative to, the official KDE Invent repository.

### 3.3 Historical anongit location

- `CONFIRMED`: The GitHub reference README records the historical pointer `git://anongit.kde.org/krecipes` (EVIDENCE-0003).
- `CONFIRMED`: A KDE Sysadmin notice dated `2020-06-11` states that `git://` access, the anongit network, and cgit were discontinued after the GitLab migration; an HTTPS compatibility redirector was to redirect older-style URLs to GitLab equivalents.
- `UNKNOWN`: The actual current response and redirect target for `https://anongit.kde.org/krecipes`. The current retrieval tool returned an internal access error without an HTTP status or `Location` header.
- `UNKNOWN`: Whether the historic KRecipes GitHub copy corresponds exactly to the repository path targeted by that redirect.

The general infrastructure notice is not KRecipes-specific proof of the redirect destination.

### 3.4 Release and archive metadata

- SourceForge's visible release listing labels the project `Beta` and has 27 version folders; the newest visible folder/archive is `2.0-beta2`, dated `2010-11-01 20:21:43 UTC`, with `krecipes-2.0-beta2.tar.gz` displayed as `6.9 MB`. `OldFiles` lists `krecipes_alpha_0.2.tar.gz` from `2003-07-20` (`849.2 kB`).
- Debian's source index lists `2.1.0-3`, `2.0~beta2-3`, `2.0~beta1-1`, and `1.0~beta1-1`. Its archive pool contains `krecipes_2.1.0.orig.tar.xz` (displayed as `4.7M`, archive timestamp `2015-11-29`) plus `krecipes_2.1.0-3.dsc` (displayed as `2.1K`, timestamp `2016-06-18`).
- `CONFIRMED`: version labels `2.0-beta2` and `2.1.0` occur across GitHub tag metadata and the corresponding public archive/package listings.
- `UNKNOWN`: exact byte equivalence between either archive and its GitHub tag tree; no archive bytes or usable digest fields were retrieved.
- `INFERRED`: SourceForge's current visible file listing is incomplete as a record of all source packages bearing later version identifiers, because Debian separately exposes a `2.1.0` source package while SourceForge's visible versions stop at `2.0-beta2`. This does not establish whether KDE published a separate official 2.1.0 archive.

See [EVIDENCE-0011](../evidence/EVIDENCE-0011-release-archive-metadata.md).

## 4. Comparison matrix

| Source | Identity / refs | Immutable revision or artifact identity | History / tree comparison | Completeness conclusion |
|---|---|---|---|---|
| KDE Invent | Official source locator from KDE Applications; repository path `unmaintained/krecipes` | Current commit/tree `UNKNOWN` | Not available from this inspection channel | Canonical locator confirmed; revision and history unknown |
| KDE GitHub reference copy | `KDE/krecipes`; default `master`; 12 branches; 27 tags | `master` `d67998d...` / tree `c5de62c...`; release tag targets pinned in EVIDENCE-0009 | Connected GitHub history; 3,089 commits reported by UI; selected tree comparisons performed | Internally substantial, but relationship to Invent and completeness unknown |
| Historical anongit | `git://anongit.kde.org/krecipes` in historical README | No immutable ref retrieved | KDE-wide GitLab migration notice, 2020-06-11; per-project redirect response not retrieved | Historical service discontinued; exact KRecipes redirect unknown |
| SourceForge | KRecipes project file listing, `Beta` | Archive name/version/date/rounded size only; no digest | Visible folders through `2.0-beta2`; separate `OldFiles` alpha archive | Useful release archive lead; not complete proof of source history |
| Debian archive | KRecipes source package versions | `2.1.0.orig.tar.xz` filename, date and rounded size; no digest | Downstream package sources available for several versions | Corroborates downstream versioned source archive; not an official KDE canonical source locator |

## 5. Proposed baseline and fallback — not selected

1. **Canonical baseline proposal:** use KDE Invent at <https://invent.kde.org/unmaintained/krecipes> once its current default branch, HEAD commit, tree, and relevant refs can be retrieved and compared. The exact revision remains `UNKNOWN`; no commit may be invented or substituted.
2. **Fallback candidate for a versioned release snapshot:** GitHub annotated tag `v2.1.0`, target commit `61465638076fee039f27cc0d56889b9ccb582fd0`, tree `bf994aae7316871bc4d6ceed3035628cf537b84c`. The explicit tag message is `Tag release of version 2.1.0`, and Debian has a correspondingly named source package/archive. This remains a secondary candidate; archive bytes and equivalence to Invent are unverified.
3. **Fallback candidate for the latest known GitHub development history:** `KDE/krecipes` `master` at `d67998d70c2544d4d869b636558d9283215757ad`, tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`. It is 336 commits beyond the `v2.1.0` tag, but is not itself a release tag and its relation to Invent remains unknown.

The choice between the two GitHub candidates depends on whether the objective is a tagged release snapshot or the latest known secondary development snapshot. The canonical source must remain KDE Invent unless the Human Project Owner records an explicit fallback decision. This investigation does not select a baseline and does not accept G1.

## 6. Unresolved questions

- Can an independent client access KDE Invent and retrieve the project metadata, default branch, commit graph, tags, and trees?
- Does the HTTPS anongit compatibility redirect for the KRecipes path resolve to `invent.kde.org/unmaintained/krecipes`?
- Are the SourceForge `2.0-beta2` tarball and Debian `2.0~beta2` original source archive byte-identical?
- Does the Debian `2.1.0.orig.tar.xz` match the GitHub `v2.1.0` tag tree, or include packaging/upstream modifications?
- Are there additional KDE-published release archives not visible in the SourceForge/ Debian listings inspected here?
- Does any snapshot contain LFS pointer blobs or external large-file objects not identified by the metadata-only check?
- Is the GitHub history complete relative to the former SVN and current KDE Invent history?

## 7. Conclusion

KRE-004 materially improves the comparison of secondary history and public archive metadata, but it does not resolve the central canonical-lineage question. The KDE Invent locator is confirmed; its current immutable revision is not. The GitHub copy contains a connected, multi-version history and remains a useful fallback candidate, but it cannot be promoted to canonical without a direct comparison or an explicit owner decision. SourceForge and Debian archive metadata add versioned distribution evidence but no archive-to-commit digest match.

No source baseline was selected. No G1, G2, G3, or G4 gate status was changed.

## 8. Related records

- [UPSTREAM.md](../../UPSTREAM.md)
- [Intake record](../governance/intake.md)
- [Task authorization AUTH-KRE-0001](../governance/task-authorizations/AUTH-KRE-0001-KRE-004-source-lineage.md)
- [EVIDENCE-0006 — KDE Invent identity](../evidence/EVIDENCE-0006-kde-invent-source-identity.md)
- [EVIDENCE-0007 — GitHub ref inventory](../evidence/EVIDENCE-0007-github-reference-copy-refs.md)
- [EVIDENCE-0009 — GitHub graph/tree comparison](../evidence/EVIDENCE-0009-github-history-tree-comparison.md)
- [EVIDENCE-0010 — anongit retirement](../evidence/EVIDENCE-0010-kde-anongit-retirement.md)
- [EVIDENCE-0011 — release archives](../evidence/EVIDENCE-0011-release-archive-metadata.md)
