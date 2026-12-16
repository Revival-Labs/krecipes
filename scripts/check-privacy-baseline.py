# SPDX-FileCopyrightText: 2026 Revival Labs
# SPDX-License-Identifier: GPL-3.0-or-later

"""Static privacy boundary checks for first-party production sources."""

from __future__ import annotations

import re
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
SOURCE_ROOTS = (ROOT / "src" / "qt", ROOT / "crates")
SOURCE_SUFFIXES = {".cpp", ".h", ".hpp", ".rs"}

CPP_LOGGING = re.compile(
    r"\bq(?:Debug|Info|Warning|Critical|Fatal)\s*\(|"
    r"\bqC(?:Debug|Info|Warning|Critical|Fatal)\s*\(|"
    r"\b(?:printf|fprintf|fputs)\s*\(|"
    r"\bstd::(?:cout|cerr|clog)\b"
)
RUST_LOGGING = re.compile(
    r"\b(?:println|eprintln|dbg|print|eprint)\s*!|"
    r"\bstd::io::(?:stderr|stdout)\s*\(|"
    r"\b(?:log|tracing)::(?:trace|debug|info|warn|error|event|instrument)\b"
)
CPP_NETWORK = re.compile(
    r"\bQ(?:NetworkAccessManager|NetworkReply|NetworkRequest|NetworkCookieJar|"
    r"TcpSocket|TcpServer|UdpSocket|WebSocket|WebSocketServer)\b|"
    r"\bQDesktopServices::openUrl\s*\(|\bQt6::Network\b|\bQt::Network\b"
)
RUST_NETWORK = re.compile(
    r"\b(?:reqwest|ureq|hyper|curl|isahc|surf|attohttpc)::|"
    r"\bstd::net::(?:TcpStream|TcpListener|UdpSocket)\b"
)
TELEMETRY = re.compile(
    r"\b(?:sentry|bugsnag|crashpad|breakpad|minidump|opentelemetry|"
    r"posthog|mixpanel|amplitude|segment|firebase_analytics)\b",
    re.IGNORECASE,
)
FORBIDDEN_CRATES = {
    "amplitude",
    "attohttpc",
    "bugsnag",
    "crashpad",
    "curl",
    "env_logger",
    "hyper",
    "isahc",
    "log",
    "mixpanel",
    "opentelemetry",
    "posthog",
    "reqwest",
    "sentry",
    "surf",
    "tracing",
    "tungstenite",
    "ureq",
}


def source_files() -> list[Path]:
    files: list[Path] = []
    for source_root in SOURCE_ROOTS:
        if not source_root.exists():
            continue
        for path in source_root.rglob("*"):
            if not path.is_file() or path.suffix not in SOURCE_SUFFIXES:
                continue
            if "tests" in path.parts or "target" in path.parts:
                continue
            files.append(path)
    return sorted(files)


def report(path: Path, line_number: int, category: str) -> None:
    print(f"privacy check: {path.relative_to(ROOT)}:{line_number}: {category}", file=sys.stderr)


def main() -> int:
    failed = False
    files = source_files()
    for path in files:
        text = path.read_text(encoding="utf-8")
        is_cpp = path.suffix in {".cpp", ".h", ".hpp"}
        for line_number, line in enumerate(text.splitlines(), start=1):
            patterns = (CPP_LOGGING, CPP_NETWORK) if is_cpp else (RUST_LOGGING, RUST_NETWORK)
            for pattern, category in zip(patterns, ("unredacted logging sink", "runtime network API")):
                if not pattern.search(line):
                    continue
                if (
                    category == "unredacted logging sink"
                    and path == ROOT / "crates/qt-bridge/build.rs"
                    and line.strip().startswith('println!("cargo:rerun-if-env-changed=')
                ):
                    continue
                if (
                    category == "unredacted logging sink"
                    and path == ROOT / "src/qt/infrastructure/privacy_log.cpp"
                    and line.strip() == "std::fputs(safeMessage, stderr);"
                ):
                    continue
                report(path, line_number, category)
                failed = True
            if TELEMETRY.search(line):
                report(path, line_number, "telemetry or crash-reporting integration")
                failed = True

    lockfile = ROOT / "Cargo.lock"
    if not lockfile.is_file():
        print("privacy check: Cargo.lock is missing", file=sys.stderr)
        failed = True
    else:
        for line_number, line in enumerate(lockfile.read_text(encoding="utf-8").splitlines(), start=1):
            match = re.match(r'^name = "([^"]+)"$', line)
            if match and match.group(1).lower().replace("-", "_") in FORBIDDEN_CRATES:
                report(lockfile, line_number, "unapproved network / telemetry dependency")
                failed = True

    cmake = (ROOT / "CMakeLists.txt").read_text(encoding="utf-8")
    if "Qt6::Network" in cmake or "Qt::Network" in cmake:
        report(ROOT / "CMakeLists.txt", 1, "Qt Network must not be linked by the local-first shell")
        failed = True

    main_cpp = (ROOT / "src/qt/main.cpp").read_text(encoding="utf-8")
    qt_log = (ROOT / "src/qt/infrastructure/privacy_log.cpp").read_text(encoding="utf-8")
    qt_bridge = (ROOT / "crates/qt-bridge/src/qt_object.rs").read_text(encoding="utf-8")
    attachments = (ROOT / "crates/persistence/src/attachments.rs").read_text(encoding="utf-8")
    if "installPrivacySafeQtMessageHandler();" not in main_cpp or "qInstallMessageHandler" not in qt_log:
        print("privacy check: Qt message redaction is not installed", file=sys.stderr)
        failed = True
    if "set_hook" not in qt_bridge or "Box::new(|_| {})" not in qt_bridge:
        print("privacy check: Rust panic output is not suppressed", file=sys.stderr)
        failed = True
    if "MAX_ATTACHMENT_BYTES" not in attachments or "create_new(true)" not in attachments:
        print("privacy check: bounded attachment staging is missing", file=sys.stderr)
        failed = True

    if failed:
        return 1
    print(f"Privacy baseline static checks passed ({len(files)} production source files scanned).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
