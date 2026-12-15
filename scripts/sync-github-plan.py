# SPDX-FileCopyrightText: 2026 Revival Labs
# SPDX-License-Identifier: GPL-3.0-or-later

"""Create or reconcile KRecipes milestones, labels and issues from plan.json.

Dry-run is the default. `--apply` creates missing objects. Add `--sync` to
update existing labels, milestones and issues by their stable IDs. Superseded
issues are only closed when `--close-superseded` is explicitly supplied.

The importer never merges branches, changes repository branch protections,
publishes releases, or changes existing issue state unless an explicit
`--close-completed` or `--close-superseded` flag is supplied. Missing completed
historical issues are not recreated by default.
"""
from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path
from typing import Any
from urllib.parse import quote

ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / ".github" / "project-plan" / "plan.json"
ISSUE_ID_RE = re.compile(r"^\[(KRE-\d+)\]\s*")
MILESTONE_ID_RE = re.compile(r"^(M\d+)\s*[—-]")


def run_gh(args: list[str], *, payload: dict[str, Any] | None = None) -> str:
    try:
        completed = subprocess.run(
            ["gh", *args],
            input=json.dumps(payload) if payload is not None else None,
            text=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            check=False,
        )
    except FileNotFoundError as exc:
        raise RuntimeError("GitHub CLI (`gh`) is required. Install it and authenticate first.") from exc
    if completed.returncode != 0:
        detail = completed.stderr.strip() or completed.stdout.strip()
        raise RuntimeError(f"gh {' '.join(args)} failed: {detail}")
    return completed.stdout.strip()


def gh_json(args: list[str], *, payload: dict[str, Any] | None = None) -> Any:
    output = run_gh(args, payload=payload)
    if not output:
        return None
    try:
        return json.loads(output)
    except json.JSONDecodeError as exc:
        raise RuntimeError(f"Expected JSON from gh {' '.join(args)}: {exc}") from exc


def parse_json_documents(output: str, *, command: str) -> list[Any]:
    """Decode consecutive JSON documents emitted by `gh api --paginate`."""
    decoder = json.JSONDecoder()
    documents: list[Any] = []
    position = 0

    while position < len(output):
        while position < len(output) and output[position].isspace():
            position += 1
        if position >= len(output):
            break
        try:
            document, position = decoder.raw_decode(output, position)
        except json.JSONDecodeError as exc:
            raise RuntimeError(
                f"Unable to parse paginated JSON from gh {command} "
                f"at character {exc.pos}: {exc.msg}"
            ) from exc
        documents.append(document)

    return documents


def flatten_pages(value: Any) -> list[dict[str, Any]]:
    if isinstance(value, dict):
        return [value]
    if not isinstance(value, list):
        return []
    flattened: list[dict[str, Any]] = []
    for item in value:
        flattened.extend(flatten_pages(item))
    return flattened


def fetch_all(endpoint: str) -> list[dict[str, Any]]:
    command = ["api", "--paginate", endpoint]
    output = run_gh(command)
    if not output:
        return []
    return flatten_pages(parse_json_documents(output, command=" ".join(command)))


def issue_id(item: dict[str, Any]) -> str | None:
    title = str(item.get("title", ""))
    match = ISSUE_ID_RE.match(title)
    if match:
        return match.group(1)
    body = str(item.get("body", ""))
    match = re.search(r"^\*\*Issue ID:\*\*\s*`(KRE-\d+)`", body, re.MULTILINE)
    return match.group(1) if match else None


def milestone_id(item: dict[str, Any]) -> str | None:
    title = str(item.get("title", ""))
    match = MILESTONE_ID_RE.match(title)
    return match.group(1) if match else None


def index_unique(items: list[dict[str, Any]], key_fn, *, kind: str) -> dict[str, dict[str, Any]]:
    result: dict[str, dict[str, Any]] = {}
    for item in items:
        key = key_fn(item)
        if key is None:
            continue
        if key in result:
            raise RuntimeError(f"Duplicate {kind} stable ID {key}; refusing ambiguous synchronization.")
        result[key] = item
    return result


