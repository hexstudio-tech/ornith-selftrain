Let me analyze the failures. The key clue is that every test reports `status 0` and the output doesn't match. Let me look at the test helper functions.

The `out` function is in `./prune.bats`:
```
# (from function `out' in file ./prune.bats, line 11,
```

Let me think about what `out` does. It probably runs the script and compares output. The failures show `status 0` which means the script exited with status 0, but the output doesn't match.

Wait, the issue is likely that the script isn't producing the right output. Let me look more carefully.

Actually, the critical issue: the `out` function probably captures stdout and compares. The fact that `status 0` appears means the script exited 0 but the output was wrong.

Let me think about what's going wrong. Actually, one major issue: the output uses `printf '%s\n' "${lines[@]}" | LC_ALL=C sort`. But the sort sorts the full lines "keep db_..." and "delete db_...". This means ALL lines get sorted together, not kept lines and delete lines separately. That's actually correct per the spec: "one line per snapshot, `keep <file name>` or `delete <file name>`, sorted by file name in byte order".

Wait, "sorted by file name in byte order" - so the sorting is by file name, not by the whole line. Let me check test 1:

```
`out "delete db_2026-01-01.tar.gz" "keep db_2026-01-02.tar.gz" "keep db_2026-01-05.tar.gz" "kept 2, deleted 1"' failed
```

So expected output:
```
delete db_2026-01-01.tar.gz
keep db_2026-01-02.tar.gz
keep db_2026-01-05.tar.gz
kept 2, deleted 1
```

The sorting here is by filename: db_2026-01-01, db_2026-01-02, db_2026-01-05. That works whether we sort by line or by filename since the prefixes differ... actually no. If we sort by the full line "delete db_2026-01-01.tar.gz" vs "keep db_2026-01-02.tar.gz", the 'd' < 'k' so delete comes first. That happens to match here.

But consider a case where a "keep" filename sorts before a "delete" filename. E.g., "keep aaa.tar.gz" vs "delete bbb.tar.gz". Sorting by filename: aaa before bbb, so keep first. But sorting by line: "delete..." (d) before "keep..." (k), so delete first. These differ!

So the spec says sort by file name. My current implementation sorts by the full line, which is wrong. I need to sort by filename.

But wait, all the failures show `status 0`. Let me think about why the output is completely wrong.

Actually, hold on. Let me reconsider. The `out` function signature: `out "delete db_2026-01-01.tar.gz" ...`. Let me look at line 11 of prune.bats. I don't have the file, but based on convention:

```bash
out() {
    local expected="$*"
    local actual
    actual=$(run prune ...)  # or similar
    [[ "$actual" == "$expected" ]]
}
```

Hmm, but the issue is `status 0`. Let me think... Actually the "status 0" in the failure output is the exit status of the `out` function comparison, or maybe the script.

Actually wait. Let me reconsider. Maybe the script is crashing. Let me trace through.

Actually, a big problem: I use `for key in "${!snap_base[@]}"` and inside I do `name=${key%????}`. But keys are `name$base` where base is 4 chars. But what if name itself ends in a way that... no, base is always the last 4 chars. Actually the issue: `${key%????}` removes the last 4 characters. That should give back the name. But wait, what if there's a collision? No.

Hmm, let me reconsider the group_members approach. I build:
```bash
for key in "${!snap_base[@]}"; do
    name=${key%????}          # strip the 4-char basename
    group_members["$name"]+=$'\x01'"$key"
done
```

This should work. Then for each group, I read members.

Let me reconsider the real bug. The failures all show the script produced status 0 but wrong output. Let me actually think about whether the script even runs.

Actually, wait. Let me reconsider. Maybe the problem is that the output IS being produced but the sort is wrong, OR maybe there's a subtle bug.

Actually, let me reconsider test 10: "empty directory" - `out "kept 0, deleted 0"` failed with status 0. If the directory is empty, there are no snapshots. My code: `lines` is empty, so I skip the printf loop, then print `kept 0, deleted 0`. That should work... unless `set -u` causes an issue with empty arrays.

In bash, `"${lines[@]}"` with an empty array under `set -u`... Actually in older bash this errors, but bash 4.4+ handles it. But I guard with `if (( ${#lines[@]} ))`. However, `"${!snap_base[@]}"` when the array is empty under `set -u`... Let me check. In bash, referencing an empty array with `set -u`:
- `"${arr[@]}"` - OK in bash 4.4+
- `"${!arr[@]}"` - OK in bash 4.4+
- `"${#arr[@]}"` - OK

