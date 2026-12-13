# EVIDENCE-0007 — GitHub Reference-Copy Refs Recheck

- **Type:** `HISTORY`
- **Observed on:** `2026-12-13`
- **Repository:** <https://github.com/KDE/krecipes>
- **Repository API:** <https://api.github.com/repos/KDE/krecipes>
- **Branch-list endpoint:** <https://api.github.com/repos/KDE/krecipes/branches?per_page=100>
- **Master-branch endpoint:** <https://api.github.com/repos/KDE/krecipes/branches/master>
- **Tag-ref endpoint:** <https://api.github.com/repos/KDE/krecipes/git/matching-refs/tags/>
- **Scope:** secondary GitHub reference copy only; no KDE Invent identity or history claim

## Repository and default-branch metadata — `CONFIRMED` for GitHub only

The GitHub repository metadata response reported:

- repository full name `KDE/krecipes`;
- repository ID `42729866`;
- owner `KDE`;
- visibility `public`;
- default branch `master`;
- `archived=false` at observation time.

The branch endpoint reported `master` at commit `d67998d70c2544d4d869b636558d9283215757ad`, committed at `2018-12-29T11:21:40Z`, with tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`.

Immutable references:

- Commit: <https://github.com/KDE/krecipes/commit/d67998d70c2544d4d869b636558d9283215757ad>
- Tree: <https://github.com/KDE/krecipes/tree/c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17>

## Branch refs returned by GitHub

The GitHub branches endpoint returned the following branch names and tip commit SHAs:

| Branch | Tip commit SHA | Immutable commit URL |
|---|---|---|
| `0.4` | `08ebceaa4e46cd266275625c93f8546895a8fe0d` | <https://github.com/KDE/krecipes/commit/08ebceaa4e46cd266275625c93f8546895a8fe0d> |
| `0.6` | `c00dc04540b8dd7861cb4e3cf66e775a042831ec` | <https://github.com/KDE/krecipes/commit/c00dc04540b8dd7861cb4e3cf66e775a042831ec> |
| `0.7` | `34cb056bf420fb32c61bf5b0aa2b819ba21ec977` | <https://github.com/KDE/krecipes/commit/34cb056bf420fb32c61bf5b0aa2b819ba21ec977> |
| `0.8` | `4b1b2ae0d40c3e01af76d56803e146f506e5d26e` | <https://github.com/KDE/krecipes/commit/4b1b2ae0d40c3e01af76d56803e146f506e5d26e> |
| `0.9` | `0278307c3d04a0cf0e0fab2054b1d740ae41e483` | <https://github.com/KDE/krecipes/commit/0278307c3d04a0cf0e0fab2054b1d740ae41e483> |
| `1.0-betas` | `d0a84b74ed6eac968aa3ac30d079c66f171a3626` | <https://github.com/KDE/krecipes/commit/d0a84b74ed6eac968aa3ac30d079c66f171a3626> |
| `1.0` | `a95b1097707a0940153b4c4c50051b68a3655293` | <https://github.com/KDE/krecipes/commit/a95b1097707a0940153b4c4c50051b68a3655293> |
| `1.1` | `b02d17a3d597b5f162612f07da99012bf32030d8` | <https://github.com/KDE/krecipes/commit/b02d17a3d597b5f162612f07da99012bf32030d8> |
| `2.0` | `ead333a22006b54fcfa426f1552c69b403e32c21` | <https://github.com/KDE/krecipes/commit/ead333a22006b54fcfa426f1552c69b403e32c21> |
| `2.1` | `62c82d826043971b359037052585623bf3064854` | <https://github.com/KDE/krecipes/commit/62c82d826043971b359037052585623bf3064854> |
| `kioslave` | `dfb6b479809cd3029e586bb69b93f7e91e3dcb5f` | <https://github.com/KDE/krecipes/commit/dfb6b479809cd3029e586bb69b93f7e91e3dcb5f> |
| `master` | `d67998d70c2544d4d869b636558d9283215757ad` | <https://github.com/KDE/krecipes/commit/d67998d70c2544d4d869b636558d9283215757ad> |

## Tag refs returned by GitHub

The GitHub matching-refs endpoint returned the following tag names and annotated tag-object SHAs. The SHA column is the Git tag object ID returned by the refs endpoint, **not** a dereferenced target commit SHA.

| Tag | Tag object SHA | Immutable tag-object URL |
|---|---|---|
| `v0.3-alpha` | `3f8371d23a22129ba121921aac05bda1930ab830` | <https://api.github.com/repos/KDE/krecipes/git/tags/3f8371d23a22129ba121921aac05bda1930ab830> |
| `v0.4-alpha` | `4e72c483170cd087c438c4ba55b08a6cf3965a5a` | <https://api.github.com/repos/KDE/krecipes/git/tags/4e72c483170cd087c438c4ba55b08a6cf3965a5a> |
| `v0.4.1-alpha` | `bf32c6f4e98baa3941c8459937a2c7937a691008` | <https://api.github.com/repos/KDE/krecipes/git/tags/bf32c6f4e98baa3941c8459937a2c7937a691008> |
| `v0.5-beta` | `c71056d3412d4be5dc9404f29555083c519a10b1` | <https://api.github.com/repos/KDE/krecipes/git/tags/c71056d3412d4be5dc9404f29555083c519a10b1> |
| `v0.6-beta` | `68b2becd57197e063815cbd124fb9b30621cfa34` | <https://api.github.com/repos/KDE/krecipes/git/tags/68b2becd57197e063815cbd124fb9b30621cfa34> |
| `v0.6.1-beta` | `876f676940505c08bfcd6425e6dd94deaf4988aa` | <https://api.github.com/repos/KDE/krecipes/git/tags/876f676940505c08bfcd6425e6dd94deaf4988aa> |
| `v0.6.2-beta` | `cd9ef00d5ef08f88e10f8f457bb0c747889220e5` | <https://api.github.com/repos/KDE/krecipes/git/tags/cd9ef00d5ef08f88e10f8f457bb0c747889220e5> |
| `v0.6b-beta` | `ebe439ab0535b5347dc365b9ca9e9694246a03ef` | <https://api.github.com/repos/KDE/krecipes/git/tags/ebe439ab0535b5347dc365b9ca9e9694246a03ef> |
| `v0.7-beta` | `2ab28e9b775b718bcf82698cbc121b8f475670eb` | <https://api.github.com/repos/KDE/krecipes/git/tags/2ab28e9b775b718bcf82698cbc121b8f475670eb> |
| `v0.7.1-beta` | `b6275909198cad8982067beabf8007cfa76dc493` | <https://api.github.com/repos/KDE/krecipes/git/tags/b6275909198cad8982067beabf8007cfa76dc493> |
| `v0.7b-beta` | `dd103b214a0cf895adfc8d461983178e5d21e391` | <https://api.github.com/repos/KDE/krecipes/git/tags/dd103b214a0cf895adfc8d461983178e5d21e391> |
| `v0.8-beta` | `a8ee96e1d46228f4f21ea766d59a087286b8d1ce` | <https://api.github.com/repos/KDE/krecipes/git/tags/a8ee96e1d46228f4f21ea766d59a087286b8d1ce> |
| `v0.8.1` | `81fc9c19b9933600b093c9f3ddca5b2ebf4c4231` | <https://api.github.com/repos/KDE/krecipes/git/tags/81fc9c19b9933600b093c9f3ddca5b2ebf4c4231> |
| `v0.9` | `18ded5907692707df1834899d2e40c40ac798fd5` | <https://api.github.com/repos/KDE/krecipes/git/tags/18ded5907692707df1834899d2e40c40ac798fd5> |
| `v0.9.1` | `7d07fed11e540d2634830b6d4c0288808f19e3b9` | <https://api.github.com/repos/KDE/krecipes/git/tags/7d07fed11e540d2634830b6d4c0288808f19e3b9> |
| `v1.0-beta1` | `bef00fa85658d3b7153c24aa61cd10d6c8db6444` | <https://api.github.com/repos/KDE/krecipes/git/tags/bef00fa85658d3b7153c24aa61cd10d6c8db6444> |
| `v1.0-beta2` | `bce6bea4042f8311c6b47e5335732e59d8d8268b` | <https://api.github.com/repos/KDE/krecipes/git/tags/bce6bea4042f8311c6b47e5335732e59d8d8268b> |
| `v2.0` | `289b61778ede5c685c66b1439853a2238f0154f1` | <https://api.github.com/repos/KDE/krecipes/git/tags/289b61778ede5c685c66b1439853a2238f0154f1> |
| `v2.0-alpha1` | `15c178a620ac24080bcebadd0c509ab4d9cf0c3a` | <https://api.github.com/repos/KDE/krecipes/git/tags/15c178a620ac24080bcebadd0c509ab4d9cf0c3a> |
| `v2.0-alpha2` | `4973dc18db74a8e012eade2a342264dca7bd59f5` | <https://api.github.com/repos/KDE/krecipes/git/tags/4973dc18db74a8e012eade2a342264dca7bd59f5> |
| `v2.0-alpha3` | `d91d53b60e1687ed43d06232d9f4e63de0e52f16` | <https://api.github.com/repos/KDE/krecipes/git/tags/d91d53b60e1687ed43d06232d9f4e63de0e52f16> |
| `v2.0-alpha4` | `f64ba7b3d945592ccdeadf94ff7a634400658294` | <https://api.github.com/repos/KDE/krecipes/git/tags/f64ba7b3d945592ccdeadf94ff7a634400658294> |
| `v2.0-alpha5` | `0c5cae6ff425d85c9dc2de9fcc93c351f4e25a80` | <https://api.github.com/repos/KDE/krecipes/git/tags/0c5cae6ff425d85c9dc2de9fcc93c351f4e25a80> |
| `v2.0-alpha6` | `d6ae4f9915accc03164d3adf1213a3ae034a612e` | <https://api.github.com/repos/KDE/krecipes/git/tags/d6ae4f9915accc03164d3adf1213a3ae034a612e> |
| `v2.0-beta1` | `f2113c42d74495b49389631813a58cab0cd0551a` | <https://api.github.com/repos/KDE/krecipes/git/tags/f2113c42d74495b49389631813a58cab0cd0551a> |
| `v2.0-beta2` | `275018978cdb455b325ed1758845b2758c37d6ed` | <https://api.github.com/repos/KDE/krecipes/git/tags/275018978cdb455b325ed1758845b2758c37d6ed> |
| `v2.1.0` | `aade818bcc0083cab1947f3c1455ef28537e42e8` | <https://api.github.com/repos/KDE/krecipes/git/tags/aade818bcc0083cab1947f3c1455ef28537e42e8> |

The list above is the observed result returned by the GitHub API for this secondary repository at capture time. It does not establish which refs, if any, exist in KDE Invent. Tag target commits were not dereferenced as part of this recheck.

## Relationship to canonical KDE source — `UNKNOWN`

KDE's application page links the official source browser to <https://invent.kde.org/unmaintained/krecipes>. The KDE Invent repository metadata and refs could not be retrieved in the same investigation. Consequently:

- these GitHub branch/tag refs are not represented as canonical refs;
- the GitHub `master` commit/tree is not promoted to the KRecipes canonical baseline;
- whether the GitHub copy is a mirror, fork, partial export, stale copy, or otherwise related history remains `UNKNOWN`;
- no statement is made that the GitHub refs enumerate the complete KRecipes project history.

GitHub's `archived=false` repository flag is not contradictory to KDE's `Unmaintained` catalogue category: they describe different properties on different services.

## Related records

- [UPSTREAM.md](../../UPSTREAM.md)
- [Source manifest](../provenance/source-manifest.md)
- [EVIDENCE-0002 — initial GitHub reference-copy record](EVIDENCE-0002-github-reference-copy.md)
- [EVIDENCE-0006 — KDE Invent identity and retrieval limits](EVIDENCE-0006-kde-invent-source-identity.md)
