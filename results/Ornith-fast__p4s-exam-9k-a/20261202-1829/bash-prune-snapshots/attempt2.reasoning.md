Looking at the test failures, the key observation is that in almost all cases, the script outputs `delete` for everything and `kept 0`. This means the `keep` associative array is empty at output time.

Let me look at the failures:

Test 1: daily keeps the newest N. Got `delete` for all, `kept 0, deleted 3`. Expected `keep` for the 2 newest.

So the `keep` array isn't being populated. Why?

The issue is likely the subshell. Let me look at the policy loop:

```bash
for name in "${!members[@]}"; do
    mapfile -t members_arr <<< "${members[$name]}"
    ...
    mapfile -t sorted < <(printf '%s\n' "${members_arr[@]}" | LC_ALL=C sort)
    ...
done
```

Wait, this loop runs in the main shell, not a subshell. So `keep` should persist.

Hmm, but the output shows everything deleted. Let me think about what could be wrong.

Actually wait — let me reconsider. The `keep` associative array is declared in the main shell. The loop iterates over `members`. But maybe `members` is empty?

Let me look at the discovery:

```bash
while IFS= read -r -d '' path; do
    base="${path##*/}"
    if [[ "$base" =~ ^(.+)_([0-9]{4})-([0-9]{2})-([0-9]{2})\.tar\.gz$ ]]; then
        ...
    fi
done < <(find "$dir" -maxdepth 1 -type f -print0)
```

This uses process substitution `< <(...)`, so the while loop runs in the main shell. Good.

