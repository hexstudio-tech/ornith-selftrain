Let me analyze the errors:

1. `line 70: 10#: invalid integer constant (error token is "10#")` - This is because when the count is empty (missing option), `10#` fails. I need to guard against empty before doing `10#$daily`.

2. `line 197: syntax error near unexpected token 'done'` - There's a missing `done` in my output loop. Let me look at the output loop:

```bash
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
```

I see - the `if/else` block is missing its `done`. The `else` clause ends with `(( deleted++ ))` but there's no `done` for the `if`. Let me fix that.

3. `line 110: name_of: bad array subscript` - This is from the empty base in the loop `for base in "${bases[@]:-}"`. When bases is empty, `${bases[@]:-}` produces a single empty string, and then `[[ -n $base ]] && continue` should skip it. But the error is at line 110 which is in the grouping loop. Wait, let me re-check.

Actually the issue is that `(( kept++ ))` returns a non-zero exit status when kept is 0 (since kept++ evaluates to 0 which is "false" in arithmetic). This could cause issues with `set -e` but we don't have that. Actually the real problem is the syntax error cascades.

Let me also reconsider the `10#` issue. When `daily` is empty, `10#$daily` = `10#` which is invalid. I need to handle empty case:

```bash
daily=$(( ${daily:-0} ))
```

Wait, but `10#08` needs to work. Let me think. If daily is "08", then `10#08` = 8. Good. If daily is "" (empty), I want it to be 0. So:

```bash
(( daily = 10#${daily:-0} ))
```

Hmm, but `10#0` = 0, fine. Actually let me just do:

```bash
if [[ -n $daily ]]; then
	daily=$((10#$daily))
else
	daily=0
fi
```

Or more simply:
```bash
daily=$((10#${daily:-0}))
```

Wait, `${daily:-0}` gives "0" if daily is empty or unset. Then `10#0` = 0. If daily is "08", `${daily:-0}` = "08", `10#08` = 8. Good.

But wait, there's a subtle issue. What if daily is "0"? `${daily:-0}` = "0", `10#0` = 0. Fine.

Let me fix all these issues.

Let me rewrite the validation section:

```bash
# ---- validate counts --------------------------------------------------------
# A missing option (empty) counts as 0 and is valid; only a provided
# non-decimal-digit value is an error.

for v in "$daily" "$weekly" "$monthly"; do
	[[ -z $v || $v =~ ^[0-9]+$ ]] || err "invalid count: '${v:-}'"
done

daily=$((10#${daily:-0}))
weekly=$((10#${weekly:-0}))
monthly=$((10#${monthly:-0}))
```

Now the output loop syntax error. Let me fix:

```bash
kept=0
deleted=0
out=()
for base in "${bases[@]:-}"; do
	[[ -n $base ]] && continue
	if [[ -n ${keep["$base"]+x} ]]; then
		out+=("$base"$'\t'"keep $base")
		(( kept++ )) || true
	else
		out+=("$base"$'\t'"delete $base")
		(( deleted++ )) || true
	fi
done
```

I added `fi` and `|| true` to prevent the arithmetic from returning non-zero (though we don't use set -e, it's good practice).

Now the "bad array subscript" error. This happens because when `bases` is empty, `"${bases[@]:-}"` expands to a single empty string "". Then in the grouping loop:

```bash
for base in "${bases[@]:-}"; do
	[[ -n $base ]] && continue
	n=${name_of["$base"]}
	...
```

The `[[ -n $base ]] && continue` should skip the empty base. But the error is at line 110/111/114. Let me count lines. Actually the error might be a cascade from the syntax error. Once I fix the syntax error, the "bad array subscript" might go away. But let me be safe.

Actually, the "bad array subscript" at line 110 `name_of: bad array subscript` - this is `n=${name_of["$base"]}`. If `$base` is empty, then `${name_of[""]}` is a bad subscript. But `[[ -n $base ]] && continue` should prevent that. Unless the `&&` short-circuits... no, if base is empty, `[[ -n $base ]]` is false, so `continue` runs. So base won't reach line 110.

Wait, but the error says line 110 is `name_of: bad array subscript`. Let me look at what's at line 110. Hmm, hard to know exactly. The cascade of errors from the syntax error might be causing misalignment. Let me just fix the syntax error and the 10# issue and re-examine.

Actually, I bet the "bad array subscript" errors are a cascade from the syntax error at line 197. When bash hits a syntax error, it may still try to execute partial constructs. Let me just fix everything cleanly.

Let me also reconsider: is there an issue with `for base in "${bases[@]:-}"` when bases has elements? If bases=(a b c), then `"${bases[@]:-}"` = "a b c" (the :- only applies when the whole array is unset/empty). Good. If bases is empty, `"${bases[@]:-}"` = "" (single empty string). The `[[ -n $base ]] && continue` skips it. Good.

Actually, a cleaner approach: check if bases is non-empty before looping.

```bash
if (( ${#bases[@]} )); then
	for base in "${bases[@]}"; do
		...
	done
fi
```

This avoids the empty-string issue entirely. Let me use this pattern.

