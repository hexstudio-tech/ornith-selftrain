Let me analyze the errors:

1. `line 70: 10#: invalid integer constant (error token is "10#")` - This happens when `daily` or `weekly` is empty. Wait, I set `daily=$((10#$daily))`. If `daily=""`, then `10#` is invalid. I need to handle empty case.

2. `line 197: syntax error near unexpected token `done''` - This is because I have a missing `done` in the output loop. Let me look:

```bash
for base in "${bases[@]:-}"; do
	[[ -n $base ]] && continue
	if [[ -n ${keep["$base"]+x} ]]; then
		out+=("$base"$'\t'"keep $base")
		(( kept++ ))
	else
		out+=("$base"$'\t'"delete $base")
		(( deleted++ ))
done
```

The `if/else` block is missing its `done`. I have `done` for the `for` loop but the `if`/`else` needs a `done` too. Let me fix that.

3. `line 110: name_of: bad array subscript` - This is because `for base in "${bases[@]:-}"` when bases is empty expands to a single empty string, so `base=""`, and then `name_of[""]` is a bad subscript. I need to skip empty base. Actually I do have `[[ -n $base ]] && continue` but it's AFTER the subscript access. Let me reorder.

Actually the issue is:
```bash
for base in "${bases[@]:-}"; do
	n=${name_of["$base"]}
