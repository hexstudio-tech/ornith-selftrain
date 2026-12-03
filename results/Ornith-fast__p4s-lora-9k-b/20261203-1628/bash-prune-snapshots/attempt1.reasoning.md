Let me analyze this task carefully.

I need to write a Bash script `prune.sh` that deletes old backup snapshots according to a retention policy.

Let me break down the requirements:

## Usage
```
bash prune.sh [--dry-run] [--daily N] [--weekly N] [--monthly N] [--] DIR
```

## Snapshots
A snapshot is a regular file directly inside `DIR` (not in a subdirectory) named `<name>_YYYY-MM-DD.tar.gz`, where:
- `<name>` is not empty
- the date exists in the calendar
- `<name>` may contain spaces, underscores, dots, glob characters such as `*` and `[`, and may start with `-` or `.`
- it never contains a newline

Everything else in `DIR` (other files, directories, impossible dates such as `2026-02-30`) is never touched and never printed.

So I need to parse filenames matching `<name>_YYYY-MM-DD.tar.gz`. The tricky part is that `<name>` can contain `_`, so I need to figure out where the name ends and the date begins. The date format is fixed: `_YYYY-MM-DD.tar.gz`. So the date part is always `_` followed by 4 digits, `-`, 2 digits, `-`, 2 digits, `.tar.gz`.

So I can match the pattern: `^.*_[0-9]{4}-[0-9]{2}-[0-9]{2}\.tar\.gz$`. The `<name>` is everything up to the last `_YYYY-MM-DD.tar.gz`.

Wait, but `<name>` can contain `_`. So I need to find the last occurrence of the date pattern. Since the date pattern is fixed-length (always `_YYYY-MM-DD.tar.gz`), I can just strip the suffix `_YYYY-MM-DD.tar.gz`.

Actually, the date part is always exactly `_YYYY-MM-DD.tar.gz` which is 16 characters: `_` + 4 + 1 + 2 + 1 + 2 + `.` + `t` + `a` + `r` + `.` + `g` + `z`. Let me count: `_YYYY-MM-DD.tar.gz` = `_`(1) `YYYY`(4) `-`(1) `MM`(2) `-`(1) `DD`(2) `.`(1) `tar`(3) `.`(1) `gz`(2) = 1+4+1+2+1+2+1+3+1+2 = 18 characters.

So I can match with a regex: `^(.*)(_([0-9]{4})-([0-9]{2})-([0-9]{2})\.tar\.gz)$`. Using greedy `.*` will match the longest prefix, so `<name>` is everything up to the last `_YYYY-MM-DD.tar.gz`.

But wait, I need to validate that the date is real (e.g., `2026-02-30` is invalid). So I need to check the date is a valid calendar date.

## Retention
Snapshots with the same `<name>` form a group, and the policy applies to each group on its own. A snapshot is kept if at least one rule keeps it:

- `--daily N`: the N newest snapshots of the group;
- `--weekly N`: look at the N most recent ISO 8601 weeks (Monday to Sunday) that contain at least one snapshot of the group, and keep the newest snapshot of each;
- `--monthly N`: the same with calendar months.

Weeks and months without snapshots do not count towards N. A missing option counts as 0. All other snapshots of the group are deleted. With `--dry-run` nothing is deleted, but the output is the same.

Let me think about the rules:

### Daily
The N newest snapshots of the group. So sort by date descending, keep the first N.

### Weekly
Look at the N most recent ISO 8601 weeks that contain at least one snapshot of the group, and keep the newest snapshot of each.

ISO 8601 week: Monday to Sunday. Week 1 is the week containing the first Thursday of the year (or equivalently, the week containing January 4th). Let me recall the ISO 8601 week number algorithm.

For a given date, the ISO week number can be computed. The most recent N weeks that contain at least one snapshot. So I need to:
1. For each snapshot, compute its ISO week (e.g., 2024-W03 or just the week number with year).
2. Collect the distinct weeks that contain snapshots.
3. Sort them in descending order (most recent first).
4. Take the first N.
5. For each of those weeks, keep the newest snapshot.