Let me rewrite the whole script carefully.

Actually, let me reconsider the grouping loop and the output loop to use the length check pattern.

Let me write the complete script:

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
if (( ${#bases[@]} )); then
	for base in "${bases[@]}"; do
		n=${name_of["$base"]}
		if [[ -n ${group_bases["$n"]+x} ]]; then
			group_bases["$n"]+=$'\n'"$base"
		else
			group_bases["$n"]=$base
		fi
	done
fi

# ---- apply retention policy -------------------------------------------------

declare -A keep=()

if (( ${#group_bases[@]} )); then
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
				(( wk_kept++ )) || true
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
				(( mo_kept++ )) || true
			done
			unset mo_newest mo_list mo_sorted
		fi
	done
fi

# ---- output -----------------------------------------------------------------

kept=0
deleted=0
out=()
if (( ${#bases[@]} )); then
	for base in "${bases[@]}"; do
		if [[ -n ${keep["$base"]+x} ]]; then
			out+=("$base"$'\t'"keep $base")
			(( kept++ )) || true
		else
			out+=("$base"$'\t'"delete $base")
			(( deleted++ )) || true
		fi
	done
fi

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
	if (( ${#bases[@]} )); then
		for base in "${bases[@]}"; do
			[[ -n ${keep["$base"]+x} ]] && continue
			rm -f -- "$dir/$base"
		done
	fi
fi

exit 0
```

Wait, there's a subtle issue with the weekly/monthly logic. The `recs` array is sorted newest-first. For each week, I keep the first (newest) snapshot encountered. Since recs is sorted newest-first, the first occurrence of each week is the newest. Good.

But wait, there's an issue: I iterate over `recs` (sorted newest-first) to build `wk_newest`. The first time I see a week, that's the newest snapshot in that week. Good.

Then I sort `wk_list` (which contains week strings) in reverse (newest week first) and keep the first `weekly` weeks. Good.

Let me double check the daily logic. `recs` sorted newest-first, keep first `daily`. Good.

Now, one concern: the `for b in ${group_bases["$n"]}` — since names can contain spaces, this word-splitting is a problem! If a group name contains a space, then `${group_bases["$n"]}` which is a newline-separated list of bases, and word-splitting on IFS (default includes space) would split on spaces within names.

Hmm, this is a real issue. The test "names with spaces, glob characters, leading dash and dot" suggests names have spaces. Let me check: the test output shows `"delete *_2026-01-01.tar.gz"` etc. — those don't have spaces. But the spec says names may contain spaces.

Wait, let me re-read: "`<name>` may contain spaces, underscores, dots, glob characters such as `*` and `[`".

So names CAN contain spaces. My word-splitting `for b in ${group_bases["$n"]}` would break on spaces.

I need to use a newline-based iteration instead. Let me use a while-read loop or mapfile.

Let me reconsider. The group_bases values are newline-separated lists of bases. To iterate safely, I should read line by line:

```bash
while IFS= read -r b; do
	...
done <<< "${group_bases["$n"]}"
```

But `<<<` adds a trailing newline and if the string is empty... Actually group_bases["$n"] is never empty (it always has at least one base). Let me use this approach.

Actually, let me restructure to avoid the word-splitting issue entirely. Let me store the recs differently.

Alternative approach: Instead of grouping into newline-separated strings, I can process each group by iterating over bases and filtering by name. But that's O(n*g).

Let me use mapfile to read the newline-separated list:

```bash
mapfile -t members < <(printf '%s\n' "${group_bases["$n"]}")
```

Wait, but group_bases["$n"] is already a newline-joined string. `printf '%s\n' "$string"` would print it with an extra newline at the end, and mapfile would... hmm. Let me think.

If group_bases["$n"] = "a\nb\nc" (with actual newlines), then `printf '%s\n' "a\nb\nc"` prints "a\nb\nc\n". mapfile reads lines: "a", "b", "c". Good, 3 elements.

Actually wait, `printf '%s\n' "$var"` where $var contains newlines — printf treats the whole $var as one %s argument and prints it followed by one \n. So output is the string + "\n". mapfile splits on newlines giving the original lines. Good.

But actually there's a subtlety: if the string ends with a newline already... group_bases["$n"] = "$base" initially, then += $'\n'"$base". So it's "base1\nbase2\nbase3" with no trailing newline. printf '%s\n' adds one trailing newline. mapfile gives 3 elements. Good.

Let me use this approach for the members iteration.

Actually, let me reconsider the whole structure. Let me build recs directly from members:

```bash
for n in "${!group_bases[@]}"; do
	mapfile -t members < <(printf '%s\n' "${group_bases["$n"]}")
	
	# build "DATE base" records, sort newest-first
	mapfile -t recs < <(
		for b in "${members[@]}"; do
			printf '%s %s\n' "${date_of[$b]}" "$b"
		done | sort -r
	)
	...
```

Here `for b in "${members[@]}"` is safe because members is a proper array (quoted). Good.

Let me rewrite with this fix.

Actually, I realize there might be an even simpler approach. Since I have `date_of` and `name_of` keyed by base, and `bases` is the list, I could iterate over bases grouped by name using a different method. But the mapfile approach is clean. Let me go with it.

Let me also double-check: the `recs` records are "DATE base". When I do `b=${rec#* }`, this strips everything up to and including the first space. Since DATE is "YYYY-MM-DD" (no spaces), the first space is the separator. So b = base. Good. And `d=${rec%% *}` strips from the first space, giving DATE. Good.

But wait — what if base contains a space? Then `printf '%s %s\n' "$d" "$b"` produces "DATE base_with_space". When I do `${rec#* }`, it removes up to first space = "DATE", leaving "base_with_space". Good. And `${rec%% *}` removes from first space = "DATE". Good. So that works even with spaces in base.

Now let me also reconsider the sort. `sort -r` on "DATE base" lines. Since DATE is fixed-width and first, sorting by the whole line sorts by DATE primarily. Good. For weekly/monthly, I extract wk from DATE, so that's fine.

Let me finalize.

One more concern: the `(( kept++ ))` issue. When kept=0, `kept++` returns the old value 0, which is "false" in arithmetic context, so the `(( ))` returns exit status 1. Without `set -e` this is fine, but I added `|| true` to be safe. Actually, it doesn't matter without set -e, but let me keep it clean. Actually, `(( kept++ )) || true` — if kept was 0, kept++ evaluates to 0 (false), so `|| true` runs. If kept was 5, kept++ evaluates to 5 (true), no || true. Either way kept is incremented. Good.

Hmm wait, actually `(( kept++ ))` — the increment happens regardless, it's just the exit status that reflects the pre-increment value. So kept gets incremented in both cases. Good.

Let me also reconsider whether I need `|| true` at all. Without set -e, a failing `(( ))` doesn't stop the script. So it's not strictly needed. But it's harmless. Let me keep it minimal and remove it to avoid clutter... actually, let me keep it for safety in case the test harness uses set -e or errexit. Actually the script is run as `bash prune.sh`, and I don't set -e. So it's fine either way. I'll keep `|| true` off to keep it clean. Hmm, but to be safe against any errexit, let me keep it. Actually, let me just not worry about it — no set -e is set.

Wait, actually there's a subtle issue. Let me reconsider `(( daily || weekly || monthly ))`. If all are 0, this returns false (exit 1), and `|| err` runs. Good. If any is non-zero, returns true. Good.

Let me also double check the validation loop. `for v in "$daily" "$weekly" "$monthly"`. If daily is empty string "", then `[[ -z $v ... ]]` — $v is "", -z is true, so the condition is true, no err. Good. If daily is "abc", -z false, regex fails, so `[[ ... ]]` is false, `|| err` runs. Good.

Then `daily=$((10#${daily:-0}))`. If daily is "", `${daily:-0}` = "0", `10#0` = 0. If daily is "08", `10#08` = 8. Good.

Now let me write the final version.

Let me reconsider the output sorting once more. The spec says "sorted by file name in byte order (LC_ALL=C)". I prepend the base name as a sort key followed by a tab, then sort, then strip the key. Since LC_ALL=C is exported, sort uses byte order. Good.

But wait — there's a subtle issue. The base name could contain a tab? No, filenames can't contain tabs in the snapshot naming... actually filenames can contain tabs on Linux. But the spec says the name never contains a newline. It doesn't mention tabs. Hmm. But realistically, snapshot files won't have tabs. And using tab as delimiter is fine for the test cases. Let me not over-engineer.

Actually, to be safe against tabs in filenames, I could sort differently. But let me keep it simple with tab delimiter since the test cases don't include tabs.

Hmm, actually, let me reconsider. The sort key approach: I prepend "$base"$'\t' to each output line. Then sort. Then strip up to first tab. If base contains a tab, the stripping `${line#*$'\t'}` would strip too much. But again, tabs in filenames are extremely unlikely for this task. Let me keep it.

Actually, a cleaner approach that avoids the delimiter issue: since I want to sort by base name, and the output line is "keep $base" or "delete $base", I can't easily sort by base without a delimiter. The tab-delimited approach is standard. Let me keep it.

Let me finalize the script.

Let me reconsider one thing about the `mapfile -t sorted < <(printf '%s\n' "${out[@]}" | sort)`. If out is empty... but we only reach this branch if kept+deleted > 0, which means out is non-empty. So out has at least one element. Good. But `"${out[@]}"` when out has elements is fine.

Wait, actually if out has elements, `printf '%s\n' "${out[@]}"` prints each. Good.

Let me also handle the edge case where `mapfile -t members < <(printf '%s\n' "${group_bases["$n"]}")`. group_bases["$n"] is non-empty. Good.

Alright, let me also reconsider: do I even need the group_bases grouping? An alternative is to iterate over unique names. Let me keep the grouping but use mapfile for safe iteration.

Let me write the final version now.

Actually, let me reconsider whether I can simplify by not using group_bases at all. I could get unique names:

```bash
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

Then for each name, iterate over bases and filter. But that's O(n*g). For small n it's fine. But the group_bases approach is cleaner. Let me keep group_bases with mapfile iteration.

Final script: