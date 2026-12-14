# AUTH-KRE-0002 — KRE-005 KDE Invent Source-Preservation Authorization

- **Authorization ID:** `AUTH-KRE-0002`
- **State:** `EXECUTED — ONE-TIME AUTHORIZATION CONSUMED`
- **Issue / task:** `KRE-005 — Approve the source-preservation method and destination`
- **Authorization date:** `2026-12-13`
- **Authorizing human:** Nikolay Iankovich (Human Project Owner; self-identified and recorded in `docs/governance/intake.md`; GitHub login `NYankovich` supplied by the owner; account-to-person linkage not independently verified)
- **Approval reference:** Project conversation dated `2026-12-13`: owner explicitly approved `Option A` and expressly instructed the agent to select the optimal exact absolute destination path.
- **Destination-selection basis:** Selected by the agent under the owner's explicit delegation; the path is recorded below and is not an unresolved owner-input placeholder.
- **Expiry / review condition:** One capture only. The authorization was consumed by capture `20261213T123713Z` on `2026-12-13`; any additional capture or changed scope requires a new authorization.
- **AI capability:** `L0–L2` for documentation and review. **AI execution of source capture is NOT AUTHORIZED.**

## 1. Authorized target

- **Canonical source locator:** <https://invent.kde.org/unmaintained/krecipes>
- **Exact Git clone URL used:** `https://invent.kde.org/unmaintained/krecipes.git` (recorded in the owner-supplied capture metadata).
- **Source identity:** KDE Invent KRecipes only. Do not substitute `KDE/krecipes` on GitHub.
- **Working-copy baseline for this authorization record:** repository `main` at `35e27dcb5223f57ac2c4e9f502d06c63597da4ffb46aea527fd76cc20cf50579` in the supplied SHA-256-format Git repository.
- **Accepted ADRs:** `NONE` (no ADR is required for this narrow preservation operation; this authorization does not accept an ADR).
- **Change category:** `PRESERVATION`
- **Risk level:** `HIGH` — source license coverage remains incomplete (`RISK-0001`).
- **Owner-approved method:** `Option A — one-time full Git bundle of all refs advertised by the official KDE Invent KRecipes repository, generated from a temporary full, non-shallow, non-filtered mirror clone`.

## 2. Exact scope and source-ref rule

Create one private Git bundle containing the commits and Git objects reachable from every ref advertised by the official KDE Invent KRecipes repository at the capture time. Generate the bundle from a temporary full mirror clone. The mirror is staging only and must be deleted after all verification succeeds.

The authorized source scope is dynamic and exact:

1. The symbolic default `HEAD` and its target branch reported by the official repository at capture time.
2. Every ref advertised by the official repository immediately before capture, including `refs/heads/*`, `refs/tags/*`, and any other advertised `refs/*`.
3. A saved manifest of every advertised ref name and full object ID, plus the raw `git ls-remote --symref` response.
4. A second read-only advertisement after the mirror clone; if either the refs or symbolic `HEAD` differ from the pre-clone snapshot, stop and do not produce a bundle under this authorization.

At authorization time, the exact clone URL, ref names, and object IDs were intentionally left `UNKNOWN` pending the owner's pre-capture confirmation. The owner-supplied capture metadata now records the exact URL, captured `HEAD`, and refs; see [EVIDENCE-0013](../../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md).

**Explicitly excluded:** GitHub reference-copy refs; SourceForge and Debian release archives; hidden/unadvertised refs; unreachable objects and server reflogs; Git LFS payloads; separate submodule repositories; source import into this project; and all public/private remote hosting.

## 3. Exact destination and access controls

