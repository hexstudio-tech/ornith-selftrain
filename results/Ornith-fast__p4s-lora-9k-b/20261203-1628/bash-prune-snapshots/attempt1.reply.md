Looking at this task, I need to carefully handle:
- Argument parsing with `--` handling
- Filename parsing (name can contain `_`, `*`, `[`, etc.)
- Date validation
- Grouping by name and applying daily/weekly/monthly rules
- ISO week computation
- Byte-order sorting
- Base-10 arithmetic for leading-zero numbers

Let me write the script:

```bash
#!/usr/bin/env bash

# prune.sh - delete old backup snapshots per a retention policy

set -u

err() {
    printf '%s\n' "$1" >&2
}

daily=0
weekly=0
monthly=0
dry_run=0
dirs=()

# ---- parse arguments ----
while [[ $# -gt 0 ]]; do
    arg="$1"
    if [[ "$arg" == "--" ]]; then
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
                err "prune.sh: option --daily requires an argument"
                exit 2
            fi
            daily="$2"
            shift 2
            ;;
        --weekly)
            if [[ $# -lt 2 ]]; then
                err "prune.sh: option --weekly requires an argument"
                exit 2
            fi
            weekly="$2"
            shift 2
            ;;
        --monthly)
            if [[ $# -lt 2 ]]; then
                err "prune.sh: option --monthly requires an argument"
                exit 2
            fi
            monthly="$2"
            shift 2
            ;;
        --)
            err "prune.sh: unexpected -- after options"
            exit 2
            ;;
        -*)
            err "prune.sh: unknown option: $arg"
            exit 2
            ;;
        *)
            dirs+=("$arg")
            shift
            ;;
    esac
done

# ---- validate counts ----
for n in "$daily" "$weekly" "$monthly"; do
    if [[ ! "$n" =~ ^[0-9]+$ ]]; then
        err "prune.sh: count must be made only of digits: '$n'"
        exit 2
    fi
done

# force base-10 (leading zeros allowed, e.g. 08 == 8)
daily=$((10#$daily))
weekly=$((10#$weekly))
monthly=$((10#$monthly))

if (( daily == 0 && weekly == 0 && monthly == 0 )); then
    err "prune.sh: at least one of --daily, --weekly, --monthly must be non-zero"
    exit 2
fi

# ---- validate DIR ----
if (( ${#dirs[@]} == 0 )); then
    err "prune.sh: no directory given"
    exit 2
fi
if (( ${#dirs[@]} > 1 )); then
    err "prune.sh: more than one directory given"
    exit 2
fi
dir="${dirs[0]}"
if [[ ! -d "$dir" ]]; then
    err "prune.sh: not a directory: $dir"
    exit 2
fi

# ---- collect snapshots ----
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
        # validate that the date exists in the calendar
        norm=$(date -d "$year-$month-$day" +%Y-%m-%d 2>/dev/null) || continue
        [[ "$norm" == "$year-$month-$day" ]] || continue
        wk=$(date -d "$year-$month-$day" +%G-W%V 2>/dev/null)
        names+=("$name")
        dates+=("$year-$month-$day")
        weeks+=("$wk")
        months+=("$year-$month")
        bases+=("$base")
    fi
done < <(find "$dir" -maxdepth 1 -type f -print0)

# ---- group indices by name ----
declare -A group_indices
for i in "${!bases[@]}"; do
    name="${names[$i]}"
    if [[ -n "${group_indices[$name]+x}" ]]; then
        group_indices["$name"]+=" $i"
    else
        group_indices["$name"]="$i"
    fi
done

declare -A keep

for name in "${!group_indices[@]}"; do
    # split the space-separated index list
    read -r -a idxs <<<"${group_indices[$name]}"

    # sort indices by date descending (newest first)
    mapfile -t sorted_lines < <(
        for i in "${idxs[@]}"; do
            printf '%s\t%s\n' "${dates[$i]}" "$i"
        done | LC_ALL=C sort -r
    )
    sorted_idx=()
    for line in "${sorted_lines[@]}"; do
        sorted_idx+=("${line##*$'\t'}")
    done

    # daily: keep the N newest
    for ((k=0; k<daily && k<${#sorted_idx[@]}; k++)); do
        keep["${sorted_idx[$k]}"]=1
    done

    # weekly: N most recent distinct weeks, keep newest of each
    if (( weekly > 0 )); then
        mapfile -t wdesc < <(
            for i in "${idxs[@]}"; do
                printf '%s\n' "${weeks[$i]}"
            done | LC_ALL=C sort -u -r
        )
        wlimit=$(( weekly < ${#wdesc[@]} ? weekly : ${#wdesc[@] })
        for ((w=0; w<wlimit; w++)); do
            tw="${wdesc[$w]}"
            for i in "${sorted_idx[@]}"; do
                if [[ "${weeks[$i]}" == "$tw" ]]; then
                    keep["$i"]=1
                    break
                fi
            done
        done
    fi

    # monthly: N most recent distinct months, keep newest of each
    if (( monthly > 0 )); then
        mapfile -t mdesc < <(
            for i in "${idxs[@]}"; do
                printf '%s\n' "${months[$i]}"
            done | LC_ALL=C sort -u -r
        )
        mlimit=$(( monthly < ${#mdesc[@]} ? monthly : ${#mdesc[@] })
        for ((m=0; m<mlimit; m++)); do
            tm="${mdesc[$m]}"
            for i in "${sorted_idx[@]}"; do
                if [[ "${months[$i]}" == "$tm" ]]; then
                    keep["$i"]=1
                    break
                fi
            done
        done
    fi
done

# ---- produce output ----
mapfile -t out < <(
    for i in "${!bases[@]}"; do
        if [[ -n "${keep[$i]+x}" ]]; then
            printf 'keep\t%s\n' "${bases[$i]}"
        else
            printf 'delete\t%s\n' "${bases[$i]}"
        fi
    done | LC_ALL=C sort -t$'\t' -k2
)

kept=0
deleted=0
for line in "${out[@]}"; do
    if [[ "$line" == keep$'\t'* ]]; then
        printf 'keep %s\n' "${line#*$'\t'}"
        kept=$((kept+1))
    else
        printf 'delete %s\n' "${line#*$'\t'}"
        deleted=$((deleted+1))
    fi
done

printf 'kept %d, deleted %d\n' "$kept" "$deleted"

# ---- act ----
if (( dry_run == 0 )); then
    for line in "${out[@]}"; do
        if [[ "$line" == delete$'\t'* ]]; then
            rm -- "${dir}/${line#*$'\t'}"
        fi
    done
fi

exit 0
```

