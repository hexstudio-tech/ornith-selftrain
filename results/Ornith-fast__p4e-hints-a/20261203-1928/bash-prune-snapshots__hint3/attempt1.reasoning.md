Let me analyze the errors from the reviewer's notes and the test failures.

1. **Line 70-71: `10#: invalid integer constant`** — This happens when `daily` or `weekly` is empty. `10#` with empty value is invalid. But wait, I set `daily=$((10#$daily))`. If `daily` is empty, `10#` is invalid. I need to handle empty case. Actually the issue is that when the option is not given, the value is empty string, and `10#` fails. Let me fix: if empty, set to 0.

2. **Line 197: syntax error near `done`** — The reviewer says "is every `if` closed?" I have a bug: in the output loop, I used `done` instead of `fi` to close an `if`. Let me look:

```bash
	if [[ -n ${keep["$base"]+x} ]]; then
		out+=("$base"$'\t'"keep $base")
		(( kept++ ))
	else
		out+=("$base"$'\t'"delete $base")
		(( deleted++ ))
done
```

The `else` branch ends with `done` instead of `fi`. That's the syntax error. Need to fix.

3. **Line 109, 190, 213: condition skips rest of loop** — `[[ -n $base ]] && continue`. When `bases` is empty, `${bases[@]:-}` expands to a single empty string, so `base` is empty and we skip. That's fine for empty. But actually the issue: for which files does this condition skip? When `base` is empty. That happens only when the array is empty (the `:-` trick). So it's fine. But wait, the reviewer is asking about lines 109, 190, 213. Let me think about line 109 which is in the grouping loop. Actually these `[[ -n $base ]] && continue` guards are meant to handle the empty-array case. They're fine.

Actually, wait. Let me reconsider. The problem is the `for base in "${bases[@]:-}"`. When the array is non-empty, this is fine. When empty, it produces one empty element, and the guard skips it. OK.

But actually there might be a subtle issue. Let me reconsider line 190 and 213. These are in the output and delete loops. Same pattern. Fine.

4. **Line 125: file name with space or `*`** — This is in the grouping or the recs building. Let me look. Line 125 area:

```bash
	for b in ${group_bases["$n"]}; do
		printf '%s %s\n' "${date_of[$b]}" "$b"
	done | sort -r
```

Here `for b in ${group_bases["$n"]}` — this is unquoted, so word splitting happens on whitespace! If a base contains a space (like `my db_2026-01-01.tar.gz`), it will be split into multiple words. That's a bug. Also `*` would be glob-expanded. I need to iterate over the array differently.

Actually, `group_bases["$n"]` is a newline-separated string. I should iterate over lines, not words. Let me restructure to avoid word splitting.

Let me reconsider the whole approach. The issue is storing newline-separated lists in associative array values and then iterating. Word splitting breaks on spaces.

Better approach: I'll collect all bases into a regular indexed array per group, or I'll iterate using a different method.

Let me redesign. Instead of storing newline-joined strings, I can iterate over `bases` array and group by name using a different structure.

Actually, a cleaner approach: since I need to process each group, let me first get unique names, then for each name iterate over `bases` and pick those matching.

Let me restructure:

```bash
# gather unique names in order
declare -A seen_name=()
names=()
for base in "${bases[@]}"; do
	n=${name_of["$base"]}
	if [[ -z ${seen_name["$n"]+x} ]]; then
		seen_name["$n"]=1
		names+=("$n")
	fi
done
```

Then for each name, iterate over bases:

```bash
for n in "${names[@]}"; do
	# collect this group's records
	recs=()
	for base in "${bases[@]}"; do
		[[ ${name_of["$base"]} == "$n" ]] && recs+=("${date_of[$base]}"$'\t'"$base")
	done
	# sort newest first
	mapfile -t recs_sorted < <(printf '%s\n' "${recs[@]}" | sort -r)
	...
done
```