But wait — the output shows `delete db_2026-01-01.tar.gz` etc. So the snapshots ARE being discovered (they're being printed as delete). So `snap_date` is populated. But `keep` is empty.

So the policy loop isn't adding to `keep`. Let me look more carefully.

```bash
for name in "${!members[@]}"; do
    mapfile -t members_arr <<< "${members[$name]}"
    n="${#members_arr[@]}"

    mapfile -t sorted < <(printf '%s\n' "${members_arr[@]}" | LC_ALL=C sort)

    if (( daily > 0 )); then
        for (( i = n - 1; i >= 0 && i >= n - daily; i-- )); do
            keep["${sorted[$i]}"]=1
        done
    fi
    ...
done
```

Hmm, this looks fine. Unless... `keep` is being reset or there's a scoping issue.

Wait. Let me reconsider. Actually, maybe the problem is the `mapfile -t members_arr <<< "${members[$name]}"`. 

Actually, let me reconsider the whole thing. The output shows all files being deleted. And `kept 0`. So `keep` is definitely empty at the end.

Let me think about whether the loop body even executes. If `members` is non-empty (which it must be, since files are discovered), the loop should execute.

Hmm, wait. Let me reconsider. Is it possible that `keep` is being declared inside a subshell somewhere? No...

Actually, wait. Let me re-read. The output shows the files being listed as `delete`. That output loop is:

```bash
for p in "${all_sorted[@]}"; do
    base="${p##*/}"
    if [[ -n "${keep[$base]+set}" ]]; then
        printf 'keep %s\n' "$base"
        (( kept++ ))
    else
        printf 'delete %s\n' "$base"
        (( deleted++ ))
    fi
done
```

So `keep` is empty. The base is extracted correctly (files are printed with correct names). So `keep[$base]` is never set.

So the policy loop isn't setting `keep`. Let me think why.

OH. I bet the issue is the `daily` variable. Let me check the argument parsing. Actually wait, the tests do pass `--daily 2` presumably. Let me check.

Actually, let me reconsider. Maybe the issue is that `keep` is declared but the loop that populates it runs in a subshell.

Wait, actually, let me reconsider the `for name in "${!members[@]}"` loop. This is NOT in a subshell. It's a plain loop. So `keep` changes persist.

Hmm, unless... Let me reconsider. Actually, maybe the problem is something about how I'm reading the members.

Actually, wait. Let me reconsider — maybe `mapfile -t sorted < <(...)` and the `keep` assignment inside the for loop over `i`. Let me trace test 7:

Test 7: `--daily 1` (probably), files `db_2026-01-01.tar.gz` and `db_2026-01-02.tar.gz`. Expected: keep newest (01-02), delete 01-01. Got: delete both, kept 0.

So with `--daily 1`, `n=2`, `daily=1`. The loop:
```bash
for (( i = n - 1; i >= 0 && i >= n - daily; i-- )); do
    keep["${sorted[$i]}"]=1
done
```
`i` starts at 1. Condition: `i >= 0 && i >= 1`. So `i=1` passes. `keep[sorted[1]] = 1`. `sorted[1]` is the newest (01-02). Then `i=0`, condition `0 >= 1` false, stop.

So `keep` should have the 01-02 path. But it's empty!

So something is fundamentally wrong. The `keep` array is empty.

Let me think... Is it possible that `set -u` causes an issue? No, we don't reference unset vars in a way that fails.

Wait, could the issue be that `mapfile` inside the loop, combined with process substitution, spawns a subshell that... no, the `keep` assignment is in the main loop body.

Hmm, let me reconsider. Actually, wait. Let me re-read the script more carefully.

OH WAIT. I think I see it. Let me re-read:

```bash
while IFS= read -r -d '' path; do
    ...
done < <(find "$dir" -maxdepth 1 -type f -print0)
```

This populates `members`, `snap_date`, `snap_name`.

Then:

```bash
declare -A keep

for name in "${!members[@]}"; do
    ...
    keep["${sorted[$i]}"]=1
    ...
done
```

Hmm. This should work.

Unless... the `declare -A keep` is being re-declared or the loop is in a subshell.

Actually, wait. Let me reconsider. Is it possible that the whole thing is running in a subshell because of how bats invokes it? No, bats runs `bash prune.sh ...` as a subprocess and captures output.

Let me reconsider the possibility that `members` is empty but `snap_date` is populated. No, they're populated together.

Actually, wait. The output lists the files as delete. So `all_sorted` is populated from `!snap_date`. So `snap_date` is non-empty. And `members` should be non-empty too since they're populated in the same loop.

So the `for name in "${!members[@]}"` loop should execute.

Hmm, let me think about `mapfile -t members_arr <<< "${members[$name]}"`. This uses here-string. If `members[$name]` contains paths with newlines... but names never contain newlines, and paths are one per line. So `members_arr` should have the right count.

Wait, actually — could there be an issue where `mapfile` reads from the here-string but the paths contain something weird? No.

Let me reconsider. Actually, maybe the issue is more subtle. Let me look at test 11:

Test 11: DIR after `--` may start with a dash. Got `kept 0, deleted 0`. Expected keep newest.

So with `--daily ... -- -dir` or similar, `kept 0, deleted 0` means NO snapshots were found at all. So the directory wasn't scanned. This is a separate issue — the `--` handling or directory handling.

Wait, test 11: `out "delete db_2026-01-01.tar.gz" "keep db_2026-01-02.tar.gz" "kept 1, deleted 1"`. Got `kept 0, deleted 0`. So the directory after `--` starting with a dash wasn't found. Hmm.

Actually, maybe the test passes `--daily 1 -- -dir` and my code... let me check. `after_dashdash=1` when `--` seen. Then `dirs+=("$arg")`. So `dirs=(-dir)`. Then `dir=-dir`. `[[ -d "$dir" ]]`. That should work.

But wait, maybe the test uses a different invocation. Let me not worry about test 11 specifics yet; the bigger issue is tests 1-10 where files are found but nothing kept.

Let me reconsider. Actually, maybe the real issue is that ALL of these are because the script is exiting early or the `keep` array is somehow not persisting.

Hmm, wait. Let me reconsider `(( kept++ ))`. With `set -u`... no. Actually `(( kept++ ))` when kept becomes... post-increment returns old value. When kept=0, `(( kept++ ))` returns 0 which is "false" exit status, but that's fine without set -e.

But actually — wait. Is `set -e` somehow active? No, I have `set -u` only.

Hmm, let me reconsider. Actually, let me reconsider whether the loop body runs at all.

Actually, you know what, let me reconsider the possibility that `mapfile` or the process substitution is the issue.

Wait, actually — I wonder if the issue is that the `find` produces paths, but the `read` loop... let me reconsider. `find "$dir" -maxdepth 1 -type f -print0`. If `dir` has a trailing slash or something. But the tests probably use a clean dir.

Actually, let me step back and think about what's common to ALL failures: `keep` is empty. The most likely cause is that the policy loop doesn't populate `keep`, OR `keep` is populated but with different keys than what's looked up.

The lookup is:
```bash
if [[ -n "${keep[$base]+set}" ]]; then
```
where `base="${p##*/}"`.

The population is:
```bash
keep["${sorted[$i]}"]=1
```
where `sorted` contains full paths.

So `keep` keys are FULL PATHS, but the lookup uses BASENAMES. That's the bug!

Wait, but then `keep[$base]` would never match a full-path key. So everything is deleted. That matches the symptom!

But wait, in the output loop, `p` is a full path (from `all_sorted` which comes from `!snap_date` keys, which are full paths). Then `base="${p##*/}"`. And `keep` is keyed by full path. So the lookup should be `keep[$p]` not `keep[$base]`!

Let me re-read my output loop:

```bash
mapfile -t all_sorted < <(
    for p in "${!snap_date[@]}"; do
        printf '%s\n' "$p"
    done | LC_ALL=C sort | sed 's#.*/##'
)

for p in "${all_sorted[@]}"; do
    base="${p##*/}"
    if [[ -n "${keep[$base]+set}" ]]; then
```

So `all_sorted` contains BASENAMES (after `sed 's#.*/##'`). Then `base="${p##*/}"` — but `p` is already a basename, so `base` is the same basename. And `keep` is keyed by FULL PATH. So `keep[$base]` doesn't match. BUG CONFIRMED.

The fix: either
- Keep `keep` keyed by basename (strip in population), OR
- Look up `keep[$p]` where `p` is full path.

The cleanest fix: make `keep` keyed by basename throughout. But basenames could theoretically collide? No — two files in the same dir can't have the same basename. And the policy loop iterates per name group, but `sorted` contains full paths. Since all files are in the same `dir`, basename = full path minus `dir/`. So I can strip the prefix.

Actually, the safest is to key `keep` by full path and look up by full path. Let me fix the output loop to not strip the path, and look up `keep[$p]`.

Wait, but `all_sorted` is stripped to basenames. Let me just not strip, and iterate full paths, looking up `keep[$p]`, and print basename.

Let me rewrite:

```bash
mapfile -t all_paths < <(
    for p in "${!snap_date[@]}"; do
        printf '%s\n' "$p"
    done | LC_ALL=C sort
)

for p in "${all_paths[@]}"; do
    base="${p##*/}"
    if [[ -n "${keep[$p]+set}" ]]; then
        printf 'keep %s\n' "$base"
        (( kept++ ))
    else
        printf 'delete %s\n' "$base"
        (( deleted++ ))
    fi
done
```

This keeps `keep` keyed by full path (matching population), and looks up by full path.

Now for test 11 (DIR after `--` starting with dash): `kept 0, deleted 0`. Let me look at that. With `--daily 1` and DIR after `--` starting with `-`. My `--` handling: after `--`, everything is a dir. So `dir` = that name. `find "$dir" ...`. Should work.

But wait — the test got `kept 0, deleted 0`. That means no snapshots found. Hmm. Maybe the test passes the dir name and my dir handling is fine, but... Actually maybe test 11's issue is different. Let me look: "DIR after -- may start with a dash". The test probably does something like `prune.sh --daily 1 -- -weirddir`. 

Actually, maybe the issue is that with the bug fix, test 11 will work. But let me double check the `--` logic. Actually, I bet test 11 currently fails because... hmm, `kept 0, deleted 0` means the directory scan found nothing. 

Wait, maybe the dir after `--` is created and has files, but my code isn't finding them. Let me think about `find "$dir"`. If `dir` starts with `-`, `find "-weirddir"` — find would interpret `-weirddir` as options! Because find sees `-w` etc. as options. That's the bug!

`find "$dir"` where `$dir="-weirddir"` → find tries to parse `-weirddir` as options. That fails or does nothing.

Fix: `find "$dir" -maxdepth 1 -type f -print0` → should be `find -- "$dir" -maxdepth 1 ...` or `find . -path "$dir/..."`. Actually `find -- "$dir"` — does find support `--`? GNU find does support `--` to end options. Let me use `find -- "$dir" -maxdepth 1 -type f -print0`.

Actually, let me verify GNU find supports `--`. Yes, GNU findutils supports `--`.

Hmm, but actually there might be other places. Let me also check `rm -f -- "$dir/$base"` — that has `--`. Good.

And `date -u -d "${snap_date[$p]}"` — the date string is well-formed, fine.

So the two bugs are:
1. `keep` lookup by basename instead of full path.
2. `find "$dir"` fails when `dir` starts with `-`.

Let me fix both.

Actually, for bug 2, let me use `find -- "$dir" ...`. But wait, does `-maxdepth` come after `--`? Yes: `find -- "$dir" -maxdepth 1 -type f -print0`. The `--` ends options, then `"$dir"` is the starting path, then `-maxdepth` etc. are options. Good.

Hmm, but actually there's a subtlety: `-maxdepth` must appear before other tests in some find implementations, but GNU find is lenient. It's fine.

Let me also reconsider: is there any other issue? Let me re-examine the daily loop once more:

```bash
if (( daily > 0 )); then
    for (( i = n - 1; i >= 0 && i >= n - daily; i-- )); do
        keep["${sorted[$i]}"]=1
    done
fi
```

For test 1: n=3, daily=2. i starts at 2. Condition `i >= 0 && i >= 1`. i=2: keep sorted[2]. i=1: keep sorted[1]. i=0: `0 >= 1` false, stop. So keeps sorted[1], sorted[2] = the 2 newest. Correct.

Now, the weekly loop for test 2:
```bash
if (( weekly > 0 )); then
    declare -A seen_week=()
    weeks=0
    for (( i = n - 1; i >= 0 && weeks < weekly; i-- )); do
        p="${sorted[$i]}"
        iso="$(date -u -d "${snap_date[$p]}" +%G-W%V 2>/dev/null)"
        [[ -n "${seen_week[$iso]+set}" ]] && continue
        seen_week["$iso"]=1
        keep["$p"]=1
        (( weeks++ ))
    done
    unset seen_week
fi
```

This looks correct.

For test 11, the issue is `find "$dir"` with dir starting with `-`. Let me fix that.

Actually, wait, let me reconsider test 11 more carefully. The expected output is `keep db_2026-01-02.tar.gz` and `delete db_2026-01-01.tar.gz`, `kept 1, deleted 1`. Got `kept 0, deleted 0`. So indeed no files found → `find` failed on the dash dir. Fix with `find -- "$dir"`.

Let me now also double-check: are there other places where a dash-prefixed value could cause issues? 

- `date -u -d "${snap_date[$p]}"` — date strings are fine.
- `rm -f -- "$dir/$base"` — has `--`. Good.
- `printf '%s\n' "$p"` — fine.
- `sed 's#.*/##'` — fine.

OK so the main fixes:
1. Output loop: look up `keep[$p]` with full path.
2. `find -- "$dir"`.

Let me also reconsider the `all_sorted`/`all_paths` — I'll iterate full paths and print basename.

Let me rewrite the relevant sections.

Actually, let me reconsider whether I even need to strip the path in the output. The output should be `keep <file name>` where file name is without DIR. So I print `base="${p##*/}"`. Good.

Let me also double check: the `keep` array keys are full paths like `/tmp/xxx/db_2026-01-02.tar.gz`. The lookup `keep[$p]` where `p` is the same full path. Match. 

Now let me also reconsider test 9 (leading zeros):
```
[ "${lines[9]}" = "kept 8, deleted 1" ]
```
This passed? No wait, test 9 is `ok 10` in the list... let me recount. The output shows:
```
ok 9 numbers with leading zeros are decimal  -- wait it says "ok 10 empty directory"
```

Let me recount:
```
not ok 1 ...
not ok 2 ...
not ok 3 ...
not ok 4 ...
not ok 5 ...
not ok 6 ...
not ok 7 ...
not ok 8 ...
ok 9 numbers with leading zeros are decimal  -- no wait
```

Hmm, the numbering. Let me re-read:

```
not ok 1 daily keeps the newest N and deletes the rest
not ok 2 weekly uses ISO weeks...
not ok 3 monthly skips empty months...
not ok 4 rules are combined as a union
not ok 5 each name is its own group...
not ok 6 names with spaces, glob characters...
not ok 7 other files, directories and impossible dates...
not ok 8 dry run prints the same...
ok 9 numbers with leading zeros are decimal
ok 10 empty directory
not ok 11 DIR after -- may start with a dash
ok 12 invalid usage is refused...
```

Wait, the text says:
```
not ok 9 numbers with leading zeros are decimal
(in test file ./prune.bats, line 89)
#   `[ "${lines[9]}" = "kept 8, deleted 1" ]' failed
ok 10 empty directory
```

Hmm, it says `not ok 9` for "numbers with leading zeros". Wait no:

```
not ok 9 numbers with leading zeros are decimal
# (in test file ./prune.bats, line 89)
#   `[ "${lines[9]}" = "kept 8, deleted 1" ]' failed
ok 10 empty directory
```

So test 9 (numbers with leading zeros) FAILED. And test 10 (empty directory) passed.

Wait, but the label says "ok 10 empty directory". Let me recount the labels. The output:

```
not ok 1 daily keeps the newest N and deletes the rest
not ok 2 weekly uses ISO weeks, also across the year boundary
not ok 3 monthly skips empty months without counting them
not ok 4 rules are combined as a union
not ok 5 each name is its own group, even when one is a prefix of another
not ok 6 names with spaces, glob characters, leading dash and dot
not ok 7 other files, directories and impossible dates are never touched
not ok 8 dry run prints the same and deletes nothing
not ok 9 numbers with leading zeros are decimal
ok 10 empty directory
not ok 11 DIR after -- may start with a dash
ok 12 invalid usage is refused and deletes nothing
```

So test 9 "numbers with leading zeros" failed. Expected `kept 8, deleted 1`. Let me think about why.

This test probably has 9 snapshots with names like `db`, `db2`, etc. and `--daily 08`. Leading zeros should be decimal 8. My code does `daily=$((10#$val))`. So `08` → 8. That should work.

But it failed with... let me see. The output for test 9 isn't shown in detail. Hmm. But the assertion is on `lines[9]` being `kept 8, deleted 1`. 

Actually, maybe the failure is a cascade from the same bug (keep lookup). If the keep lookup is broken, then for test 9 with `--daily 08` = 8, n=9, we'd keep 8 and delete 1. But with the bug, we keep 0 and delete 9. So `kept 0, deleted 9` instead of `kept 8, deleted 1`. The assertion `lines[9] = "kept 8, deleted 1"` fails. So test 9 fails due to the same bug.

So fixing the keep lookup bug should fix tests 1-9 and 11.

Let me verify test 11 will be fixed by the `find --` change. Yes.

Now, let me reconsider: are there any other subtle issues?

Let me reconsider the `find -- "$dir"`. Actually, I realize there might be an even simpler concern. Let me reconsider whether `find --` works. GNU find: `find -- path...`. Yes, GNU find supports `--`.

But wait, actually, what if `$dir` is something like `-maxdepth`? Unlikely in tests. `find -- "$dir"` handles any dir name.

Let me also reconsider: the `mapfile -t members_arr <<< "${members[$name]}"`. If a name maps to a single path, `members_arr` has 1 element. If multiple, newline-separated. Good. But what if the path itself contains a newline? Names never contain newlines, and paths are `dir` + `/` + name. `dir` could theoretically contain a newline but that's absurd. Fine.

Now let me also reconsider the sorting. `LC_ALL=C sort` on full paths. Within a group, all paths share the same `dir/` prefix, so sorting by full path = sorting by name+date. Since name is fixed within group, sorting by date. Good. Ascending. Newest is last. Good.

Now the output: I iterate `all_paths` (full paths, sorted in byte order by full path). But the requirement is "sorted by file name in byte order". File name = basename. Since all basenames are in the same dir, sorting by full path = sorting by basename (same dir prefix). So byte order of full paths = byte order of basenames. Good.

Wait, is that right? Full path = `dir/basename`. If `dir` is constant, then comparing two full paths is comparing `dir/basename1` vs `dir/basename2`, which is the same as comparing `basename1` vs `basename2` (since the common prefix `dir/` doesn't affect relative order). Yes. Good.

So the output order is correct.

Let me now write the fixed script.

Actually, let me reconsider one more time the keep population vs lookup to be 100% sure.

Population (in policy loop):
```bash
keep["${sorted[$i]}"]=1   # sorted[i] is a full path
```

Lookup (in output loop):
```bash
keep["$p"]                   # p is a full path from all_paths
```

Both full paths. Match. 

Let me finalize.

Actually, let me reconsider whether I should keep `keep` keyed by basename to be safe against any path weirdness. No, full path is fine and correct.

Let me write the final version.

One more consideration: `(( kept++ ))` and `(( deleted++ ))`. With `set -u` this is fine. But note `(( kept++ ))` returns exit status 1 when the result (old value) is 0. Since we don't have `set -e`, this is fine. But to be safe and clean, I could use `kept=$((kept+1))`. Let me use that form to avoid any edge cases. Actually it doesn't matter without set -e. But let me use the assignment form for cleanliness.

Let me write it.

Also, I want to double-check the `is_valid_date` for the date extraction. The regex captures year, month, day. `d="${BASH_REMATCH[2]}-${BASH_REMATCH[3]}-${BASH_REMATCH[4]}"`. Then `is_valid_date "$d"`. Inside, `y="${d:0:4}"`, `m="${d:5:2}"`, `day="${d:8:2}"`. For `2026-01-01`: positions 0-3 = `2026`, 5-6 = `01`, 8-9 = `01`. Correct.

`(( 10#$m >= 1 ...))` — `10#01` = 1. Good.

Now, there's a subtle issue: `10#$m` where `m` could be like `08`. `10#08` = 8. Good. And `10#09` = 9. Good.

Alright, let me also verify: the regex requires the date to be exactly 4-2-2 digits. Good. And `.tar.gz` literal. Good.

Let me also reconsider: what about a file like `db_2026-1-1.tar.gz` (single digit month)? The regex requires `[0-9]{2}` for month, so `2026-1-1` wouldn't match. Good, it's not a valid snapshot format.

What about `db_2026-01-01.tar.gz.bak`? The regex requires `.tar.gz` at end (`$`), so `.tar.gz.bak` wouldn't match. Good.

What about a file that is exactly `.tar.gz`? `.+` requires at least one char for name. So name is non-empty. Good.

Alright, finalizing.

Let me reconsider the `find --` once more. Actually, I want to make sure `-maxdepth` works after a path that starts with `-`. With `find -- "$dir" -maxdepth 1 -type f -print0`:
- `--` ends option parsing.
- `"$dir"` is a starting point (even if it starts with `-`, it's now a positional arg).
- `-maxdepth 1` is an option.
- `-type f` test.
- `-print0` action.

GNU find handles this. Good.

Now let me write the complete fixed script.

Actually, I realize I should double-check: does the test harness check that output goes to stdout and nothing to stdout on error? Test 12 passed, so error handling is fine.

Let me also reconsider: in the output, should there be a trailing newline after `kept K, deleted D`? `printf 'kept %d, deleted %d\n'` adds newline. Good.

Final script:

```bash
#!/usr/bin/env bash
#
# prune.sh - delete old backup snapshots according to a retention policy.
#
# Usage:
#   bash prune.sh [--dry-run] [--daily N] [--weekly N] [--monthly N] [--] DIR
#
# A snapshot is a regular file directly inside DIR named
#   <name>_YYYY-MM-DD.tar.gz
# where <name> is non-empty and the date is a real calendar date.

set -u

# ---------------------------------------------------------------------------
# helpers
# ---------------------------------------------------------------------------

# Print an error message to stderr and exit with status 2.
die() {
    printf '%s\n' "$*" >&2
    exit 2
}

# Return success if the argument is a real calendar date (YYYY-MM-DD).
is_valid_date() {
    local d="$1" y m day
    y="${d:0:4}"
    m="${d:5:2}"
    day="${d:8:2}"

    (( 10#$m >= 1 && 10#$m <= 12 )) || return 1
    (( 10#$day >= 1 && 10#$day <= 31 )) || return 1

    case "$m" in
        01|03|05|07|08|10|12) (( 10#$day <= 31 )) ;;
        04|06|09|11)           (( 10#$day <= 30 )) ;;
        02)
            if (( (10#$y % 4 == 0 && 10#$y % 100 != 0) || 10#$y % 400 == 0 )); then
                (( 10#$day <= 29 ))
            else
                (( 10#$day <= 28 ))
            fi
            ;;
        *) return 1 ;;
    esac
}

# ---------------------------------------------------------------------------
# argument parsing
# ---------------------------------------------------------------------------

dry_run=0
daily=0
weekly=0
monthly=0
after_dashdash=0
declare -a dirs=()

while (( $# > 0 )); do
    arg="$1"

    if (( after_dashdash )); then
        dirs+=("$arg")
        shift
        continue
    fi

    case "$arg" in
        --)
            after_dashdash=1
            shift
            continue
            ;;
        --dry-run)
            dry_run=1
            shift
            continue
            ;;
        --daily|--weekly|--monthly)
            opt="${arg#--}"
            (( $# >= 2 )) || die "option '$opt' requires a value"
            val="$2"
            [[ "$val" =~ ^[0-9]+$ ]] || die "option '$opt' requires a non-negative integer"
            case "$opt" in
                daily)   daily=$((10#$val)) ;;
                weekly)  weekly=$((10#$val)) ;;
                monthly) monthly=$((10#$val)) ;;
            esac
            shift 2
            continue
            ;;
        --*|-*)
            die "unknown option: $arg"
            ;;
        *)
            dirs+=("$arg")
            shift
            continue
            ;;
    esac
done

# ---------------------------------------------------------------------------
# validate policy and directory
# ---------------------------------------------------------------------------

if (( daily == 0 && weekly == 0 && monthly == 0 )); then
    die "no retention rules given (all counts are 0)"
fi

if (( ${#dirs[@]} == 0 )); then
    die "missing DIR"
fi
if (( ${#dirs[@]} > 1 )); then
    die "too many directories"
fi

dir="${dirs[0]}"
[[ -d "$dir" ]] || die "not a directory: $dir"

# ---------------------------------------------------------------------------
# discover snapshots
# ---------------------------------------------------------------------------

declare -A members      # name -> newline separated list of full paths
declare -A snap_date    # full path -> date string (YYYY-MM-DD)
declare -A snap_name    # full path -> name

shopt -s nullglob dotglob

while IFS= read -r -d '' path; do
    base="${path##*/}"

    if [[ "$base" =~ ^(.+)_([0-9]{4})-([0-9]{2})-([0-9]{2})\.tar\.gz$ ]]; then
        name="${BASH_REMATCH[1]}"
        d="${BASH_REMATCH[2]}-${BASH_REMATCH[3]}-${BASH_REMATCH[4]}"

        if is_valid_date "$d"; then
            snap_name["$path"]="$name"
            snap_date["$path"]="$d"
            if [[ -n "${members[$name]+set}" ]]; then
                members["$name"]+=$'\n'"$path"
            else
                members["$name"]="$path"
            fi
        fi
    fi
done < <(find -- "$dir" -maxdepth 1 -type f -print0)

shopt -u nullglob dotglob

# ---------------------------------------------------------------------------
# apply retention policy
# ---------------------------------------------------------------------------

declare -A keep

for name in "${!members[@]}"; do
    mapfile -t members_arr <<< "${members[$name]}"
    n="${#members_arr[@]}"

    # Ascending chronological order == byte order (fixed-width date, same name).
    mapfile -t sorted < <(printf '%s\n' "${members_arr[@]}" | LC_ALL=C sort)

    # ---- daily: keep the N newest -------------------------------------
    if (( daily > 0 )); then
        for (( i = n - 1; i >= 0 && i >= n - daily; i-- )); do
            keep["${sorted[$i]}"]=1
        done
    fi

    # ---- weekly: newest of each of the N most recent ISO weeks --------
    if (( weekly > 0 )); then
        declare -A seen_week=()
        weeks=0
        for (( i = n - 1; i >= 0 && weeks < weekly; i-- )); do
            p="${sorted[$i]}"
            iso="$(date -u -d "${snap_date[$p]}" +%G-W%V 2>/dev/null)"
            [[ -n "${seen_week[$iso]+set}" ]] && continue
            seen_week["$iso"]=1
            keep["$p"]=1
            (( weeks++ ))
        done
        unset seen_week
    fi

    # ---- monthly: newest of each of the N most recent months ----------
    if (( monthly > 0 )); then
        declare -A seen_month=()
        months=0
        for (( i = n - 1; i >= 0 && months < monthly; i-- )); do
            p="${sorted[$i]}"
            mon="${snap_date[$p]:0:7}"
            [[ -n "${seen_month[$mon]+set}" ]] && continue
            seen_month["$mon"]=1
            keep["$p"]=1
            (( months++ ))
        done
        unset seen_month
    fi
done

# ---------------------------------------------------------------------------
# output
# ---------------------------------------------------------------------------

kept=0
deleted=0

mapfile -t all_paths < <(
    for p in "${!snap_date[@]}"; do
        printf '%s\n' "$p"
    done | LC_ALL=C sort
)

for p in "${all_paths[@]}"; do
    base="${p##*/}"
    if [[ -n "${keep[$p]+set}" ]]; then
        printf 'keep %s\n' "$base"
        kept=$((kept + 1))
    else
        printf 'delete %s\n' "$base"
        deleted=$((deleted + 1))
    fi
done

if (( dry_run == 0 )); then
    for p in "${!keep[@]}"; do
        base="${p##*/}"
        rm -f -- "$dir/$base"
    done
fi

printf 'kept %d, deleted %d\n' "$kept" "$deleted"
exit 0
```

Wait, I need to double check the `rm -f -- "$dir/$base"`. If `dir` starts with `-`, then `"$dir/$base"` starts with `-`. `rm -f -- "$dir/$base"` — the `--` ends options, then the path. Good. But actually, the path is `$dir/$base`. If dir is `-weird` and base is `db.tar.gz`, path is `-weird/db.tar.gz`. `rm -f -- -weird/db.tar.gz`. The `--` handles it. Good.

Hmm, but actually there's a subtlety with `rm -- -weird/db.tar.gz`. The argument is `-weird/db.tar.gz`. With `--`, rm treats it as a filename. Good.

Let me reconsider whether there are issues with the `date` command for ISO weeks. `date -u -d "2025-12-28" +%G-W%V`. For 2025-12-28 (Sunday), ISO week... 2025-12-28 is a Sunday. The ISO week containing it. Let me not compute by hand; `date` handles it. The test expects certain keeps. My logic keeps the newest snapshot per week. Should be fine.

Actually, let me reconsider test 2 more carefully:
```
not ok 2 weekly uses ISO weeks, also across the year boundary
#   `out "delete db_2025-12-28.tar.gz" "delete db_2025-12-29.tar.gz" "delete db_2026-01-01.tar.gz" \'
```
The expected output starts with those deletes. Let me see the full expected — it's truncated with `\'`. The full expected probably is:
```
delete db_2025-12-28.tar.gz
delete db_2025-12-29.tar.gz
delete db_2026-01-01.tar.gz
keep db

Time is up. Stop thinking and write the final answer now.