- **Storage type:** Local `ext4` filesystem containing the owner's Linux home directory. The owner waived the LUKS/dm-crypt-at-rest requirement in the capture preflight and accepted the unencrypted-at-rest risk; the filesystem is not represented as encrypted.
- **Exact absolute destination root:** `/home/nikolay/.local/share/revival-engineering/private/krecipes-preservation`
- **Destination selection:** Chosen under the owner's explicit instruction to choose the most appropriate exact path. The earlier owner-supplied terminal prompt identified the local account as `nikolay`.
- **Capture directory:** `/home/nikolay/.local/share/revival-engineering/private/krecipes-preservation/krecipes/kde-invent/<capture-id>/`
- **Temporary staging directory:** `/home/nikolay/.local/share/revival-engineering/private/krecipes-preservation/.staging/<capture-id>/`
- **Final bundle:** `krecipes-kde-invent-all-refs.bundle`
- **Access:** Owner-only. Directories `0700`; files `0600`; owner must be `nikolay`.
- **Synchronization:** No automatic cloud sync, network share, shared drive, public object storage, web root, or other remote host.
- **Retention:** Indefinite until the Human Project Owner explicitly authorizes disposal; no automatic expiry.
- **Public visibility:** None.

**Storage preflight outcome:** The owner-supplied preflight reports `/home` on `/dev/nvme0n1p8` with filesystem type `ext4`. The Human Project Owner recorded an explicit waiver of LUKS/dm-crypt on `2026-12-13` and accepted the unencrypted-at-rest risk for this private capture. The preflight also records owner confirmation that the destination was local, private, unsynchronized/unshared, and had sufficient free space. This owner-recorded waiver is an exception to the original encryption condition; it is not evidence that encryption was present. See [EVIDENCE-0013](../../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md).

## 4. Authorized operator and permitted actions

- **Authorized operator:** Human Project Owner, Nikolay Iankovich, only.
- **AI/operator execution:** AI may prepare or review documentation and may inspect resulting logs supplied by the owner. AI may not execute `git ls-remote`, `git clone`, mirror, fetch, bundle, archive download, or any source-capture command under this authorization.
- **File writes:** Only the capture artifacts and logs explicitly listed in this record, under the exact destination above; temporary staging only under the exact `.staging/<capture-id>` path.
- **Dependencies:** No dependency installation. Use already available standard Git and GNU/Linux utilities only.
- **Build/test/code execution:** Not authorized. No KRecipes source file, hook, build script, installer, binary, or test may be run.
- **Commit/PR/merge/release:** Not authorized.

## 5. Mandatory preflight commands and restrictions

The following are read-only checks and must be completed by the human operator before any source bytes are fetched:

```sh
id -un
printf 'HOME=%s\n' "$HOME"
findmnt --target /home/nikolay --output TARGET,SOURCE,FSTYPE,OPTIONS
lsblk --inverse --paths --output NAME,TYPE,FSTYPE,MOUNTPOINTS "$(findmnt --target /home/nikolay --noheadings --output SOURCE)"
df -h /home/nikolay
```

The original preflight required the operator to confirm that `id -un` is `nikolay`, `HOME` is `/home/nikolay`, the block-device ancestry proves LUKS/dm-crypt encryption, the selected location is not cloud/network synchronized, and sufficient storage is available. The capture preflight records the owner's explicit waiver of the encryption condition and acceptance of the unencrypted-at-rest risk. The actual recorded `/home` filesystem is `ext4`; no encryption is claimed. Other preflight confirmations are summarized in [EVIDENCE-0013](../../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md).

For this capture, the owner confirmed the official KDE Invent HTTPS URL as `https://invent.kde.org/unmaintained/krecipes.git`. The capture records no credential helper, token, SSH key, or authenticated upstream access.

## 6. Capture command allowlist

The following sequence is the complete allowed source-capture procedure. Set `CLONE_URL` to the exact official HTTPS URL copied from the KDE Invent project UI. The script intentionally rejects any other URL. Run it only after every preflight in section 5 passes and network egress has been restricted as in section 7.

