#!/usr/bin/env python3
"""ornith-selftrain benchmark harness (Aider-Polyglot style), stdlib only.

  python3 bench/run.py --check-tasks          # validate tasks: reference passes, stub fails
  python3 bench/run.py [--tasks a,b] [--model M --base-url URL]
  python3 bench/run.py --tasks-dir bench/phase4 --samples 4   # phase 4 collection: 4 independent samples per task

Coding tasks: the model sees instructions + editable files (tests hidden), returns whole
files; tests run; on failure it sees the test output and gets one more attempt.
Reasoning tasks: the last `ANSWER:` line of the reply is compared with task.json "answer".
"""
import argparse
import json
import os
import re
import shutil
import signal
import subprocess
import time
import urllib.request
from datetime import datetime
from pathlib import Path

BENCH = Path(__file__).resolve().parent
ROOT = BENCH.parent
WORK = BENCH / ".work"  # under bench/ so node resolves bench/node_modules

FORMAT_RULES = """Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so."""


def load_tasks(selected, tasks_dir=BENCH / "tasks"):
    tasks = [json.loads(p.read_text()) | {"dir": p.parent} for p in sorted(Path(tasks_dir).glob("*/task.json"))]
    return [t for t in tasks if not selected or t["id"] in selected]


def prepare(task, dest, overlay=None):
    shutil.rmtree(dest, ignore_errors=True)
    shutil.copytree(task["dir"] / "workspace", dest)
    if overlay:
        for rel, content in overlay.items():
            (dest / rel).parent.mkdir(parents=True, exist_ok=True)
            (dest / rel).write_text(content)


def run_tests(task, cwd):
    # 8 GB per process and kill the whole group on timeout: a generated endless loop once took 18 GB of RAM
    p = subprocess.Popen("ulimit -d 8388608; " + task["test_cmd"], shell=True, cwd=cwd, stdout=subprocess.PIPE,
                         stderr=subprocess.PIPE, text=True, start_new_session=True)
    try:
        out, err = p.communicate(timeout=task.get("timeout", 300))
        return p.returncode == 0, out + err
    except subprocess.TimeoutExpired as e:
        os.killpg(p.pid, signal.SIGKILL)
        return False, f"TIMEOUT after {e.timeout}s\n{p.communicate()[0]}"


def parse_files(reply, editable):
    """Map editable path -> new content from 'path\\n```lang\\n...```' blocks."""
    out = {}
    names = {Path(f).name: f for f in editable}
    for m in re.finditer(r"^([^\n`]*)\n```[^\n]*\n(.*?)^```", reply, re.M | re.S):
        label = m.group(1).strip().strip("*#:` ")
        path = label if label in editable else names.get(Path(label).name)
        if path:
            out[path] = m.group(2)
    if not out and len(editable) == 1:  # single file, model forgot the path line
        blocks = re.findall(r"```[^\n]*\n(.*?)^```", reply, re.M | re.S)
        if blocks:
            out[editable[0]] = blocks[-1]
    return out


def extract_answer(reply):
    found = re.findall(r"^\**ANSWER:?\**:?\s*(.+)$", reply, re.M | re.I)
    return found[-1].strip().strip("*`$ ") if found else None


def answers_match(got, expected):
    if got is None:
        return False
    if isinstance(expected, list):
        try:
            return json.loads(got) == expected
        except json.JSONDecodeError:
            return False
    return got.replace(" ", "") == str(expected)


def chat(args, messages):
    body = {"model": args.model, "messages": messages, "max_tokens": args.max_tokens}
    req = urllib.request.Request(f"{args.base_url}/chat/completions", json.dumps(body).encode(),
                                 {"Content-Type": "application/json"})
    t0 = time.time()
    with urllib.request.urlopen(req, timeout=args.request_timeout) as r:
        data = json.load(r)
    msg = data["choices"][0]["message"]
    return {
        "content": msg.get("content") or "",
        "reasoning": msg.get("reasoning_content") or "",
        "finish_reason": data["choices"][0].get("finish_reason"),
        "usage": data.get("usage", {}),
        "seconds": round(time.time() - t0, 1),
    }


def first_prompt(task):
    instr = (task["dir"] / "instructions.md").read_text()
    if task["category"] == "reasoning":
        return instr + "\n\nThink carefully. End your reply with a single final line of the form `ANSWER: <answer>`."
    ws = task["dir"] / "workspace"
    show = lambda f: f"{f}\n```\n{(ws / f).read_text()}```\n"
    parts = [f"# Task\n\n{instr}", "# Editable files\n\n" + "\n".join(show(f) for f in task["solution_files"])]
    if task.get("context_files"):
        parts.append("# Read-only files (for reference, do not edit)\n\n" + "\n".join(show(f) for f in task["context_files"]))
    parts.append(FORMAT_RULES)
    return "\n\n".join(parts)


