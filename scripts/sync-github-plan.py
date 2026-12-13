"""Create the KRecipes GitHub milestones, labels, and issues from plan.json.

Dry-run is the default. Use --apply to make remote changes. The importer is
idempotent: it skips exact-title objects that already exist and never edits
existing issues or milestones.
"""
from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / ".github" / "project-plan" / "plan.json"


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
    """Decode one or more JSON documents emitted by `gh api --paginate`.

    GitHub CLI versions differ in their pagination output. Some versions
    provide a `--slurp` flag; others emit each page as a separate JSON value.
    Parsing consecutive JSON documents keeps this importer compatible with
    both output styles without depending on `--slurp`.
    """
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
    """Flatten paginated list responses into their object records."""
    if isinstance(value, dict):
        return [value]
    if not isinstance(value, list):
        return []
    flattened: list[dict[str, Any]] = []
    for item in value:
        flattened.extend(flatten_pages(item))
    return flattened


def fetch_all(endpoint: str) -> list[dict[str, Any]]:
    # Do not use `--slurp`: it is not available in all supported gh versions.
    command = ["api", "--paginate", endpoint]
    output = run_gh(command)
    if not output:
        return []
    pages = parse_json_documents(output, command=" ".join(command))
    return flatten_pages(pages)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", default="revival-engineering/krecipes", help="GitHub repository in OWNER/NAME form")
    parser.add_argument("--apply", action="store_true", help="Actually create remote GitHub objects; default is dry-run")
    parser.add_argument("--manifest", type=Path, default=MANIFEST, help="Path to plan.json")
    args = parser.parse_args()

    if "/" not in args.repo or args.repo.startswith("/") or args.repo.endswith("/"):
        parser.error("--repo must be in OWNER/NAME form")
    if not args.manifest.is_file():
        parser.error(f"Manifest not found: {args.manifest}")

    plan = json.loads(args.manifest.read_text(encoding="utf-8"))
    milestones = plan["milestones"]
    labels = plan["labels"]
    issues = plan["issues"]

    print(f"Repository: {args.repo}")
    print(f"Milestones: {len(milestones)} | Labels: {len(labels)} | Issues: {len(issues)}")
    print("Mode: APPLY" if args.apply else "Mode: DRY RUN (no remote changes)")
    if not args.apply:
        for milestone in milestones:
            count = sum(issue["milestone"] == milestone["id"] for issue in issues)
            noun = "issue" if count == 1 else "issues"
            print(f"  {milestone['title']} ({count} {noun})")
        for issue in issues:
            print(f"  {issue['title']} -> {issue['milestone']}")
        print("\nRun again with --apply after the repository exists and GitHub CLI is authenticated.")
        return 0

    run_gh(["auth", "status"])
    gh_json(["api", f"repos/{args.repo}"])  # Fail early if the repository is not reachable.

    existing_labels = {item["name"] for item in fetch_all(f"repos/{args.repo}/labels?per_page=100")}
    for label in labels:
        if label["name"] in existing_labels:
            print(f"SKIP label: {label['name']}")
            continue
        gh_json(["api", "--method", "POST", f"repos/{args.repo}/labels", "--input", "-"], payload={
            "name": label["name"], "color": label["color"], "description": label["description"]
        })
        print(f"CREATE label: {label['name']}")

    existing_milestones = fetch_all(f"repos/{args.repo}/milestones?state=all&per_page=100")
    milestone_numbers: dict[str, int] = {}
    for milestone in milestones:
        existing = next((item for item in existing_milestones if item.get("title") == milestone["title"]), None)
        if existing:
            number = int(existing["number"])
            print(f"SKIP milestone: {milestone['title']} (#{number})")
        else:
            created = gh_json(["api", "--method", "POST", f"repos/{args.repo}/milestones", "--input", "-"], payload={
                "title": milestone["title"], "description": milestone["description"], "state": "open"
            })
            number = int(created["number"])
            print(f"CREATE milestone: {milestone['title']} (#{number})")
        milestone_numbers[milestone["id"]] = number

    existing_issues = fetch_all(f"repos/{args.repo}/issues?state=all&per_page=100")
    existing_issue_titles = {
        item.get("title") for item in existing_issues if "pull_request" not in item
    }
    for issue in issues:
        if issue["title"] in existing_issue_titles:
            print(f"SKIP issue: {issue['title']}")
            continue
        payload = {
            "title": issue["title"],
            "body": issue["body"],
            "labels": issue["labels"],
            "milestone": milestone_numbers[issue["milestone"]],
        }
        created = gh_json(["api", "--method", "POST", f"repos/{args.repo}/issues", "--input", "-"], payload=payload)
        print(f"CREATE issue: #{created['number']} {issue['title']}")

    print("\nDone. Review the created milestones and issues in GitHub; no due dates or assignees were set.")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (RuntimeError, KeyError, ValueError, json.JSONDecodeError) as error:
        print(f"ERROR: {error}", file=sys.stderr)
        raise SystemExit(1)