```sh
set -euo pipefail
DEST="/home/nikolay/.local/share/revival-engineering/private/krecipes-preservation"
: "${CLONE_URL:?Set CLONE_URL to the exact HTTPS clone URL shown by KDE Invent}"
case "$CLONE_URL" in
  https://invent.kde.org/unmaintained/krecipes|https://invent.kde.org/unmaintained/krecipes.git) ;;
  *) printf '%s\n' 'Refusing unapproved clone URL' >&2; exit 2 ;;
esac
test "$(id -un)" = "nikolay"
test "$HOME" = "/home/nikolay"
test ! -L "$DEST"
CAPTURE_ID="$(date -u +%Y%m%dT%H%M%SZ)"
MANIFEST_DIR="$DEST/krecipes/kde-invent/$CAPTURE_ID"
STAGING="$DEST/.staging/$CAPTURE_ID"
BUNDLE="$MANIFEST_DIR/krecipes-kde-invent-all-refs.bundle"
export GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null GIT_TERMINAL_PROMPT=0
umask 077
test ! -e "$MANIFEST_DIR"
test ! -e "$STAGING"
install -d -m 0700 "$DEST" "$DEST/krecipes" "$DEST/krecipes/kde-invent" "$MANIFEST_DIR" "$DEST/.staging" "$STAGING"
test "$(stat -c '%U' "$DEST")" = "nikolay"
test "$(stat -c '%a' "$DEST")" = "700"
git --version > "$MANIFEST_DIR/git-version.txt"
printf 'capture_utc=%s\nclone_url=%s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$CLONE_URL" > "$MANIFEST_DIR/capture-metadata.txt"
git ls-remote --refs "$CLONE_URL" > "$MANIFEST_DIR/refs-advertised-before.txt"
git ls-remote --symref "$CLONE_URL" HEAD > "$MANIFEST_DIR/head-advertised-before.txt"
test -s "$MANIFEST_DIR/refs-advertised-before.txt"
grep -q '^ref: refs/.*[[:space:]]HEAD$' "$MANIFEST_DIR/head-advertised-before.txt"
git clone --mirror --no-recurse-submodules -- "$CLONE_URL" "$STAGING/krecipes.git" > "$MANIFEST_DIR/clone.txt" 2>&1
git ls-remote --refs "$CLONE_URL" > "$MANIFEST_DIR/refs-advertised-after.txt"
git ls-remote --symref "$CLONE_URL" HEAD > "$MANIFEST_DIR/head-advertised-after.txt"
diff -u "$MANIFEST_DIR/refs-advertised-before.txt" "$MANIFEST_DIR/refs-advertised-after.txt" > "$MANIFEST_DIR/advertised-before-after.diff"
diff -u "$MANIFEST_DIR/head-advertised-before.txt" "$MANIFEST_DIR/head-advertised-after.txt" > "$MANIFEST_DIR/head-before-after.diff"
git -C "$STAGING/krecipes.git" for-each-ref --format='%(refname) %(objectname)' > "$MANIFEST_DIR/refs-captured.txt"
git -C "$STAGING/krecipes.git" symbolic-ref -q HEAD > "$MANIFEST_DIR/head-captured.txt"
git -C "$STAGING/krecipes.git" rev-parse --verify HEAD > "$MANIFEST_DIR/head-captured-sha.txt"
awk '{print $2, $1}' "$MANIFEST_DIR/refs-advertised-before.txt" | LC_ALL=C sort > "$STAGING/refs-advertised-normalized.txt"
awk '{print $1, $2}' "$MANIFEST_DIR/refs-captured.txt" | LC_ALL=C sort > "$STAGING/refs-captured-normalized.txt"
diff -u "$STAGING/refs-advertised-normalized.txt" "$STAGING/refs-captured-normalized.txt" > "$MANIFEST_DIR/advertised-vs-captured.diff"
git -C "$STAGING/krecipes.git" fsck --full > "$MANIFEST_DIR/fsck.txt" 2>&1
git -C "$STAGING/krecipes.git" bundle create "$BUNDLE" --all > "$MANIFEST_DIR/bundle-create.txt" 2>&1
git bundle list-heads "$BUNDLE" > "$MANIFEST_DIR/bundle-refs.txt"
awk '{print $2, $1}' "$MANIFEST_DIR/bundle-refs.txt" | LC_ALL=C sort > "$STAGING/bundle-refs-normalized.txt"
diff -u "$STAGING/refs-captured-normalized.txt" "$STAGING/bundle-refs-normalized.txt" > "$MANIFEST_DIR/captured-vs-bundle.diff"
git init --bare "$STAGING/bundle-verify.git" > "$MANIFEST_DIR/verify-repo-init.txt" 2>&1
git -C "$STAGING/bundle-verify.git" bundle verify "$BUNDLE" > "$MANIFEST_DIR/bundle-verify.txt" 2>&1
git clone --mirror --no-recurse-submodules "$BUNDLE" "$STAGING/bundle-roundtrip.git" > "$MANIFEST_DIR/bundle-roundtrip-clone.txt" 2>&1
git -C "$STAGING/bundle-roundtrip.git" fsck --full > "$MANIFEST_DIR/roundtrip-fsck.txt" 2>&1
git -C "$STAGING/bundle-roundtrip.git" for-each-ref --format='%(refname) %(objectname)' | LC_ALL=C sort > "$STAGING/roundtrip-refs-normalized.txt"
diff -u "$STAGING/refs-captured-normalized.txt" "$STAGING/roundtrip-refs-normalized.txt" > "$MANIFEST_DIR/captured-vs-roundtrip.diff"
sha256sum "$BUNDLE" "$MANIFEST_DIR/capture-metadata.txt" "$MANIFEST_DIR/git-version.txt" "$MANIFEST_DIR/refs-advertised-before.txt" "$MANIFEST_DIR/head-advertised-before.txt" "$MANIFEST_DIR/refs-advertised-after.txt" "$MANIFEST_DIR/head-advertised-after.txt" "$MANIFEST_DIR/refs-captured.txt" "$MANIFEST_DIR/head-captured.txt" "$MANIFEST_DIR/head-captured-sha.txt" "$MANIFEST_DIR/bundle-refs.txt" "$MANIFEST_DIR/clone.txt" "$MANIFEST_DIR/advertised-before-after.diff" "$MANIFEST_DIR/head-before-after.diff" "$MANIFEST_DIR/advertised-vs-captured.diff" "$MANIFEST_DIR/fsck.txt" "$MANIFEST_DIR/bundle-create.txt" "$MANIFEST_DIR/captured-vs-bundle.diff" "$MANIFEST_DIR/bundle-verify.txt" "$MANIFEST_DIR/roundtrip-fsck.txt" "$MANIFEST_DIR/captured-vs-roundtrip.diff" > "$MANIFEST_DIR/SHA256SUMS"
test "$(stat -c '%a' "$MANIFEST_DIR")" = "700"
# Delete only the exact temporary staging directory, and only after all checks pass.
test "$STAGING" = "$DEST/.staging/$CAPTURE_ID"
rm -rf -- "$STAGING"
```