def same_label_set(existing: list[dict[str, Any]], desired: list[str]) -> bool:
    return {item.get("name") for item in existing} == set(desired)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", default="revival-engineering/krecipes", help="GitHub repository in OWNER/NAME form")
    parser.add_argument("--apply", action="store_true", help="Actually write changes; default is dry-run")
    parser.add_argument("--sync", action="store_true", help="Update existing objects by stable M/KRE ID")
    parser.add_argument(
        "--close-completed",
        action="store_true",
        help="Comment on and close existing remote issues whose manifest status is COMPLETED",
    )
    parser.add_argument(
        "--close-superseded",
        action="store_true",
        help="Comment on and close only issue IDs listed in plan.json superseded_issues",
    )
    parser.add_argument("--manifest", type=Path, default=MANIFEST, help="Path to plan.json")
    args = parser.parse_args()

    if "/" not in args.repo or args.repo.startswith("/") or args.repo.endswith("/"):
        parser.error("--repo must be in OWNER/NAME form")
    if args.sync and not args.apply:
        parser.error("--sync requires --apply")
    if args.close_superseded and not args.sync:
        parser.error("--close-superseded requires both --apply and --sync")
    if args.close_completed and not args.sync:
        parser.error("--close-completed requires both --apply and --sync")
    if not args.manifest.is_file():
        parser.error(f"Manifest not found: {args.manifest}")

    plan = json.loads(args.manifest.read_text(encoding="utf-8"))
    milestones = plan["milestones"]
    labels = plan["labels"]
    issues = plan["issues"]
    superseded = plan.get("superseded_issues", [])

    # Validate that the plan itself does not contain duplicate stable IDs.
    milestone_ids = [item["id"] for item in milestones]
    issue_ids = [item["id"] for item in issues]
    superseded_ids = [item["id"] for item in superseded]
    if len(milestone_ids) != len(set(milestone_ids)):
        raise RuntimeError("plan.json contains duplicate milestone IDs.")
    if len(issue_ids) != len(set(issue_ids)):
        raise RuntimeError("plan.json contains duplicate issue IDs.")
    if set(issue_ids) & set(superseded_ids):
        raise RuntimeError("An issue ID cannot be both active and superseded.")
    for issue in issues:
        if issue["milestone"] not in set(milestone_ids):
            raise RuntimeError(f"{issue['id']} references unknown milestone {issue['milestone']}.")
        if issue.get("status") not in {"COMPLETED", "PLANNED", "IN_PROGRESS", "BLOCKED"}:
            raise RuntimeError(f"{issue['id']} has unsupported plan status {issue.get('status')!r}.")

    print(f"Repository: {args.repo}")
    print(
        f"Milestones: {len(milestones)} | Labels: {len(labels)} | "
        f"Active/historical issues: {len(issues)} | Superseded: {len(superseded)}"
    )
    print("Mode: APPLY + SYNC" if args.apply and args.sync else (
        "Mode: APPLY (create missing only)" if args.apply else "Mode: DRY RUN (no remote changes)"
    ))
    print("Completed issue closure: ENABLED" if args.close_completed else "Completed issue closure: DISABLED")
    print("Superseded issue closure: ENABLED" if args.close_superseded else "Superseded issue closure: DISABLED")

    if not args.apply:
        print("\nMilestones:")
        for item in milestones:
            print(f"  {item['id']}: {item['title']}")
        print("\nIssues:")
        for item in issues:
            print(f"  {item['id']}: {item['title']} -> {item['milestone']}")
        print("\nSuperseded (not closed by default):")
        for item in superseded:
            print(f"  {item['id']} -> {', '.join(item['superseded_by'])}")
        print("\nRun with --apply to create missing objects; add --sync to update existing objects.")
        return 0

    run_gh(["auth", "status"])
    gh_json(["api", f"repos/{args.repo}"])  # Fail early if repository access is unavailable.

    existing_labels = {item["name"]: item for item in fetch_all(f"repos/{args.repo}/labels?per_page=100")}
    for label in labels:
        existing = existing_labels.get(label["name"])
        if existing is None:
            gh_json(
                ["api", "--method", "POST", f"repos/{args.repo}/labels", "--input", "-"],
                payload={"name": label["name"], "color": label["color"], "description": label["description"]},
            )
            print(f"CREATE label: {label['name']}")
        elif args.sync and (
            existing.get("color", "").lower() != label["color"].lower()
            or existing.get("description", "") != label["description"]
        ):
            endpoint = f"repos/{args.repo}/labels/{quote(label['name'], safe='')}"
            gh_json(
                ["api", "--method", "PATCH", endpoint, "--input", "-"],
                payload={"new_name": label["name"], "color": label["color"], "description": label["description"]},
            )
            print(f"UPDATE label: {label['name']}")
        else:
            print(f"SKIP label: {label['name']}")

    existing_milestones = fetch_all(f"repos/{args.repo}/milestones?state=all&per_page=100")
    milestone_map = index_unique(existing_milestones, milestone_id, kind="milestone")
    milestone_numbers: dict[str, int] = {}
    for item in milestones:
        existing = milestone_map.get(item["id"])
        if existing is None:
            created = gh_json(
                ["api", "--method", "POST", f"repos/{args.repo}/milestones", "--input", "-"],
                payload={"title": item["title"], "description": item["description"], "state": "open"},
            )
            number = int(created["number"])
            print(f"CREATE milestone: {item['id']} #{number}")
        else:
            number = int(existing["number"])
            changed = (
                existing.get("title") != item["title"]
                or existing.get("description", "") != item["description"]
            )
            if args.sync and changed:
                gh_json(
                    ["api", "--method", "PATCH", f"repos/{args.repo}/milestones/{number}", "--input", "-"],
                    payload={"title": item["title"], "description": item["description"]},
                )
                print(f"UPDATE milestone: {item['id']} #{number}")
            else:
                print(f"SKIP milestone: {item['id']} #{number}")
        milestone_numbers[item["id"]] = number

    existing_issues_raw = [
        item for item in fetch_all(f"repos/{args.repo}/issues?state=all&per_page=100")
        if "pull_request" not in item
    ]
    existing_issues = index_unique(existing_issues_raw, issue_id, kind="issue")
    for item in issues:
        existing = existing_issues.get(item["id"])
        desired_milestone = milestone_numbers[item["milestone"]]
        payload = {
           "title": item["title"],
            "body": item["body"],
            "labels": item["labels"],
            "milestone": desired_milestone,
        }
        if existing is None:
            if item.get("status") == "COMPLETED":
                print(f"SKIP CREATE completed historical issue: {item['id']} (not recreated by default)")
                continue
            created = gh_json(
                ["api", "--method", "POST", f"repos/{args.repo}/issues", "--input", "-"],
                payload=payload,
            )
            print(f"CREATE issue: {item['id']} #{created['number']}")
            continue

        number = int(existing["number"])
        current_milestone = (existing.get("milestone") or {}).get("number")
        changed = (
            existing.get("title") != payload["title"]
            or existing.get("body", "") != payload["body"]
            or not same_label_set(existing.get("labels", []), payload["labels"])
            or current_milestone != desired_milestone
        )
        if args.sync and changed:
            gh_json(
                ["api", "--method", "PATCH", f"repos/{args.repo}/issues/{number}", "--input", "-"],
                payload=payload,
            )
            print(f"UPDATE issue: {item['id']} #{number}")
        else:
            print(f"SKIP issue: {item['id']} #{number}")

        # Plan status changes are destructive and therefore always opt-in.
        if item.get("status") == "COMPLETED":
            if existing.get("state") == "closed":
                print(f"COMPLETED ISSUE ALREADY CLOSED: {item['id']} #{number}")
            elif args.close_completed:
                comment = (
                    "The project plan records this historical task as COMPLETED. "
                    "Closing it as completed during the explicitly requested plan reconciliation."
                )
                gh_json(
                    ["api", "--method", "POST", f"repos/{args.repo}/issues/{number}/comments", "--input", "-"],
                    payload={"body": comment},
                )
                gh_json(
                    ["api", "--method", "PATCH", f"repos/{args.repo}/issues/{number}", "--input", "-"],
                    payload={"state": "closed", "state_reason": "completed"},
                )
                print(f"CLOSE COMPLETED: {item['id']} #{number}")
            else:
                print(f"COMPLETED IN PLAN; REMOTE STATE UNCHANGED: {item['id']} #{number}")
        elif item.get("status") == "PLANNED" and existing.get("state") == "closed":
            print(f"PLANNED IN MANIFEST; REMOTE CLOSED STATE PRESERVED: {item['id']} #{number}")

    for item in superseded:
        existing = existing_issues.get(item["id"])
        if existing is None:
            print(f"NO REMOTE ISSUE: superseded {item['id']}")
            continue
        number = int(existing["number"])
        if existing.get("state") == "closed":
            print(f"ALREADY CLOSED: superseded {item['id']} #{number}")
            continue
        replacement_text = ", ".join(item["superseded_by"])
        if args.close_superseded:
            comment = (
                f"This issue is superseded by {replacement_text} as part of the approved "
                "KRecipes Modern / Legacy roadmap. The original issue history is retained; "
                "the replacement scope is tracked in the new plan. No source or release "
                "authorization is implied by closure."
            )
            gh_json(
                ["api", "--method", "POST", f"repos/{args.repo}/issues/{number}/comments", "--input", "-"],
                payload={"body": comment},
            )
            gh_json(
                ["api", "--method", "PATCH", f"repos/{args.repo}/issues/{number}", "--input", "-"],
                payload={"state": "closed", "state_reason": "not_planned"},
            )
            print(f"CLOSE SUPERSEDED: {item['id']} #{number} -> {replacement_text}")
        else:
            print(f"SUPERSEDED (left open): {item['id']} #{number} -> {replacement_text}")

    print("\nDone. Review the remote diff before accepting it. No branch protection, branch, tag or Release is created.")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (RuntimeError, KeyError, ValueError, json.JSONDecodeError) as error:
        print(f"ERROR: {error}", file=sys.stderr)
        raise SystemExit(1)
