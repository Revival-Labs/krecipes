# Upstream Project Identity

## Canonical source — KDE Invent

| Field | Observation | Status |
|---|---|---|
| Project | KRecipes (also styled Krecipes) | `CONFIRMED` |
| KDE application page | <https://apps.kde.org/krecipes/> | `CONFIRMED` |
| Official source link | <https://invent.kde.org/unmaintained/krecipes> | `CONFIRMED` |
| Exact clone URL used | `https://invent.kde.org/unmaintained/krecipes.git` | `CONFIRMED` by owner capture metadata |
| KDE catalogue maintenance classification | `Unmaintained`; page says it is no longer released by KDE | `CONFIRMED` |
| Default branch at capture | `master` | `CONFIRMED` |
| Symbolic `HEAD` | `refs/heads/master` | `CONFIRMED` |
| Captured `HEAD` commit | `d67998d70c2544d4d869b636558d9283215757ad` | `CONFIRMED` |
| Tree SHA | `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17` — recomputed from the captured bundle during KRE-008 | `CONFIRMED` by EVIDENCE-0014 |
| Advertised refs at capture | 43 (12 branches, 27 tags, 4 backup refs) | `CONFIRMED` |
| Capture ID | `20261213T123713Z` | `CONFIRMED` |
| Capture timestamp | `2026-12-13T12:37:13Z` | As recorded in capture metadata/log |

The KDE Applications page identifies the official source locator. The owner subsequently completed the one-time private source capture under [AUTH-KRE-0002](docs/governance/task-authorizations/AUTH-KRE-0002-KRE-005-source-preservation.md). The immutable capture identity, artifact digest, ref counts, verification results, and exclusions are recorded in [EVIDENCE-0013](docs/evidence/EVIDENCE-0013-kde-invent-preservation-capture.md) and [the source manifest](docs/provenance/source-manifest.md).

The capture used the official HTTPS clone URL shown above. The pre-clone and post-clone advertisements matched exactly. The resulting private bundle preserves the Git objects reachable from all 43 refs advertised by KDE Invent at capture time, plus its symbolic `HEAD`. This does not claim that unadvertised refs or unreachable server-side objects were captured.

### Earlier API access limitation

The earlier read-only inspection environment could not resolve or retrieve the KDE Invent page/API. That earlier result remains valid for that inspection attempt only; it is superseded for source reachability and Git-ref identity by the later successful owner-run Git capture. The capture does not provide a separate GitLab API response or a separately recorded tree SHA.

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

The GitHub reference copy and the captured KDE Invent repository have the same `master` HEAD commit object ID (`d67998d70c2544d4d869b636558d9283215757ad`) and root tree object ID (`c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`). The matching tree ID establishes identical path, mode, and blob-object entries for this exact 615-file `master` snapshot (650 recursive tree entries including directories). It does not establish that all branch/tag refs, inaccessible history, hidden objects, LFS payloads, or separate submodule contents are identical. The GitHub repository remains a secondary reference and must not replace the canonical KDE Invent locator.

The GitHub `archived=false` property is GitHub repository metadata only. It does not override KDE's separate application-catalogue `Unmaintained` classification.

## Historical source pointer — anongit and GitLab migration

The README in the GitHub reference copy refers to `git://anongit.kde.org/krecipes` as the historical development source location ([EVIDENCE-0003](docs/evidence/EVIDENCE-0003-readme-build-requirements.md)). A KDE Sysadmin notice dated `2020-06-11` states that the general `git://` protocol support and anongit network were discontinued following migration to GitLab, and that an HTTPS compatibility redirector would remain under `anongit.kde.org` to redirect older-style URLs to GitLab equivalents ([EVIDENCE-0010](docs/evidence/EVIDENCE-0010-kde-anongit-retirement.md)).

This is a KDE-wide infrastructure notice, not a KRecipes-specific redirect record. The actual redirect target for the KRecipes path remains `UNKNOWN`. The former `git://` URL is a historical pointer, not a current canonical source locator.

## KRE-004 lineage comparison — GitHub refs and trees

The public GitHub reference copy exposes 12 branches and 27 tag refs, as enumerated separately in [EVIDENCE-0007](docs/evidence/EVIDENCE-0007-github-reference-copy-refs.md). Selected annotated tags were dereferenced and compared with the `master` and `2.1` branch tips:

