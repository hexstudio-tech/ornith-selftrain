Let me analyze this task carefully.

We need to write a Bash script `prune.sh` that deletes old backup snapshots according to a retention policy.

Let me break down the requirements:

## Usage
```
bash prune.sh [--dry-run] [--daily N] [--weekly N] [--monthly N] [--] DIR
```

## Snapshots
A snapshot is a regular file directly inside `DIR` (not in a subdirectory) named `<name>_YYYY-MM-DD.tar.gz`, where:
- `<name>` is not empty
- the date exists in the calendar
- `<name>` may contain spaces, underscores, dots, glob characters such as `*` and `[`, and may start with `-` or `.`; it never contains a newline.
- Everything else in `DIR` (other files, directories, impossible dates such as `2026-02-30`) is never touched and never printed.

So the pattern is `<name>_YYYY-MM-DD.tar.gz`. The name is everything before the `_YYYY-MM-DD.tar.gz` suffix. Note that name can contain underscores, so we need to be careful about parsing. The date part is fixed format `_YYYY-MM-DD.tar.gz`.

Wait, but the name can contain underscores and glob characters. So how do we parse the name from the date? The date part is always `_YYYY-MM-DD.tar.gz` at the end. So we need to match the suffix `_YYYY-MM-DD.tar.gz` where YYYY-MM-DD is a valid date.

Let me think about the regex. The format is:
`<name>_YYYY-MM-DD.tar.gz`

The date is `YYYY-MM-DD` where YYYY is 4 digits, MM is 2 digits, DD is 2 digits, and it's a valid calendar date.

So the suffix to match is `_<4digits>_<2digits>_<2digits>.tar.gz`.

But wait, the name can contain dots. So `.tar.gz` — the name could end with something that looks like part of the date? No, because the date must be exactly `YYYY-MM-DD.tar.gz` at the end. Let me think.

The filename is `<name>_YYYY-MM-DD.tar.gz`. The last part is `.tar.gz`. Before that is `-DD`. Before that is `-MM`. Before that is `YYYY`. Before that is `_`.

So the regex at the end is: `_YYYY-MM-DD\.tar\.gz` where YYYY is `[0-9]{4}`, MM is `[0-9]{2}`, DD is `[0-9]{2}`, and it's a valid date.

The name is everything before the `_YYYY`. Since name can contain `_`, we need to be greedy or match the date part specifically.

Let me construct a regex: `^(.+)_([0-9]{4})-([0-9]{2})-([0-9]{2})\.tar\.gz$`

But `.+` is greedy, so it would match as much as possible. That's fine because the date format is specific. Actually, we need the LAST occurrence of the date pattern. Since `.+` is greedy, it matches as much as possible, then backtracks to find `_YYYY-MM-DD.tar.gz`. This should correctly find the date suffix.

Wait, but what if the name itself contains something like `_2020-01-01`? For example, name = `foo_2020-01-01`, and the full name is `foo_2020-01-01_2021-02-03.tar.gz`. Then the regex `^(.+)_([0-9]{4})-([0-9]{2})-([0-9]{2})\.tar\.gz$` with greedy `.+` would match name = `foo_2020-01-01` and date = `2021-02-03`. Good, that's correct.

But what about a tricky case: name = `foo`, date = `2021-02-03`, full = `foo_2021-02-03.tar.gz`. Regex matches name = `foo`, date = `2021-02-03`. Good.

Now, we need to validate that the date is a real calendar date. E.g., `2026-02-30` is not valid. We can use `date` command to check, or compute manually.

Let me think about how to validate a date. We can use:
```bash
if date -d "YYYY-MM-DD" >/dev/null 2>&1; then ...
```
But `date -d` might be lenient. Actually GNU date is strict about calendar dates. Let me verify: `date -d "2026-02-30"` — GNU date would reject this? Let me think. Actually GNU date does reject invalid dates like `2026-02-30` with an error. Let me double check.

Actually, `date -d "2026-02-30"` gives: `date: invalid date '2026-02-30'`. Yes, GNU date validates.