Any non-zero command result aborts the sequence. Do not delete the staging directory after a failure; preserve it for owner review. Do not rerun against a changed ref set under this authorization. The owner must report all logs, output, warnings, and the final `SHA256SUMS` for review.

## 7. Network policy

- Outbound HTTPS/TCP port `443` only to `invent.kde.org` for Git's read-only fetch/upload-pack transport.
- The operator must enforce an egress allowlist so Git cannot reach another hostname. If that cannot be enforced, do not start capture.
- No HTTP, `git://`, SSH, Git push, credential helper, personal access token, authenticated upstream access, or credentials of any kind.
- No connection to GitHub, SourceForge, Debian, external LFS endpoints, or submodule hosts.
- Any redirect or connection attempt to a hostname other than `invent.kde.org` is a stop condition; do not follow it or approve it implicitly.
- No network access from KRecipes source code, build scripts, hooks, installers, binaries, or tests.

## 8. Verification and checksums

- Preserve the raw pre- and post-clone `git ls-remote --refs` and `git ls-remote --symref ... HEAD` outputs.
- Require the pre- and post-clone advertised refs and symbolic `HEAD` to be byte-for-byte identical.
- Reconcile advertised refs, mirror refs, bundle refs, and round-trip clone refs.
- Require successful `git fsck --full` on the source mirror and on the round-trip clone.
- Require successful `git bundle verify` in a fresh bare verification repository.
- Calculate SHA-256 for the bundle and each saved manifest/log listed in `SHA256SUMS`.
- Record Git version, UTC timestamp, exact clone URL, symbolic `HEAD`, all ref SHAs, command output, warnings, and errors.
- Do not claim server-side completeness beyond the refs advertised at the capture time. Checksums and Git verification do not prove licensing, canonical history before the advertised refs, or equivalence to another mirror/archive.

