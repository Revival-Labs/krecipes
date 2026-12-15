#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Revival Labs
# SPDX-License-Identifier: GPL-3.0-or-later
"""Create a deterministic, secret-free metadata bundle for a tested CI binary."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import platform
import shutil
import subprocess
import sys
from pathlib import Path
from typing import Any


BUILD_DEPENDENCIES: dict[str, Any] = {
    "schema_version": 1,
    "application": {
        "rust": "1.100.1",
        "qt": {"version": "6.12.1", "modules": ["Core", "Gui", "Widgets"]},
        "cxx_qt": "0.10.0",
        "cxx": "1.0.206",
        "cmake": "3.31.6",
        "ninja": "1.13.2",
        "compiler": {"family": "GCC", "major": 13, "language_standard": "C++17"},
    },
    "cmake_fetch_content": [
        {
            "name": "CXX-Qt CMake",
            "repository": "https://github.com/KDAB/cxx-qt-cmake",
            "commit": "64e63f560737b3b7f85ef8267c5918e4b8176d5a",
        },
        {
            "name": "Corrosion",
            "repository": "https://github.com/corrosion-rs/corrosion",
            "commit": "a1a1aaa057a5da656c06c3d8505b767a4e941709",
        },
    ],
    "ci_tools": [
        {"name": "cargo-deny", "version": "0.22.3"},
        {"name": "cargo-cyclonedx", "version": "0.5.10"},
        {
            "name": "Gitleaks",
            "version": "8.30.1",
            "platform": "linux-x64",
            "sha256": "551f6fc83ea457d62a0d98237cbad105af8d557003051f41f3e7ca7b3f2470eb",
        },
    ],
    "github_actions": [
        {"name": "actions/checkout", "commit": "3d3c42e5aac5ba805825da76410c181273ba90b1"},
        {"name": "jurplel/install-qt-action", "commit": "d325aaf2a8baeeda41ad0b5d39f84a6af9bcf005"},
        {"name": "actions-rust-lang/setup-rust-toolchain", "commit": "166cdcfd11aee3cb47222f9ddb555ce30ddb9659"},
        {"name": "actions/upload-artifact", "commit": "b7c566a772e6b6bfb58ed0dc250532a479d7789f"},
        {"name": "actions/download-artifact", "commit": "018cc2cf5baa6db3ef3c5f8a56943fffe632ef53"},
        {"name": "actions/attest", "commit": "59d89421af93a897026c735860bf21b6eb4f7b26"},
    ],
}

VERSION_COMMANDS: dict[str, list[str]] = {
    "rustc": ["rustc", "--version", "--verbose"],
    "cargo": ["cargo", "--version"],
    "cmake": ["cmake", "--version"],
    "ninja": ["ninja", "--version"],
    "g++": ["g++-13", "-dumpfullversion", "-dumpversion"],
    "qt": ["qmake", "-query", "QT_VERSION"],
    "git": ["git", "--version"],
}


def run_version(name: str, command: list[str]) -> str:
    try:
        result = subprocess.run(
            command,
            check=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
            timeout=30,
        )
    except (OSError, subprocess.SubprocessError) as exc:
        raise RuntimeError(f"Unable to capture required {name} toolchain identity") from exc
    value = result.stdout.strip()
    if not value:
        raise RuntimeError(f"The {name} version command returned no output")
    return value


def collect_toolchain() -> dict[str, str]:
    commands = dict(VERSION_COMMANDS)
    commands["qt"] = [os.environ.get("QMAKE", "qmake"), "-query", "QT_VERSION"]
    return {name: run_version(name, command) for name, command in commands.items()}


def load_toolchain(path: Path) -> dict[str, str]:
    try:
        value = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        raise RuntimeError("Unable to read captured build toolchain identity") from exc
    required = set(VERSION_COMMANDS)
    if not isinstance(value, dict) or not required.issubset(value):
        raise RuntimeError("Captured build toolchain identity is incomplete")
    if any(not isinstance(value[name], str) or not value[name] for name in required):
        raise RuntimeError("Captured build toolchain identity contains invalid values")
    return {name: value[name] for name in VERSION_COMMANDS}


def validate_target_and_toolchain(toolchain: dict[str, str]) -> None:
    if platform.system() != "Linux" or platform.machine().lower() not in {"x86_64", "amd64"}:
        raise SystemExit("Artifact metadata is limited to the validated Linux x86_64 target")

    expected = {
        "rustc": lambda value: value.startswith("rustc 1.100.1 "),
        "cargo": lambda value: value.startswith("cargo 1.100.1 "),
        "cmake": lambda value: value.startswith("cmake version 3.31.6"),
        "ninja": lambda value: value == "1.13.2",
        "g++": lambda value: value.split(".", 1)[0] == "13",
        "qt": lambda value: value == "6.12.1",
        "git": lambda value: value.startswith("git version "),
    }
    for name, predicate in expected.items():
        if not predicate(toolchain[name]):
            raise SystemExit(f"Refusing artifact metadata: {name} is outside the pinned CI baseline")


def repository_revision() -> str:
    try:
        object_format = subprocess.run(
            ["git", "rev-parse", "--show-object-format"],
            check=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            timeout=10,
        ).stdout.strip()
        revision = subprocess.run(
            ["git", "rev-parse", "HEAD"],
            check=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            timeout=10,
        ).stdout.strip()
    except (OSError, subprocess.SubprocessError) as exc:
        raise SystemExit("Unable to verify the checked-out Git source revision") from exc

    if object_format != "sha256" or len(revision) != 64 or any(c not in "0123456789abcdef" for c in revision):
        raise SystemExit("Artifact metadata requires the repository's SHA-256 Git object format")
    event_revision = os.environ.get("GITHUB_SHA")
    if event_revision and event_revision.lower() != revision:
        raise SystemExit("Checked-out Git revision does not match the GitHub event commit")
    return revision


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def write_json(path: Path, value: Any) -> None:
    path.write_text(
        json.dumps(value, ensure_ascii=False, indent=2, sort_keys=True) + "\n",
        encoding="utf-8",
        newline="\n",
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path)
    parser.add_argument("--sbom", action="append", type=Path, default=[])
    parser.add_argument("--output-dir", type=Path)
    parser.add_argument("--capture-toolchain", type=Path)
    parser.add_argument("--toolchain-file", type=Path)
    args = parser.parse_args()

    if args.capture_toolchain is not None:
        if args.binary or args.sbom or args.output_dir or args.toolchain_file:
            parser.error("--capture-toolchain cannot be combined with metadata-generation options")
        if args.capture_toolchain.exists():
            raise SystemExit(f"Refusing to overwrite existing toolchain file: {args.capture_toolchain}")
        toolchain = collect_toolchain()
        validate_target_and_toolchain(toolchain)
        args.capture_toolchain.parent.mkdir(parents=True, exist_ok=True)
        write_json(args.capture_toolchain, toolchain)
        return 0

    if args.binary is None or not args.sbom or args.output_dir is None:
        parser.error("--binary, at least one --sbom, and --output-dir are required")

    binary = args.binary.resolve()
    sboms = [item.resolve() for item in args.sbom]
    output = args.output_dir.resolve()

    if not binary.is_file() or binary.stat().st_size == 0:
        raise SystemExit(f"Required build binary is missing or empty: {binary}")
    if not sboms or any(not item.is_file() or item.stat().st_size == 0 for item in sboms):
        raise SystemExit("At least one non-empty SBOM file is required")

    # Refuse to overwrite any existing path; metadata generation must be non-destructive.
    if output.exists():
        raise SystemExit(f"Output directory already exists; choose a fresh build path: {output}")
    if args.toolchain_file is not None:
        toolchain = load_toolchain(args.toolchain_file)
    else:
        toolchain = collect_toolchain()
    validate_target_and_toolchain(toolchain)
    source_revision = repository_revision()

    output.mkdir(parents=True, exist_ok=False)
    sbom_output = output / "sbom"
    sbom_output.mkdir()

    binary_copy = output / "krecipes-modern"
    shutil.copy2(binary, binary_copy)
    copied_sboms: list[Path] = []
    for index, source in enumerate(sorted(sboms, key=lambda item: item.name), start=1):
        destination = sbom_output / source.name
        if destination.exists():
            destination = sbom_output / f"{index}-{source.name}"
        shutil.copy2(source, destination)
        copied_sboms.append(destination)
    write_json(output / "toolchain.json", toolchain)
    write_json(output / "build-dependencies.json", BUILD_DEPENDENCIES)

    payload_files = [binary_copy, *copied_sboms, output / "toolchain.json", output / "build-dependencies.json"]
    payload_records = []
    for path in sorted(payload_files, key=lambda item: item.relative_to(output).as_posix()):
        payload_records.append(
            {
                "path": path.relative_to(output).as_posix(),
                "size_bytes": path.stat().st_size,
                "sha256": sha256(path),
            }
        )

    checksums_path = output / "SHA256SUMS"
    checksums_text = "".join(f"{record['sha256']}  {record['path']}\n" for record in payload_records)
    checksums_path.write_text(checksums_text, encoding="ascii", newline="\n")

    runner = {
        "os": os.environ.get("RUNNER_OS", "local"),
        "architecture": os.environ.get("RUNNER_ARCH", "unknown"),
        "image_os": os.environ.get("ImageOS", "unknown"),
        "image_version": os.environ.get("ImageVersion", "unknown"),
    }
    manifest = {
        "schema_version": 1,
        "repository": os.environ.get("GITHUB_REPOSITORY", "local"),
        "commit": source_revision,
        "ref": os.environ.get("GITHUB_REF", "unknown"),
        "event": os.environ.get("GITHUB_EVENT_NAME", "local"),
        "workflow": os.environ.get("GITHUB_WORKFLOW", "local"),
        "run_id": os.environ.get("GITHUB_RUN_ID", "unknown"),
        "run_attempt": os.environ.get("GITHUB_RUN_ATTEMPT", "unknown"),
        "target": "x86_64-unknown-linux-gnu",
        "runner": runner,
        "toolchain": toolchain,
        "files": payload_records,
        "checksums_file": {
            "path": "SHA256SUMS",
            "sha256": sha256(checksums_path),
        },
        "notes": [
            "CI validation artifact only; not a release package.",
            "Cargo SBOM scope is the Rust dependency closure rooted at krecipes_qt_bridge.",
            "Qt SDK, compiler, host packages and CMake FetchContent components are separately declared in build-dependencies.json.",
        ],
    }
    write_json(output / "artifact-manifest.json", manifest)
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except RuntimeError as exc:
        print(f"build metadata error: {exc}", file=sys.stderr)
        raise SystemExit(1) from exc