Wait, "the N most recent ISO 8601 weeks that contain at least one snapshot". So we look at all weeks that have snapshots, sort them by recency, take the top N. Then for each of those weeks, keep the newest snapshot in that week.

### Monthly
Same with calendar months. So for each snapshot, compute its calendar month (YYYY-MM). Collect distinct months, sort descending, take top N, keep newest snapshot of each.

## Output
On standard output, one line per snapshot, `keep <file name>` or `delete <file name>` (the file name without `DIR`), sorted by file name in byte order (`LC_ALL=C`). Then a last line: `kept K, deleted D`. With no snapshots, only `kept 0, deleted 0` is printed. The exit status is 0.

## Invalid usage
In these cases print a message to standard error, print nothing to standard output, delete nothing and exit with status 2:

- an unknown option, or an option without its value;
- N is not made only of decimal digits (leading zeros are allowed: `08` is eight);
- all three counts are 0 (this would delete everything);
- `DIR` is missing, is not a directory, or there is more than one.

Options and `DIR` may come in any order. After `--`, every argument is a `DIR`, even if it starts with `-`.

Let me now think about the implementation.

### Argument parsing

I'll use a loop to parse arguments. Let me handle `--` specially: after `--`, everything is a DIR.

```bash
#!/usr/bin/env bash

set -u

daily=0
weekly=0
monthly=0
dry_run=0
dirs=()

while [[ $# -gt 0 ]]; do
    arg="$1"
    if [[ "$arg" == "--" ]]; then
        # everything after is a DIR
        shift
        while [[ $# -gt 0 ]]; do
            dirs+=("$1")
            shift
        done
        break
    fi
    case "$arg" in
        --dry-run)
            dry_run=1
            shift
            ;;
        --daily)
            if [[ $# -lt 2 ]]; then
                echo "error: --daily requires an argument" >&2
                exit 2
            fi
            daily="$2"
            shift 2
            ;;
        --weekly)
            if [[ $# -lt 2 ]]; then
                echo "error: --weekly requires an argument" >&2
                exit 2
            fi
            weekly="$2"
            shift 2
            ;;
        --monthly)
            if [[ $# -lt 2 ]]; then
                echo "error: --monthly requires an argument" >&2
                exit 2
            fi
            monthly="$2"
            shift 2
            ;;
        --*)
            echo "error: unknown option: $arg" >&2
            exit 2
            ;;
        *)
            # This is a DIR (before --)
            dirs+=("$arg")
            shift
            ;;
    esac
done
```

Wait, but I need to be careful. Before `--`, an argument that doesn't start with `-` is a DIR. But what about an argument that starts with `-` but isn't a known option? That's an unknown option error. Let me reconsider.

Actually, the case statement handles `--*` as unknown option. But `--dry-run` etc. are matched first. Let me make sure the order is right. In bash case, the first matching pattern wins. So `--dry-run` matches `--dry-run` first, then `--daily` etc. Then `--*` catches other options starting with `--`. But what about single-dash options like `-x`? The task says "an unknown option". Let me handle any argument starting with `-` that isn't recognized.

Hmm, but a DIR could theoretically start with `-`? No — "After `--`, every argument is a `DIR`, even if it starts with `-`." This implies that before `--`, arguments starting with `-` are options. So before `--`, anything starting with `-` is treated as an option (and if unknown, error).

Let me refine:

```bash
case "$arg" in
    --dry-run)
        dry_run=1
        shift
        ;;
    --daily)
        ...
    --weekly)
        ...
    --monthly)
        ...
    --)
        # handled before the case
    --*)
        echo "error: unknown option: $arg" >&2
        exit 2
        ;;
    -*)
        echo "error: unknown option: $arg" >&2
        exit 2
        ;;
    *)
        dirs+=("$arg")
        shift
        ;;
esac
```

Actually `--*` and `-*` can be combined as `-*`. But `--dry-run` starts with `-` too. Since case matches first pattern, `--dry-run` is fine. Let me use `-*` for the catch-all unknown option (but it must come after the specific ones).

