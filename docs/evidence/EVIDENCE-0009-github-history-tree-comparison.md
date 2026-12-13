# EVIDENCE-0009 — GitHub Reference-Copy Commit Graph and Tree Comparison

- **Type:** `HISTORY`
- **Observed on:** `2026-12-13` (`2026-12-13T01:57:33+00:00`; UTC `2026-12-13T01:57:33Z`)
- **Repository:** <https://github.com/KDE/krecipes>
- **Repository API:** <https://api.github.com/repos/KDE/krecipes>
- **Scope:** GitHub reference copy only; this record does not establish lineage to KDE Invent.
- **Capture mode:** read-only API metadata; no clone, checkout, archive, or source download.

## Immutable references observed

| Ref | Ref object / branch tip | Commit | Tree | Relevant timestamp |
|---|---|---|---|---|
| `master` | branch `master` | `d67998d70c2544d4d869b636558d9283215757ad` | `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17` | Commit `2018-12-29T11:21:40Z` |
| `v2.0-beta2` | annotated tag object `275018978cdb455b325ed1758845b2758c37d6ed` | `614456e942c97a09d238fe9da136cf2572c0df1d` | `0e1f46e4b9b309fab9f5080d97fa6bc933e51ef9` | Commit `2010-11-01T19:43:35Z`; tagger `2010-11-01T20:55:11Z` |
| `v2.1.0` | annotated tag object `aade818bcc0083cab1947f3c1455ef28537e42e8` | `61465638076fee039f27cc0d56889b9ccb582fd0` | `bf994aae7316871bc4d6ceed3035628cf537b84c` | Commit `2015-03-19T23:50:18Z`; tagger `2015-03-23T20:33:09Z` |
| branch `2.1` | branch tip | `62c82d826043971b359037052585623bf3064854` | Not dereferenced for this comparison | — |

Immutable browser locators:

- Master commit: <https://github.com/KDE/krecipes/commit/d67998d70c2544d4d869b636558d9283215757ad>
- Master tree: <https://github.com/KDE/krecipes/tree/c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17>
- `v2.0-beta2` tag object: <https://api.github.com/repos/KDE/krecipes/git/tags/275018978cdb455b325ed1758845b2758c37d6ed>
- `v2.0-beta2` target commit: <https://github.com/KDE/krecipes/commit/614456e942c97a09d238fe9da136cf2572c0df1d>
- `v2.0-beta2` target tree: <https://github.com/KDE/krecipes/tree/0e1f46e4b9b309fab9f5080d97fa6bc933e51ef9>
- `v2.1.0` tag object: <https://api.github.com/repos/KDE/krecipes/git/tags/aade818bcc0083cab1947f3c1455ef28537e42e8>
- `v2.1.0` target commit: <https://github.com/KDE/krecipes/commit/61465638076fee039f27cc0d56889b9ccb582fd0>
- `v2.1.0` target tree: <https://github.com/KDE/krecipes/tree/bf994aae7316871bc4d6ceed3035628cf537b84c>
- Branch `2.1` tip: <https://github.com/KDE/krecipes/commit/62c82d826043971b359037052585623bf3064854>

## Commit-graph observations — GitHub repository only

The GitHub compare API reported:

| Base | Head | Status | Ahead | Behind | Merge base |
|---|---|---|---:|---:|---|
| `v2.0-beta2` target `614456e...` | `v2.1.0` target `6146563...` | `ahead` | 192 | 0 | `614456e942c97a09d238fe9da136cf2572c0df1d` |
| `v2.1.0` target `6146563...` | branch `2.1` tip `62c82d8...` | `ahead` | 8 | 0 | `61465638076fee039f27cc0d56889b9ccb582fd0` |
| `v2.1.0` target `6146563...` | `master` `d67998d...` | `ahead` | 336 | 0 | `61465638076fee039f27cc0d56889b9ccb582fd0` |
| `v2.0-beta2` target `614456e...` | `master` `d67998d...` | `ahead` | 528 | 0 | `614456e942c97a09d238fe9da136cf2572c0df1d` |