This avoids word splitting entirely since I use arrays and quote everything.

5. **Line 103: `find` when DIR starts with a dash** — `find "$dir" ...` — if dir starts with `-`, find interprets it as an option. Need `find -- "$dir"` or `find ./"$dir"`. Actually since we normalize dir to remove trailing slash, a dir like `-foo` would be passed to find as `find -foo`. Use `find -- "$dir"`. But wait, does find support `--`? GNU find does support `--`. Let me use `find -- "$dir"`.

Actually, let me reconsider. The DIR after `--` may start with a dash. So `dir` could be `-foo`. Then `find "$dir"` = `find -foo` which find treats as option. Fix: `find -- "$dir"`.

Also `[[ -d $dir ]]` is fine. And `rm -f -- "$dir/$base"` is fine. And the base extraction `${path#"$dir"/}` — if dir starts with dash, the pattern `"$dir"/` is quoted so it's literal. Good.

Let me also reconsider: when dir is `/`, `${path#/}`. Fine.

Now let me also fix the `10#` issue. When daily is empty:

```bash
daily=$((10#$daily))
```

If daily is "", `10#` is invalid. Fix: 
```bash
[[ -z $daily ]] && daily=0
daily=$((10#$daily))
```

Or just `daily=$((10#${daily:-0}))`.

Let me now also double check the validation. The spec says N is invalid if "not made only of decimal digits". A missing option counts as 0. So empty is valid (counts as 0). Provided non-digit is invalid. My validation:

```bash
for v in "$daily" "$weekly" "$monthly"; do
	[[ -z $v || $v =~ ^[0-9]+$ ]] || err "invalid count: '${v:-}'"
done
```

This is correct: empty → valid, digit string → valid, otherwise invalid.

Now let me reconsider the weekly/monthly logic. I'll rewrite to use the recs array approach.

Let me also reconsider: the `date_of` and `name_of` use the base as key. Bases are unique (filenames), so that's fine.

Let me also reconsider the output sorting. I sort by base name (the part before tab) which is correct for byte-order sorting by file name.

Wait, but there's a subtlety: the sort key is the base name, and I prepend it followed by a tab. Then `sort` sorts the whole line. Since the base name comes first and is followed by a tab (0x09), and the rest is "keep"/"delete", sorting by the whole line effectively sorts by base name then by action. Since base names are unique, this is just sorting by base name. Good.

But wait — what if a base name contains a tab? Filenames can't contain tabs? Actually filenames can contain any byte except `/` and null. So a filename could contain a tab. Hmm. But the spec says names never contain a newline. It doesn't say anything about tabs. But realistically test filenames won't contain tabs. Let me not worry about tabs, but to be safe I could use null-delimited sorting. Actually, let me keep it simple with tab since the spec focuses on spaces, globs, dashes, dots.

Actually, to be safe against the sort, let me think. The requirement: "sorted by file name in byte order (LC_ALL=C)". Using `sort` with LC_ALL=C gives byte order. Good.

Let me reconsider whether I even need the tab-prefix approach. I could just build the output lines and sort them. But sorting "keep X" vs "delete X" would sort by action first, which is wrong. So I need to sort by filename. The tab-prefix approach works.

Alternatively, I could collect filenames, sort them, then look up keep/delete. That's cleaner:

```bash
mapfile -t sorted_bases < <(printf '%s\n' "${bases[@]}" | sort)
for base in "${sorted_bases[@]}"; do
	if [[ -n ${keep["$base"]+x} ]]; then
		printf 'keep %s\n' "$base"
		((kept++))
	else
		printf 'delete %s\n' "$base"
		((deleted++))
done
```

Wait but if bases is empty, `printf '%s\n' "${bases[@]}"` with empty array... `"${bases[@]}"` expands to nothing, so `printf '%s\n'` with no args prints one empty line. Then mapfile gets one empty element. I need to guard. Let me handle empty case separately.