| GitHub ref | Immutable commit | Tree | Relationship inside `KDE/krecipes` |
|---|---|---|---|
| `v2.0-beta2` | `614456e942c97a09d238fe9da136cf2572c0df1d` | `0e1f46e4b9b309fab9f5080d97fa6bc933e51ef9` | Ancestor of `v2.1.0` and `master` |
| `v2.1.0` | `61465638076fee039f27cc0d56889b9ccb582fd0` | `bf994aae7316871bc4d6ceed3035628cf537b84c` | 192 commits after `v2.0-beta2`; ancestor of `2.1` and `master` |
| branch `2.1` | `62c82d826043971b359037052585623bf3064854` | Not dereferenced in this comparison | 8 commits after `v2.1.0` |
| branch `master` | `d67998d70c2544d4d869b636558d9283215757ad` | `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17` | 336 commits after `v2.1.0`; 528 after `v2.0-beta2` |

The recursive trees returned 525 entries for `v2.0-beta2`, 542 for `v2.1.0`, and 650 for `master`. Path/object comparisons show non-trivial differences between the tagged snapshots and `master`. The common captured `master` commit now confirms a shared tip object with KDE Invent, but this comparison does not extend to every ref or hidden object. No submodule gitlinks were seen in the three GitHub snapshots; a comprehensive Git LFS pointer/object scan was not performed. Full GitHub-only observations remain in [EVIDENCE-0009](docs/evidence/EVIDENCE-0009-github-history-tree-comparison.md).

## Public release/archive metadata

SourceForge's visible KRecipes file listing is labelled `Beta`, contains 27 version folders, and lists `2.0-beta2` as the newest visible version (`2010-11-01 20:21:43 UTC`; `krecipes-2.0-beta2.tar.gz`, displayed as `6.9 MB`). Its `OldFiles` listing contains `krecipes_alpha_0.2.tar.gz` dated `2003-07-20`. The visible SourceForge version-folder listing does not include `2.1.0`.

Separately, Debian Sources lists `krecipes` source packages through `2.1.0-3`; the Debian archive pool lists `krecipes_2.1.0.orig.tar.xz` and its Debian `.dsc` packaging metadata. This confirms a downstream source package/archive labelled `2.1.0`, not that KDE published that archive or that its bytes match a KDE Invent tree. No SourceForge or Debian archive was included in the authorized capture. See [EVIDENCE-0011](docs/evidence/EVIDENCE-0011-release-archive-metadata.md).

## Baseline and preservation status

- **Canonical source locator:** KDE Invent `unmaintained/krecipes`.
- **Preserved source revision:** captured `master` HEAD `d67998d70c2544d4d869b636558d9283215757ad`.
- **Preservation artifact:** private all-advertised-refs Git bundle; integrity checks passed for the captured ref scope.
- **Canonical tree SHA:** `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17` (recomputed from the private captured bundle during KRE-008; see [EVIDENCE-0014](docs/evidence/EVIDENCE-0014-kde-invent-file-level-license-inventory.md)).
- **G1 As-Is baseline:** `ACCEPTED WITH LIMITATIONS` by the Human Project Owner on 2026-12-13 for the exact static source revision; see `docs/governance/g1-baseline-review-KRE-017.md`. This is not runtime verification or a source-import/redistribution grant.
- **File-level licensing:** path-by-path review recorded for this exact `master` tree; third-party rights remain unresolved. The private preservation authorization does not permit import or redistribution.

The prior KRE-004 fallback candidates remain historical comparisons. The canonical KDE Invent capture now pins the source HEAD and its root tree. KRE-008 records a file-level license/third-party inventory for this exact `master` tree; unresolved rights remain open. The G1 decision accepts the bounded static As-Is description only. It does not authorize implementation, source import, redistribution, merge, or release.

## External references

- KDE application catalogue: <https://apps.kde.org/krecipes/>
- Official source browser: <https://invent.kde.org/unmaintained/krecipes>
- KDE Invent Git clone URL used for capture: <https://invent.kde.org/unmaintained/krecipes.git>
- GitHub reference copy: <https://github.com/KDE/krecipes>

## File-level license and third-party review

The canonical `master` tree contains 615 files. Its commit and root tree IDs match the previously recorded GitHub reference-copy `master` snapshot. The file-level notice classification, third-party material, and unresolved rights are recorded in [EVIDENCE-0014](docs/evidence/EVIDENCE-0014-kde-invent-file-level-license-inventory.md), the [path inventory](docs/provenance/license-path-inventory.tsv), the [third-party material register](docs/provenance/third-party-material-register.md), and [unresolved rights](docs/provenance/unresolved-rights.md). This comparison does not imply equality of every ref or authorization to redistribute the full tree.