But there's a subtlety. We should use `date -d` carefully. Let me use a method that formats and re-parses:
```bash
formatted=$(date -d "$datestr" +%Y-%m-%d 2>/dev/null)
if [[ "$formatted" == "$datestr" ]]; then valid; fi
```
This is more robust. But wait, `date -d "2026-02-30"` fails outright, so formatted would be empty. Good.

Actually, there's a subtle issue: leading zeros. `date -d "2021-01-05" +%Y-%m-%d` gives `2021-01-05`. Good. But what about `date -d "2021-1-5"`? That's not our format since we require 2 digits. Our regex ensures 2 digits for MM and DD and 4 digits for YYYY.

Hmm, but actually, does GNU date accept `2021-1-5`? It might, but our regex won't match that. Good.

Let me use the round-trip method to be safe:
```bash
validate_date() {
    local d="$1"
    local f
    f=$(date -d "$d" +%Y-%m-%d 2>/dev/null) || return 1
    [[ "$f" == "$d" ]]
}
```

Wait, but there's a concern: what if `date -d` interprets the date differently? For a strict `YYYY-MM-DD` format, GNU date should parse it as ISO 8601. Let me not overthink; the round-trip handles it.

Actually, I realize there might be an issue with `date -d` and things like `2021-13-01` (month 13). GNU date rejects that. Good.

Let me also consider: the regex `[0-9]{4}` for year. What about year `0000`? `date -d "0000-01-01"` — GNU date might handle it or not. Actually, year 0 in the proleptic Gregorian calendar... GNU date might reject `0000-01-01`. Hmm. Let me not worry too much; the round-trip validation handles whatever date does. If date accepts it and round-trips, we keep it. If not, we reject. Either way it's consistent.

Actually wait, there's a concern about whether the task wants specific behavior for year 0000. Let me just use the date round-trip approach which is the most natural interpretation of "the date exists in the calendar".

## Retention

Snapshots with the same `<name>` form a group, and the policy applies to each group on its own. A snapshot is kept if at least one rule keeps it:

- `--daily N`: the N newest snapshots of the group;
- `--weekly N`: look at the N most recent ISO 8601 weeks (Monday to Sunday) that contain at least one snapshot of the group, and keep the newest snapshot of each;
- `--monthly N`: the same with calendar months.

Weeks and months without snapshots do not count towards N. A missing option counts as 0. All other snapshots of the group are deleted. With `--dry-run` nothing is deleted, but the output is the same.

So for each group:
1. **Daily**: Sort snapshots by date descending. Keep the top N.
2. **Weekly**: Determine the ISO 8601 week for each snapshot. ISO 8601 week: weeks start on Monday, and week 1 is the week containing the first Thursday of the year (or equivalently, the week containing January 4th). Find the N most recent weeks (that have at least one snapshot), and keep the newest snapshot in each week.
3. **Monthly**: Same but with calendar months.

A snapshot is kept if it's kept by ANY of these rules. Otherwise deleted.

Let me think about how to compute the ISO week. GNU date supports `%V` for ISO week number and `%G` for ISO year. So the ISO week can be identified by `YYYY-Www` using `%G-W%V`. 

For "N most recent ISO weeks that contain at least one snapshot", we:
- Compute the ISO week key for each snapshot.
- Get the unique set of ISO week keys.
- Sort them in descending order (most recent first).
- Take the top N.
- Keep the newest snapshot in each of those weeks.

For "newest snapshot of each week", within a week, the snapshot with the latest date is kept.

Similarly for months: the month key is `YYYY-MM`. Unique months, sorted descending, take top N, keep newest snapshot in each.

Let me think about the sorting. Snapshots are sorted by date. Since dates are in `YYYY-MM-DD` format, lexicographic sort equals chronological sort. Good.

For the "newest snapshot of each week", since within a week all snapshots have the same ISO week, we just keep the one with the latest date. If we sort the group's snapshots by date descending, the newest in each week is the first one encountered for that week.

Let me design the algorithm:

