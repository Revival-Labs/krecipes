# EVIDENCE-0011 — Public Release Archive Metadata

- **Type:** `RELEASE` / `ARTIFACT` / `DOCUMENTATION`
- **Observed on:** `2026-12-13` (`2026-12-13T01:57:33+00:00`; UTC `2026-12-13T01:57:33Z`)
- **Scope:** Public SourceForge and Debian archive listings; no archive bytes downloaded.

## SourceForge project and file listing

- Project page: <https://sourceforge.net/projects/krecipes/>
- Files root: <https://sourceforge.net/projects/krecipes/files/>
- Version folders: <https://sourceforge.net/projects/krecipes/files/krecipes/>
- `OldFiles`: <https://sourceforge.net/projects/krecipes/files/OldFiles/>
- Latest listed archive page: <https://sourceforge.net/projects/krecipes/files/krecipes/2.0-beta2/>
- Archive download landing page (not downloaded): <https://sourceforge.net/projects/krecipes/files/krecipes/2.0-beta2/krecipes-2.0-beta2.tar.gz/download>

The SourceForge project and file pages displayed `Status: Beta`. The project page lists maintainers `jmsantamaria` and `tsdgeos`, a registration date of `2003-05-01`, and a page-level `Last Updated` value of `2023-04-19`. This page-level update value is not the release archive's upload date.

The SourceForge `krecipes` version directory listed 27 version folders. The newest folder in that listing was `2.0-beta2`, dated `2010-11-01 20:21:43 UTC`. It contained `krecipes-2.0-beta2.tar.gz`, displayed as `6.9 MB`. The list included older 2.x alphas/betas and 1.x/0.x versions, ending with `0.1`. The separate `OldFiles` folder listed `krecipes_alpha_0.2.tar.gz`, dated `2003-07-20 23:19:14 UTC`, size `849.2 kB`.

The SourceForge listing exposed no archive SHA-256 digest or immutable source commit locator in the inspected page. The archive was not downloaded.

## Debian source archive metadata

- Debian Sources version index: <https://sources.debian.org/src/krecipes/>
- Debian archive directory: <https://archive.debian.org/debian/pool/main/k/krecipes/>

The Debian Sources index listed source package versions:

- `2.1.0-3` (`stretch`)
- `2.0~beta2-3` (`wheezy`, `jessie`, `jessie-kfreebsd`)
- `2.0~beta1-1` (`squeeze`)
- `1.0~beta1-1` (`etch`, `etch-m68k`)

The Debian archive directory listed the following original source archives and packaging metadata:

| File | Archive timestamp shown | Displayed size |
|---|---|---:|
| `krecipes_2.0~beta2.orig.tar.gz` | `2010-11-16 15:02` | `6.6M` |
| `krecipes_2.1.0.orig.tar.xz` | `2015-11-29 10:37` | `4.7M` |
| `krecipes_2.1.0-3.dsc` | `2016-06-18 14:10` | `2.1K` |

This demonstrates that Debian published a source package labelled `2.1.0` and that an original `2.1.0` source archive was present in its archive pool. It does not establish that the `.orig.tar.xz` bytes are identical to the GitHub `v2.1.0` tree, or that the package was a KDE-published release. The `.dsc` digest fields were not retrieved; no archive or packaging file was downloaded.

## Cross-source version-name observations

- SourceForge's latest listed version directory is `2.0-beta2`; the same version name exists as a GitHub tag (`v2.0-beta2`). The version labels are consistent, but no archive checksum or file-content comparison proves that the SourceForge tarball equals the GitHub tag tree.
- GitHub has an annotated `v2.1.0` tag and Debian has a `2.1.0` source package/archive. The matching version label is a useful correlation, not proof that the Debian archive equals the tag tree.
- The current SourceForge version-folder listing does not include `2.1.0`; therefore SourceForge's current visible file listing is not a complete record of every independently published source package carrying a later version number.

## Related immutable references and limitations

- GitHub `v2.0-beta2` target commit: <https://github.com/KDE/krecipes/commit/614456e942c97a09d238fe9da136cf2572c0df1d>
- GitHub `v2.1.0` target commit: <https://github.com/KDE/krecipes/commit/61465638076fee039f27cc0d56889b9ccb582fd0>
- GitHub branch/tag inventory: [EVIDENCE-0007](EVIDENCE-0007-github-reference-copy-refs.md)
- GitHub tree comparison: [EVIDENCE-0009](EVIDENCE-0009-github-history-tree-comparison.md)

No source archive bytes were retrieved, no SHA-256 digest was computed, and no archive-to-commit content comparison was performed. Archive contents, provenance, and completeness remain `UNKNOWN` unless verified from a separately authorized and safely handled capture.
