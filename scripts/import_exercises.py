#!/usr/bin/env python3
"""Import the chosen Exercism exercises into bench/tasks/ (reproducible provenance).

Usage: python3 scripts/import_exercises.py <polyglot-benchmark checkout> <exercism/c checkout>
       python3 scripts/import_exercises.py <polyglot-benchmark checkout> - --dev   # phase-3 dev set -> bench/overthink/
Sources: https://github.com/Aider-AI/polyglot-benchmark and https://github.com/exercism/c (MIT).
Like Aider's benchmark, skipped tests are un-skipped so every test counts.
"""
import json
import re
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TASKS = ROOT / "bench" / "tasks"

PICKS = [  # (language, exercise, repo key)
    ("python", "forth", "polyglot"), ("python", "pov", "polyglot"), ("python", "sgf-parsing", "polyglot"),
    ("javascript", "alphametics", "polyglot"), ("javascript", "zipper", "polyglot"),
    ("rust", "decimal", "polyglot"), ("rust", "doubly-linked-list", "polyglot"),
    ("c", "react", "c"), ("c", "wordy", "c"),
]
DEV_PICKS = [  # phase 3 dev set: never in the benchmark, never used to tune on the benchmark
    ("python", "bowling", "polyglot"), ("python", "book-store", "polyglot"), ("python", "two-bucket", "polyglot"),
    ("python", "react", "polyglot"), ("javascript", "poker", "polyglot"), ("javascript", "ocr-numbers", "polyglot"),
    ("javascript", "rectangles", "polyglot"), ("javascript", "word-search", "polyglot"),
]
TEST_CMD = {
    "python": "python3 -m pytest -q",
    "javascript": "npx jest --ci --rootDir .",
    "rust": "cargo test --quiet -- --include-ignored",
    "c": "make -s test",
}
SKIP = {".meta", ".docs", "LICENSE", ".eslintrc", ".npmrc", "package.json", ".gitignore"}


def src_dir(lang, name, repos):
    if lang == "c":
        return repos["c"] / "exercises" / "practice" / name
    return repos["polyglot"] / lang / "exercises" / "practice" / name


def unskip(path: Path, lang: str):
    text = path.read_text()
    if lang == "javascript":
        text = re.sub(r"\bxtest\(", "test(", text)
    elif lang == "c":
        text = re.sub(r"^\s*TEST_IGNORE\(\);.*\n", "", text, flags=re.M)
    path.write_text(text)


def main(polyglot, c_repo, dev=False):
    repos = {"polyglot": Path(polyglot), "c": Path(c_repo)}
    tasks_dir = ROOT / "bench" / "overthink" if dev else TASKS
    for lang, name, repo in (DEV_PICKS if dev else PICKS):
        src = src_dir(lang, name, repos)
        meta = json.loads((src / ".meta" / "config.json").read_text())["files"]
        dst = tasks_dir / f"{lang}-{name}"
        shutil.rmtree(dst, ignore_errors=True)
        ws = dst / "workspace"
        shutil.copytree(src, ws, ignore=lambda d, names: [n for n in names if d == str(src) and n in SKIP])
        for t in meta["test"]:
            unskip(ws / t, lang)

        docs = src / ".docs"
        parts = [docs / f for f in ("instructions.md", "instructions.append.md") if (docs / f).exists()]
        (dst / "instructions.md").write_text("\n\n".join(p.read_text().strip() for p in parts) + "\n")

        solution = meta["solution"]
        ref = dst / "reference"
        ref.mkdir()
        for ex in meta["example"]:  # map example file -> solution file with the same extension
            target = next(s for s in solution if Path(s).suffix == Path(ex).suffix)
            (ref / target).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(src / ex, ref / target)
        cargo_ex = src / ".meta" / "Cargo-example.toml"
        if cargo_ex.exists():
            shutil.copy(cargo_ex, ref / "Cargo.toml")

        context = [str(p.relative_to(ws)) for p in ws.rglob("pre_implemented.rs")]
        task = {
            "id": f"{lang}-{name}",
            "category": lang,
            "language": lang,
            "source": "Aider Polyglot benchmark (Exercism)" if repo == "polyglot" else "Exercism C track",
            "source_url": f"https://github.com/{'Aider-AI/polyglot-benchmark/tree/main/' + lang if repo == 'polyglot' else 'exercism/c/tree/main'}/exercises/practice/{name}",
            "license": "MIT",
            "solution_files": solution,
            "context_files": context,
            "test_cmd": TEST_CMD[lang],
            "timeout": 300,
        }
        (dst / "task.json").write_text(json.dumps(task, indent=2) + "\n")
        print("imported", task["id"])


if __name__ == "__main__":
    main(*sys.argv[1:3], dev="--dev" in sys.argv)