Wait, but there's a subtlety. What if someone passes `-` alone (a single dash)? That's `-*`? No, `-` alone doesn't match `-*` because `-*` requires at least one more character. Hmm, actually `-*` matches `-` followed by zero or more characters, so `-` alone matches `-*`. Actually in glob, `*` matches zero or more characters, so `-*` matches `-` and `-x` etc. So `-` alone would match `-*` and be treated as unknown option. That's probably fine.

Let me reconsider the whole flow. Let me put `--` handling before the case.

### Validation

After parsing:
- Validate that daily, weekly, monthly are all digits (only decimal digits, leading zeros allowed).
- If any is not digits, error exit 2.
- If all three are 0, error exit 2.
- If DIR is missing, not a directory, or more than one, error exit 2.

```bash
for n in "$daily" "$weekly" "$monthly"; do
    if [[ ! "$n" =~ ^[0-9]+$ ]]; then
        echo "error: N must be made only of digits" >&2
        exit 2
    fi
done

if [[ "$daily" -eq 0 && "$weekly" -eq 0 && "$monthly" -eq 0 ]]; then
    echo "error: all counts are 0" >&2
    exit 2
fi

if [[ ${#dirs[@]} -eq 0 ]]; then
    echo "error: DIR is missing" >&2
    exit 2
fi

if [[ ${#dirs[@]} -gt 1 ]]; then
    echo "error: more than one DIR" >&2
    exit 2
fi

dir="${dirs[0]}"

if [[ ! -d "$dir" ]]; then
    echo "error: DIR is not a directory" >&2
    exit 2
fi
```

Wait, the validation order matters for which error message is printed, but the task doesn't specify exact messages, just "print a message to standard error". So I have flexibility. But I should be careful about the order of checks. Let me think about what order makes sense.

Actually, let me reconsider. The task says "N is not made only of decimal digits". So I validate N is digits. But what if N is empty? Like `--daily ""`? Then `daily=""`. The regex `^[0-9]+$` requires at least one digit, so empty fails. Good.

Hmm, but wait — what about `--daily` being the last argument with no value? I handle that in parsing (check `$# -lt 2`). Good.

### Finding snapshots

Now I need to find all snapshots in `DIR`. I need to:
1. List regular files directly in `DIR` (not subdirectories).
2. For each, check if it matches the snapshot pattern.
3. Extract `<name>` and the date.
4. Validate the date is a real calendar date.

To list files directly in DIR, I can use a glob or `find`. Since filenames can contain spaces and special characters, I need to be careful. Let me use `find` with `-maxdepth 1 -type f`.

Actually, using `find` and reading null-delimited is safest:

```bash
while IFS= read -r -d '' file; do
    ...
done < <(find "$dir" -maxdepth 1 -type f -print0)
```

But `find` might have issues with the order. I'll sort later anyway.

For each file, I get the basename. Let me extract the basename. Since `find` gives the full path, I can use `${file##*/}`.

Then match against the regex:
```bash
if [[ "$base" =~ ^(.*)(_([0-9]{4})-([0-9]{2})-([0-9]{2})\.tar\.gz)$ ]]; then
    name="${BASH_REMATCH[1]}"
    year="${BASH_REMATCH[3]}"
    month="${BASH_REMATCH[4]}"
    day="${BASH_REMATCH[5]}"
    # name must not be empty
    if [[ -z "$name" ]]; then
        continue
    fi
    # validate date
    ...
fi
```

Wait, the regex `^(.*)(_([0-9]{4})-([0-9]{2})-([0-9]{2})\.tar\.gz)$`. The `.*` is greedy, so it matches as much as possible. But there's a subtlety: what if the name itself contains something that looks like a date? E.g., `foo_2024-01-01_2024-02-02.tar.gz`. The greedy match would take `name = foo_2024-01-01` and date = `2024-02-02`. That's correct because the date is the last `_YYYY-MM-DD.tar.gz`.