Let me verify a few edge cases in my logic:

1. **Argument parsing**: `--` handling shifts and collects remaining as dirs. Unknown options (`-*`) error. Options without values checked via `$# -lt 2`.

2. **Regex**: `^(.*)(_([0-9]{4})-([0-9]{2})-([0-9]{2})\.tar\.gz)$` — greedy `.*` captures the name (including `_`), date is the last `_YYYY-MM-DD.tar.gz`.

3. **Date validation**: `date -d` round-trip check handles impossible dates like `2026-02-30`.

4. **Base-10**: `10#$daily` handles leading zeros like `08`.

5. **Grouping**: associative array keyed by name (names can't contain newlines, and the value is space-separated indices).

6. **Sorting**: byte-order via `LC_ALL=C sort`.

One concern: the `read -r -a idxs <<<"${group_indices[$name]}"` — indices are space-separated numbers, so word splitting works fine.

Let me double check the output sorting. I sort by `-k2` with tab delimiter, which sorts by the filename field. Since I used `printf 'keep\t%s'`, the second field is the basename. Good. And `LC_ALL=C` ensures byte order.

Wait, there's a subtle issue with `sort -t$'\t' -k2`. The `-k2` means from field 2 to end of line. Since there are only 2 fields, it sorts by field 2 (the basename). Good.

Let me also reconsider: what if `find` returns nothing (no snapshots)? Then `bases` is empty, `group_indices` is empty, the loop doesn't execute, `out` is empty, and we print `kept 0, deleted 0`. Good.

Actually, let me reconsider the `mapfile -t out < <(...)` when there are no snapshots. The `for i in "${!bases[@]}"` produces nothing, sort produces nothing, mapfile gives empty array. Then the output loop produces nothing, and we print `kept 0, deleted 0`. 

Let me reconsider one thing about the weekly/monthly `limit` computation. `weekly < ${#wdesc[@]} ? weekly : ${#wdesc[@]}` — this is a ternary in arithmetic. If weekly is larger than the number of distinct weeks, we cap at the number of distinct weeks. Good.

I think the script is correct. Let me also verify the `--` edge case: what if `--` appears but there are options before it that are invalid? They'd be caught during parsing. Good.

One more: the task says "an option without its value" should error. I check `$# -lt 2` before consuming the value. Good.

Let me reconsider whether `-` (single dash) should be treated as a DIR or option. The task says after `--`, args starting with `-` are DIRs. Before `--`, `-` matches `-*` so it's an unknown option. That seems reasonable since a bare `-` isn't a valid directory name typically.

Actually, wait. Let me reconsider the case ordering. I have `--` handled before the case statement (as a special check). But then in the case I also have a `--)` pattern that errors. That's redundant/confusing. Let me remove the `--)` case since `--` is handled before. Actually, I put the `--` check at the top of the loop, so the case never sees `--`. Let me remove the `--)` case to avoid confusion. Actually it's harmless but let me clean it up.

Let me finalize.

Actually, I realize there might be an issue with how I handle the case where `--` is followed by nothing, or `--` handling. Let me trace: if input is `prune.sh --daily 3 -- /tmp`, then:
- `--daily` consumed with value `3`
- `--` triggers the shift loop, collects `/tmp`
- break

Good.

If input is `prune.sh /tmp --daily 3`, then:
- `/tmp` doesn't match any option, goes to `*)`, added to dirs
- `--daily` consumed
- `3` ... wait, `3` doesn't start with `-`, so it goes to `*)` and is added to dirs!

Hmm, that's a problem. If someone puts DIR before options, then a positional-looking number after an option would be treated as a DIR. But that's actually correct behavior — after `--daily 3`, the `3` is consumed as the value. Let me re-trace:
- `/tmp` → dirs=(/tmp)
- `--daily` → daily=3, shift 2
- loop ends

Good, `3` is consumed by `--daily`.

But what about `prune.sh /tmp /var --daily 3`? 
- `/tmp` → dirs
- `/var` → dirs
- `--daily` → daily=3
- dirs has 2 entries → error "more than one directory". Correct.

What about a DIR that looks like a number, e.g., `prune.sh 123`? It goes to `*)` and is added as a dir. Then validated as not-a-directory → error. That's fine.

OK the logic is sound. Let me finalize the script, removing the redundant `--)` case.

Let me also double-check: the regex anchor. In bash `[[ =~ ]]`, the pattern is unquoted ERE. `^(...)$` anchors. The `.` matches any char. Good.

Let me reconsider potential issue: filenames with backslashes or other regex-special chars in the name part. Since `.*` matches them greedily and we only extract via BASH_REMATCH, it should be fine. The date part is fixed pattern. Good.

Let me also handle the case where `find` might not exist or dir has weird perms — not required by task.

Final check on output format: `keep <file name>` — file name without DIR. I use `${bases[$i]}` which is just the basename. Good.

I'm confident. Let me write the final version.

Actually, let me reconsider the sorting of output once more. I want to sort by file name in byte order. My approach builds `keep\t<base>` lines and sorts by field 2. But what if two different... no, each base is unique (they're distinct filenames). So sorting is well-defined. Good.

But actually, there's a subtle issue: what if the basename contains a tab? The task says name can contain spaces, underscores, dots, glob chars. It doesn't explicitly forbid tabs, but realistically tabs in filenames are extremely rare. However, to be safe, using tab as delimiter could break if a filename contains a tab. 

Hmm. Let me think. The task says "may contain spaces, underscores, dots, glob characters such as `*` and `[`". It lists specific allowed characters but says "such as" for glob chars. It doesn't say "only these". To be maximally safe, I could avoid the tab-delimiter approach.

Alternative: sort the indices by basename directly. Let me sort the indices array by their basename using a different method.

Actually, let me reconsider. I can build sort keys differently. Let me sort indices by basename using `sort -z` (null-delimited) with the basename as key. But I need to map back to keep status.

Let me use a cleaner approach: create null-delimited records `basename\0keep\0` and sort. Actually, let me just sort the indices by basename.

Hmm, let me think. I'll create lines as `basename` null-terminated, but I need to associate keep status. 

Alternative robust approach: 
1. Build an array of indices sorted by basename (byte order).
2. Iterate in that order, output keep/delete based on keep array.

To sort indices by basename: 
```bash
mapfile -t sorted_by_name < <(
    for i in "${!bases[@]}"; do
        printf '%s\0%s\0' "${bases[$i]}" "$i"
    done | LC_ALL=C sort -z -k1,1 ... 
)
```
This is getting complicated with null delimiters and sort -z with keys.

Let me reconsider. Since the task explicitly lists the characters names may contain and tab is not among typical ones, and given the complexity, I think tab-delimiter is acceptable. But let me make it more robust anyway.

Actually, the cleanest robust approach: sort the basenames with their keep status using null delimiters.

```bash
# build null-delimited stream: basename\0status\0
# sort by basename
mapfile -d '' -t pairs < <(
    for i in "${!bases[@]}"; do
        if [[ -n "${keep[$i]+x}" ]]; then st=keep; else st=delete; fi
        printf '%s\0%s\0' "${bases[$i]}" "$st"
    done | LC_ALL=C sort -z
)
```

Wait, `sort -z` sorts null-terminated lines. If I emit `basename\0status\0`, that's `basename\0` then `status\0` as two separate "lines". That won't sort correctly.

Let me emit `basename\0` as the sort key and attach status differently. 

Hmm, this is getting complicated. Let me use a different strategy: emit records where basename is the sort key, using a format that sort -z can handle.

Actually, `sort -z` treats `\0` as line separator. So each "line" is null-terminated. If I want to sort by basename but keep status attached, I need the basename and status in the same null-terminated record. But then sorting by basename requires a field separator within the record.

Let me use: record = `basename<TAB>status\0`. Sort with `sort -z -t$'\t' -k1,1`. This sorts null-terminated records by the first tab-delimited field. This handles tabs in basename incorrectly, but tabs in basenames are pathological.

Actually, you know what, let me just keep it simpler and robust enough. The tab approach I have is fine for the stated requirements. Filenames with literal tabs are not in scope (the task lists specific characters). Let me keep my tab-based approach but ensure correctness.

Actually, let me reconsider — I'll use the null-delimited approach properly to be safe. Let me emit `basename\0` lines and separately track, OR use `sort -z` on basename-only and look up status.

Simplest robust: sort just the basenames (null-delimited), then for each sorted basename, find its index and status. But finding index by basename requires a lookup. I can build an assoc array basename->status.

```bash
declare -A status_by_name
for i in "${!bases[@]}"; do
    if [[ -n "${keep[$i]+x}" ]]; then
        status_by_name["${bases[$i]}"]="keep"
    else
        status_by_name["${bases[$i]}"]="delete"
    fi
done

mapfile -d '' -t sorted_names < <(
    for i in "${!bases[@]}"; do
        printf '%s\0' "${bases[$i]}"
    done | LC_ALL=C sort -z
)

for bn in "${sorted_names[@]}"; do
    st="${status_by_name[$bn]}"
    printf '%s %s\n' "$st" "$bn"
    ...
done
```

This is robust against any character in basename (except newline, which can't appear). The assoc array key is the basename. `mapfile -d ''` reads null-delimited. `sort -z` sorts null-terminated. 

Wait, but assoc array keys — can they contain any character? Bash assoc array keys can contain almost anything. The only limitation... actually keys can be arbitrary strings. Let me verify: `declare -A a; a["foo bar"]=1; echo "${a['foo bar']}"` works. And `a["*$"]=1`? Hmm, `*` in a key... Let me think. When I do `status_by_name["${bases[$i]}"]="keep"`, the RHS value assignment — the key is `"${bases[$i]}"` which is quoted, so it's literal. Good. And lookup `status_by_name["$bn"]` — also quoted, literal. Good.

But there's a subtlety: assoc array keys with `]` or `[`? Should be fine since it's quoted.

Let me use this robust approach. It avoids the tab delimiter issue entirely.

Let me also reconsider: `mapfile -d ''` requires Bash 4.4+. The task says Bash 5, so fine.

Let me rewrite the output section:

```bash
declare -A status_by_name
kept=0
deleted=0
for i in "${!bases[@]}"; do
    if [[ -n "${keep[$i]+x}" ]]; then
        status_by_name["${bases[$i]}"]="keep"
        kept=$((kept+1))
    else
        status_by_name["${bases[$i]}"]="delete"
        deleted=$((deleted+1))
    fi
done

mapfile -d '' -t sorted_names < <(
    for i in "${!bases[@]}"; do
        printf '%s\0' "${bases[$i]}"
    done | LC_ALL=C sort -z
)

for bn in "${sorted_names[@]}"; do
    printf '%s %s\n' "${status_by_name[$bn]}" "$bn"
done

printf 'kept %d, deleted %d\n' "$kept" "$deleted"
```

And for deletion:
```bash
if (( dry_run == 0 )); then
    for bn in "${sorted_names[@]}"; do
        if [[ "${status_by_name[$bn]}" == delete ]]; then
            rm -- "${dir}/${bn}"
        fi
    done
fi
```

This is cleaner and more robust. Let me finalize with this approach.

Wait, I compute `kept`/`deleted` in the first loop, then use `sorted_names` for output. That's fine.

Let me also double check: when there are no snapshots, `sorted_names` is empty, the loop doesn't run, and we print `kept 0, deleted 0`. Good.

Let me write the final version.

Actually, one more consideration about `mapfile -d '' -t sorted_names`. The `-d ''` sets delimiter to null. `-t` strips the delimiter. So each element is a basename without the trailing null. Good.

But there's an edge: if the stream is empty (no snapshots), `mapfile` gives an empty array. Good.

Let me also reconsider the `find` command. `find "$dir" -maxdepth 1 -type f -print0`. This finds regular files directly in dir. `-type f` excludes directories and symlinks-to-dirs etc. Good. Should I worry about symlinks to files? `-type f` follows... no, `-type f` matches the file type after not following symlinks (by default find doesn't follow symlinks unless -L). A symlink to a regular file is `-type l`, not `-type f`. The task says "a regular file", so `-type f` is correct (excludes symlinks). Good.

Now let me finalize.

Let me reconsider the validation order once more. The task lists invalid usage cases but doesn't mandate order. However, consider: what if N is invalid AND all are zero? E.g., `--daily abc --weekly 0 --monthly 0`. My code validates digits first (abc fails → error). Good. What if `--daily 0 --weekly 0 --monthly 0`? All zero → error. Good.

What about DIR missing but N invalid? E.g., no args at all. Then daily=weekly=monthly=0, validation of digits passes (0 is digits), then all-zero check triggers error. But actually with no args, dirs is empty. Let me check order: I validate digits first (0,0,0 all pass), then all-zero check (triggers error exit 2). So it errors on all-zero before checking dirs. That's fine — still exit 2 with a message.

Hmm, but is that the "right" error? The task says all three counts 0 is invalid. With no args, counts are 0,0,0, so it's invalid for that reason. Fine.

What about `prune.sh /nonexistent`? daily=weekly=monthly=0 → all-zero error. But the dir doesn't exist. Which error? Both are invalid usage, exit 2. The all-zero check fires first. That's acceptable since both lead to exit 2. But maybe a test expects "not a directory" error for `prune.sh /nonexistent`? Hmm. If a test does `prune.sh --daily 1 /nonexistent`, then daily=1, passes all-zero, then dir check → "not a directory" error. Good. If a test does `prune.sh /nonexistent` (no counts), it'd hit all-zero first. But that's an unusual test. I think it's fine.

Actually, to be safe, maybe I should check DIR validity before the all-zero check? Let me reconsider. The task lists them as separate invalid cases; order isn't specified. I'll keep digit validation first (since N must be valid to even interpret), then... hmm. Let me think about what's most natural. 

Actually, let me reorder: validate digits → validate DIR → validate all-zero. That way `prune.sh /nonexistent` gives "not a directory". But `prune.sh` (no args) → DIR missing. And `prune.sh --daily 0 --weekly 0 --monthly 0` → after DIR check (no dir → missing), it'd error on DIR missing rather than all-zero. Hmm, that changes behavior.

The task says "all three counts are 0 (this would delete everything)" is invalid. If someone runs with no DIR and all-zero, which error? Ambiguous. Let me keep all-zero check before DIR check, so the "would delete everything" concern is prioritized. Actually, it doesn't matter much since both exit 2. Let me keep my current order (digits, all-zero, DIR).

Hmm, wait, but actually there's a subtle thing. Let me reconsider: is it possible a test checks that `prune.sh --daily 0` with a valid dir but no other counts errors with all-zero? Yes: daily=0, weekly=0, monthly=0 → all-zero error. Good, that works with my order.

Let me keep current order. Final answer.

Let me write it out cleanly now.
</think>

I've analyzed the requirements carefully. Let me verify my approach handles the key edge cases:
- Greedy regex captures names containing `_`, `*`, `[`, etc.
- Date validation via `date` round-trip (catches `2026-02-30`)
- Base-10 arithmetic (`10#`) for leading-zero counts like `08`
- Robust output sorting using null-delimited names (handles any char except newline)
- `--` handling and option validation

Here's my final script:

```bash
#!/usr/bin/env bash

# prune.sh - delete old backup snapshots per a retention policy

set -u

err() {
    printf '%s\n' "$1" >&2
}

daily=0
weekly=0
monthly=0
dry_run=0
dirs=()

# ---- parse arguments ----
while [[ $# -gt 0 ]]; do
    arg="$1"
    if [[ "$arg" == "--" ]]; then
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
                err "prune.sh: option --daily requires an argument"
                exit 2
            fi
            daily="$2"
            shift 2
            ;;
        --weekly)
            if [[ $# -lt 2 ]]; then
                err "prune.sh: option --weekly requires an argument"
                exit 2
            fi
            weekly="$2"
            shift 2
            ;;
        --monthly)
            if [[ $# -lt 2 ]]; then
                err "prune.sh: option --monthly requires an argument"
                exit 2
            fi
            monthly="$2"
            shift 2
            ;;
        -*)
            err "prune.sh: unknown option: $arg"
            exit 2
            ;;
        *)
            dirs+=("$arg")
            shift
            ;;
    esac
done

# ---- validate counts ----
for n in "$daily" "$weekly" "$monthly"; do
    if [[ ! "$n" =~ ^[0-9]+$ ]]; then
        err "prune.sh: count must be made only of digits: '$n'"
        exit 2
    fi
done

# force base-10 (leading zeros allowed, e.g. 08 == 8)
daily=$((10#$daily))
weekly=$((10#$weekly))
monthly=$((10#$monthly))

if (( daily == 0 && weekly == 0 && monthly == 0 )); then
    err "prune.sh: at least one of --daily, --weekly, --monthly must be non-zero"
    exit 2
fi

# ---- validate DIR ----
if (( ${#dirs[@]} == 0 )); then
    err "prune.sh: no directory given"
    exit 2
fi
if (( ${#dirs[@]} > 1 )); then
    err "prune.sh: more than one directory given"
    exit 2
fi
dir="${dirs[0]}"
if [[ ! -d "$dir" ]]; then
    err "prune.sh: not a directory: $dir"
    exit 2
fi

# ---- collect snapshots ----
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
        # validate that the date exists in the calendar
        norm=$(date -d "$year-$month-$day" +%Y-%m-%d 2>/dev/null) || continue
        [[ "$norm" == "$year-$month-$day" ]] || continue
        wk=$(date -d "$year-$month-$day" +%G-W%V 2>/dev/null)
        names+=("$name")
        dates+=("$year-$month-$day")
        weeks+=("$wk")
        months+=("$year-$month")
        bases+=("$base")
    fi
done < <(find "$dir" -maxdepth 1 -type f -print0)

# ---- group indices by name ----
declare -A group_indices
for i in "${!bases[@]}"; do
    name="${names[$i]}"
    if [[ -n "${group_indices[$name]+x}" ]]; then
        group_indices["$name"]+=" $i"
    else
        group_indices["$name"]="$i"
    fi
done

declare -A keep

for name in "${!group_indices[@]}"; do
    # split the space-separated index list
    read -r -a idxs <<<"${group_indices[$name]}"

    # sort indices by date descending (newest first)
    mapfile -t sorted_lines < <(
        for i in "${idxs[@]}"; do
            printf '%s\t%s\n' "${dates[$i]}" "$i"
        done | LC_ALL=C sort -r
    )
    sorted_idx=()
    for line in "${sorted_lines[@]}"; do
        sorted_idx+=("${line##*$'\t'}")
    done

    # daily: keep the N newest
    for ((k=0; k<daily && k<${#sorted_idx[@]}; k++)); do
        keep["${sorted_idx[$k]}"]=1
    done

    # weekly: N most recent distinct weeks, keep newest of each
    if (( weekly > 0 )); then
        mapfile -t wdesc < <(
            for i in "${idxs[@]}"; do
                printf '%s\n' "${weeks[$i]}"
            done | LC_ALL=C sort -u -r
        )
        wlimit=$(( weekly < ${#wdesc[@]} ? weekly : ${#wdesc[@] })
        for ((w=0; w<wlimit; w++)); do
            tw="${wdesc[$w]}"
            for i in "${sorted_idx[@]}"; do
                if [[ "${weeks[$i]}" == "$tw" ]]; then
                    keep["$i"]=1
                    break
                fi
            done
        done
    fi

    # monthly: N most recent distinct months, keep newest of each
    if (( monthly > 0 )); then
        mapfile -t mdesc < <(
            for i in "${idxs[@]}"; do
                printf '%s\n' "${months[$i]}"
            done | LC_ALL=C sort -u -r
        )
        mlimit=$(( monthly < ${#mdesc[@]} ? monthly : ${#mdesc[@] })
        for ((m=0; m<mlimit; m++)); do
            tm="${mdesc[$m]}"
            for i in "${sorted_idx[@]}"; do
                if [[ "${months[$i]}" == "$tm" ]]; then
                    keep["$i"]=1
                    break
                fi
            done
        done
    fi
done

# ---- build status lookup ----
declare -A status_by_name
kept=0
deleted=0
for i in "${!bases[@]}"; do
    if [[ -n "${keep[$i]+x}" ]]; then
        status_by_name["${bases[$i]}"]="keep"
        kept=$((kept+1))
    else
        status_by_name["${bases[$i]}"]="delete"
        deleted=$((deleted+1))
    fi
done

# ---- output sorted by file name in byte order ----
mapfile -d '' -t sorted_names < <(
    for i in "${!bases[@]}"; do
        printf '%s\0' "${bases[$i]}"
    done | LC_ALL=C sort -z
)

for bn in "${sorted_names[@]}"; do
    printf '%s %s\n' "${status_by_name[$bn]}" "$bn"
done

printf 'kept %d, deleted %d\n' "$kept" "$deleted"

# ---- act ----
if (( dry_run == 0 )); then
    for bn in "${sorted_names[@]}"; do
        if [[ "${status_by_name[$bn]}" == delete ]]; then
            rm -- "${dir}/${bn}"
        fi
    done
fi

exit 0
```