## 9. Preservation, licensing, privacy, and redistribution

- Retain all original copyright, licensing, attribution, and third-party notices in the captured Git objects.
- The license audit is incomplete; `RISK-0001` remains `HIGH`. This authorization permits only the explicitly described private preservation copy, subject to applicable law and license conditions.
- If legal or license review identifies a required permission or unresolved condition, stop before capture.
- Permission to make a private preservation copy does not authorize import into this repository, redistribution, republication, public mirroring, sharing, or release.
- Keep the capture owner-only because public commit metadata may contain contributor names and email addresses.
- No personal recipe data, user databases, secrets, or credentials are in scope.
- No upstream notification/contact is included. This does not claim that all license or legal notice obligations have been exhaustively assessed; preserve notices and comply with applicable requirements.

## 10. Explicit exclusions

- No source modification, history rewrite, ref update, push, or publication.
- No `git remote update`, later fetch, submodule update, or `git lfs pull`.
- No release-archive downloads.
- No dependency installation, code execution, build, test, or data migration.
- No license conclusion, redistribution permission, canonical baseline selection, AAR acceptance, ADR acceptance, G1/G2/G3/G4 change, merge, or release.
- No AI execution of source capture.
- No second capture, new destination, new source, or expanded ref scope without a new authorization.

## 11. Human approval and revocation

- **Human Project Owner:** Nikolay Iankovich.
- **Owner identity source:** `docs/governance/intake.md` and the project conversation dated `2026-12-13`.
- **Approved method:** Option A, explicitly approved by the owner on `2026-12-13`.
- **Destination:** selected by the agent under the owner's explicit delegation and fixed as `/home/nikolay/.local/share/revival-engineering/private/krecipes-preservation`.
- **State:** `EXECUTED — ONE-TIME AUTHORIZATION CONSUMED`.
- **Date granted:** `2026-12-13`.
- **Authorized operator:** Human Project Owner only.
- **Capture status:** `COMPLETE` — capture `20261213T123713Z`; one-time authorization consumed.
- **Owner-recorded preflight amendment:** on `2026-12-13`, the owner waived the LUKS/dm-crypt-at-rest condition and accepted the unencrypted-at-rest risk. The decision is recorded in the supplied capture `preflight.txt` and summarized in [EVIDENCE-0013](../../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md).
- **AI source-capture execution:** `NOT AUTHORIZED`.
- **Revocation:** The Human Project Owner may revoke this authorization by explicit recorded instruction; stop immediately and retain the audit record.

This authorization was narrow and single-use and is now consumed. The supplied preflight records an owner-approved waiver of the LUKS/dm-crypt condition and acceptance of the unencrypted-at-rest risk. The source, destination, and ref scope were not expanded. The capture does not grant redistribution rights or authorize any activity outside this record.

## 12. Related records

- [Intake record](../intake.md)
- [Gate status](../gate-status.md)
- [Task authorization register](README.md)
- [Existing KRE-004 authorization — AUTH-KRE-0001](AUTH-KRE-0001-KRE-004-source-lineage.md)
- [KRE-004 source-lineage investigation](../../investigations/INVESTIGATION-KRE-004-source-lineage.md)
- [KRE-005 preservation-options investigation](../../investigations/INVESTIGATION-KRE-005-source-preservation-options.md)
- [UPSTREAM.md](../../../UPSTREAM.md)
- [EVIDENCE-0005 — License material](../../evidence/EVIDENCE-0005-license-material.md)
- [EVIDENCE-0011 — Release archive metadata](../../evidence/EVIDENCE-0011-release-archive-metadata.md)
- [EVIDENCE-0012 — Git preservation command semantics](../../evidence/EVIDENCE-0012-git-preservation-command-semantics.md)
- [EVIDENCE-0013 — KDE Invent preservation capture](../../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md)