These comparisons establish ancestry within `KDE/krecipes`. They do not prove that the GitHub repository is a complete mirror of KDE Invent or that the GitHub branch is the official current branch.

The GitHub repository page displayed `3,089` commits. The REST history query used `per_page=100`: the current page and page 31 were inspected; page 31 returned 89 entries, and page 32 returned no entries. The oldest entry observed on page 31 was commit `0cf62a28790fd97e959beb227c08c49676b6e47e`, dated `2003-05-16T01:38:06Z`. Its commit message includes the SVN marker `svn path=/trunk/kdeextragear-3/krecipes/; revision=226097`. This is direct evidence that this commit message preserves an SVN path/revision marker; it is not proof that all earlier SVN history was imported.

## Recursive tree observations

The recursive GitHub tree endpoints returned the following entry totals (including directory tree entries):

| Snapshot | Tree SHA | Recursive entries |
|---|---|---:|
| `v2.0-beta2` | `0e1f46e4b9b309fab9f5080d97fa6bc933e51ef9` | 525 |
| `v2.1.0` | `bf994aae7316871bc4d6ceed3035628cf537b84c` | 542 |
| `master` | `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17` | 650 |

Comparison by relative path, object type, and object SHA between the two tagged snapshots and `master` produced:

| Comparison | Shared paths | Only in earlier snapshot | Only in `master` | Same object at shared paths | Different object at shared paths |
|---|---:|---:|---:|---:|---:|
| `v2.0-beta2` vs `master` | 415 | 110 | 235 | 200 | 215 |
| `v2.1.0` vs `master` | 488 | 54 | 162 | 348 | 140 |

These are Git object/path counts, not semantic code-equivalence measurements. The API recursive tree for each of the three snapshots contained no entries of type `commit` (no submodule gitlinks). No root `.gitmodules`, `.gitattributes`, or `.lfsconfig` entry was present in these snapshots. Git LFS pointer completeness remains `UNKNOWN`: no exhaustive scan of every blob or LFS object endpoint was performed.

## Reproducible metadata method

1. Read repository metadata and the default branch using `GET /repos/KDE/krecipes`.
2. Read branch names/tips using `GET /repos/KDE/krecipes/branches?per_page=100`.
3. Read tag refs and tag-object SHAs using `GET /repos/KDE/krecipes/git/matching-refs/tags/`.
4. Dereference selected annotated tags with `GET /repos/KDE/krecipes/git/tags/{tag-object-sha}`; resolve the returned target commit and tree.
5. Read selected commits and trees using `GET /repos/KDE/krecipes/commits/{sha}` and `GET /repos/KDE/krecipes/git/trees/{tree-sha}?recursive=1`.
6. Compare ancestry using `GET /repos/KDE/krecipes/compare/{base}...{head}`.
7. Compare returned recursive tree entries by path, object type, and SHA. No archive bytes or source tree were downloaded.

## Limitations

- All refs, ancestry, and tree results in this record belong to GitHub's `KDE/krecipes` repository only.
- The full GitHub commit list was not downloaded; the UI count and boundary pages were used to characterize the accessible history boundary.
- The GitHub ref inventory is listed in [EVIDENCE-0007](EVIDENCE-0007-github-reference-copy-refs.md); only selected release tags were dereferenced here.
- No complete blob scan was performed for Git LFS pointers.
- No tree or commit from KDE Invent was available for pairwise comparison.
- No source archive was downloaded, decompressed, hashed, or compared with a Git tree.

## Related records

- [UPSTREAM.md](../../UPSTREAM.md)
- [EVIDENCE-0007 — GitHub refs](EVIDENCE-0007-github-reference-copy-refs.md)
- [EVIDENCE-0010 — historical anongit transition](EVIDENCE-0010-kde-anongit-retirement.md)
- [EVIDENCE-0011 — release archive metadata](EVIDENCE-0011-release-archive-metadata.md)