But what about validation of the date? I need to check that the date is a real calendar date. `2026-02-30` is invalid. I can use `date` command:

```bash
if ! date -d "$year-$month-$day" >/dev/null 2>&1; then
    continue
fi
```

But `date -d` might accept things like `2026-02-30` and roll over? Let me think. GNU `date -d "2026-02-30"` — actually GNU date would reject `2026-02-30` because February 30 doesn't exist. Let me verify. Actually, GNU date does validate: `date -d "2026-02-30"` gives an error "invalid date". Yes.

But wait, there's a subtlety with `date -d`. It might interpret the string in different ways. Let me use a more robust approach. Actually, `date -d "YYYY-MM-DD"` should work for validation. But there could be edge cases. Let me think about using `date -d "$year-$month-$day" +%Y-%m-%d` and checking it round-trips.

Actually, a cleaner approach: use `date -d "$year-$month-$day" +%Y-%m-%d 2>/dev/null` and compare to the input. If it matches, the date is valid.

```bash
normalized=$(date -d "$year-$month-$day" +%Y-%m-%d 2>/dev/null) || continue
if [[ "$normalized" != "$year-$month-$day" ]]; then
    continue
fi
```

This ensures the date is valid and normalizes it. But actually for our purposes, we just need to know if it's valid. The round-trip check handles the rollover case (e.g., `2024-02-30` would normalize to `2024-03-01`, which doesn't match, so we skip).

Hmm wait, but there's a concern: does GNU date accept `2024-02-30`? Let me think... Actually I recall GNU date does reject invalid dates. Let me just use the round-trip check to be safe.

Actually, let me reconsider. There's a subtle issue: `date -d "2024-02-30"`. I believe GNU date gives: "date: invalid date '2024-02-30'". So the `|| continue` handles it. But to be extra safe, the round-trip check is good.

Now, I also need the ISO week number for the weekly rule. I can compute it with `date -d "$year-$month-$day" +%G-W%V`. `%G` is the ISO 8601 year, `%V` is the ISO 8601 week number. This gives something like `2024-W03`.

For the monthly rule, I need `YYYY-MM`, which is just `$year-$month`.

Let me store for each snapshot: name, date string, ISO week, month, and the basename.

### Grouping

I need to group by `<name>`. Then apply the policy to each group.

Let me think about data structures. Bash associative arrays can help. Let me store snapshots in arrays.

Actually, this is getting complex. Let me think about a clean approach.

For each snapshot, I have:
- `name` (the group key)
- `date` (YYYY-MM-DD)
- `week` (ISO week, e.g., 2024-W03)
- `month` (YYYY-MM)
- `base` (basename for output)

I need to group by name. For each group, apply the three rules and determine keep/delete.

Let me use associative arrays keyed by name to collect the snapshots. But a name could contain special characters. Associative array keys can be arbitrary strings in Bash (including spaces, etc.), so that's fine. But they can't contain... actually they can contain almost anything. Let me check: bash associative array keys can be any string. Yes.

Hmm, but there's a subtlety with `declare -A`. Let me think.

Actually, let me store all snapshots in a single structure and process them. Let me use parallel arrays:

```bash
names=()
dates=()
weeks=()
months=()
bases=()
```

Then group by name. To group, I can iterate and for each unique name, collect indices.

Alternatively, I can build a list of "name<TAB>index" and sort. But names can contain tabs? The task says name never contains a newline, but could contain tabs? Hmm, "may contain spaces, underscores, dots, glob characters such as `*` and `[`". It doesn't mention tabs explicitly, but to be safe, I should avoid using tab as a delimiter if tabs could appear. Actually, since names can contain arbitrary characters except newline, I should be careful. Let me use null delimiters where possible.

Let me think of a cleaner approach. Since I need to group by name and then sort within groups, maybe I should:

1. Collect all snapshots into an array of records.
2. For each group (unique name), determine which snapshots to keep.

Let me use an associative array to map name -> list of indices (newline or null separated). Actually, let me store the indices.

Hmm, this is getting complicated. Let me think about using a different strategy.

Alternative approach: Process each unique name. To get unique names, I can collect all names, sort -u, then for each name, find matching snapshots.

But names can contain newlines? No, the task says "it never contains a newline". So I can use newline as a delimiter for names! Great.

So:
1. Collect all valid snapshots with their name, date, week, month, base.
2. Get unique names (newline-separated, sort -u).
3. For each unique name, find all snapshots with that name, apply policy.

But matching snapshots by name requires care. Let me store snapshots in arrays indexed 0..n-1, and for each unique name, iterate over all snapshots and pick those with matching name.

Actually, that's O(n * unique_names) which could be slow but probably fine for this task.

Let me think about a cleaner way. Let me build an array where each element is a record. I'll use a delimiter that can't appear in the data. Since names can't contain newlines, and dates/weeks/months are fixed format, I can use newline to separate records and some other delimiter within a record.

Wait, but within a record I have name, date, week, month, base. The name can contain anything except newline. The base is the same as name + date suffix. So base also can't contain newline. date, week, month are safe.

Let me use a format like: `name \t date \t week \t month \t base` but tab could be in name. Hmm.

Actually, let me reconsider. Since I need to sort by byte order for output, and group by name, let me think about what's cleanest.

Let me use a approach where I store each snapshot as a line in a temp structure, but I need to handle the name specially.

Actually, here's an idea. Let me store snapshots in parallel arrays. Then to group, I create an index sorted by (name, date descending). Then I can process groups.

Let me think about sorting. I want to sort snapshots by name (byte order) and within each group by date descending. 

Hmm, let me use `sort` with null delimiters? That's tricky with multiple fields.

Let me step back and think about a simpler, robust approach.

Since names can't contain newlines, I can process name by name. Let me:

1. Build a list of valid snapshots. For each, output a line: `name` (just the name). Collect into an array `all_names`.
2. Get unique sorted names: `printf '%s\n' "${all_names[@]}" | LC_ALL=C sort -u`.
3. For each unique name, collect the matching snapshots.

But step 3 requires matching. Let me store snapshots in arrays and filter.

Actually, let me reconsider. Let me just store all snapshot data in a single array of records, where each record is a line with fields separated by a control character that won't appear. 

What control characters can't appear? The name can contain any character except newline. So newline is the only guaranteed-safe delimiter for names. But I have multiple fields per record.

Hmm. Let me think differently. 

What if I store records where the name is last? No, name can contain anything except newline, so if name is last in a line, the rest of the line before name is safe fields.

Record format: `date \t week \t month \t base \t name`? No, base and name can contain tabs.

OK here's another idea. Since I need to group by name and the name is the tricky part, let me just do the grouping in Bash using associative arrays.

```bash
declare -A group_indices
# group_indices[name] = space-separated list of indices
```

But names can contain spaces, so space-separated indices within the value is fine (indices are numbers). The key is the name. Let me build this:

```bash
for i in "${!bases[@]}"; do
    name="${names[$i]}"
    if [[ -v group_indices["$name"] ]]; then
        group_indices["$name"]+=" $i"
    else
        group_indices["$name"]="$i"
    fi
done
```

Wait, `-v` with associative array and special key... `[[ -v group_indices["$name"] ]]`. Hmm, the quoting might be tricky. Let me use a different check:

```bash
if [[ -n "${group_indices[$name]+x}" ]]; then
    group_indices["$name"]+=" $i"
else
    group_indices["$name"]="$i"
fi
```

`${group_indices[$name]+x}` — if the key is set, expands to `x`, else empty. This works for associative arrays with arbitrary string keys. Good.

Then for each unique name (keys of group_indices), I get the indices, and process.

To iterate over keys: `for name in "${!group_indices[@]}"; do ... done`.

Now, for each group, I have a list of indices. I need to:
1. Sort the snapshots in the group by date descending (newest first).
2. Apply daily rule: keep first N_daily.
3. Apply weekly rule: compute ISO week for each, find N most recent distinct weeks, keep newest of each.
4. Apply monthly rule: compute month for each, find N most recent distinct months, keep newest of each.
5. A snapshot is kept if any rule keeps it.

Let me think about how to sort by date descending within a group. The dates are YYYY-MM-DD, which sort lexicographically = chronologically. So I can sort the indices by their date descending.

Let me create a sortable list. For each index in the group, I have the date. I want to sort indices by date descending. 

I can build lines like `date index` and sort. But index is a number, date is safe. Let me do:

```bash
# For the group, collect "date<TAB>index" lines
mapfile -t sorted < <(
    for i in ${group_indices[$name]}; do
        printf '%s\t%s\n' "${dates[$i]}" "$i"
    done | LC_ALL=C sort -r
)
```

Wait, sort -r sorts descending. Since date is YYYY-MM-DD and index is a number, sorting by the whole line descending... but the index is after the tab. Hmm, if two dates are equal (can two snapshots have the same name and date? Possibly, but unlikely; let me assume dates within a group are distinct... actually they might not be). Let me sort primarily by date. Using `sort -r` on `date\tindex` lines: it sorts by the whole line. Since date comes first and is fixed width, it sorts by date first, then by index. That's fine. Descending order gives newest first.

Actually, I realize I should double check: can two snapshots have the same name and same date? The task doesn't forbid it. If they do, they're both in the same week and month, so the rules would keep both (daily keeps N newest, if N>=2 both kept; weekly keeps newest of the week which is one of them... hmm). This is an edge case. Let me not worry too much but handle it reasonably. Actually if two have the same date, "the newest snapshot of each week" — which one? Ambiguous. Let me just keep both if they tie? Or keep one? The task says "keep the newest snapshot of each". If there's a tie, it's ambiguous. Let me handle by keeping all that tie for newest? Hmm.

Actually, let me reconsider. Let me not overthink. For weekly, I find the N most recent weeks, then for each such week, keep the newest snapshot. If there are ties for newest in a week, I'll keep... let me keep the first one encountered (or all). Let me think about what's most sensible. I'll keep the newest; if tie, I'll keep all tied ones to be safe? Or just one? 

Hmm, let me think about the daily rule too: "the N newest snapshots". If there's a tie at the boundary, ambiguous. Let me just keep the first N after sorting. For sorting stability, I'll sort by date desc and keep a deterministic order.

Let me not overthink ties. I'll assume dates within a group are distinct for the main logic, but handle ties gracefully by being deterministic.

Actually, let me reconsider the whole approach to make it cleaner. Let me sort all snapshots in a group by date descending, then:

**Daily**: keep indices[0 .. N_daily-1] (the first N_daily in the sorted list).

**Weekly**: 
- Get distinct weeks from the group, sorted descending (most recent first).
- Take first N_weekly distinct weeks.
- For each such week, find the newest snapshot (first in date-sorted order) with that week, and keep it.

**Monthly**: same with months.

Let me implement weekly:
```bash
# distinct weeks sorted descending
mapfile -t weeks_desc < <(
    for i in ${group_indices[$name]}; do
        printf '%s\n' "${weeks[$i]}"
    done | LC_ALL=C sort -u -r
)
# take first N_weekly
for ((w=0; w<N_weekly && w<${#weeks_desc[@]}; w++)); do
    target_week="${weeks_desc[$w]}"
    # find newest snapshot with this week
    for i in ${sorted_indices[@]}; do  # sorted_indices is date-desc
        if [[ "${weeks[$i]}" == "$target_week" ]]; then
            keep[$i]=1
            break
        fi
    done
done
```

Wait, I need sorted_indices sorted by date descending. Let me compute that once per group.

Similarly for monthly.

Let me define keep as an associative array: `keep[index]=1` for snapshots to keep.

At the end, for each snapshot, if keep[index] is set, it's "keep", else "delete".

Let me now think about the overall structure.

```bash
#!/usr/bin/env bash

set -u

# ... parse args ...
# ... validate ...

# Collect snapshots
names=()
dates=()
weeks=()
months=()
bases=()

while IFS= read -r -d '' file; do
    base="${file##*/}"
    if [[ "$base" =~ ^(.*)(_([0-9]{4})-([0-9]{2})-([0-9]{2})\.tar\.gz)$ ]]; then
        name="${BASH_REMATCH[1]}"
        year="${BASH_REMATCH[3]}"
        month="${BASH_REMATCH[4]}"
        day="${BASH_REMATCH[5]}"
        [[ -z "$name" ]] && continue
        # validate date
        norm=$(date -d "$year-$month-$day" +%Y-%m-%d 2>/dev/null) || continue
        [[ "$norm" == "$year-$month-$day" ]] || continue
        week=$(date -d "$year-$month-$day" +%G-W%V 2>/dev/null)
        month_str="$year-$month"
        names+=("$name")
        dates+=("$year-$month-$day")
        weeks+=("$week")
        months+=("$month_str")
        bases+=("$base")
    fi
done < <(find "$dir" -maxdepth 1 -type f -print0)
```

Wait, there's an issue. The regex `^(.*)(_([0-9]{4})-([0-9]{2})-([0-9]{2})\.tar\.gz)$`. The `.*` is greedy. But consider a filename like `foo.tar.gz` (no date). It won't match because there's no `_YYYY-MM-DD`. Good. Consider `_2024-01-01.tar.gz` — name would be empty, so we skip. Good.

Consider `a_b_2024-01-01.tar.gz` — greedy `.*` matches `a_b`, date `2024-01-01`. Good.

Consider a filename with the date pattern but invalid name... handled.

Now, one concern: the regex uses `.` which in bash regex matches any char except newline. Since names don't contain newlines, fine. And `.*` is greedy. Good.

But wait, there's a subtle issue with `tar.gz` — the `.` in `.tar.gz` needs escaping in regex. I have `\.tar\.gz`. Good.

Also, the regex requires the file to end with `.tar.gz`. Good.

Now, about `date -d`. Let me make sure GNU date is available (task says GNU coreutils). `date -d` is a GNU extension. Good.

Now, potential issue: `date -d "$year-$month-$day"`. If year is like `0000`, is that valid? Probably date handles it. Let me not worry.

Hmm, wait. There's a subtle issue with `date -d` and the round-trip. Consider `2024-02-29`. 2024 is a leap year, so Feb 29 is valid. `date -d "2024-02-29" +%Y-%m-%d` = `2024-02-29`. Round-trips. Good. Consider `2023-02-29`. Not a leap year. `date -d "2023-02-29"` → error. So `|| continue`. Good. Consider `2024-02-30` → error or rollover? Let me check: GNU date `date -d "2024-02-30"` → "date: invalid date '2024-02-30'". So error, `|| continue`. Good.

Actually wait, I'm not 100% sure GNU date rejects `2024-02-30`. Let me think... I believe it does reject it. But even if it rolls over, the round-trip check catches it. So I'm safe either way.

Hmm, actually, let me reconsider. Does GNU date roll over or reject? I recall that GNU date rejects out-of-range dates like `2024-02-30`. Let me just rely on the round-trip check to be safe.

Now let me think about the grouping and processing.

```bash
declare -A group_indices
for i in "${!bases[@]}"; do
    name="${names[$i]}"
    if [[ -n "${group_indices[$name]+x}" ]]; then
        group_indices["$name"]+=" $i"
    else
        group_indices["$name"]="$i"
    fi
done
```

Then process each group:

```bash
declare -A keep
for name in "${!group_indices[@]}"; do
    indices=(${group_indices[$name]})  # split by space
    # sort indices by date descending
    mapfile -t sorted < <(
        for i in "${indices[@]}"; do
            printf '%s\t%s\n' "${dates[$i]}" "$i"
        done | LC_ALL=C sort -r
    )
    # extract sorted indices
    sorted_indices=()
    for line in "${sorted[@]}"; do
        sorted_indices+=("${line##*$'\t'}")
    done
    # Daily rule
    N=$daily
    for ((k=0; k<N && k<${#sorted_indices[@]}; k++)); do
        keep["${sorted_indices[$k]}"]=1
    done
    # Weekly rule
    if (( weekly > 0 )); then
        mapfile -t weeks_desc < <(
            for i in "${indices[@]}"; do
                printf '%s\n' "${weeks[$i]}"
            done | LC_ALL=C sort -u -r
        )
        limit=$(( weekly < ${#weeks_desc[@]} ? weekly : ${#weeks_desc[@] })
        for ((w=0; w<limit; w++)); do
            target_week="${weeks_desc[$w]}"
            for i in "${sorted_indices[@]}"; do
                if [[ "${weeks[$i]}" == "$target_week" ]]; then
                    keep["$i"]=1
                    break
                fi
            done
        done
    fi
    # Monthly rule
    if (( monthly > 0 )); then
        mapfile -t months_desc < <(
            for i in "${indices[@]}"; do
                printf '%s\n' "${months[$i]}"
            done | LC_ALL=C sort -u -r
        )
        limit=$(( monthly < ${#months_desc[@] ? monthly : ${#months_desc[@]} ))
        for ((m=0; m<limit; m++)); do
            target_month="${months_desc[$m]}"
            for i in "${sorted_indices[@]}"; do
                if [[ "${months[$i]}" == "$target_month" ]]; then
                    keep["$i"]=1
                    break
                fi
            done
        done
    fi
done
```

Wait, there's a subtle issue with `indices=(${group_indices[$name]})`. This splits by IFS (whitespace). But indices are just numbers separated by spaces, so this is fine. Good.

But there's a concern: `for i in "${indices[@]}"` — indices are numbers, fine.

Now, the daily rule: keep first N in date-desc order. Good.

Now, one concern: the daily rule uses `N=$daily`. But `daily` could be a large number with leading zeros like `08`. `(( k < N ))` — arithmetic context handles leading zeros? In bash arithmetic, `08` is interpreted as octal! That's a problem. `(( 08 ))` gives an error "value too great for base". 

Hmm, wait. Let me reconsider. The task says leading zeros are allowed and `08` is eight. So `daily="08"`. In arithmetic context `(( daily > 0 ))`, bash would try to interpret `08` as octal and fail. I need to force base-10 interpretation.

I can use `10#$daily` to force base 10: `(( 10#$daily > 0 ))`. But `10#08` = 8. Good. And `10#008` = 8. Good.

But wait, what about very large numbers? `10#` with a huge number... bash arithmetic is 64-bit. Should be fine for reasonable N.

Let me use `10#` everywhere I do arithmetic on daily/weekly/monthly.

Actually, let me convert them to base-10 integers early:
```bash
daily=$((10#$daily))
weekly=$((10#$weekly))
monthly=$((10#$monthly))
```

But this must be after validation (that they're all digits). And it handles leading zeros. But what if the number is too large for 64-bit? Edge case, ignore.

Wait, but `10#` with an empty string would error. But we've validated they're non-empty digits. Good.

Hmm, actually, let me reconsider. `$((10#$daily))` where daily="08" → 8. Where daily="0" → 0. Good. Where daily="007" → 7. Good.

Let me do the conversion right after validation.

Now, after determining keep, I output.

### Output

I need to output one line per snapshot, sorted by file name in byte order (LC_ALL=C). Then a summary line.

```bash
# Build output lines
output_lines=()
kept=0
deleted=0
for i in "${!bases[@]}"; do
    if [[ -n "${keep[$i]+x}" ]]; then
        output_lines+=("keep ${bases[$i]}")
        kept=$((kept+1))
    else
        output_lines+=("delete ${bases[$i]}")
        deleted=$((deleted+1))
    fi
done

# Sort by file name in byte order
# The file name is bases[i]. I need to sort the output lines by the file name.
```

Hmm, sorting by file name. The output line is `keep <base>` or `delete <base>`. I need to sort by `<base>` in byte order.

Time is up. Stop thinking and write the final answer now.