For each group (identified by name):
- Collect all snapshots (date, filename).
- Sort by date descending.

Daily:
- If daily N > 0, keep the first N snapshots (in date-desc order).

Weekly:
- If weekly N > 0, iterate through snapshots in date-desc order. Track which weeks we've seen. For each new week (first time we see it in the descending iteration), mark that week as "kept" and keep the current snapshot (which is the newest in that week). Stop after we've collected N weeks.

Monthly:
- Similar with months.

Then, a snapshot is kept if it's in the union of kept sets. Otherwise deleted.

Let me now think about implementation details.

### Parsing arguments

```
bash prune.sh [--dry-run] [--daily N] [--weekly N] [--monthly N] [--] DIR
```

Options and DIR may come in any order. After `--`, every argument is a DIR, even if it starts with `-`.

So I need to parse:
- `--dry-run`: flag
- `--daily N`: requires a value
- `--weekly N`: requires a value
- `--monthly N`: requires a value
- `--`: end of options, rest are DIRs
- Everything else is a DIR.

Invalid usage cases:
- unknown option
- option without its value (e.g., `--daily` at the end with no value)
- N is not made only of decimal digits (leading zeros allowed)
- all three counts are 0
- DIR is missing, not a directory, or more than one

Let me write the argument parser.

```bash
#!/usr/bin/env bash

# Default values
dry_run=0
daily=0
weekly=0
monthly=0
dirs=()
after_double_dash=0

while [[ $# -gt 0 ]]; do
    arg="$1"
    if [[ $after_double_dash -eq 1 ]]; then
        dirs+=("$arg")
        shift
        continue
    fi
    case "$arg" in
        --)
            after_double_dash=1
            shift
            continue
            ;;
        --dry-run)
            dry_run=1
            shift
            continue
            ;;
        --daily)
            shift
            if [[ $# -eq 0 ]]; then
                err "..."
            fi
            daily="$1"
            # validate
            shift
            continue
            ;;
        --weekly)
            ...
            ;;
        --monthly)
            ...
            ;;
        --*)
            err "unknown option"
            ;;
        *)
            dirs+=("$arg")
            shift
            continue
            ;;
    esac
done
```

Wait, but there's a subtlety. After `--`, every argument is a DIR. But what about before `--`? A DIR that starts with `-` but isn't a recognized option? For example, a directory literally named `-foo`. Hmm. The spec says "Options and DIR may come in any order. After --, every argument is a DIR, even if it starts with -."

This implies that before `--`, arguments starting with `-` are treated as options. So a directory name starting with `-` before `--` would be... an unknown option? That seems to be the intended behavior. The user is expected to use `--` to disambiguate. Let me follow that: before `--`, anything starting with `--` (or maybe `-`?) that's not a recognized option is an error.

Hmm, actually, let me reconsider. What about a single-dash option? The spec only mentions `--dry-run`, `--daily`, `--weekly`, `--monthly`, and `--`. So all options are double-dash. What about `-x`? That would be an unknown option. Let me treat any argument starting with `-` (before `--`) as an option-like token and check if it's recognized. Actually, let me be careful.

Let me treat: if arg starts with `--`, it's an option. If it's `--dry-run`, `--daily`, etc., handle it. Otherwise unknown option error. If arg doesn't start with `-`, it's a DIR.

But what about a single `-`? That's ambiguous. Let me just treat args starting with `-` as options (unknown if not recognized). Actually, to be safe, let me handle `--*` and also single-dash as unknown. Hmm, but the spec says "an unknown option" is an error. Let me treat any unrecognized token starting with `-` as an unknown option.

Actually, let me reconsider. The cleanest approach:
- If arg == `--`: switch to after_double_dash mode.
- If arg starts with `-` and is not `--`: it's an option token. Check against known options. If unknown, error.
- Else: it's a DIR.

Wait, but `--` itself starts with `-`. Let me handle `--` first.

