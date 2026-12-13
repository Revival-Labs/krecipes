# EVIDENCE-0010 — KDE Anongit Retirement and HTTPS Redirect Policy

- **Type:** `HISTORY` / `DOCUMENTATION`
- **Observed on:** `2026-12-13` (`2026-12-13T01:57:33+00:00`; UTC `2026-12-13T01:57:33Z`)
- **Historical KRecipes pointer:** `git://anongit.kde.org/krecipes` (recorded in [EVIDENCE-0003](EVIDENCE-0003-readme-build-requirements.md))
- **KDE infrastructure announcement:** <https://sourceforge.net/p/ktechlab/mailman/ktechlab-devel/?page=2>
- **Scope:** KDE-wide historical Git infrastructure policy; not a KRecipes-specific redirect proof.

## Direct observations

A forwarded message from KDE Sysadmin Ben Cooksley dated `2020-06-11` in the KTechLab development mailing-list archive states that:

- `git://` protocol support for the legacy KDE Git infrastructure had been discontinued;
- the former `cgit.kde.org` browser had been shut down;
- the anongit network had been discontinued following the migration to GitLab;
- a legacy compatibility redirector would continue under `anongit.kde.org` for HTTPS URLs and redirect older-style URLs to their replacement GitLab equivalents.

The announcement is visible in the mailing-list archive around the forwarded message dated `2020-06-11` and the repeated message body later on the same page. Its language describes the KDE infrastructure generally, not the KRecipes repository path specifically.

The following KRecipes HTTPS URL was opened through the current retrieval tool but returned an internal access error, without an HTTP status or `Location` header:

- <https://anongit.kde.org/krecipes>

No redirect target was observed. The historical `git://` URL was not contacted through Git transport.

## Claim status

- `CONFIRMED`: KDE announced discontinuation of the general anongit network and `git://` access in June 2020.
- `CONFIRMED`: KDE announced that an HTTPS compatibility redirector would remain at `anongit.kde.org` for older-style URLs.
- `UNKNOWN`: Whether the exact historical KRecipes path currently redirects successfully, and its actual `Location` target.
- `UNKNOWN`: Whether the GitHub reference copy's history is identical to the redirected KDE Invent history.

## Limitations

The message is a KDE-wide infrastructure notice reproduced in another KDE project's mailing-list archive. It does not name KRecipes or provide a repository-specific redirect mapping. The current retrieval tool did not expose a status code or redirect response for the tested KRecipes URL. No Git transport request, clone, mirror, or repository fetch was performed.

## Related records

- [UPSTREAM.md](../../UPSTREAM.md)
- [EVIDENCE-0003 — historical Git URL in the GitHub README](EVIDENCE-0003-readme-build-requirements.md)
- [EVIDENCE-0006 — KDE Invent source identity](EVIDENCE-0006-kde-invent-source-identity.md)
