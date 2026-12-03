Let me analyze this task carefully.

I need to write a Bash script `prune.sh` that deletes old backup snapshots according to a retention policy.

Let me break down the requirements:

## Command line interface
```
bash prune.sh [--dry-run] [--daily N] [--weekly N] [--monthly N] [--] DIR
```

## Snapshots
- A snapshot is a regular file directly inside `DIR` (not in a subdirectory)
- Named `<name>_YYYY-MM-DD.tar.gz`
- `<name>` is not empty
- The date exists in the calendar
- `<name>` may contain spaces, underscores, dots, glob characters such as `*` and `[`, and may start with `-` or `.`
- It never contains a newline
- Everything else in `DIR` is never touched and never printed

So I need to parse filenames matching `<name>_YYYY-MM-DD.tar.gz`. The tricky part is that `<name>` can contain `_`, so I need to figure out where the date part starts. The date is always `YYYY-MM-DD` which is a fixed format: 4 digits, dash, 2 digits, dash, 2 digits. And it's followed by `.tar.gz`.

So the filename ends with `YYYY-MM-DD.tar.gz`. I need to find the last occurrence of a valid date pattern followed by `.tar.gz`.

Let me think. The suffix is `_<date>.tar.gz` where date is `YYYY-MM-DD`. Since `<name>` can contain `_`, I should match the date at the end. The date format is fixed: `\d{4}-\d{2}-\d{2}`. So I can use a regex to find `([_].*)?(\d{4}-\d{2}-\d{2})\.tar\.gz` — but I need `<name>` to be non-empty.