Let me refine:
```bash
case "$arg" in
    --) ... ;;
    --dry-run) ... ;;
    --daily) ... ;;
    --weekly) ... ;;
    --monthly) ... ;;
    --*) # other -- options
        err "unknown option: $arg"
        ;;
    -*) # other - options (single dash)
        err "unknown option: $arg"
        ;;
    *) # DIR
        dirs+=("$arg")
        ;;
esac
```

Hmm, but should single-dash be an error? The spec doesn't mention single-dash options. Let me think about whether a directory could start with a single dash and appear before `--`. The spec says "After --, every argument is a DIR, even if it starts with -." This strongly implies that before `--`, a token starting with `-` is NOT treated as a DIR. So a single-dash token before `--` would be an unknown option. I'll treat it as an error. Actually, to be safe, maybe I should only error on `--*` and treat single-dash... hmm.

Let me just treat any `-`-prefixed token (other than `--`) before `--` as an unknown option. That's the safest interpretation.

Actually, wait. Let me reconsider whether `-` alone (single dash) should be a DIR. In many tools, `-` means stdin/stdout. But here it doesn't make sense for a directory. Let me treat `-` as unknown option. Actually, hmm, this is an edge case that probably won't be tested. Let me treat any token starting with `-` (other than the recognized options and `--`) as an unknown option.

### Validating N

"N is not made only of decimal digits (leading zeros are allowed: 08 is eight)"

So N must match `^[0-9]+$`. Leading zeros allowed. So `08` = 8. Empty string is not allowed (must have at least one digit). Let me validate with regex `^[0-9]+$`.

But wait, there's a subtlety with leading zeros and arithmetic. In bash, `$((08))` would fail because 8 is octal... no wait, `08` is not valid octal. Bash arithmetic treats numbers with leading 0 as octal. So `echo $((08))` gives an error. I need to handle this. I should strip leading zeros or use `10#` prefix.

Let me use `$((10#$daily))` to force base 10. But first validate that it's all digits.

Actually, let me store the validated value and convert to a number using base 10: `daily=$((10#$daily))`.

### Checking "all three counts are 0"

After parsing, if daily == 0 && weekly == 0 && monthly == 0, error.

### Checking DIR

- If dirs is empty: error "DIR missing".
- If dirs has more than one: error "more than one DIR".
- If dirs[0] is not a directory: error.

```bash
if [[ ${#dirs[@]} -eq 0 ]]; then
    err "DIR is missing"
fi
if [[ ${#dirs[@]} -gt 1 ]]; then
    err "too many DIRs"
fi
dir="${dirs[0]}"
if [[ ! -d "$dir" ]]; then
    err "not a directory: $dir"
fi
```

### Finding snapshots

Now, iterate over files directly in DIR. Use a glob or `find`. Since filenames can contain spaces and special chars, I need to be careful. Let me use `find "$dir" -maxdepth 1 -type f` with `-print0` and read with null delimiter.

Wait, but `find` with `-maxdepth 1 -type f` gives regular files directly in DIR. But it also includes hidden files (starting with `.`), which is fine since names can start with `.`. Good.