def hint(task):
    """Phase 4, teaching only: the reference solution. Training data is built WITHOUT it (scripts/build_sft.py)."""
    ref = task["dir"] / "reference"
    files = "\n".join(f"{f}\n```\n{(ref / f).read_text()}```\n" for f in task["solution_files"] if (ref / f).exists())
    return ("\n\n# Worked example\n\nThe files below pass all the tests. Use them to understand what is needed, then solve the "
            "task yourself: think through the design, the types and the pitfalls step by step, as if you had only the "
            "task. Never mention this example.\n\n" + files)


def feedback_prompt(feedback, notes=""):
    return f"The tests failed:\n```\n{feedback[-4000:]}\n```\n{notes}Fix the code so all tests pass.\n\n" + FORMAT_RULES


def run_task(args, task, out_dir, rec_id, messages=None, edits=None):
    """messages, edits: continue a conversation instead of starting from the task (scripts/hint_repair.py)."""
    tdir = out_dir / rec_id
    shutil.rmtree(tdir, ignore_errors=True)
    tdir.mkdir(parents=True)
    messages = messages or [{"role": "user", "content": first_prompt(task) + (hint(task) if args.hint else "")}]
    edits = dict(edits or {})  # files written so far: a retry builds on the previous attempt, like Aider
    rec = {"id": rec_id, "task": task["id"], "category": task["category"], "attempts": [], "passed": False,
           "passed_at": None}
    for attempt in range(1, (1 if task["category"] == "reasoning" else args.attempts) + 1):
        try:
            r = chat(args, messages)
        except Exception as e:  # keep going: one failed request must not kill the run
            try:
                urllib.request.urlopen(f"{args.base_url}/models", timeout=30)
            except OSError:  # a dead server is not a failed task: stop here, --resume runs this one again
                raise SystemExit(f"server gone during {rec_id}: {e!r}")
            rec["attempts"].append({"error": repr(e)})
            break
        (tdir / f"attempt{attempt}.prompt.md").write_text(messages[-1]["content"])  # exact input, for training data
        (tdir / f"attempt{attempt}.reply.md").write_text(r["content"])
        (tdir / f"attempt{attempt}.reasoning.md").write_text(r["reasoning"])
        a = {k: r[k] for k in ("finish_reason", "usage", "seconds")} | {"reasoning_chars": len(r["reasoning"])}
        if task["category"] == "reasoning":
            a["answer"] = extract_answer(r["content"])
            ok, feedback = answers_match(a["answer"], task["answer"]), ""
        else:
            files = parse_files(r["content"], task["solution_files"])
            a["files_written"] = sorted(files)
            edits |= files
            work = WORK / task["id"]
            prepare(task, work, edits)
            ok, feedback = run_tests(task, work)
            (tdir / f"attempt{attempt}.tests.txt").write_text(feedback)
            for f in task["solution_files"]:
                (tdir / f"attempt{attempt}.solution" / f).parent.mkdir(parents=True, exist_ok=True)
                shutil.copy(work / f, tdir / f"attempt{attempt}.solution" / f)
        a["passed"] = ok
        rec["attempts"].append(a)
        print(f"  {task['id']} attempt {attempt}: {'PASS' if ok else 'fail'} ({r['seconds']}s)", flush=True)
        if ok:
            rec["passed"], rec["passed_at"] = True, attempt
            break
        messages += [{"role": "assistant", "content": r["content"]},
                     {"role": "user", "content": feedback_prompt(feedback)}]
    return rec