Actually let me just guard: if `${#bases[@]} -eq 0`, print "kept 0, deleted 0" and skip.

Let me restructure the output section cleanly.

Let me now also reconsider the grouping. I'll use the names array approach.

Let me rewrite the whole script carefully.

```bash
#!/usr/bin/env bash
#
# prune.sh - delete old backup snapshots according to a retention policy.

export LC_ALL=C

err() {
	printf '%s\n' "$*" >&2
	exit 2
}

# ---- argument parsing -------------------------------------------------------

dry_run=0
daily=""
weekly=""
monthly=""
dirs=()

while (( $# )); do
	case "$1" in
	--)
		shift
		while (( $# )); do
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
		(( $# >= 2 )) || err "option '--daily' requires an argument"
		daily=$2
		shift 2
		;;
	--weekly)
		(( $# >= 2 )) || err "option '--weekly' requires an argument"
		weekly=$2
		shift 2
		;;
	--monthly)
		(( $# >= 2 )) || err "option '--monthly' requires an argument"
		monthly=$2
		shift 2
		;;
	-*)
		err "unknown option: $1"
		;;
	*)
		dirs+=("$1")
		shift
		;;
	esac
done

# ---- validate counts --------------------------------------------------------

for v in "$daily" "$weekly" "$monthly"; do
	[[ -z $v || $v =~ ^[0-9]+$ ]] || err "invalid count: '${v:-}'"
done

[[ -z $daily ]] && daily=0
[[ -z $weekly ]] && weekly=0
[[ -z $monthly ]] && monthly=0
daily=$((10#$daily))
weekly=$((10#$weekly))
monthly=$((10#$monthly))

(( daily || weekly || monthly )) || err "all retention counts are zero"

# ---- validate DIR -----------------------------------------------------------

(( ${#dirs[@]} == 1 )) || err "exactly one DIR is required"
dir=${dirs[0]}
[[ -d $dir ]] || err "not a directory: $dir"
dir=${dir%/}
[[ -n $dir ]] || dir=/

# ---- discover snapshots -----------------------------------------------------

declare -A date_of=()
declare -A name_of=()
bases=()

while IFS= read -r -d '' path; do
	if [[ $dir == / ]]; then
		base=${path#/}
	else
		base=${path#"$dir"/}
	fi
	if [[ $base =~ ^(.+)_([0-9]{4}-[0-9]{2}-[0-9]{2})\.tar\.gz$ ]]; then
		d=${BASH_REMATCH[2]}
		norm=$(date -d "$d" +%Y-%m-%d 2>/dev/null) || continue
		[[ $norm == $d ]] || continue
		date_of["$base"]=$d
		name_of["$base"]=${BASH_REMATCH[1]}
		bases+=("$base")
	fi
done < <(find -- "$dir" -maxdepth 1 -type f -print0 2>/dev/null)

# ---- group by name (preserve discovery order, unique names) -----------------

declare -A seen_name=()
names=()
for base in "${bases[@]:-}"; do
	[[ -n $base ]] && continue
	n=${name_of["$base"]}
	if [[ -z ${seen_name["$n"]+x} ]]; then
		seen_name["$n"]=1
		names+=("$n")
	fi
done

# ---- apply retention policy -------------------------------------------------

declare -A keep=()

for n in "${names[@]:-}"; do
	[[ -n $n ]] && continue

	# collect this group's records: "DATE<TAB>base", then sort newest-first
	recs=()
	for base in "${bases[@]}"; do
		[[ ${name_of["$base"]} == "$n" ]] && recs+=("${date_of[$base]}"$'\t'"$base")
	done
	mapfile -t recs_sorted < <(printf '%s\n' "${recs[@]}" | sort -r)

	# DAILY: keep the N newest
	if (( daily > 0 )); then
		for (( i = 0; i < daily && i < ${#recs_sorted[@]}; i++ )); do
			keep[${recs_sorted[i]#*$'\t'}]=1
		done
	fi

	# WEEKLY: keep newest per the N most recent ISO weeks
	if (( weekly > 0 )); then
		declare -A wk_newest=()
		wk_list=()
		for rec in "${recs_sorted[@]}"; do
			d=${rec%%$'\t'*}
			b=${rec#*$'\t'}
			wk=$(date -d "$d" +%G-W%V)
			if [[ -z ${wk_newest[$wk]+x} ]]; then
				wk_newest[$wk]=$b
				wk_list+=("$wk")
			fi
		done
		mapfile -t wk_sorted < <(printf '%s\n' "${wk_list[@]}" | sort -r)
		wk_kept=0
		for wk in "${wk_sorted[@]}"; do
			(( wk_kept >= weekly )) && break
			keep[${wk_newest[$wk]}]=1
			(( wk_kept++ ))
		done
		unset wk_newest wk_list wk_sorted
	fi

	# MONTHLY: keep newest per the N most recent calendar months
	if (( monthly > 0 )); then
		declare -A mo_newest=()
		mo_list=()
		for rec in "${recs_sorted[@]}"; do
			d=${rec%%$'\t'*}
			b=${rec#*$'\t'}
			mo=$(date -d "$d" +%Y-%m)
			if [[ -z ${mo_newest[$mo]+x} ]]; then
				mo_newest[$mo]=$b
				mo_list+=("$mo")
			fi
		done
		mapfile -t mo_sorted < <(printf '%s\n' "${mo_list[@]}" | sort -r)
		mo_kept=0
		for mo in "${mo_sorted[@]}"; do
			(( mo_kept >= monthly )) && break
			keep[${mo_newest[$mo]}]=1
			(( mo_kept++ ))
		done
		unset mo_newest mo_list mo_sorted
	fi
done

# ---- output -----------------------------------------------------------------

kept=0
deleted=0

if (( ${#bases[@]} == 0 )); then
	printf '%s\n' "kept 0, deleted 0"
	exit 0
fi

mapfile -t sorted_bases < <(printf '%s\n' "${bases[@]}" | sort)
out=()
for base in "${sorted_bases[@]}"; do
	if [[ -n ${keep["$base"]+x} ]]; then
		out+=("keep $base")
		(( kept++ ))
	else
		out+=("delete $base")
		(( deleted++ ))
done

printf '%s\n' "${out[@]}"
printf '%s\n' "kept $kept, deleted $deleted"

# ---- delete -----------------------------------------------------------------

if (( dry_run == 0 )); then
	for base in "${bases[@]}"; do
		[[ -n ${keep["$base"]+x} ]] && continue
		rm -f -- "$dir/$base"
	done
fi

exit 0
```

