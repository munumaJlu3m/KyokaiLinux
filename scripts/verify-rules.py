import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
CYRILLIC_RE = re.compile(r"[\u0400-\u04ff]")
SKIP_DIRS = {".git", "target", "build", "out"}
SKIP_FILES = {"LICENSE", "Cargo.lock"}
CODE_EXTS = {
    ".rs", ".sh", ".py", ".toml", ".yml", ".yaml", ".conf", ".hook",
    ".service", ".timer", ".jsonc", ".json", ".in", ".x86_64",
    ".js", ".css", ".html", ".desktop",
}

def has_disallowed_comment(path: pathlib.Path, text: str) -> list[tuple[int, str]]:
    hits = []
    ext = path.suffix
    for idx, line in enumerate(text.splitlines(), start=1):
        stripped = line.lstrip()
        if ext == ".rs":
            if stripped.startswith("//") or stripped.startswith("/*") or stripped.startswith("* "):
                hits.append((idx, stripped[:80]))
            elif "//" in line:
                no_strings = re.sub(r'"(?:\\.|[^"\\])*"', '""', line)
                if "//" in no_strings:
                    hits.append((idx, stripped[:80]))
            if "/*" in line:
                no_strings = re.sub(r'"(?:\\.|[^"\\])*"', '""', line)
                if "/*" in no_strings:
                    hits.append((idx, stripped[:80]))
        elif ext in {".sh", ".py", ".toml", ".yml", ".yaml", ".conf", ".hook", ".service", ".timer", ".in", ".x86_64", ".desktop"}:
            if stripped.startswith("#"):
                hits.append((idx, stripped[:80]))
        elif ext in {".jsonc", ".json", ".js", ".css"}:
            if stripped.startswith("//") or stripped.startswith("/*"):
                hits.append((idx, stripped[:80]))
            if "/*" in line:
                no_strings = re.sub(r'"(?:\\.|[^"\\])*"', '""', line)
                if "/*" in no_strings:
                    hits.append((idx, stripped[:80]))
        elif ext == ".html":
            if "<!--" in line:
                hits.append((idx, stripped[:80]))
    return hits

def main() -> int:
    failures = []
    checked = 0
    for path in sorted(ROOT.rglob("*")):
        if not path.is_file():
            continue
        if any(part in SKIP_DIRS for part in path.parts):
            continue
        if path.name in SKIP_FILES:
            continue
        try:
            text = path.read_text(encoding="utf-8")
        except UnicodeDecodeError:
            continue
        checked += 1
        rel = path.relative_to(ROOT)
        in_docs = len(rel.parts) > 0 and rel.parts[0] == "docs"
        if not in_docs:
            if CYRILLIC_RE.search(text):
                failures.append(f"{rel}: contains Cyrillic characters outside docs/")
            if re.search(r"\brussian\b|\bru_RU\b", text, re.IGNORECASE):
                failures.append(f"{rel}: mentions restricted locale term outside docs/")
        if path.suffix in CODE_EXTS or path.name in {"os-release", "lsb-release", "pacman.conf"}:
            for line_no, snippet in has_disallowed_comment(path, text):
                failures.append(f"{rel}:{line_no}: comment detected -> {snippet}")
        if path.suffix in {".json", ".jsonc"}:
            try:
                json.loads(text)
            except json.JSONDecodeError as exc:
                failures.append(f"{rel}: invalid JSON -> {exc}")
    readme = (ROOT / "README.md").read_text(encoding="utf-8")
    if "Kyōkai [境界]" not in readme:
        failures.append("README.md: missing exact name Kyōkai [境界]")
    os_rel = (ROOT / "system" / "os-release").read_text(encoding="utf-8")
    if 'NAME="Kyōkai [境界]"' not in os_rel:
        failures.append("system/os-release: missing exact NAME")
    if failures:
        print("RULE AUDIT FAILED:")
        for f in failures:
            print("  -", f)
        return 1
    print(f"RULE AUDIT PASSED ({checked} files checked): zero comments, OS English-only, exact branding.")
    return 0

if __name__ == "__main__":
    sys.exit(main())