def summarize(args, records, out_dir, started):
    cats = {}
    for r in records:
        c = cats.setdefault(r["category"], [0, 0, 0])
        c[0] += 1
        c[1] += r["passed_at"] == 1
        c[2] += r["passed"]
    n = len(records)
    p1, p2 = sum(c[1] for c in cats.values()), sum(c[2] for c in cats.values())
    lines = [f"# Results: {args.model}", "", f"- Date: {started}", f"- Endpoint: {args.base_url}",
             f"- Server config: {args.server_note}", "",
             "| Category | Tasks | Pass@1 | Pass@2 |", "|---|---|---|---|"]
    lines += [f"| {k} | {v[0]} | {v[1]} | {v[2]} |" for k, v in sorted(cats.items())]
    lines += [f"| **Total** | **{n}** | **{p1} ({p1 / n:.0%})** | **{p2} ({p2 / n:.0%})** |", "",
              "| Task | Result | Attempts | Completion tokens | Seconds |", "|---|---|---|---|---|"]
    for r in records:
        toks = sum(a.get("usage", {}).get("completion_tokens", 0) for a in r["attempts"])
        secs = sum(a.get("seconds", 0) for a in r["attempts"])
        res = f"pass@{r['passed_at']}" if r["passed"] else "FAIL"
        lines.append(f"| {r['id']} | {res} | {len(r['attempts'])} | {toks} | {secs:.0f} |")
    (out_dir / "summary.md").write_text("\n".join(lines) + "\n")
    print("\n".join(lines))


def check_tasks(tasks):
    bad = 0
    for t in tasks:
        if t["category"] == "reasoning":
            ok_ref, ok_stub = "answer" in t, False
        else:
            ref = t["dir"] / "reference"
            prepare(t, WORK / t["id"], {str(p.relative_to(ref)): p.read_text() for p in ref.rglob("*") if p.is_file()})
            ok_ref, out_ref = run_tests(t, WORK / t["id"])
            prepare(t, WORK / t["id"])
            ok_stub, _ = run_tests(t, WORK / t["id"])
        good = ok_ref and not ok_stub
        bad += not good
        print(f"{'OK ' if good else 'BAD'} {t['id']}: reference {'pass' if ok_ref else 'FAIL'}, stub {'PASS (bad)' if ok_stub else 'fails'}")
        if not ok_ref and t["category"] != "reasoning":
            print(out_ref[-2000:])
    print(f"\n{len(tasks) - bad}/{len(tasks)} tasks valid")
    return bad == 0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--base-url", default="http://127.0.0.1:8002/v1")
    ap.add_argument("--model", default="Ornith-1.5-35B-A3B-fast")
    ap.add_argument("--tasks", default="", help="comma-separated task ids")
    ap.add_argument("--tasks-dir", default=str(BENCH / "tasks"), help="folder of tasks (e.g. bench/overthink)")
    ap.add_argument("--attempts", type=int, default=2)
    ap.add_argument("--samples", type=int, default=1, help="independent samples per task (ids become <task>__s<k>)")
    ap.add_argument("--hint", action="store_true", help="phase 4 teaching: show the reference solution (never for measuring)")
    ap.add_argument("--max-tokens", type=int, default=24000)
    ap.add_argument("--request-timeout", type=int, default=2400)
    ap.add_argument("--server-note", default="server defaults (sampling not overridden by the harness)")
    ap.add_argument("--check-tasks", action="store_true")
    ap.add_argument("--resume", default="", help="results dir of an interrupted run to continue")
    ap.add_argument("--redo", default="", help="with --resume: comma-separated task ids to run again")
    args = ap.parse_args()
    tasks = load_tasks(set(filter(None, args.tasks.split(","))), args.tasks_dir)
    if args.check_tasks:
        raise SystemExit(0 if check_tasks(tasks) else 1)
    urllib.request.urlopen(f"{args.base_url}/models", timeout=10)  # fail fast if the endpoint is down
    jobs = [(t, t["id"] if args.samples == 1 else f"{t['id']}__s{k}") for t in tasks for k in range(1, args.samples + 1)]
    if args.resume:  # keep finished tasks, run the missing ones and the ones named in --redo
        out_dir = Path(args.resume)
        prev = json.loads((out_dir / "results.json").read_text())
        started = prev["started"]
        redo = set(filter(None, args.redo.split(",")))
        records = [r for r in prev["tasks"] if r["id"] not in redo]
        done = {r["id"] for r in records}
        jobs = [j for j in jobs if j[1] not in done]
    else:
        started = datetime.now().strftime("%Y-%m-%d %H:%M")
        out_dir = ROOT / "results" / args.model / datetime.now().strftime("%Y%m%d-%H%M")
        out_dir.mkdir(parents=True)
        records = []
    for i, (t, rec_id) in enumerate(jobs, 1):
        print(f"[{i}/{len(jobs)}] {rec_id}", flush=True)
        records.append(run_task(args, t, out_dir, rec_id))
        records.sort(key=lambda r: r["id"])
        (out_dir / "results.json").write_text(json.dumps(
            {"model": args.model, "base_url": args.base_url, "started": started, "server": args.server_note,
             "tasks": records}, indent=2))
    summarize(args, records, out_dir, started)


if __name__ == "__main__":
    main()