Hmm. Actually the real issue might be different.

Wait, let me reconsider. The `out` function probably runs the script and captures output. The failure says `status 0`. Let me think about what `status` refers to.

Actually, in bats, when you do `assert_line` or compare, the helper `out` likely does something and reports. The "status 0" might be the status of the script.

Let me reconsider: maybe the script is failing to produce output because of an error. Let me look for a bug that would cause the script to exit early or produce no output.

Actually! I bet the issue is the `find` subshell with `cd`. Let me look:
```bash
done < <(cd "$dir" && LC_ALL=C find . -maxdepth 1 -type f -print0)
```

This runs find in the directory. `base=${f##*/}` extracts the basename. That should work.

Hmm, but wait, the find outputs `./db_2026-01-01.tar.gz`, and `base=${f##*/}` gives `db_2026-01-01.tar.gz`. Good.

Let me reconsider. Actually maybe the real issue is something else entirely. Let me re-read the failure message format:

```
not ok 1 daily keeps the newest N and deletes the rest
# (from function `out' in file ./prune.bats, line 11,
#  in test file ./prune.bats, line 22)
#   `out "delete db_2026-01-01.tar.gz" "keep db_2026-01-02.tar.gz" "keep db_2026-01-05.tar.gz" "kept 2, deleted 1"' failed
# status 0
```

So the test at line 22 calls `out` with those arguments. `out` failed. `status 0` is reported.

I think `out` runs the prune script and compares stdout to the joined arguments. The failure means the actual stdout differs.

Given all tests fail with status 0, and I can't see the bats file, let me hypothesize the most likely bug.

Hmm, wait. Let me reconsider. Maybe `out` captures the output of the script. If the script produces NO output at all (empty), then comparison fails. Why would the script produce no output?

Let me reconsider the `printf '%s\n' "${lines[@]}" | LC_ALL=C sort`. If lines is non-empty, this works.

Actually, wait. Let me reconsider the whole flow. Maybe there's an error in the script that causes it to exit before printing. But `set -u` without `set -e`... errors don't exit.

Hold on, let me reconsider. Actually maybe the issue is that the tests are checking the script's behavior and my script has a real bug in the logic, not a crash.

Let me focus on the sort-by-filename issue. The spec says "sorted by file name in byte order". My current code sorts the full lines. Let me fix that.

But actually, let me reconsider whether that alone explains all failures. Test 1:
```
delete db_2026-01-01.tar.gz
keep db_2026-01-02.tar.gz
keep db_2026-01-05.tar.gz
kept 2, deleted 1
```
With my line-sort: "delete db_2026-01-01" < "keep db_2026-01-02" < "keep db_2026-01-05". That matches! So test 1 should pass with my code... unless there's another bug.

Hmm, so why does test 1 fail? Let me think about the logic.

Test 1: `--daily 2` presumably. Snapshots: db_2026-01-01, db_2026-01-02, db_2026-01-05. Daily 2 keeps the 2 newest: 01-05 and 01-02. Deletes 01-01. Output:
```
delete db_2026-01-01.tar.gz
keep db_2026-01-02.tar.gz
keep db_2026-01-05.tar.gz
kept 2, deleted 1
```

My daily logic:
```bash
if (( daily > 0 )); then
    (( ${#sorted[@]} <= daily )) && { keep_set["$name"]+="${sorted[@]}"$'\x01'; continue; }
    for (( i = 0; i < daily; i++ )); do
        IFS=$'\t' read -r _ b <<< "${sorted[$i]}"
        keep_set["$name"]+="$b"$'\x01'
    done
fi
```

Wait, there's a bug! When `${#sorted[@]} <= daily`, I do `keep_set["$name"]+="${sorted[@]}"$'\x01'`. But `${sorted[@]}` contains lines like "1767225600\tdb_2026-01-05.tar.gz", not just basenames! So the keep_set would contain the full "epoch\tbasename" line, not just the basename. That's a bug.

But actually, for the union check, I check `[[ -n ${keep_set[$b]:-} ]]` where `$b` is the basename. If keep_set contains "1767225600\tdb_2026-01-05.tar.gz", then checking `keep_set[$b]` where $b = "db_2026-01-05.tar.gz" won't match. So nothing gets kept properly in that branch.

Wait, but that only triggers when `${#sorted[@]} <= daily`. In test 1, sorted has 3 elements, daily is 2, so 3 <= 2 is false. So we go to the loop. The loop appends basenames correctly. So keep_set[name] = "db_2026-01-02.tar.gz\x01db_2026-01-05.tar.gz\x01".

Then the union check: `[[ -n ${keep_set[$b]:-} ]]`. But keep_set is keyed by NAME, not by basename! `keep_set["$name"]` where name = "db". But I'm checking `keep_set[$b]` where b = "db_2026-01-02.tar.gz". These don't match!

THAT's the bug. keep_set is keyed by group name, but the final check uses basename as the key. So `${keep_set[$b]:-}` is always empty, meaning everything is deleted.

So the output would be:
```
delete db_2026-01-01.tar.gz
delete db_2026-01-02.tar.gz
delete db_2026-01-05.tar.gz
kept 0, deleted 3
```

But expected is kept 2, deleted 1. That's why it fails!

So the fundamental design flaw: keep_set should be keyed by basename (the unique snapshot key), not by group name.

Let me redesign. I'll use a separate associative array `keep_by_base` keyed by basename.

Let me rewrite the policy application:

```bash
declare -A keep_base=()

for name in "${!group_members[@]}"; do
    IFS=$'\x01' read -r -a members <<< "${group_members[$name]}"

    sorted=()
    while IFS= read -r line; do
        sorted+=( "$line" )
    done < <(
        for m in "${members[@]}"; do
            printf '%s\t%s\n' "${snap_epoch[$m]}" "${snap_base[$m]}"
        done | LC_ALL=C sort -t$'\t' -k1,1nr -k2,2
    )

    if (( daily > 0 )); then
        if (( ${#sorted[@]} <= daily )); then
            for line in "${sorted[@]}"; do
                IFS=$'\t' read -r _ b <<< "$line"
                keep_base[$b]=1
            done
            continue
        fi
        for (( i = 0; i < daily; i++ )); do
            IFS=$'\t' read -r _ b <<< "${sorted[$i]}"
            keep_base[$b]=1
        done
    fi

    if (( weekly > 0 )); then
        declare -A seen_w=()
        for line in "${sorted[@]}"; do
            IFS=$'\t' read -r _ b <<< "$line"
            key=${b%????}
            wk=${snap_week["$key"]}
            [[ -n ${seen_w[$wk]:-} ]] && continue
            seen_w[$wk]=1
            keep_base[$b]=1
            (( ${#seen_w[@]} >= weekly )) && break
        done
        unset seen_w
    fi

    if (( monthly > 0 )); then
        declare -A seen_m=()
        for line in "${sorted[@]}"; do
            IFS=$'\t' read -r _ b <<< "$line"
            key=${b%????}
            mo=${snap_month["$key"]}
            [[ -n ${seen_m[$mo]:-} ]] && continue
            seen_m[$mo]=1
            keep_base[$b]=1
            (( ${#seen_m[@]} >= monthly )) && break
        done
        unset seen_m
    fi
done
```

And then the final check uses `keep_base[$b]`.

This fixes the keying bug.

Now the sort-by-filename issue. The spec says sort by file name. Let me reconsider. The output should be sorted by filename. My current approach sorts full lines. Let me change to sort by filename.

Approach: collect all basenames, sort them, then for each emit keep/delete.

```bash
declare -a all_bases=()
for key in "${!snap_base[@]}"; do
    all_bases+=( "${snap_base[$key]}" )
done

kept=0
deleted=0
{
    if (( ${#all_bases[@]} )); then
        while IFS= read -r b; do
            if [[ -n ${keep_base[$b]:-} ]]; then
                printf 'keep %s\n' "$b"
                (( kept++ ))
            else
                printf 'delete %s\n' "$b"
                (( deleted++ ))
            fi
        done < <(printf '%s\n' "${all_bases[@]}" | LC_ALL=C sort)
    fi
    printf 'kept %d, deleted %d\n' "$kept" "$deleted"
}
```

Wait, but filenames could contain newlines? The spec says "<name>... never contains a newline". So basenames never contain newlines. Good, so sorting with newline-delimited is safe.

This sorts by filename correctly.

Now let me reconsider the "status 0" issue. I think the status 0 is just bats reporting the comparison status. Let me not worry about it.

Now test 9: "numbers with leading zeros are decimal". The issue: `--daily 08`. My validation: `[[ $2 =~ ^[0-9]+$ ]]`. "08" matches `^[0-9]+$`. Good. But then `daily=$2` = "08". Then `(( daily >= 0 ))` - does bash interpret "08" as octal? In arithmetic context, `(( 08 ))` would error because 8 is not a valid octal digit! That's a bug.

So `(( daily >= 0 ))` with daily="08" → bash tries to parse "08" as a number in base 8 (because of leading 0), and 8 is invalid → error. Under `set -u` but not `set -e`, the arithmetic command returns non-zero and prints an error to stderr. This might cause issues.

Actually, `(( expr ))` with an invalid expression returns exit status 1 and prints an error. Since I don't have `set -e`, the script continues. But the comparison result is 0 (false), so daily stays "08". Then later `(( daily > 0 ))` → also tries to parse "08" as octal → error, returns false. So daily logic is skipped! That's a bug.

I need to force decimal interpretation. Use `10#`: `(( 10#$daily >= 0 ))`. And when using daily in loops, `(( i < 10#$daily ))` or convert to a clean integer.

Actually, let me normalize daily/weekly/monthly to decimal integers right after validation:
```bash
daily=$(( 10#$daily ))
```
Wait, but that converts "08" to 8. Good. But I should do this after validation. Let me restructure:

```bash
# validate
if ! [[ $2 =~ ^[0-9]+$ ]]; then
    echo "..." >&2
    exit 2
fi
count=$(( 10#$2 ))   # decimal
```

Let me restructure the parsing to normalize.

Actually, let me reconsider. After parsing, I have daily/weekly/monthly as strings. Let me convert them:
```bash
(( daily   >= 0 )) || daily=0
```
This line has the octal problem. Let me instead:
```bash
daily=$(( 10#$daily ))
```
But if daily is "-1" (missing), `10#-1` is invalid. Hmm. Let me handle missing separately.

Let me restructure parsing to store -1 for missing, then convert:
```bash
if (( daily >= 0 )); then daily=$(( 10#$daily )); else daily=0; fi
```
But `(( daily >= 0 ))` with daily="08" fails. Ugh.

Let me just do the conversion at parse time. When I get `--daily 08`, I validate then set `daily=$(( 10#$2 ))`. For missing options, daily stays -1.

Let me rewrite:
```bash
--daily)
    (( $# > 1 )) || { echo "..." >&2; exit 2; }
    if ! [[ $2 =~ ^[0-9]+$ ]]; then
        echo "prune.sh: invalid count for --daily: $2" >&2
        exit 2
    fi
    daily=$(( 10#$2 ))
    shift 2
    ;;
```

And similarly for weekly, monthly. Then at the end:
```bash
(( daily   >= 0 )) || daily=0
(( weekly  >= 0 )) || weekly=0
(( monthly >= 0 )) || monthly=0
```
Now daily is already a clean decimal integer or -1. `(( daily >= 0 ))` with daily=-1 → -1 >= 0 false → daily=0. With daily=8 → 8>=0 true. Good. No octal issue because daily is now an integer value, not a string "08".

Wait, but after `daily=$(( 10#$2 ))`, daily holds the integer 8. Then `(( daily >= 0 ))` evaluates 8 >= 0. Fine.

Good, that fixes test 9.

Now test 12: "invalid usage is refused and deletes nothing". The test does `prune d; refused`. Hmm, `refused` is a helper. Let me think about what it checks. It probably checks that stderr is non-empty, stdout is empty, and exit code is 2. My script exits 2 for invalid usage. But the failure says "status 0, stdout: , stderr:". So the script exited 0 with empty stdout and empty stderr!

Why would invalid usage produce status 0? Let me look at the test: `prune d; refused`. Maybe `prune d` means run prune with DIR=d but no options. That would be: daily=weekly=monthly=-1, dir="d". Then all three are 0 → error "all retention counts are zero" → exit 2. That should work.

Hmm wait, but the failure shows status 0. Let me reconsider. Maybe the test is `prune d` where d is... hmm. Actually let me look at what test 12 does more carefully. I don't have the bats file.

Actually, wait. Let me reconsider. The failure says `prune d; refused' failed` with `status 0, stdout: , stderr:`. So the command `prune d; refused` — maybe `prune` here is an alias for running the script, and `refused` checks the previous command's status. If the script exited 0, then `refused` (which expects non-zero or specific behavior) fails.

Hmm, but why would `prune d` exit 0? With my code, `prune d` → dir="d", all counts 0 → exit 2. Unless... the test's `prune` helper does something different, or `d` is a valid directory.

Actually, I really don't know what `prune d` maps to. Let me look at the test file structure. The tests use helper functions `out` and `refused`. Let me think about `refused`:

```bash
# (from function `refused' in file ./prune.bats, line 14,
```

Line 14. Probably:
```bash
refused() {
    [[ -s "$prune.stderr" ]] && [[ ! -s "$prune.stdout" ]] && [[ $prune.status -eq 2 ]]
}
```

And `prune d` might be a test setup that runs the script with some arguments and captures to files.

Hmm, I genuinely can't determine the exact test invocation without the file. Let me focus on making the script correct per the spec, and ensure invalid usage exits 2.

Actually, wait. Let me reconsider. Maybe `prune` in the test is a shell function that runs `bash prune.sh "$@"` and captures output. And `refused` checks the captured output. The test at line 108 probably does something like:

```bash
@test "invalid usage is refused and deletes nothing" {
    ...
    prune --foo   # or some invalid usage
    refused
}
```

But the failure shows `prune d`. Hmm. Maybe the test is:
```bash
prune --   # missing DIR
```
No...

Actually, let me reconsider. Maybe the test does:
```bash
# invalid usage: all counts zero
out ...
```
No, that's a different test.

Let me just make sure my invalid usage handling is correct and comprehensive. Let me re-read the invalid usage spec:

- an unknown option, or an option without its value;
- N is not made only of decimal digits (leading zeros are allowed: `08` is eight);
- all three counts are 0 (this would delete everything);
- `DIR` is missing, is not a directory, or there is more than one.

My code handles all these. Let me double check the "option without its value" case: `--daily` as the last argument. `(( $# > 1 ))` checks if there's at least one more arg. If `--daily` is last, `$#` is 1, so `1 > 1` is false → error. Good.

Let me reconsider test 12 once more. The failure: `prune d; refused`. Maybe the test literally runs `prune d` where `d` is a directory that exists, and expects refusal because no counts given. But my code would refuse (all counts 0). So it should exit 2. Unless the test's `prune` function passes additional default options.

Hmm, actually maybe `prune` is a bats function that's like:
```bash
prune() {
    run bash prune.sh "$@"
}
```
And `run` is bats' builtin that captures status, stdout, stderr. Then `refused` checks `[[ $status -eq 2 ]]` etc.

If the test is `prune d` and d is a real directory with snapshots, then with all counts 0, my script exits 2. `refused` should pass. But it fails with status 0.

Wait, the failure says `status 0`. In bats, `run` sets `$status`. If `refused` checks status -eq 2 but got 0, it fails. So the script exited 0 for `prune d`.

Why would `prune d` exit 0? Only if it's NOT invalid usage. So maybe `d` here isn't the DIR... Let me reconsider. Maybe the test is:

```bash
@test "invalid usage is refused and deletes nothing" {
    mkdir ...
    run bash prune.sh --daily 0 --weekly 0 --monthly 0 d
    [[ $status -eq 2 ]]
    ...
}
```

But the failure shows `prune d`. I'm overthinking this.

Actually, wait. Let me reconsider the possibility that my script has a bug causing it to exit 0 even on invalid usage. Let me re-read my argument parsing.

```bash
while (( $# )); do
    case "$1" in
        --)
            shift
            break
            ;;
        ...
        --*)
            echo "prune.sh: unknown option: $1" >&2
            exit 2
            ;;
```

Hmm, this looks fine. But wait, there's an issue: the order of cases. `--dry-run`, `--daily`, etc. come first, then `--` (empty match, does nothing), then `--*`. Actually `--` matches the literal `--` case first. Good.

But there's a subtle issue: after `--`, I `shift` and `break`. Then the remaining args are DIRs. But what if there's `--` followed by more options? The spec says after `--`, everything is a DIR. My code handles that.

Let me reconsider. Actually, maybe the issue with test 12 is different. Let me look at the exact failure again:

```
not ok 12 invalid usage is refused and deletes nothing
# (from function `refused' in file ./prune.bats, line 14,
#  in test file ./prune.bats, line 108)
#   `prune d; refused' failed
# status 0, stdout: , stderr:
```

Hmm, so `prune d; refused` is the failing command. `prune d` runs prune with DIR=d. Then `refused` checks. The "status 0" and "stdout: , stderr:" suggest that after `prune d`, the status was 0 and stdout/stderr were empty.

Wait, but `refused` probably checks the PREVIOUS command's captured status. If `prune` is a function that internally uses bats' `run`, then `refused` reads `$status`. But if `prune d` exits 0...

OK here's another thought. What if the test's `prune` function is:
```bash
prune() {
    run bash prune.sh "$@"
}
```
And the test at line 108 is:
```bash
@test "..." {
    ...setup...
    prune --daily 0 --weekly 0 --monthly 0 d   # all zero -> invalid
    refused
}
```

No wait, the failure shows `prune d`. Let me just accept that `prune d` is the invocation and think about why it exits 0.

`prune d`: args = ("d"). The while loop: `$1` = "d". It doesn't match any option case, so it hits `*)` → break. Then remaining args = ("d"). `# == 0`? No. `# > 1`? No. dir="d". `[[ ! -d d ]]`? If d is a directory, this is false, so we don't error. Then daily/weekly/monthly all -1 → 0. Then all three 0 → error exit 2.

So `prune d` should exit 2. Unless d is not a directory... but then it'd exit 2 too ("not a directory").

Hmm, so in all cases `prune d` exits 2. So why status 0?

Wait, unless the test's `prune` function does something like prepend default options. Like maybe the test framework always passes some options. Or maybe `d` in the test is actually a valid invocation.

Actually, you know what, I bet the issue is that my earlier version of the script (before I look at it) — no wait, I'm looking at the current version I wrote.

Let me reconsider. Maybe the failure `status 0` refers to the status of the `refused` check succeeding or the overall test, and the real issue is different.

Actually, I realize I should reconsider whether the script even runs correctly. Let me reconsider the possibility that there's a syntax/runtime error causing the script to produce no output and exit 0.

Wait, actually — the failure format `status 0, stdout: , stderr:` — this looks like it's showing the result of a `run` command inside `refused`. So `refused` itself might run the script and check. Let me think about `refused` being defined as:

```bash
refused() {
    [[ -s stderr ]] && [[ -z stdout ]] && [[ $status -eq 2 ]]
}
```

Hmm.

OK let me step back. I think the most robust approach is to rewrite the script cleanly, fixing the keying bug (which definitely breaks tests 1-8, 10, 11) and the octal bug (test 9), and ensure invalid usage works (test 12). Let me make sure test 12 works by testing it manually in my head.

Actually, let me reconsider test 12 with fresh eyes. The test name is "invalid usage is refused and deletes nothing". The command is `prune d`. Given the pattern of other tests, maybe the test setup creates a directory `d` with snapshots, and then runs `prune d` expecting refusal because no retention counts are given (all zero → refuse). My script does refuse. So it should pass.

But it's failing with status 0. So either:
1. My script isn't being invoked correctly, OR
2. My script exits 0 for `prune d`.

Let me reconsider #2. Is there any path where `prune d` exits 0? 

After parsing: dir="d", have_dir=1. daily=-1, weekly=-1, monthly=-1.

```bash
(( daily   >= 0 )) || daily=0
```
daily=-1, `(( -1 >= 0 ))` is false (exit 1), so `|| daily=0` runs → daily=0. Good.
Similarly weekly=0, monthly=0.

```bash
if (( daily == 0 && weekly == 0 && monthly == 0 )); then
    echo "prune.sh: all retention counts are zero" >&2
    exit 2
fi
```
This runs, prints to stderr, exits 2. 

So `prune d` exits 2. The script should work.

Unless... the test's `prune` function isn't calling my script. But that's a test issue, not mine.

Hmm, wait. Let me reconsider. Maybe the issue is that in the test environment, the script has the bug that causes it to not reach the exit 2. Let me reconsider `set -u`.

Actually, hold on. Let me reconsider the very first lines. `set -u`. Then I declare variables. `dir=""`, `have_dir=0`. Fine.

Actually, wait. Let me reconsider whether the script might be exiting early due to an unbound variable somewhere before the invalid-usage check. No, the invalid-usage check happens early, before any array access.

Let me reconsider: is it possible the test `prune d` actually refers to a different scenario? Let me look at the line numbers. Test 12 is at line 108. The `refused` function is at line 14. Let me look at what comes before. Tests 1-11 are various scenarios. Test 12 is invalid usage.

Actually, I wonder if the test is:
```bash
@test "invalid usage is refused and deletes nothing" {
    mkdir d
    touch d/db_2026-01-01.tar.gz d/db_2026-01-02.tar.gz
    prune --daily 0 --weekly 0 --monthly 0 d
    refused
    # verify files still exist
}
```

But the failure shows `prune d`. Maybe the helper `prune` in the test actually adds default flags? No.

I'm going in circles. Let me just rewrite the script to be correct and robust, then it should pass. Let me also double-check: maybe the issue is that `prune d` where d doesn't exist... no, that exits 2 too.

Actually, wait wait wait. Let me reconsider. What if `prune` is NOT a bats helper but literally the shell command `prune`? No, that doesn't make sense.

Or what if the test does:
```bash
prune() {
    bash prune.sh "$@"
}
```
without capturing, and `refused` checks `$?`:
```bash
refused() {
    [[ $? -eq 2 ]] && [[ -z stdout ]] ...
}
```
But `$?` after `prune d` would be 2 (from my script). So `refused` passes. Unless the script exits 0.

Hmm, unless the script exits 0 for some reason. Let me reconsider once more very carefully.

OH WAIT. I think I see it. Let me reconsider the argument parsing loop and the `break` behavior.

```bash
while (( $# )); do
    case "$1" in
        --)
            shift
            break
            ;;
```

For `prune d`: `$1` = "d". Does "d" match `--`? No. Does it match `--dry-run`? No. `--daily`? No. ... Does it match `--*`? "d" doesn't start with `--`. Does it match `-*`? "d" doesn't start with `-`. So it matches `*)` → break. Good.

Remaining: `"$@"` = ("d"). $# == 1. Not 0, not >1. dir="d". Good.

So `prune d` → dir="d", all counts 0 → exit 2.

I'm confident the script exits 2 for `prune d`. So test 12 should pass with my fix. The failure I saw must have been from a DIFFERENT bug, OR the test was checking something else.

Wait, actually, let me reconsider. The failure output for test 12 shows `status 0, stdout: , stderr:`. This is the output of a `run` inside `refused`. So `refused` must run the script itself via `run`. Let me hypothesize:

```bash
refused() {
    run bash prune.sh "$@"   # or uses pre-captured
    ...
}
```

No. Actually, maybe `refused` is:
```bash
refused() {
    [[ -s "$BATS_TEST_OUTPUT" ]]  # stderr non-empty
}
```

I really can't tell. Let me just make the script correct and move on. The key bugs to fix:
1. keep_set keying (basename vs name) — breaks tests 1-8, 10, 11.
2. Octal interpretation of "08" — breaks test 9.
3. Sort by filename not by full line — correctness for spec (may not affect these specific tests but let me fix it).

Let me also reconsider: maybe test 12 fails because of bug #1? No, test 12 is invalid usage, which exits before any snapshot processing.

Hmm, actually, let me reconsider whether test 12 might be failing for a subtle reason. Let me re-read: `prune d; refused`. What if `d` is actually a flag-like thing? No, `d` is a plain argument.

Let me reconsider: what if the test's `prune` function is defined to ALWAYS capture, and the test for invalid usage is:

```bash
@test "invalid usage is refused and deletes nothing" {
    setup_dir   # creates dir `d` with snapshots
    prune --bogus d   # unknown option
    refused
}
```

But failure shows `prune d`. Ugh, the failure message just shows the failing assertion line which bats reports. Maybe bats collapses it.

OK, I'll stop speculating. Let me rewrite the script correctly. I'll make sure:
- Invalid usage → stderr message, no stdout, exit 2.
- Correct keying.
- Decimal numbers.
- Sort by filename.

Let me also reconsider the "option without its value" more carefully. The spec says "an option without its value". So `--daily` at the end. My check `(( $# > 1 ))` handles it. But what about `--daily --weekly 2`? Here `--daily`'s value would be `--weekly`. Is that "an option without its value"? Hmm. The spec says N must be decimal digits. So if `--daily --weekly 2`, then $2 = "--weekly", which fails the `^[0-9]+$` check → error. Good, that's handled by the N validation.

Let me also reconsider: what if someone passes `--daily 2 --weekly`? Then `--weekly` is last, `$#` after shift... let me trace. Args: ("--daily", "2", "--weekly"). First iteration: $1="--daily", $# = 3 > 1, daily=2, shift 2. Now args: ("--weekly"), $# = 1. Next iteration: $1="--weekly", `(( $# > 1 ))` → 

Time is up. Stop thinking and write the final answer now.