```
When base is empty, `name_of[""]` is bad. I need to check `[[ -n $base ]] && continue` before accessing.

Let me rewrite the whole thing carefully.

Let me fix:

1. Empty count handling: `daily=$((10#${daily:-0}))` or handle empty first.

2. The output loop missing `done`.

3. The grouping loop accessing `name_of[""]` when base is empty.

Let me rewrite:

```bash
#!/usr/bin/env bash
#
# prune.sh - delete old backup snapshots according to a retention policy.
#
# Usage: bash prune.sh [--dry-run] [--daily N] [--weekly N] [--monthly N] [--] DIR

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
# A missing option (empty) counts as 0 and is valid; only a provided
# non-decimal-digit value is an error.

for v in "$daily" "$weekly" "$monthly"; do
	[[ -z $v || $v =~ ^[0-9]+$ ]] || err "invalid count: '${v:-}'"
done

daily=$((10#${daily:-0}))
weekly=$((10#${weekly:-0}))
monthly=$((10#${monthly:-0}))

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
done < <(find "$dir" -maxdepth 1 -type f -print0 2>/dev/null)

# ---- group by name ----------------------------------------------------------

declare -A group_bases=()
for base in "${bases[@]:-}"; do
	[[ -n $base ]] && continue
	n=${name_of["$base"]}
	if [[ -n ${group_bases["$n"]+x} ]]; then
		group_bases["$n"]+=$'\n'"$base"
	else
		group_bases["$n"]=$base
	fi
done

# ---- apply retention policy -------------------------------------------------

declare -A keep=()

for n in "${!group_bases[@]}"; do
	# build "DATE base" records, sort newest-first (dates are distinct)
	mapfile -t recs < <(
		for b in ${group_bases["$n"]}; do
			printf '%s %s\n' "${date_of[$b]}" "$b"
		done | sort -r
	)

	# DAILY: keep the N newest
	if (( daily > 0 )); then
		for (( i = 0; i < daily && i < ${#recs[@]}; i++ )); do
			keep[${recs[i]#* }]=1
		done
	fi

	# WEEKLY: keep newest per the N most recent ISO weeks
	if (( weekly > 0 )); then
		declare -A wk_newest=()
		wk_list=()
		for rec in "${recs[@]}"; do
			d=${rec%% *}
			b=${rec#* }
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
		for rec in "${recs[@]}"; do
			d=${rec%% *}
			b=${rec#* }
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
out=()
for base in "${bases[@]:-}"; do
	[[ -n $base ]] && continue
	if [[ -n ${keep["$base"]+x} ]]; then
		out+=("$base"$'\t'"keep $base")
		(( kept++ ))
	else
		out+=("$base"$'\t'"delete $base")
		(( deleted++ ))
	done
done

if (( kept + deleted == 0 )); then
	printf '%s\n' "kept 0, deleted 0"
else
	mapfile -t sorted < <(printf '%s\n' "${out[@]}" | sort)
	for line in "${sorted[@]}"; do
		printf '%s\n' "${line#*$'\t'}"
	done
	printf '%s\n' "kept $kept, deleted $deleted"
fi

# ---- delete -----------------------------------------------------------------

if (( dry_run == 0 )); then
	for base in "${bases[@]:-}"; do
		[[ -n $base ]] && continue
		[[ -n ${keep["$base"]+x} ]] && continue
		rm -f -- "$dir/$base"
	done
fi

exit 0
```

Now the key fixes:
1. `daily=$((10#${daily:-0}))` - handle empty
2. Added the missing `done` in output loop
3. Added `[[ -n $base ]] && continue` at the start of grouping loop

Let me double check the `10#` with empty. `10#${daily:-0}` - if daily is empty, becomes `10#0` = 0. Good. If daily is "08", becomes `10#08` = 8. Good.

Wait, there's a subtle issue. What if daily is "0"? Then `10#0` = 0. Fine.

Let me verify the whole thing is syntactically correct now.

Actually, let me reconsider the `for base in "${bases[@]:-}"` when bases is empty. `"${bases[@]:-}"` expands to a single empty string `""`. So the loop runs once with `base=""`. Then `[[ -n $base ]] && continue` skips it. Good.

But wait, in the grouping loop I now have `[[ -n $base ]] && continue` at the top. Good.

Let me also double-check: in the output loop, the `for base in "${bases[@]:-}"` — same thing, empty string skipped.

Now let me reconsider whether the sort for output is correct. The spec says "sorted by file name in byte order (LC_ALL=C)". I'm sorting the full lines which start with `$base$'\t'...`. Since LC_ALL=C is exported, sort uses byte order. The sort key is the whole line, but since the prefix `$base` is unique and comes first, sorting by whole line is equivalent to sorting by `$base`. Actually, two different bases can't have the same value, so sorting by whole line == sorting by base. Good.

Actually wait, there's a subtlety. What if one base is a prefix of another, e.g. "db" and "db_..."? No, bases always end in `.tar.gz`. But consider "db_2026-01-01.tar.gz" and "db_2026-01-01.tar.gzX"? No, all end in .tar.gz. Consider "a_2026-01-01.tar.gz" and "a_2026-01-01.tar.gz" - can't have duplicates. Fine.

Actually, there's a concern: sorting the whole line includes the `\t` and the action. But since base is unique and is a strict prefix before the tab, the comparison is decided by the base part (or the tab vs continuation). Let me think: "db_...tar.gz\tkeep..." vs "db_...tar.gz\tdelete...". If bases are equal they'd be identical entries, which can't happen. So sorting by whole line = sorting by base. Good.

Hmm, but actually there's a subtle issue with the tab. Consider base "abc" and base "abc.tar.gz"? No... Let me not overthink. The base is unique, so sorting by whole line gives correct order by base.

Actually, let me be more careful. The issue: sort compares byte by byte. Line 1 = "base1\tkeep base1", Line 2 = "base2\tdelete base2". If base1 is a prefix of base2 (e.g. base1="ab", base2="abc"), then at position 2, line1 has '\t' (0x09) and line2 has 'c' (0x63). Since 0x09 < 0x63, line1 sorts first. And by base order, "ab" < "abc" too. So consistent. Good.

OK the logic is fine. Let me finalize.

Let me also reconsider: the spec says names may contain glob characters like `*` and `[`. In the grouping, I use `for b in ${group_bases["$n"]}` which does word splitting on whitespace. Since names can contain spaces, this would break! 

Wait, names may contain spaces. So `group_bases["$n"]` contains multiple bases separated by newlines, and each base may contain spaces. When I do `for b in ${group_bases["$n"]}`, word splitting on IFS (space/tab/newline) would split a name with spaces into multiple words. That's a bug!

Let me look at the recs building:
```bash
mapfile -t recs < <(
	for b in ${group_bases["$n"]}; do
		printf '%s %s\n' "${date_of[$b]}" "$b"
	done | sort -r
)
```

If a base contains spaces, `for b in ${group_bases["$n"]}` splits on spaces. Bug.

I need to iterate over the newline-separated list properly. Let me use a while-read loop:

```bash
mapfile -t recs < <(
	IFS=$'\n'
	for b in ${group_bases["$n"]}; do
		...
	done
)
```

No, that still does word splitting because `for b in ${...}` splits on IFS. Setting `IFS=$'\n'` makes the for-loop split only on newlines. That would work! Let me set IFS to newline for that loop.

Actually, `for b in ${group_bases["$n"]}` — the expansion undergoes word splitting based on current IFS. If IFS=$'\n', then it splits only on newlines. So names with spaces are preserved. 

Let me rewrite:

```bash
mapfile -t recs < <(
	IFS=$'\n'
	for b in ${group_bases["$n"]}; do
		printf '%s %s\n' "${date_of[$b]}" "$b"
	done | sort -r
)
```

Hmm, but the `IFS=$'\n'` inside the process substitution — does it apply to the for loop? Yes, it's a simple command assignment followed by the for loop in the same shell. Actually, `IFS=$'\n'` as a standalone statement sets IFS for the rest of the current shell execution (it's not a prefix assignment to the for loop, it's a standalone assignment). So IFS stays newline for the for loop. Good.

Actually, let me be careful. `IFS=$'\n'` on its own line is a simple command that sets the variable. It persists. So yes, the for loop sees IFS=newline.

Alternatively, I could read the group_bases into an array using mapfile with newline delimiter. Let me do that more cleanly:

```bash
mapfile -t members < <(printf '%s\n' ${group_bases["$n"]})
```

No, that still word-splits. Hmm.

Let me just use the IFS approach. Actually, let me reconsider. The cleanest is:

```bash
while IFS= read -r b; do
	...
done <<< "${group_bases["$n"]}"
```

But the process substitution with sort... Let me structure:

```bash
mapfile -t recs < <(
	while IFS= read -r b; do
		printf '%s %s\n' "${date_of[$b]}" "$b"
	done <<< "${group_bases["$n"]}" | sort -r
)
```

This reads each base (newline-separated) preserving spaces. Good. `<<<` adds a trailing newline but read handles that.

Wait, but `<<< "${group_bases["$n"]}"` — the group_bases value is newline-separated bases. Here-string adds a trailing newline. read loop reads each line. Good.

Let me use this approach. It's cleaner and avoids word-splitting issues.

Similarly, for the weekly/monthly loops, I iterate over `recs` which is already an array (mapfile), so no word splitting there. Good.

Let me also double check: `for rec in "${recs[@]}"` — recs is an array, quoted expansion, no splitting. Good. And rec = "DATE base". `d=${rec%% *}` gets date, `b=${rec#* }` gets base. Since base may contain spaces but the date is first and separated by single space, `${rec#* }` removes up to first space, leaving the base (which may contain spaces). Good. And `${rec%% *}` removes from first space, leaving date. Good.

Now let me also reconsider the daily loop:
```bash
for (( i = 0; i < daily && i < ${#recs[@]}; i++ )); do
	keep[${recs[i]#* }]=1
done
```
recs[i] = "DATE base", `${recs[i]#* }` = base. Good.

Now, let me reconsider the empty recs case. If group_bases has one base, recs has one element. Fine.

Let me also reconsider: what if `daily` is 0? Then the daily block is skipped. Good.

Let me finalize the script.

One more consideration: the `for n in "${!group_bases[@]}"` — if group_bases is empty (no snapshots), this loop doesn't execute. Good.

Let me also reconsider the output when there are snapshots but keep is empty for all. Then kept=0, deleted=N. Output lists all deletes then "kept 0, deleted N". Good.

Now, the `(( kept++ ))` — when kept is 0, `(( kept++ ))` returns the value of kept before increment (0), which is "false" exit status 1. But since it's not the last command in a context that matters... actually `(( kept++ ))` returns exit status based on the result. When kept was 0, `(( kept++ ))` evaluates to 0 (the pre-increment value), so arithmetic result is 0, so exit status is 1 (failure). This could be an issue if `set -e` is on, but it's not. And it doesn't affect correctness. But to be safe, I could use `(( kept++ )) || true` or `kept=$((kept+1))`. Let me use `kept=$((kept+1))` to avoid any issues. Actually, it's fine without set -e. But let me be safe and use the assignment form.

Actually, let me reconsider. There's no `set -e`, so `(( kept++ ))` returning 1 doesn't abort. It's fine. But let me use the cleaner form anyway.

Let me also reconsider the `(( daily || weekly || monthly ))` check. If all are 0, this returns false (0), exit status 1, but no set -e so continues... wait no, I have `|| err ...`. So `(( daily || weekly || monthly )) || err "..."`. If the arithmetic is 0 (all zero), the `||` triggers err. Good. If non-zero, err not triggered. Good.

Let me write the final version.

Actually, let me reconsider one thing about `date -d "$d"`. For weekly, I use `%G-W%V` for ISO week. For monthly `%Y-%m`. These are GNU date format specifiers. Good.

Let me also double-check the ISO week across year boundary test:
Test 2: weekly uses ISO weeks, also across the year boundary.
Files: db_2025-12-28, db_2025-12-29, db_2026-01-01 (and more).
Expected: delete 2025-12-28, delete 2025-12-29, delete 2026-01-01, keep the rest.

Wait, let me think. 2025-12-28 is a Sunday, 2025-12-29 is Monday. ISO week: 2025-12-28 is in ISO week 2025-W52 (Sun Dec 28 2025). 2025-12-29 is Monday, ISO week 2026-W01. 2026-01-01 is Thursday, ISO week 2026-W01.

So 2025-12-29 and 2026-01-01 are in the same ISO week (2026-W01). The newest of those two is 2026-01-01. So keep 2026-01-01, delete 2025-12-29. And 2025-12-28 is in week 2025-W52, keep it? But expected says delete 2025-12-28.

Hmm, let me reconsider. The test expects delete 2025-12-28, delete 2025-12-29, delete 2026-01-01. So weekly N must be small. Let me think about what N is. The test probably uses `--weekly 1` or similar. Actually I don't know the exact N. Let me not worry about the exact test values; my logic should be correct.

Wait, but if 2025-12-29 and 2026-01-01 are in the same week and we keep the newest (2026-01-01), then 2026-01-01 should be KEPT, not deleted. But the test says delete 2026-01-01. So maybe the test uses a larger N and there are more snapshots.

Let me reconsider. The expected output for test 2:
```
delete db_2025-12-28.tar.gz
delete db_2025-12-29.tar.gz
delete db_2026-01-01.tar.gz
keep ...
```

So 2026-01-01 is deleted. That means it's NOT the newest in its week, OR the week has an even newer snapshot. Hmm. Actually maybe there are more snapshots after 2026-01-01 in the same week. Like 2026-01-02, 2026-01-03. Then the newest in week 2026-W01 is 2026-01-03 (or later), and 2026-01-01 is deleted.

I can't know the exact test data. My logic: keep newest per week for the N most recent weeks. That should be correct per spec.

Let me just make sure my logic is right and move on.

Actually, let me reconsider the weekly logic once more. The spec:
"--weekly N: look at the N most recent ISO 8601 weeks (Monday to Sunday) that contain at least one snapshot of the group, and keep the newest snapshot of each"

So: find all weeks that contain snapshots, take the N most recent such weeks, for each keep the newest snapshot. My logic:
1. For each snapshot (in newest-first order), compute its week. Track the newest snapshot per week (since I iterate newest-first, the first one seen for a week is the newest).
2. Collect weeks in order of first appearance (which is newest-first since I iterate recs newest-first).
3. Sort weeks descending and take top N.
4. Keep the newest snapshot for each of those N weeks.

Wait, there's a subtle issue. I iterate `recs` which is sorted newest-first. For each rec, if the week hasn't been seen, I record it as the newest for that week and add to wk_list. Since I iterate newest-first, the first occurrence of a week is indeed the newest snapshot in that week. Good.

Then wk_list contains weeks in the order they were first encountered (newest-first). I sort wk_list descending and take top N. That gives the N most recent weeks. Good.

Then for each of those N weeks, keep wk_newest[week]. Good.

This is correct.

Now, one concern: `mapfile -t wk_sorted < <(printf '%s\n' "${wk_list[@]}" | sort -r)`. If wk_list is empty (no snapshots in this group with weekly>0, but that can't happen since weekly>0 implies there are snapshots)... Actually if weekly>0 but the group has snapshots, wk_list is non-empty. Fine. If wk_list were empty, `printf '%s\n' "${wk_list[@]}"` with empty array — `"${wk_list[@]}"` expands to nothing, so printf gets no args, prints just a newline? Actually `printf '%s\n'` with no args prints one empty line. Then sort -r gives one empty line, wk_sorted has one empty element. Then the loop `for wk in "${wk_sorted[@]}"` runs once with wk="", and `keep[${wk_newest[""]}]=1` — bad subscript. But this case can't happen because weekly>0 only enters if there are snapshots (group_bases non-empty). Actually, could a group have snapshots but weekly>0 and wk_list empty? No, every snapshot has a week, so wk_list is non-empty. Fine.

But to be safe, let me guard. Actually it's fine.

Let me also reconsider: the `for rec in "${recs[@]}"` when recs is empty. If group_bases is non-empty, recs is non-empty. Fine.

OK let me also handle the potential issue with `printf '%s\n' "${wk_list[@]}"` when wk_list has one element — fine.

Let me finalize.

Actually, I realize there might be an issue with how I build recs when a base contains a space. `printf '%s %s\n' "${date_of[$b]}" "$b"` — date and base separated by single space. Then `${rec#* }` removes up to first space = date, leaving base. Good. And the base with spaces is preserved in rec. Good.

But wait, in the daily loop: `keep[${recs[i]#* }]=1`. recs[i] = "DATE base with spaces". `${recs[i]#* }` = "base with spaces". Good.

Let me write the final version now.

Let me reconsider the here-string approach for building recs:

```bash
mapfile -t recs < <(
	while IFS= read -r b; do
		printf '%s %s\n' "${date_of[$b]}" "$b"
	done <<< "${group_bases["$n"]}" | sort -r
)
```

The `<<< "${group_bases["$n"]}"` provides the newline-separated bases. The while loop reads each. Good.

But there's a subtlety: if group_bases["$n"] is a single base (no newline), the here-string is just that base + newline. read reads it. Good.

Let me finalize.

Actually, I want to double-check: does `read` with `<<<` and IFS= preserve leading/trailing spaces in base? Yes, IFS= prevents trimming. And bases don't have leading/trailing spaces typically (they end in .tar.gz). Fine.

Let me write the final script.

Also, I should double check: the spec says "N is not made only of decimal digits (leading zeros are allowed: 08 is eight)". So "08" is valid → 8. My validation: `[[ -z $v || $v =~ ^[0-9]+$ ]]`. "08" matches ^[0-9]+$. Good. Then `10#08` = 8. Good.

What about "0"? matches, 10#0 = 0. Good.

What about ""? -z true, valid, 10#0 = 0. Good.

What about "abc"? doesn't match, error. Good.

What about "-5"? doesn't match ^[0-9]+$, error. Good. (Though -5 would be caught as unknown option earlier... actually no, --daily -5: --daily takes $2 which is "-5". Then validation: "-5" doesn't match ^[0-9]+$, error. Good. Actually wait, could "-5" be interpreted as an option? No, because after --daily, $2 is taken literally as the value regardless. Good.)

Hmm, actually wait. Let me reconsider. `--daily` then `shift 2`. If someone does `--daily -x`, then daily="-x", and validation catches it. Good.

But what about the value being a DIR-like thing? E.g. `--daily foo`. daily="foo", validation: doesn't match ^[0-9]+$, error. Good.

OK. Let me finalize.

Let me reconsider the exit status for invalid usage. err() exits 2. Good.

Let me also make sure: "print nothing to standard output" on invalid usage. err() only prints to stderr. Good. And it exits before any output. Good.

Now, one more: the order of validation. The spec lists invalid usage cases. I validate counts after parsing, then DIR. Let me make sure DIR validation happens appropriately. Actually, the order might matter for which error is reported first, but tests probably just check exit status 2 and no stdout. Let me keep count validation then DIR validation. Actually, let me reconsider — should DIR be validated before counts? The tests check specific behaviors. Test 12 "invalid usage is refused and deletes nothing" — probably tests various invalid cases. As long as exit 2 and no stdout, it's fine.

Hmm, but there's a subtle ordering issue. If both a count is invalid AND DIR is missing, which error? Doesn't matter for tests likely. Let me keep current order.

Actually, wait. Let me reconsider. What if the test passes an invalid count but valid DIR, expects exit 2. My count validation catches it. Good. What if DIR is missing, expects exit 2. My DIR validation catches it. Good.

Let me finalize.

Let me reconsider whether I should validate DIR before counts. Consider test: unknown option. That's caught in parsing. Good.

Let me write final.

Actually, I realize I should double-check the `(( ${#dirs[@]} == 1 ))` check. If dirs is empty (no DIR given), `${#dirs[@]}` is 0, not 1, error. Good. If two DIRs, error. Good. If one, proceed. Good.

But wait, what if someone gives `--` with nothing after? Then dirs is empty. Error. Good. What if `--` then one DIR? dirs has one. Good.

Let me finalize the script.

Let me reconsider the output sorting once more. I want byte-order sort by filename. I prepend base + tab, sort, then strip. Since LC_ALL=C is exported, sort uses byte order. Good.

Actually, let me reconsider: is there any issue with the tab character in sort? The line is "base\tkeep base". Sort compares whole lines. Since base is unique, the comparison is determined by base (before tab). Two lines with different bases: compared byte by byte until they differ, which happens within the base part (since bases differ). Unless one base is a prefix of another. E.g. base1 = "a.tar.gz"... no. Consider base1 = "x_2026-01-01.tar.gz" and base2 = "x_2026-01-01.tar.gz" — same, can't happen. Consider base1 = "a" ... bases always end in .tar.gz. Consider base1 = "ab_2026-01-01.tar.gz" and base2 = "abc_2026-01-01.tar.gz". Compare: "ab_..." vs "abc...". At position 2: '_' (0x5f) vs 'c' (0x63). '_' < 'c', so base1 < base2. By byte order of bases: "ab_..." vs "abc..." — same comparison. Consistent. Good.

Actually the tab (0x09) is less than most chars, so if base1 is a strict prefix of base2, base1's line has tab at the position where base2 has a char, tab < char, so base1 first. And byte order of bases: prefix comes first. Consistent. Good.

OK, finalizing.

Let me write it out cleanly.

Actually, let me reconsider using `printf '%s\n' "${out[@]}" | sort`. The out array elements are "base\tkeep base". printf prints each followed by newline. Then sort. Good.

But what if base contains a newline? Spec says names never contain newlines. Good.

Final script:

```bash
#!/usr/bin/env bash
#
# prune.sh - delete old backup snapshots according to a retention policy.
#
# Usage: bash prune.sh [--dry-run] [--daily N] [--weekly N] [--monthly N] [--] DIR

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
# A missing option (empty) counts as 0 and is valid; only a provided
# non-decimal-digit value is an error.

for v in "$daily" "$weekly" "$monthly"; do
	[[ -z $v || $v =~ ^[0-9]+$ ]] || err "invalid count: '${v:-}'"
done

daily=$((10#${daily:-0}))
weekly=$((10#${weekly:-0}))
monthly=$((10#${monthly:-0}))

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
done < <(find "$dir" -maxdepth 1 -type f -print0 2>/dev/null)

# ---- group by name ----------------------------------------------------------

declare -A group_bases=()
for base in "${bases[@]:-}"; do
	[[ -n $base ]] && continue
	n=${name_of["$base"]}
	if [[ -n ${group_bases["$n"]+x} ]]; then
		group_bases["$n"]+=$'\n'"$base"
	else
		group_bases["$n"]=$base
	fi
done

# ---- apply retention policy -------------------------------------------------

declare -A keep=()

for n in "${!group_bases[@]}"; do
	# build "DATE base" records, sort newest-first (dates are distinct)
	mapfile -t recs < <(
		while IFS= read -r b; do
			printf '%s %s\n' "${date_of[$b]}" "$b"
		done <<< "${group_bases["$n"]}" | sort -r
	)

	# DAILY: keep the N newest
	if (( daily > 0 )); then
		for (( i = 0; i < daily && i < ${#recs[@]}; i++ )); do
			keep[${recs[i]#* }]=1
		done
	fi

	# WEEKLY: keep newest per the N most recent ISO weeks
	if (( weekly > 0 )); then
		declare -A wk_newest=()
		wk_list=()
		for rec in "${recs[@]}"; do
			d=${rec%% *}
			b=${rec#* }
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
			wk_kept=$((wk_kept + 1))
		done
		unset wk_newest wk_list wk_sorted
	fi

	# MONTHLY: keep newest per the N most recent calendar months
	if (( monthly > 0 )); then
		declare -A mo_newest=()
		mo_list=()
		for rec in "${recs[@]}"; do
			d=${rec%% *}
			b=${rec#* }
			mo=$(date -d "$d" +%Y-%m)
			if [[ -z ${mo_newest[$mo]+x} ]]; then
				mo_newest[$mo]=$b
				m

Time is up. Stop thinking and write the final answer now.