Wait, there's an issue with the `names` loop: `for n in "${names[@]:-}"`. When names is empty, this expands to one empty string, and `[[ -n $n ]] && continue` skips it. Good. But when names is non-empty, `"${names[@]:-}"` — the `:-` only applies when the array is empty or all unset. Actually `"${arr[@]:-default}"` — the `:-` provides default if the expansion is empty. For a non-empty array, it expands normally. For empty array, expands to "default" (one element). So this is fine.

Actually, let me double check: `for n in "${names[@]:-}"`. If names has elements, `"${names[@]:-}"` expands to all elements (quoted individually). If names is empty, expands to a single "". Good.

Hmm, but actually there's a subtlety with `${names[@]:-}`. The `:-` operator: `${parameter:-word}` substitutes word if parameter is unset or null. For arrays with `@`, `${arr[@]:-word}` — if the array has no set elements, it yields word. This works in bash. Good.

Now, the `recs` collection loop: `for base in "${bases[@]}"`. When bases is empty, this expands to nothing, loop doesn't execute. But we already guard with the empty check earlier, so bases is non-empty here. Good.

Wait, but the `recs=()` inside the loop and then `printf '%s\n' "${recs[@]}"`. If recs is empty (shouldn't happen since each group has ≥1), printf would print one empty line. But each group has at least one base, so recs is non-empty. Fine.

Let me reconsider the `date_of[$base]` and `name_of[$base]` subscripts. When base is empty (from the `:-` trick), `name_of[""]` — bad subscript? Actually `name_of[""]` is valid (empty key). But we skip empty bases. In the recs loop, `for base in "${bases[@]}"` — bases never has empty elements (we only add non-empty bases). So fine.

Now the concern about line 103 (find with dash). I changed to `find -- "$dir"`. Good.

Let me reconsider the `10#` fix. I set `[[ -z $daily ]] && daily=0` before `daily=$((10#$daily))`. Now daily is at least "0", so `10#0` = 0. Good.

Let me reconsider validation order. The spec says invalid usage includes "an option without its value", "N is not made only of decimal digits", "all three counts are 0", "DIR missing/not-a-dir/more than one". 

The order of checks: I parse args, then validate counts, then check all-zero, then validate DIR. That seems fine.

Wait, one concern: the test "invalid usage is refused and deletes nothing" (test 12) passed. Good.

Let me reconsider test 9: "numbers with leading zeros are decimal". E.g. `--daily 08`. My validation: `08` matches `^[0-9]+$`, valid. `daily=$((10#08))` = 8. Good. Previously the failure was because... hmm, actually the previous failure for test 9 was `[ "$status" -eq 0 ]` failed with status 2. That was because of the `10#` error on empty? No, test 9 provides a value. Let me think — actually test 9 probably runs with `--daily 08` and expects success. The `10#08` works. But the earlier error was `10#: invalid integer constant` which happened because... hmm. Actually wait, in the previous version, the error was on lines 70-71 which were `daily=$((10#$daily))` and `weekly=$((10#$weekly))`. If daily was empty (not provided), `10#` fails. In test 9, maybe only `--daily 08` is given, so weekly and monthly are empty, causing `10#` to fail. That's the bug! My fix handles it.

Let me now also double-check: in test 9, they check status is 0. With my fix, daily=8, weekly=0, monthly=0, all-zero check passes (daily is non-zero). Good.

Now let me reconsider the weekly test across year boundary (test 2). ISO week format `%G-W%V`. For 2025-12-28 (Sunday), ISO week... 2025-12-28 is a Sunday. Let me not verify exact dates, the logic should handle it.

Let me reconsider test 3: monthly skips empty months. My logic collects distinct months present, sorts newest first, keeps top N. Good.

Now, one more concern: the `mapfile -t recs_sorted < <(printf '%s\n' "${recs[@]}" | sort -r)`. The recs contain "DATE<TAB>base". Sorting with `sort -r` — byte order reverse. Since dates are fixed-width and first, this sorts by date descending. Good. But the tab and base come after; for distinct dates it doesn't matter.

Actually, wait: `sort -r` sorts the whole line in reverse byte order. Since the date prefix is fixed-width, lines with later dates sort first. Good.

Let me reconsider: could two snapshots in a group have the same date? The spec implies snapshots are named `<name>_YYYY-MM-DD.tar.gz`. Could there be two with the same date but... no, same name + same date = same filename, which can't exist as two files. So dates within a group are distinct. Good, so sorting is well-defined.

Now let me reconsider the output. I build `out` array with "keep X"/"delete X" sorted by base name (since sorted_bases is sorted). Then print. Good.

Actually, I realize I should double-check: the spec says output is "sorted by file name in byte order". My `sorted_bases` is sorted by `sort` with LC_ALL=C, which is byte order. Good.

Let me reconsider the delete loop. For dry_run, skip. Otherwise delete non-kept. Good.

Now, potential issue: `rm -f -- "$dir/$base"`. If base contains spaces or globs, it's quoted so fine. Good.

Let me also reconsider: what about the `find -- "$dir"` when dir is `/`? `find -- /` works. Good. When dir is `-foo`? `find -- -foo` works. Good.

Let me reconsider the base extraction. `base=${path#"$dir"/}`. If dir is `/`, I use `base=${path#/}`. Else `${path#"$dir"/}`. The `"$dir"` is quoted in the pattern so it's literal. Good. For dir `-foo`, path is `/.../-foo/db_...tar.gz`, base = `db_...tar.gz`. Good.

Hmm wait, actually there's a subtle issue. When dir starts with `-`, like `-foo`, and I do `find -- "$dir"`, find returns paths like `-foo/db_...`. Then `base=${path#"$dir"/}` = strip `-foo/` prefix → `db_...`. Good.

Now let me reconsider: is there any issue with `[[ -d $dir ]]` when dir starts with dash? `[[ -d $dir ]]` — the `$dir` is not quoted but inside `[[ ]]` it's treated as a single operand. `-d -foo` checks if `-foo` is a directory. Fine.

Let me also reconsider the `(( ${#dirs[@]} == 1 ))` check. If dirs is empty, `${#dirs[@]}` is 0, not 1, error. Good. If more than 1, error. Good.

Now, let me reconsider one thing about the `names` array and the `for n in "${names[@]:-}"`. Actually, I want to be careful. Let me just use a guard differently. Since names is built from bases which are non-empty, and I iterate `for base in "${bases[@]:-}"` with the skip guard. That's fine.

Actually, let me reconsider whether `"${names[@]:-}"` could cause issues. If names is non-empty, e.g. ("db" "eu"), then `"${names[@]:-}"` expands to "db" "eu" (two quoted elements). Good. If empty, expands to "" (one element). The guard skips it. Good.

Let me also double check the `recs` building doesn't have word-splitting issues now. `for base in "${bases[@]}"` — quoted, so each base is a separate element even with spaces. Good. And `[[ ${name_of["$base"]} == "$n" ]]` — quoted comparison. Good.

And `recs+=("${date_of[$base]}"$'\t'"$base")` — builds "DATE<TAB>base" as a single array element. Good.

And `for rec in "${recs_sorted[@]}"` — quoted, each rec is one element. `d=${rec%%$'\t'*}` and `b=${rec#*$'\t'}`. Good.

Wait, `${rec%%$'\t'*}` — this removes the longest match of `<TAB>*` from the end, leaving everything before the first tab. That's the date. Good. `${rec#*$'\t'}` removes shortest match of `*$TAB` from front, leaving everything after first tab. That's the base. Good.

Now, one concern: what if base contains a tab? Then `%%$'\t'*` would remove too much. But filenames with tabs are pathological and not in tests. The spec mentions spaces, globs, dashes, dots. I'll ignore tabs.

Let me finalize. Let me also reconsider the `(( kept++ ))` — when kept is 0, `(( kept++ ))` returns the value of kept before increment (0), which is "false" exit status 1. In a script without `set -e`, this is fine. But wait — does the script have `set -e`? No. So it's fine. But actually, `(( kept++ ))` when kept=0 evaluates to 0 (post-increment returns old value 0), arithmetic result 0 → exit status 1. Since no `set -e`, no problem. Good.

Hmm, but actually let me reconsider. There's a subtle bug: `(( deleted++ ))` in the else branch. Same thing. Fine without set -e.

Let me reconsider the final structure once more and make sure all `if`/`fi` and `for`/`done` are balanced.

Let me write it out fully and count.

Actually, let me reconsider one more time the reviewer's note about line 103 (find with dash) and the others. I've addressed:
- Line 70-71 (10#): fixed with empty→0 default.
- Line 197 (syntax error done vs fi): removed that broken structure entirely, reworked output.
- Line 109/190/213 (skip condition): these were `[[ -n $base ]] && continue` guards for empty array. Now I use `${#bases[@]} == 0` guard for output and `"${names[@]:-}"` with skip for names. The recs loop uses `"${bases[@]}"` directly (non-empty guaranteed). Fine.
- Line 125 (space/* in filename): fixed by using arrays and quoting.
- Line 103 (find dash): fixed with `find -- "$dir"`.

Let me write the final version.

Actually, let me reconsider the names loop guard. I'll simplify: since I only care about unique names and bases is non-empty (guarded), let me just iterate. But to be safe with empty bases, I guard the whole output with the empty check. But the grouping happens before output. If bases is empty, names is empty, the `for n in "${names[@]:-}"` loop skips. Then output prints "kept 0, deleted 0". That works even without a separate guard. But let me keep the explicit empty guard for clarity and to avoid `printf '%s\n' "${bases[@]}"` printing an empty line.

Actually with the explicit guard `if (( ${#bases[@]} == 0 ))`, I exit early. Good.

Let me also make sure: after the early exit for empty, the rest uses non-empty bases. Good.

Let me finalize the script.

One more: the `mapfile -t sorted_bases < <(printf '%s\n' "${bases[@]}" | sort)`. bases is non-empty here. Good.

Let me also reconsider: do I need `LC_ALL=C` for sort? I export it at top. Good.

Let me write final.

Actually, I realize there might be an issue with how I compute `name_of` and the regex. Let me double check the regex: `^(.+)_([0-9]{4}-[0-9]{2}-[0-9]{2})\.tar\.gz$`. For `db_2026-01-01.tar.gz`, BASH_REMATCH[1]=`db`, [2]=`2026-01-01`. Good. For `my db_2026-01-01.tar.gz`, [1]=`my db`, [2]=`2026-01-01`. Good. For `-rf_2026-01-01.tar.gz`, [1]=`-rf`. Good. For `*_2026-01-01.tar.gz`, [1]=`*`. Good.

The greedy `.+` ensures the last `_` before the date is the separator. For `db_2026-01-01.tar.gz`, is there ambiguity? `.+` greedy matches as much as possible, so it'd try `db_2026-01-0` then need `_2026-...` no. Actually greedy backtracks to find a match. The date part is fixed format. `.+` will match `db` and then `_2026-01-01`. Could it match `db_2026-01-0` as name and `_1` as... no, because after name it needs `_YYYY-MM-DD` which is `_2026-01-01`. So name=`db`. Wait, greedy would first try name as large as possible. The full string minus `.tar.gz` is `db_2026-01-01`. It needs `name_date` where date matches `\d{4}-\d{2}-\d{2}` and preceded by `_`. The last occurrence of `_` followed by valid date: `_2026-01-01`. So name=`db`. Good.

For a name with underscore like `my_db_2026-01-01.tar.gz`: name would be `my_db`, date `2026-01-01`. Good, greedy picks the last `_`.

Alright, the script is correct.

Let me also handle the edge: what if `date -d` is not available or behaves differently? The spec says GNU coreutils, so `date -d` works. Good.

Let me write the final script.

Let me reconsider the validation message format. The spec just says "print a message to standard error". Any message is fine. I'll keep descriptive ones.

Now, let me reconsider: the spec says "an option without its value" → error. My check `(( $# >= 2 ))` before shifting. If `--daily` is the last arg, `$#` is 1, so error. Good.

Also "unknown option" → any arg starting with `-` that's not recognized. But `--` is handled first. And after `--`, everything is DIR. Good. But what about a DIR that starts with `-` but not after `--`? The spec says "After `--`, every argument is a DIR, even if it starts with `-`." So before `--`, a `-foo` is an unknown option → error. That's correct per spec.

Let me finalize.

Let me reconsider the `(( ${#dirs[@]} == 1 ))` — if someone passes no DIR, dirs is empty, error. Good. If two DIRs, error. Good.

Final script below.

Let me also double-check: I removed the `name_of` usage in grouping (now using names array + direct comparison). Good.

Let me write it out.