Actually, I should be careful: `-type f` matches regular files. Symlinks to files? `-type f` follows... no, `-type f` matches the file type after not following symlinks by default (find doesn't follow symlinks unless -L). So a symlink would be `-type l`. The spec says "regular file", so `-type f` is correct (symlinks excluded). Good.

Let me read the filenames:
```bash
while IFS= read -r -d '' fname; do
    # fname is the full path
    base="${fname##*/}"
    # try to match the snapshot pattern
done < <(find "$dir" -maxdepth 1 -type f -print0)
```

Wait, but I need to handle the case where the filename matches the pattern. Let me extract the name and date.

The pattern: `<name>_YYYY-MM-DD.tar.gz`. Regex: `^(.+)_([0-9]{4})-([0-9]{2})-([0-9]{2})\.tar\.gz$`.

In bash, I can use `[[ "$base" =~ ^(.+)_([0-9]{4})-([0-9]{2})-([0-9]{2})\.tar\.gz$ ]]`. Then `${BASH_REMATCH[1]}` is name, `BASH_REMATCH[2]` is year, etc.

But wait, `.+` is greedy and bash regex uses POSIX ERE with greedy matching. Let me verify bash does greedy. Yes, bash regex matching is greedy by default. So `.+` matches as much as possible, then backtracks to allow the date pattern to match. This finds the LAST possible date suffix. Good.

Hmm, but actually there's a subtlety. Consider name that contains a partial date-like sequence. E.g., base = `a_2020-13-40_2021-02-03.tar.gz`. The name part would be `a_2020-13-40` and date `2021-02-03`. But wait, is `a_2020-13-40` a valid name? The name can contain anything (except newline). So `a_2020-13-40` is a valid name. And the date is `2021-02-03`, valid. So this is a snapshot with name `a_2020-13-40`.

But the greedy match: `^(.+)_([0-9]{4})-([0-9]{2})-([0-9]{2})\.tar\.gz$`. The `.+` would try to match `a_2020-13-40_2021-02-03` (everything up to `.tar.gz`), then backtrack. It needs `_YYYY-MM-DD.tar.gz` after `.+`. The last position where this works: after `a_2020-13-40`, we have `_2021-02-03.tar.gz`. So name = `a_2020-13-40`, date = `2021-02-03`. 

But wait, could it match name = `a` and date = `2020-13-40`? Only if `2020-13-40` is a valid date format (4-2-2 digits) AND followed by `_YYYY-MM-DD.tar.gz`. But `2020-13-40.tar.gz` — after `2020-13-40` we have `_2021...`, not `.tar.gz`. So no. The greedy match correctly finds the last date.

Actually, hold on. Let me reconsider. The regex needs `\.tar\.gz$` at the very end. So the date must be immediately before `.tar.gz`. The only place `.tar.gz` appears is at the end. So the date is the `_YYYY-MM-DD` immediately before `.tar.gz`. The greedy `.+` matches everything before that. So name = everything before the last `_YYYY-MM-DD` that precedes `.tar.gz`. Since `.tar.gz` only appears once (at the end), the date is uniquely determined as the `_YYYY-MM-DD` right before `.tar.gz`. 

Wait, unless `.tar.gz` appears in the name. Like name = `foo.tar.gz`, base = `foo.tar.gz_2021-02-03.tar.gz`. Hmm, then `.tar.gz` appears twice. The regex `^(.+)_([0-9]{4})-([0-9]{2})-([0-9]{2})\.tar\.gz$`. The `.+` is greedy, matches `foo.tar.gz_2021-02-03`? No wait, it needs `_YYYY-MM-DD.tar.gz` after. Let me think. The string is `foo.tar.gz_2021-02-03.tar.gz`. The regex needs to end with `_YYYY-MM-DD.tar.gz`. The suffix `_2021-02-03.tar.gz` matches. So `.+` = `foo.tar.gz`, date = `2021-02-03`. Name = `foo.tar.gz`. That's a valid name (contains dots). Good.

But greedy matching: `.+` first matches the whole string, backtracks. The last `_YYYY-MM-DD.tar.gz` match... there's only one `.tar.gz` at the very end. So date = `2021-02-03`, name = `foo.tar.gz`. Correct.

OK so the regex approach works. Let me also make sure the date is a valid calendar date.

### Grouping

Group by name. For each name, collect the list of (date, filename).

I'll use associative arrays. But bash associative arrays with arbitrary keys (names with special chars) — keys can be arbitrary strings. Let me use an associative array mapping name -> list of dates. But I also need to map date+name back to filename, and I need to preserve filenames for output.

Let me think about data structures:
- `names`: list of unique names.
- For each name, a list of snapshots, each with date and filename.

Since a name can appear multiple times (different dates), and I need to sort by date, let me store for each name an array of "date|filename" or similar. But filenames can contain `|`? The spec says name never contains a newline, but could contain `|`. Hmm. Let me use a delimiter that can't appear. Filenames can't contain `/` (well, they can't contain `/` in the base name since that's the path separator... actually the base name can't contain `/`). Filenames can't contain null byte. Filenames can't contain newline (per spec, name never contains newline; and it's a filename in a directory so no newline... well actually filenames CAN contain newlines on Unix, but the spec says the name never contains a newline).

Wait, the spec says "it never contains a newline". So the name part doesn't contain a newline. But could the filename (which is name + date suffix) contain a newline? The name doesn't, and the date suffix doesn't, so the whole filename doesn't contain a newline. Good. So I can use newline as a delimiter safely for storing lists.

Hmm, but actually, let me reconsider. Filenames in general can contain newlines on Unix. But the spec explicitly says the name never contains a newline. And the date suffix is fixed. So the snapshot filenames never contain newlines. Good. So I can use newline-separated storage.

But to be safe with reading, let me use null-delimited where possible.

Let me design:

I'll maintain:
- An associative array `group_members[name]` = newline-separated list of `date<TAB>filename`? But filename could contain tab. Hmm. Let me think.

Actually, let me reconsider. I need to:
1. Group snapshots by name.
2. For each group, sort by date descending.
3. Apply retention rules.
4. Output keep/delete per filename, sorted by filename in byte order.

Let me store snapshots in a way that's easy to process. Since filenames can contain almost anything except newline and null, let me use null-delimited records.

Approach: For each snapshot, I compute a sort key and store it. Let me create records like: `name \t date \t filename \0`? But name and filename can contain tab. Hmm.

Actually, let me think differently. The date is always in `YYYY-MM-DD` format (10 chars). The filename is `name_date.tar.gz`. So I can derive the date from the filename's last 21 characters (`_YYYY-MM-DD.tar.gz` is 1 + 10 + 7 = 18 chars... wait `_YYYY-MM-DD.tar.gz`: `_` (1) + `YYYY-MM-DD` (10) + `.tar.gz` (7) = 18 chars). And the name is everything before that.

So actually, I don't need to store name and date separately. I can store just the filename, and derive name and date from it.

For grouping, I need the name. For sorting within a group, I need the date.

Let me store snapshots as null-delimited filenames in an array. Then process.

Actually, let me think about the overall flow:

1. Collect all snapshot filenames into an array `snaps` (null-delimited from find).
2. For each snapshot, extract name and date.
3. Group by name.
4. For each group, apply retention, mark each snapshot as keep or delete.
5. Sort all snapshots by filename (byte order), output keep/delete.

Let me use associative arrays:
- `declare -A name_of` : filename -> name
- `declare -A date_of` : filename -> date
- `declare -A group` : name -> space/newline separated list of filenames

Hmm, but iterating. Let me think.

Alternative cleaner approach: 

Let me collect all snapshots. For each, compute name and date. Store in parallel arrays or in a single structure.

Since bash is limited, let me use this approach:

```bash
declare -A snap_name      # filename -> name
declare -A snap_date      # filename -> date
declare -A group_list     # name -> list of filenames (newline separated)
```

Wait, but I want to be careful. Let me just build a list of records and sort.

Let me use a different approach that avoids complex data structures. Since I need to sort by filename at the end anyway, let me:

1. Read all snapshot filenames (null-delimited).
2. For each, compute name and date.
3. Store records in an array as `name \x1f date \x1f filename`? Using a separator unlikely to appear. But name could contain anything except newline. Hmm, `\x1f` (unit separator) is unlikely but possible in theory. But the spec says name can contain spaces, underscores, dots, glob chars, start with `-` or `.`. It doesn't say it can contain arbitrary bytes. Let me re-read.

"`<name>` may contain spaces, underscores, dots, glob characters such as `*` and `[`, and may start with `-` or `.`; it never contains a newline."

So the name can contain: spaces, underscores, dots, glob chars (`*`, `[`, etc.), and can start with `-` or `.`. It never contains a newline. The phrase "such as" suggests the list is not exhaustive. So the name could contain other characters too, but not a newline.

Hmm, so I can't assume a specific separator is safe except newline and null.

Since the name never contains a newline, I can use newline as a record separator. And within a record, I need to separate name and date. But name could contain... hmm, could name contain a tab? The spec doesn't explicitly forbid it. Let me avoid tab as separator too.

Actually, the cleanest: since the date is always exactly `_YYYY-MM-DD.tar.gz` (18 chars) at the end, and name is everything before, I can store just the filename. To get the name, strip the last 18 chars. To get the date, take chars 18 from the end.

So I only need to store filenames. Let me store them newline-separated (since they can't contain newlines). Wait, but can a filename contain a newline? The spec says the name never contains a newline. The filename = name + `_YYYY-MM-DD.tar.gz`. So the filename never contains a newline. 

So I can store filenames newline-separated. But for grouping, I need to compute the name for each. Let me do that.

Let me structure:

```bash
# Read snapshot filenames
mapfile -d '' -t snaps < <(find "$dir" -maxdepth 1 -type f -print0)
```

Wait, `mapfile -d ''` reads null-delimited. Good. Then `snaps` is an array of filenames.

For each filename, compute name and date:
```bash
base="${fname##*/}"
if [[ "$base" =~ ^(.+)_([0-9]{4})-([0-9]{2})-([0-9]{2})\.tar\.gz$ ]]; then
    name="${BASH_REMATCH[1]}"
    date="${BASH_REMATCH[2]}-${BASH_REMATCH[3]}-${BASH_REMATCH[4]}"
    # validate date
    if validate_date "$date"; then
        # it's a snapshot
    fi
fi
```

Wait, but `find "$dir" -maxdepth 1 -type f` gives full paths like `/path/to/dir/file.tar.gz`. The `base` extraction `${fname##*/}` gives the filename. But if `dir` is `.` then `.`/file... Actually `find . -maxdepth 1` gives `./file`. `${fname##*/}` gives `file`. Good.

Hmm, but the spec says output the file name without DIR. So if dir is `/foo/bar`, and file is `/foo/bar/baz_2021-01-01.tar.gz`, output `baz_2021-01-01.tar.gz`. So I strip the dir prefix. Since `find "$dir"` produces paths starting with `$dir/`, I can strip that prefix, OR just use the basename. But what if `dir` has a trailing slash? `find /foo/bar/ -maxdepth 1` gives `/foo/bar/file` (find normalizes? Actually `find /foo/bar/` gives `/foo/bar/file`? Let me think. `find /foo/bar/ -maxdepth 1 -type f` gives `/foo/bar/file`. The trailing slash is handled. So basename works.

Actually, to be safe and to produce "file name without DIR", let me just use the basename. The basename of the full path. That gives the filename without any DIR prefix. 

But wait, there's a subtlety: what if two different files have the same basename? No, they're in the same directory, so basenames are unique. Good.

So output filename = basename.

Now, grouping. Let me build:
- A list of valid snapshots: each is (name, date, filename).
- Group by name.

Let me use associative arrays keyed by filename:
```bash
declare -A snap_date   # filename -> date string
declare -A snap_name   # filename -> name
```

And a way to list unique names and their members.

```bash
declare -A seen_name
declare -a all_names
declare -A members       # name -> newline-separated filenames
```

For each valid snapshot:
```bash
snap_date["$fname"]="$date"
snap_name["$fname"]="$name"
if [[ -z "${seen_name[$name]+x}" ]]; then
    seen_name[$name]=1
    members[$name]="$fname"
else
    members[$name]="${members[$name]}"$'\n'"$fname"
fi
```

Hmm wait, but filename could contain newline? No, we established it can't. But it could contain other chars. Using newline as separator in `members` is fine since filenames don't contain newlines.

But wait, there's another subtlety. Filenames could contain `=`. In associative array assignment `snap_date["$fname"]="$date"`, the key `"$fname"` is fine as long as it's quoted. Yes.

Now for each group (each name in `members`), apply retention.

For a given name, I have a newline-separated list of filenames. For each filename, I know the date (from `snap_date`).

Let me sort the group's filenames by date descending. Since dates are `YYYY-MM-DD`, I can sort by date. Let me create a list of `date filename` and sort.

Actually, let me build a sortable representation. For each filename in the group, I have date and filename. I want to sort by date descending, and within the same date... well, can two snapshots have the same name and same date? That would mean two files with the same name and same date but... the filename is `name_date.tar.gz`, which would be identical. But filenames in a directory are unique. So no two snapshots in a group have the same filename. And same name + same date = same filename. So each (name, date) is unique within a group. Good. So no ties.

Wait, unless... two different names could produce the same filename? No, filename = name + date suffix, so same filename implies same name and date. So within a group (same name), all dates are distinct. Good.

So sorting by date descending gives a total order.

Let me sort the group. I'll create lines `date<TAB>filename`? But filename could contain tab. Hmm. Let me sort differently.

Since date is fixed 10 chars and I want to sort by date, let me sort by the full filename? No, because name is fixed within a group, sorting by filename is equivalent to sorting by date (since filename = name + date + suffix, and name+suffix are... wait suffix is `_YYYY-MM-DD.tar.gz` which contains the date, so it's not fixed). Hmm.

Wait, filename = name + `_` + YYYY-MM-DD + `.tar.gz`. Within a group, name is fixed. So filename = name + `_` + date + `.tar.gz`. Since name and `_` and `.tar.gz` are fixed, sorting filenames lexicographically is equivalent to sorting by date. Because the only varying part is the date (10 chars, fixed width). So lexicographic sort of filenames = chronological sort of dates. 

So I can sort the group's filenames lexicographically (byte order, LC_ALL=C) to get chronological order. Then reverse for descending.

Wait, is that right? filename = name + `_` + YYYY-MM-DD + `.tar.gz`. The date is at a fixed position (after name). Since all filenames in the group share the same prefix `name_` and same suffix `.tar.gz`, comparing two filenames is comparing the date portions. And YYYY-MM-DD sorts lexicographically = chronologically. So yes, lexicographic sort of filenames within a group = chronological sort. 

But careful: byte order sort (LC_ALL=C). The date chars are ASCII digits and dashes, so byte order = numeric order here. Good.

So for each group:
1. Get the list of filenames.
2. Sort them in ascending byte order (LC_ALL=C): this is chronological ascending.
3. For daily: keep the N newest = last N in ascending order = first N in descending order.
4. For weekly: iterate from newest (descending), track weeks, keep newest of each of the N most recent weeks.
5. For monthly: same with months.

Let me implement.

For each group, I'll compute a set of "keep" filenames.

```bash
# filenames sorted ascending (chronological)
mapfile -t sorted < <(printf '%s\n' "${member_list[@]}" | LC_ALL=C sort)
```

Wait, `member_list` is newline-separated. Let me convert to array. Actually, I stored members as newline-separated string. Let me read it into an array:
```bash
mapfile -t members_arr <<< "${members[$name]}"
```
But `<<<` adds a trailing newline and mapfile handles it. Actually `mapfile -t members_arr <<< "$str"` — the here-string appends a newline, and mapfile reads lines. Since the last element has no trailing newline in `$str`... hmm, `<<<` adds exactly one newline at the end. So if `$str` = "a\nb\nc", the here-string is "a\nb\nc\n", and mapfile reads a, b, c. Good. But if `$str` contains a trailing newline already... it shouldn't since I built it with `$'\n'` joins without trailing.

Actually, let me just use the null-delimited approach from find and keep an array per group. Let me reconsider the data structure.

Alternative: Instead of newline-separated strings, let me keep an array of arrays. But bash doesn't have nested arrays easily. I can use nameref or just process groups one at a time.

Hmm, let me reconsider. Let me store, for each snapshot, an index, and group indices by name.

Actually, let me just use the newline-separated approach but be careful. Since filenames don't contain newlines, it's safe.

Let me restructure the whole thing more cleanly:

```bash
#!/usr/bin/env bash
set -u

err() {


Time is up. Stop thinking and write the final answer now.