Actually, let me think about the regex. The filename is `<name>_YYYY-MM-DD.tar.gz`. So it must contain at least one `_` before the date (since `<name>` is non-empty, and there's an `_` separator). Wait, is the `_` part of the separator or part of `<name>`?

The format is `<name>_YYYY-MM-DD.tar.gz`. So the separator `_` is explicit. `<name>` is non-empty. So the filename has the form: `<name>` + `_` + `YYYY-MM-DD` + `.tar.gz`.

So I need to match: something non-empty, then `_`, then date, then `.tar.gz`.

The date is `\d{4}-\d{2}-\d{2}`. Let me use a greedy match for `<name>` but ensure the date part is valid.

Let me think about how to parse. Given a filename `f`, I want to extract `<name>` and `<date>`.

Approach: Use a regex. In Bash, I can use `[[ $f =~ regex ]]`.

The regex: `^(.+)_([0-9]{4}-[0-9]{2}-[0-9]{2})\.tar\.gz$`

But `.+` is greedy, so it would match as much as possible for `<name>`. Since the date is at the end and fixed format, this should work. But wait, what if `<name>` itself contains something that looks like a date? E.g., `foo_2020-01-01_2021-02-02.tar.gz`. Here `<name>` = `foo_2020-01-01` and date = `2021-02-02`. The greedy `.+` would match `foo_2020-01-01` and then `_2021-02-02.tar.gz`. Good.

But what about `foo_2021-02-02.tar.gz` where name = `foo`? Greedy `.+` matches `foo`, then `_2021-02-02.tar.gz`. Good.

Hmm, but there's a subtlety. Consider `foo_bar_2021-02-02.tar.gz`. Greedy matches `foo_bar`, then `_2021-02-02.tar.gz`. Good, name = `foo_bar`.

Now, the date must be a valid calendar date. So `2026-02-30` is invalid and the file is not a snapshot. I need to validate the date.

Also, `<name>` must be non-empty. So `.+` requires at least one char. But wait, what about the `_`? The regex `^(.+)_...` — the `.+` is greedy, so it will consume as much as possible. If the filename is `_2021-02-02.tar.gz` (name would be empty), then `.+` needs at least one char before `_`. Let's see: `_2021-02-02.tar.gz`. The regex `^(.+)_([0-9]{4}-...)`. `.+` matches `_2021-02-0` ... hmm wait. Let me think. Actually `.+` is greedy so it tries to match everything, then backtracks. It needs `_` followed by date followed by `.tar.gz`. 

For `_2021-02-02.tar.gz`: We need `(.+)_DATE.tar.gz`. The last `_` before a valid date... The `_` at position 0, then `2021-02-02.tar.gz`. So `.+` would need to match empty, but `.+` requires at least 1 char. Alternatively, `.+` matches `_2021-02-0` and then `_`? No, there's no `_` after `2021-02-0`. Let me look at the string: `_2021-02-02.tar.gz`. Characters: `_`, `2`,`0`,`2`,`1`,`-`,`0`,`2`,`-`,`0`,`2`,`.`,`t`,`a`,`r`,`.`,`g`,`z`. The only `_` is at position 0. So for the regex to match, `.+` must match something ending right before position 0's `_`, i.e., `.+` matches empty. But `.+` needs ≥1 char. So no match. Good, empty name is rejected.

Wait, but actually there might be backtracking issues. Let me reconsider. The regex engine tries `.+` = whole string, then backtracks to find `_DATE.tar.gz`. The only `_` is at position 0. So `.+` would need to match the empty string before position 0. Since `.+` requires ≥1, fails. So `_2021-02-02.tar.gz` is not a snapshot. 

But hold on — what if name can start with `_`? Like `_foo_2021-02-02.tar.gz`? Then name = `_foo`. The regex: `.+` matches `_foo`, then `_2021-02-02.tar.gz`. Good.

OK so the regex approach works. But I need to be careful about the date validation.

Actually, let me reconsider. There's a subtle issue with greedy matching and multiple dates. Consider `a_2020-01-01.tar.gz`. Fine. Consider a filename like `2020-01-01.tar.gz` (no name, no leading underscore separator... wait it has no `_`). The regex requires `_` before date. `2020-01-01.tar.gz` — is there a `_`? No. So no match. Good, because name would be empty.

Hmm wait, but what about the separator. The format is `<name>_YYYY-MM-DD.tar.gz`. So there must be an `_`. But what if name contains no `_` and the date... no, the `_` is always there as separator. So `2020-01-01.tar.gz` (no underscore) is not a valid snapshot. Good.

Now, date validation. I need to check that the date is a real calendar date. `2026-02-30` is invalid. I can use `date` command: `date -d "2026-02-30"` would fail or roll over. Actually `date -d "2026-02-30"` on GNU date... let me think. GNU date with `-d "2026-02-30"` — I believe it errors out with "invalid date". Let me verify mentally. Actually, GNU date does error on `2026-02-30`. Let me use that.

Actually, to be safe, I can validate using a manual approach or `date`. Let me use `date -d`.

Hmm, but calling `date` for every file might be slow but correctness-wise fine.

Actually, a cleaner approach: use `date -d "$date" +%Y-%m-%d` and check if it round-trips. If `date -d "2026-02-30" +%Y-%m-%d` gives something other than `2026-02-30`, then it's invalid. But GNU date errors on invalid dates, returning non-zero. Let me use the round-trip check to be safe:

```bash
if ! normalized=$(date -d "$date" +%Y-%m-%d 2>/dev/null); then
    invalid
fi
if [[ "$normalized" != "$date" ]]; then
    invalid
fi
```

Wait, but `date -d "2026-02-30"` — does it error or roll over? Let me recall. GNU date: `date -d "2026-02-30"` → "date: invalid date '2026-02-30'". Yes, it errors. So the round-trip check handles it.

Actually, I realize there might be an even simpler validation. Since the format is fixed `\d{4}-\d{2}-\d{2}`, I can check month 01-12 and day 01-31 with proper days-in-month logic (leap years). But using `date` is simpler and more robust. Let me use `date`.

Hmm, but there's a concern: `date -d` might interpret the date in a timezone-sensitive way, but for just parsing a calendar date and reformatting, it should be fine. Let me set `TZ=UTC` to be safe? Actually for round-trip of `YYYY-MM-DD`, timezone doesn't matter since we're just parsing a date. Let me not worry about it, but I could set TZ to avoid any edge cases.

Actually, let me reconsider. `date -d "2026-02-30"` — I want to make sure this errors. Let me think about whether GNU date validates. Yes, GNU date validates the date. `date -d "2026-02-30"` gives error. Good.

## Retention

Snapshots with the same `<name>` form a group. The policy applies to each group.

A snapshot is kept if at least one rule keeps it:

- `--daily N`: the N newest snapshots of the group (by date).
- `--weekly N`: look at the N most recent ISO 8601 weeks (Monday to Sunday) that contain at least one snapshot of the group, and keep the newest snapshot of each.
- `--monthly N`: same with calendar months.

Weeks and months without snapshots don't count towards N. A missing option counts as 0. All other snapshots deleted.

Let me think about each rule.

### Daily
The N newest snapshots of the group. "Newest" by date. If there are ties (same date), hmm. Well, a group could have multiple snapshots with the same date but different... no wait, the filename includes the date, and name is the same. Could there be two snapshots with the same name and same date? The filename is `<name>_YYYY-MM-DD.tar.gz`. If name and date are the same, the filename is identical, so they can't both exist (same file). So within a group, all dates are distinct. Good, no ties.

Wait, is that right? Two files with the same name and same date would have the same filename, which is impossible in a directory. So yes, within a group, dates are distinct. Good.

So daily N: sort the group's snapshots by date descending, keep the top N.

### Weekly
ISO 8601 week: Monday to Sunday. The N most recent ISO weeks that contain at least one snapshot. For each such week, keep the newest snapshot.

So I need to map each snapshot's date to its ISO week. Then find the N most recent weeks (that have snapshots), and for each, keep the newest snapshot in that week.

ISO 8601 week number: `date -d "$date" +%V` gives the ISO week number (01-53). But I also need the year, because week 01 of different years are different weeks. Actually, ISO week also has an ISO year. The safest is to compute the ISO week date: `date -d "$date" +%G-W%V-%u` gives ISO year, week, weekday. Two dates are in the same ISO week iff they have the same `%G-W%V`. Let me use `%G-W%V` as the week key.

Actually, to find "the N most recent ISO weeks that contain at least one snapshot", I need to order the weeks. I can order by the ISO week key string (since `%G-W%V` sorts correctly as a string for ISO weeks? Let me think. `%G` is 4-digit year, `%V` is 2-digit week. As a string "2021-W05", sorting lexically works because year is fixed width and week is fixed width. Yes.)

So for each snapshot, compute week key = `date -d "$date" +%G-W%V`. Group snapshots by week key. Sort weeks by key descending (most recent first). Take the top N weeks. For each of those weeks, keep the newest snapshot (max date).

### Monthly
Same with calendar months. Month key = `date -d "$date" +%Y-%m`. Group by month key. Sort descending, take top N, keep newest snapshot in each.

## Output

One line per snapshot: `keep <file name>` or `delete <file name>` (filename without DIR prefix). Sorted by file name in byte order (LC_ALL=C). Then last line: `kept K, deleted D`.

With no snapshots, only `kept 0, deleted 0`.

Exit status 0.

## Invalid usage

Print message to stderr, nothing to stdout, delete nothing, exit 2:
- unknown option, or option without its value
- N not only decimal digits (leading zeros allowed)
- all three counts are 0
- DIR missing, not a directory, or more than one

Options and DIR may come in any order. After `--`, every argument is a DIR.

Let me now design the script.

### Argument parsing

```bash
#!/usr/bin/env bash

set -u  # maybe

dry_run=0
daily=""
weekly=""
monthly=""
dirs=()

# parse
while [[ $# -gt 0 ]]; do
    arg="$1"
    if [[ "$arg" == "--" ]]; then
        # everything after is a DIR
        shift
        dirs+=("$@")
        break
    elif [[ "$arg" == "--dry-run" ]]; then
        dry_run=1
        shift
    elif [[ "$arg" == "--daily" ]]; then
        [[ $# -ge 2 ]] || { error "option requires argument"; }
        daily="$2"
        shift 2
    elif [[ "$arg" == "--weekly" ]]; then
        ...
    elif [[ "$arg" == "--monthly" ]]; then
        ...
    elif [[ "$arg" == -* ]]; then
        # unknown option
        error
    else
        dirs+=("$arg")
        shift
    fi
done
```

Wait, I need to be careful. Let me handle the case where an option requires a value. For `--daily`, if it's the last argument (no value), error.

Also, N must be only decimal digits. So after getting the value, validate `[[ "$daily" =~ ^[0-9]+$ ]]`. If not, error.

Hmm, but what about `--daily` followed by something that looks like an option? E.g., `--daily --weekly 3`. The value would be `--weekly`. That's not digits, so error. That seems correct per spec (N is not made only of decimal digits). Actually wait, is that the intended behavior? The spec says "an option without its value" is an error, and "N is not made only of decimal digits" is an error. If someone writes `--daily --weekly 3`, then `--daily`'s value is `--weekly`, which is not digits, so error. That's fine.

But hmm, should `--daily` consume the next argument as its value even if it starts with `-`? The spec says "an option without its value" is an error. I think consuming the next arg as the value is the standard behavior (like getopt). Let me do that. If the value isn't digits, error.

Actually, let me reconsider. There's ambiguity. Let me just consume the next argument as the value for `--daily`, `--weekly`, `--monthly`. If there's no next argument, error (option without value). Then validate it's digits.

Let me also handle: what if `--dry-run` appears... it's a flag, no value.

Let me reconsider the "unknown option" detection. After `--`, everything is a DIR. Before `--`, any arg starting with `-` that's not a known option is unknown. But `--dry-run`, `--daily`, etc. are known. What about `-x`? Unknown. What about `--daily`? Known. 

Hmm, one tricky thing: what if someone passes `--` and then nothing? Then dirs is empty → DIR missing → error.

Let me also consider: the order. Options and DIR can be in any order. So `bash prune.sh DIR --daily 3` should work. And `bash prune.sh --daily 3 DIR`.

Let me handle the parsing loop carefully.

```bash
while [[ $# -gt 0 ]]; do
    case "$1" in
        --)
            shift
            while [[ $# -gt 0 ]]; do
                dirs+=("$1")
                shift
            done
            break
            ;;
        --dry-run)
            dry_run=1
            shift
            ;;
        --daily)
            [[ $# -ge 2 ]] || die "option --daily requires an argument"
            daily=$2
            shift 2
            ;;
        --weekly)
            [[ $# -ge 2 ]] || die "option --weekly requires an argument"
            weekly=$2
            shift 2
            ;;
        --monthly)
            [[ $# -ge 2 ]] || die "option --monthly requires an argument"
            monthly=$2
            shift 2
            ;;
        --*)
            die "unknown option: $1"
            ;;
        -*)
            die "unknown option: $1"
            ;;
        *)
            dirs+=("$1")
            shift
            ;;
    esac
done
```

Wait, `--*` would match `--daily` etc. too, but those are handled earlier in the case. Case statements match in order, so `--daily` is matched first. Good. But `--dry-run` is also matched first. Good.

Actually, `--*` matches anything starting with `--` except exact matches handled above. And `-*` matches single-dash options. Let me combine: `-*` matches both `--foo` and `-x`. But I need to be careful that `--daily` etc. are handled before `-*`. Since case matches first pattern, and `--daily` comes before `-*`, it's fine.

Hmm, but wait: `--` is handled first. Good.

Now validation:
- Validate daily, weekly, monthly are digits (if set). Actually, they're only set if the option was given. If not given, they're empty (count as 0).
- If all three are 0 → error.
- Validate DIR: exactly one, is a directory.

Let me write the die function:
```bash
die() {
    printf '%s\n' "$1" >&2
    exit 2
}
```

Wait, but the spec says "print a message to standard error". The exact message isn't specified, so any message is fine. Let me print something reasonable.

Now, after parsing:
```bash
# validate counts
for v in "$daily" "$weekly" "$monthly"; do
    if [[ -n "$v" && ! "$v" =~ ^[0-9]+$ ]]; then
        die "invalid value: $v"
    fi
done
```

Wait, but I should validate each option's value at the time it's parsed, or after. Let me do it after. Actually, let me validate right when I assign. Hmm, but the "option without value" check happens during parsing. Let me validate digits after parsing.

Actually, let me reconsider: should I validate digits before or after checking "all three are 0"? Order of errors probably doesn't matter for the tests, but let me think. If someone passes `--daily abc --weekly 0 --monthly 0`, that's an invalid N error. If someone passes `--daily 0 --weekly 0 --monthly 0`, that's all-zero error. Let me validate N digits first, then all-zero.

Hmm, actually, wait. Let me reconsider the all-zero check. "all three counts are 0 (this would delete everything)". So if daily=0, weekly=0, monthly=0 → error. But what if only `--daily 0` is given and others are missing (count as 0)? Then all three are 0 → error. Yes.

Let me convert daily/weekly/monthly to integers. Since they're digit strings (possibly with leading zeros), I can use them as-is for comparison, but for arithmetic I should strip leading zeros or use 10# prefix. Actually, for the "keep N newest" logic, I need integer N. Let me use `10#$daily` to force base 10. But if daily is empty, that's a problem. Let me default to 0.

```bash
daily=${daily:-0}
weekly=${weekly:-0}
monthly=${monthly:-0}
```

Then check all zero:
```bash
if (( daily == 0 && weekly == 0 && monthly == 0 )); then
    die "all retention counts are zero"
fi
```

But wait, `(( daily == 0 ))` with daily="08" — bash arithmetic interprets "08" as octal and errors! So I need `(( 10#$daily == 0 ))`. Let me use `10#`.

Actually, let me be careful. `daily=08`, then `(( daily == 0 ))` → bash tries to parse "08" as octal → error "value too great for base". So I must use `(( 10#$daily == 0 ))`.

Let me set:
```bash
daily=$((10#${daily:-0}))
weekly=$((10#${weekly:-0}))
monthly=$((10#${monthly:-0}))
```

This converts to integer. Good.

Then check all zero:
```bash
if (( daily == 0 && weekly == 0 && monthly == 0 )); then
    die "..."
fi
```

### DIR validation

```bash
if [[ ${#dirs[@]} -ne 1 ]]; then
    die "expected exactly one DIR"
fi
dir=${dirs[0]}
if [[ ! -d "$dir" ]]; then
    die "not a directory: $dir"
fi
```

Wait, "DIR is missing, is not a directory, or there is more than one." So if 0 or >1 dirs → error. If the one dir isn't a directory → error.

Note: `-d` follows symlinks. A symlink to a directory is a directory. That's probably fine.

### Finding snapshots

Now I need to find all snapshots in `dir`. I'll iterate over files directly in `dir` (not subdirectories), that are regular files, and match the snapshot pattern.

```bash
shopt -s nullglob
for path in "$dir"/*; do
    [[ -f "$path" ]] || continue
    base=${path#"$dir"/}
    # parse base
done
```

Wait, `"$dir"/*` — if dir has a trailing slash? Let me not worry, but `${path#"$dir"/}` strips the prefix. Actually, if dir is `.` then `./` ... let me just use `${path#"$dir"/}`. Hmm, if dir is `foo`, path is `foo/bar`, strip `foo/` → `bar`. Good.

But what about hidden files (starting with `.`)? `nullglob` with `*` doesn't match hidden files by default. Should I include hidden files? The spec says name may start with `-` or `.`. So a snapshot could be named `.foo_2021-02-02.tar.gz`. So I need to match hidden files too.

Hmm, but `*` doesn't match dotfiles. Let me use a different approach. I could enable `dotglob`:
```bash
shopt -s nullglob dotglob
```
With `dotglob`, `*` matches files starting with `.`. But it also matches `.` and `..`? No, `dotglob` does not match `.` and `..` (those are always excluded). Good.

Wait, does `dotglob` cause `*` to match `.` and `..`? Let me recall. From bash manual: "If set, bash includes filenames beginning with a `.` in the results of pathname expansion. The filenames `.` and `..` must always be matched explicitly, even if dotglob is set." So with dotglob, `*` matches `.foo` but not `.` or `..`. Good.

So:
```bash
shopt -s nullglob dotglob
for path in "$dir"/*; do
    [[ -f "$path" ]] || continue
    base=${path#"$dir"/}
    ...
done
```

Hmm, but there's a subtlety: `"$dir"/*` with dir containing special chars. Should be fine with quoting.

Actually, wait. What if dir is `/`? Then `"$dir"/*` = `//*`? No, `"/"/*` = `//*`? Let me think. `dir="/"`, then `"$dir"/*` = `//*`. Hmm, that would glob `//*`. That's weird but probably not a test case. Let me not worry about dir = `/`.

Actually, let me reconsider. To be safe with the prefix stripping, let me compute base differently. If dir doesn't end with `/`, then `base=${path#"$dir"/}`. If dir ends with `/`... let me just normalize. Actually, let me not overthink. The test dirs are probably normal paths.

Hmm, but let me handle it robustly. Let me strip the directory prefix:
```bash
base=${path#"$dir"/}
```
If dir = `foo`, path = `foo/bar.txt`, base = `bar.txt`. Good.
If dir = `foo/`, path = `foo//bar.txt`? No. `"$dir"/*` with dir=`foo/` gives `foo//*` which globs to `foo/bar.txt` (double slash collapsed? No, glob doesn't collapse). Hmm, `foo//*` → matches `foo/bar.txt`? The pattern `foo//*` needs two slashes. `foo/bar.txt` has one slash. So no match → nullglob → empty. That's a problem if dir has trailing slash.

Let me just strip trailing slash from dir:
```bash
dir=${dir%/}
```
But if dir is `/`, then `dir%/` = `` (empty). Then `/*` globs root. Hmm. Edge case, ignore.

Actually, let me reconsider. Let me not strip, and assume dir doesn't have trailing slash (typical). Or strip trailing slash but handle root. Let me strip trailing slash:
```bash
dir=${dir%/}
```
And if dir becomes empty (was `/`), skip. Actually `/` as a dir is unusual. Let me just do `dir=${dir%/}` and proceed. If dir is empty after, then `"$dir"/*` = `/*` which globs root — probably not a test case.

Hmm, let me reconsider. Actually the cleanest: use `find`. But `find` with the pattern matching... Let me think about whether `find` is cleaner.

Actually, let me use a glob approach but be careful. Let me strip trailing slash.

Let me reconsider using `find`:
```bash
find "$dir" -maxdepth 1 -type f -print0
```
This gives all regular files directly in dir, null-separated. Then I process each. This handles hidden files automatically (find doesn't skip dotfiles). And `-maxdepth 1 -type f` ensures regular files directly in dir. This is cleaner!

But wait, `-type f` follows... no, `-type f` matches regular files. Symlinks to files are `-type l`, not `-type f`. The spec says "regular file". So `-type f` is correct (a symlink is not a regular file). Good.

Let me use find with -print0:
```bash
while IFS= read -r -d '' path; do
    base=${path#"$dir"/}
    ...
done < <(find "$dir" -maxdepth 1 -type f -print0)
```

Hmm, but `find` order is not sorted. I'll sort later anyway. Let me collect into arrays.

Actually, let me collect the snapshots into a structure. I need, for each snapshot: base name, name (group), date. Then group by name, apply policy, then output sorted by base name.

Let me use associative arrays. But base names can contain special chars (spaces, globs, etc.). Associative arrays in bash can have arbitrary keys (except null). Base names don't contain null (filenames can't contain null). So I can use base name as key.

Let me store:
- `date_of[base]` = the date string
- `name_of[base]` = the group name

Then group by name. I need to iterate over names and their snapshots.

Let me build a list of groups. I'll use an associative array `groups` mapping name → list of bases (space-separated? no, bases can contain spaces). Hmm.

Let me think. Bases can contain spaces, newlines? No, newlines are excluded ("never contains a newline"). But spaces are allowed. So I can't use space as separator easily. I could use newline as separator since bases don't contain newlines. Let me use newline-separated lists in the associative array.

Actually, let me reconsider. Let me store for each base its name and date. Then to process groups, I iterate over all bases, and for each name, collect the bases.

Let me use a different approach. Let me create a list of "name<TAB>date<TAB>base" records, but base can contain tabs? Filenames can contain tabs technically. Hmm. But the spec says name can contain spaces, underscores, dots, globs, start with `-` or `.`. It doesn't mention tabs. But to be safe...

Actually, let me use associative arrays keyed by base. For grouping, I'll iterate over bases and accumulate.

Let me do:
```bash
declare -A date_of
declare -A name_of
bases=()  # list of bases

while IFS= read -r -d '' path; do
    base=${path#"$dir"/}
    if [[ $base =~ ^(.+)_([0-9]{4}-[0-9]{2}-[0-9]{2})\.tar\.gz$ ]]; then
        n=${BASH_REMATCH[1]}
        d=${BASH_REMATCH[2]}
        # validate date
        norm=$(date -d "$d" +%Y-%m-%d 2>/dev/null) || continue
        [[ $norm == "$d" ]] || continue
        date_of["$base"]=$d
        name_of["$base"]=$n
        bases+=("$base")
    fi
done < <(find "$dir" -maxdepth 1 -type f -print0)
```

Wait, the regex `^(.+)_([0-9]{4}-[0-9]{2}-[0-9]{2})\.tar\.gz$`. The `.+` is greedy. Let me double check with a tricky case. Consider base = `a_2020-01-01_2021-02-02.tar.gz`. Greedy `.+` matches `a_2020-01-01`, then `_2021-02-02.tar.gz`. So name = `a_2020-01-01`, date = `2021-02-02`. Good.

But wait, could greedy matching cause an issue where `.+` matches too much and then can't find the date? Let me think about base = `x.tar.gz` (no date). `.+` matches `x`, then needs `_DATE.tar.gz` but there's `_`? No `_`. Actually `x.tar.gz` has no `_`. So `(.+)_...` needs a `_`. No match. Good.

Base = `a_b.tar.gz` (no date). No date pattern. No match. Good.

Now, the date validation with `date`. Let me make sure `date -d "2026-02-30"` errors. Yes, GNU date errors. And `norm != d` catches rollovers (though GNU date errors before rollover for invalid dates). Let me keep both checks.

Hmm, wait. Actually there's a subtle issue. `date -d "2026-02-30"` — let me reconsider. Does GNU date error or roll over? I'm fairly sure GNU date errors: "date: invalid date '2026-02-30'". Let me keep the `|| continue` and the round-trip check.

Actually, let me reconsider whether to use `date` at all for validation, because it spawns a process per file. For correctness it's fine. Let me keep it.

But there's another concern: `date -d "$d"` where d = `2021-02-02`. This parses as midnight UTC? Or local time? For round-trip `%Y-%m-%d`, it doesn't matter. Good.

Now, grouping. Let me build groups. I'll iterate over bases and for each name, collect bases.

```bash
declare -A group_bases  # name -> newline-separated bases
for base in "${bases[@]}"; do
    n=${name_of["$base"]}
    if [[ -n ${group_bases["$n"]+x} ]]; then
        group_bases["$n"]+=$'\n'"$base"
    else
        group_bases["$n"]=$base
    fi
done
```

Wait, but `bases` could be empty. If `bases` is empty, `"${bases[@]}"` with `set -u`... Let me be careful. If `bases=()` is empty, `"${bases[@]}"` expands to nothing, and the loop doesn't execute. With `set -u`, accessing an empty array with `"${arr[@]}"` is OK in bash 4.4+. Let me not use `set -u` to avoid issues, or handle it. Actually, let me avoid `set -u` to keep things simple, or use it carefully.

Hmm, let me reconsider. Let me not use `set -u` to avoid edge cases with empty arrays. Actually, `set -u` is good practice but empty array expansion `"${arr[@]}"` is fine in bash 4.4+. Let me check bash version — the task says Bash 5. So `"${arr[@]}"` with empty array under `set -u` is fine (bash 4.4+). OK let me use `set -u`. Actually, let me just be careful and maybe not use `set -u` to reduce risk. I'll decide later.

Now for each group, apply the policy.

For a group, I have a list of bases (newline-separated). For each base, I have date_of[base]. Let me sort the group's snapshots by date descending.

Let me create an array of "date base" for the group, sort by date.

Actually, since dates are distinct within a group and in `YYYY-MM-DD` format (which sorts lexically = chronologically), I can sort by date string.

Let me build a list of `date<TAB>base` and sort. But base can contain tabs? Unlikely but possible. Let me use a different delimiter. Since dates are fixed format and bases don't contain newlines, let me sort by date using a newline-separated approach.

Hmm, let me think of a cleaner approach. Let me create records as `date base` separated by newlines, but I need to sort by date. Since date is fixed-width and at the start, I can sort the whole line lexically (date first) and it'll sort by date then by base. That's fine for daily (I just need order by date). For ties... no ties in date. So sorting lines lexically sorts by date. Good.

Wait, but I need to separate date from base. If I do `printf '%s %s\n' "$d" "$base"`, and base contains spaces, then splitting on first space is fine. Let me use a space delimiter and split on first space. Since date has no spaces, the first space separates date from base.

Let me collect for a group:
```bash
records=()
while IFS= read -r base; do
    [[ -z $base ]] && continue
    records+=("${date_of["$base"]} $base")
done <<< "${group_bases["$n"]}"
```

Hmm, `<<<` adds a trailing newline, and the last element... Let me handle. Actually `<<<` here-string appends a newline. The content is the newline-separated bases. Reading with `read -r` line by line. The last line has no trailing newline issue because here-string adds one. Let me just filter empty lines.

Then sort records by date (which is the prefix). `printf '%s\n' "${records[@]}" | sort`. Since date is fixed-width at start, lexical sort = date sort. Then I can process.

Actually, let me reconsider. Let me sort the records. `sort` with default (LC_ALL=C) sorts lexically. Since date is `YYYY-MM-DD` (fixed width), lexical sort = chronological. Good.

For daily: keep top N (newest = first N after descending sort). So sort descending, take first N.

Let me sort descending: `sort -r`. Then take first N.

For weekly: compute week key for each, group by week, find N most recent weeks, keep newest per week.

For monthly: similar with month key.

Let me handle each rule and accumulate a set of "keep" bases.

Let me use an associative array `keep[base]=1` for bases to keep.

### Daily processing

```bash
if (( daily > 0 )); then
    # sort group by date desc, keep first daily
    mapfile -t sorted < <(printf '%s\n' "${records[@]}" | sort -r)
    i=0
    for rec in "${sorted[@]}"; do
        (( i >= daily )) && break
        base=${rec#* }  # strip date and first space
        keep["$base"]=1
        ((i++))
    done
fi
```

Wait, `base=${rec#* }` strips everything up to and including the first space. Since rec = `date base` and date has no space, this gives base. Good. But what if base is empty? base can't be empty (name non-empty, plus date suffix). So rec always has at least `date base` with base non-empty. Good.

Hmm, but `mapfile` with `sort -r`. Let me make sure sort is LC_ALL=C. I'll set `LC_ALL=C`

Time is up. Stop thinking and write the final answer now.