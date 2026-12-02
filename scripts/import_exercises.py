#!/usr/bin/env python3
"""Import the chosen Exercism exercises into bench/tasks/ (reproducible provenance).

Usage: python3 scripts/import_exercises.py <polyglot-benchmark checkout> <exercism/c checkout>
       python3 scripts/import_exercises.py <polyglot-benchmark checkout> - --dev   # phase-3 dev set -> bench/overthink/
       python3 scripts/import_exercises.py --phase4 sources   # full tracks -> bench/phase4/ + bench/heldout/
Phase 4: practice exercises, difficulty >= 3, not deprecated, no slug or instructions shared with bench/tasks or
bench/overthink (in any language). ~1 slug in 8 goes to bench/heldout/ (eval only, never trained), all its languages.
Sources: https://github.com/Aider-AI/polyglot-benchmark and https://github.com/exercism/c (MIT).
Like Aider's benchmark, skipped tests are un-skipped so every test counts.
"""
import hashlib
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
    "bash": "LC_ALL=C.UTF-8 BATS_RUN_SKIPPED=true npx bats .",
}
SKIP = {".meta", ".docs", "LICENSE", ".eslintrc", "eslint.config.mjs", ".npmrc", "package.json", ".gitignore"}
LANGS = ("python", "javascript", "rust", "c", "bash")
BASH_PICKS = {"list-ops", "rail-fence-cipher", "satellite"}  # only these: Bash is a small part of the training set
# Fail --check-tasks: refactoring exercises (the stub already passes) and lens-person (needs files outside the exercise)
PHASE4_EXCLUDE = {"ledger", "markdown", "lens-person"}


def src_dir(lang, name, repos):
    if lang == "c":
        return repos["c"] / "exercises" / "practice" / name
    return repos["polyglot"] / lang / "exercises" / "practice" / name


def unskip(path: Path, lang: str):
    text = path.read_text()
    if lang == "javascript":
        text = re.sub(r"\bx(test|it|describe)\(", r"\1(", text)
    elif lang == "c":
        text = re.sub(r"^\s*TEST_IGNORE\(\);.*\n", "", text, flags=re.M)
    path.write_text(text)


def import_one(src: Path, dst: Path, lang: str):
    meta = json.loads((src / ".meta" / "config.json").read_text())["files"]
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
    return solution, context


def text_hash(text):
    return hashlib.sha256(" ".join(text.split()).lower().encode()).hexdigest()


def exam_fingerprints():
    """Slugs and instruction hashes of the benchmark and the dev set: phase 4 must never touch them."""
    slugs, hashes = set(), set()
    for p in list(TASKS.glob("*/task.json")) + list((ROOT / "bench" / "overthink").glob("*/task.json")):
        lang, _, slug = p.parent.name.partition("-")
        if lang in LANGS:
            slugs.add(slug)
        hashes.add(text_hash((p.parent / "instructions.md").read_text()))
    return slugs, hashes


def is_heldout(key):
    return int(hashlib.sha256(key.encode()).hexdigest(), 16) % 8 == 0


def main_phase4(sources):
    sources = Path(sources)
    slugs, hashes = exam_fingerprints()
    out = {"phase4": ROOT / "bench" / "phase4", "heldout": ROOT / "bench" / "heldout"}
    for d in out.values():  # re-import from scratch, keep README.md
        d.mkdir(exist_ok=True)
        for t in d.iterdir():
            if t.is_dir():
                shutil.rmtree(t)
    counts, skipped = {}, []
    for lang in LANGS:
        repo = sources / f"exercism-{lang}"
        for ex in json.loads((repo / "config.json").read_text())["exercises"]["practice"]:
            slug = ex["slug"]
            if ex.get("difficulty", 0) < 3 or ex.get("status") == "deprecated" or slug in PHASE4_EXCLUDE \
                    or (lang == "bash" and slug not in BASH_PICKS):
                continue
            src = repo / "exercises" / "practice" / slug
            instr = "\n\n".join((src / ".docs" / f).read_text().strip()
                                 for f in ("instructions.md", "instructions.append.md") if (src / ".docs" / f).exists())
            if slug in slugs or text_hash(instr) in hashes:
                skipped.append(f"{lang}-{slug}")
                continue
            split = "heldout" if is_heldout(slug) else "phase4"
            dst = out[split] / f"{lang}-{slug}"
            solution, context = import_one(src, dst, lang)
            task = {"id": dst.name, "category": lang, "language": lang, "split": split,
                    "difficulty": ex["difficulty"], "source": f"Exercism {lang} track",
                    "source_url": f"https://github.com/exercism/{lang}/tree/main/exercises/practice/{slug}",
                    "license": "MIT", "solution_files": solution, "context_files": context,
                    "test_cmd": TEST_CMD[lang], "timeout": 300}
            (dst / "task.json").write_text(json.dumps(task, indent=2) + "\n")
            counts[(split, lang)] = counts.get((split, lang), 0) + 1
    for (split, lang), n in sorted(counts.items()):
        print(f"{split:8} {lang:11} {n}")
    print(f"excluded (overlap with benchmark/dev set): {len(skipped)}: {' '.join(skipped)}")


def main(polyglot, c_repo, dev=False):
    repos = {"polyglot": Path(polyglot), "c": Path(c_repo)}
    tasks_dir = ROOT / "bench" / "overthink" if dev else TASKS
    for lang, name, repo in (DEV_PICKS if dev else PICKS):
        dst = tasks_dir / f"{lang}-{name}"
        solution, context = import_one(src_dir(lang, name, repos), dst, lang)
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
    if sys.argv[1] == "--phase4":
        main_phase4(sys.argv[2])
    else:
        main(*sys.argv[1:3], dev="--dev" in sys.argv)
