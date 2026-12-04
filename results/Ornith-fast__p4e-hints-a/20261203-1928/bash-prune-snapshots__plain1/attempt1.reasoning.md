There are several errors:

1. `10#: invalid integer constant` — this happens when `daily` or `weekly` is empty. Wait, I set `daily=$((10#$daily))`. If `daily=""`, then `10#` fails. I need to guard against empty. Let me use `${daily:-0}` or check.

Actually `10#` with empty string fails. I should default empty to 0. Let me do:
```
daily=$((10#${daily:-0}))
```

2. Syntax error at line 197 `done` — I have a missing `done` in the output loop. Let me look:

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

The `if` block needs a `done`, and the `for` loop needs a `done`. I only have one `done` at the end. Let me fix that.

3. `name_of: bad array subscript` — this happens when `base` is empty (from `${bases[@]:-}` expansion producing an empty element). The `[[ -n $base ]] && continue` should catch it, but the error is at line 110/111 which is in the grouping loop. Wait, actually the error occurs because when `bases` is empty, `${bases[@]:-}` expands to a single empty string, and then... actually the `[[ -n $base ]] && continue` should skip it. But the error says line 110 `name_of: bad array subscript`. Hmm.

Wait, actually the issue: when `daily`/`weekly`/`monthly` are empty and `10#` fails, the script might exit? No, `(( ))` arithmetic... Actually `daily=$((10#$daily))` with empty daily — the `$((...))` command fails but doesn't exit the script (no `set -e`). So daily stays unset or the assignment fails.

Actually the real problem: the `10#` error causes the script to continue but `daily` is not set properly. Then later errors cascade.

But the `bad array subscript` error at line 110 — let me think. Line 110 is in the grouping loop:
```bash
for base in "${bases[@]:-}"; do
	[[ -n $base ]] && continue
	n=${name_of["$base"]}
```

If `base` is empty, `[[ -n $base ]]` is false, so `continue` skips. So that shouldn't error... unless `bases` is empty and `${bases[@]:-}` produces one empty element, which is skipped. Hmm.

Wait, actually the `bad array subscript` might be because `name_of["$base"]` where base is empty. But we skip empty base. Let me re-examine.

Actually, maybe the issue is different. Let me reconsider. The `(( kept++ ))` — when `kept` is 0, `(( kept++ ))` returns the pre-increment value 0, which is "false" in arithmetic, returning exit status 1. That's fine, doesn't crash.

Hmm, but the real issue causing cascade: the `10#` errors. Let me fix those first, then the syntax error, then re-examine.

Actually wait — the syntax error at line 197 `done` is a fatal parse error. Bash parses the whole script before executing. So the syntax error would prevent execution entirely. But we also see runtime errors. That's contradictory unless... Actually bash reports syntax errors as it parses, but with `source`-like execution it might parse function by function. Actually no.

Hmm, actually the errors shown are a mix. The syntax error would be fatal. Let me just fix everything.

Let me rewrite carefully:

The output loop:
```bash
for base in "${bases[@]:-}"; do
	[[ -n $base ]] && continue
	if [[ -n ${keep["$base"]+x} ]]; then
		out+=("$base"$'\t'"keep $base")
		(( kept++ ))
	else
		out+=("$base"$'\t'"delete $base")
		(( deleted++ ))
	fi
done
```

I need to add `fi` before the final `done`.

For the `10#` fix:
```bash
daily=$((10#${daily:-0}))
weekly=$((10#${weekly:-0}))
monthly=$((10#${monthly:-0}))
```

For the `bad array subscript` — this is likely a consequence of the script not actually failing there but the `10#` errors cascading. Actually, let me think again. When `10#` fails, `daily` is not assigned (the assignment fails). Actually in bash, `daily=$((10#))` — the `$((...))` evaluates to empty or errors. Let me test mentally: `$((10#))` → bash error "10#: invalid integer constant", and the result is empty. So `daily=""`. Then `(( daily || weekly || monthly ))` → `(( || || ))` which is a syntax error? No, `(( "" || "" || "" ))`... hmm, empty strings in arithmetic. Actually `(( daily ))` with daily="" → treated as 0, fine. But `(( daily || weekly || monthly ))` with all empty → `(( 0 || 0 || 0 ))` → false, exit status 1, but doesn't crash. Then the script continues to the rest.

Actually the `bad array subscript` at line 110... Let me look at what's at line 110. In my script the grouping loop. Let me recount. Actually the line numbers in the error are approximate. The key issue is the empty base subscript.

Actually, I bet the real issue: when `daily`/`weekly`/`monthly` all end up empty (due to 10# failure), then `(( daily || weekly || monthly ))` is false → err exits with status 2. That would explain status 2 for tests 8, 9, 10, 11. And test 12 (invalid usage) passes.

But then why the syntax error at 197? That's a parse error that should always fire. Unless the file as executed is different. Hmm.

Wait — actually maybe the syntax error is the root cause and it's preventing proper execution. Let me just fix all issues:

1. Fix `10#` with `${var:-0}`.
2. Fix the missing `fi` in output loop.
3. Ensure empty base is skipped before subscript.

Let me also double check: the `bad array subscript` for `name_of["$base"]` when base is empty. With `set -u`? No, I don't have `set -u`. But bash gives "bad array subscript" for empty subscript even without set -u? Actually yes, empty subscript is an error in bash for associative arrays. But we skip empty base with `[[ -n $base ]] && continue`. 

Hmm, but `${bases[@]:-}` — when bases is empty array, this expands to a single empty string argument. Then the loop runs once with base="". `[[ -n "" ]]` is false, so `continue`. So name_of["$base"] is never reached with empty base. Good.

Unless... the issue is that `bases` contains an actual empty string element? No.

Let me reconsider. Maybe the `bad array subscript` is because of the `10#` failure causing `daily` etc. to be unset, and then... no.

Actually, I think the cascade is: syntax error at line 197 means the script fails to parse. When bash fails to parse, it may still have executed earlier parts? No.

Let me just fix everything and be careful. Let me rewrite the whole script cleanly.

Actually, I realize the syntax error is the most critical. Let me make sure all loops are properly closed.

Let me rewrite:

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
	fi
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

Wait, there's still the `bad array subscript` concern. Let me think about when `bases` is empty. `${bases[@]:-}` with empty array → expands to empty string. Loop runs with base="". `[[ -n "" ]]` false → continue. Good, name_of not accessed with empty.

But wait, the error was at line 110-114 which is the grouping loop. And it says `name_of: bad array subscript`. This happens if base is empty AND the `[[ -n $base ]] && continue` didn't skip. But it should skip...

Oh wait! I bet the issue is operator precedence: `[[ -n $base ]] && continue`. If `[[ -n $base ]]` is true (base non-empty), then `continue` runs. If false (base empty), the `&&` short-circuits and the compound returns false, but that's fine, we just fall through. So for empty base, we continue. Good.

Hmm, but actually the `bad array subscript` might be a red herring caused by the `10#` error making the script behave oddly. Actually no, the syntax error at 197 is the real killer.

Actually, I realize: the syntax error means the ENTIRE script fails to parse. So NONE of it runs. But the errors show runtime messages too. This is confusing. 

Oh! I think I understand. When bash encounters a syntax error during parsing of a script that's being run, it reports the error. But the `10#` errors are runtime. So maybe bash parsed and ran the first part, hit the syntax error later...

Actually, bash parses and executes line by line for the most part, but it does parse complete commands. A syntax error in a later command is only detected when bash reaches that command during execution. So the script runs until it hits the malformed command (the loop missing `fi`), reports the syntax error, and exits.

But the `10#` errors happen earlier (line 70-71), before the syntax error (line 197). So the order makes sense:
1. Line 70-71: `10#` errors (runtime, daily/weekly empty)
2. These cause `(( daily || weekly || monthly ))` to be false → err → exit 2

Wait, but then the script would exit at the err before reaching line 197. Unless the `10#` error doesn't set daily to empty but leaves it unset, and `(( daily || ...))` ... hmm.

Actually, let me reconsider. `daily=$((10#${daily:-0}))`. With my fix, daily becomes 0. Without fix, `daily=$((10#))` → error, daily="". Then `(( daily || weekly || monthly ))` with all empty. `(( "" || "" || "" ))`. In bash arithmetic, empty string is treated as 0. So `(( 0 || 0 || 0 ))` = 0 = false → err → exit 2.

So tests 8,9,10,11 fail with exit 2 due to the `10#` → empty → all-zero → err. That explains those.

Test 12 (invalid usage) passes because it's testing invalid input.

But the syntax error at 197 — when does that fire? If the script exits at the err (line ~75), it never reaches 197. So the syntax error must fire in a different test where daily/weekly/monthly are valid.

Hmm, but the syntax error would prevent the whole script from running in those tests too. Actually no — bash executes commands sequentially. It parses each command as it goes. When it reaches the malformed `for...done` (missing `fi`), it reports the syntax error and exits. So in tests where the script gets past the validation (valid counts), it runs until the syntax error.

Wait, but the syntax error is in the OUTPUT loop which comes after validation. So if validation passes, the script runs discovery, grouping, retention, then hits the output loop syntax error. That matches: tests 8,9,10,11 have valid counts, so they pass validation, then hit the syntax error.

But tests 8,9,10,11 ALSO show the `10#` errors. That means even with valid counts, the `10#` fails? No...

Oh! I see. In test 9 (leading zeros), the counts are like "08". `10#08` — wait, 08 in base 10 is fine. But actually the error is `10#: invalid integer constant`. Hmm, that happens with empty. 

Actually, maybe test 9 passes "08" and my code does `10#08` which is fine (=8). So why the error?

Wait, the errors shown for test 9:
```
# /home/.../prune.sh: line 70: 10#: invalid integer constant (error token is "10#")
# /home/.../prune.sh: line 71: 10#: invalid integer constant (error token is "10#")
```
Lines 70-71 are the daily and weekly `10#` lines. So daily and weekly are empty in test 9? Test 9 is "numbers with leading zeros are decimal". Maybe the test only passes `--monthly 08` or something, leaving daily and weekly empty. Then `10#` with empty fails.

YES. That's it. If a test passes only `--monthly 08` (daily and weekly missing/empty), then `daily=""` and `weekly=""`, and `10#` fails.

So my fix `10#${daily:-0}` handles empty. 

Now the syntax error at 197 — this is the missing `fi`. Let me make sure I add it.

Let me also reconsider the `bad array subscript`. This appears in tests 10 and 11. Test 10 is "empty directory". With empty bases, `${bases[@]:-}` gives empty string, loop skips it. But the error shows at line 110-114 (grouping loop). Hmm.

Actually, wait. When `daily`/`weekly`/`monthly` are empty and `10#` fails, the script continues (error doesn't exit). Then `(( daily || weekly || monthly ))` — all empty → false → err → exit 2. So the script exits before grouping. So the `bad array subscript` in test 10 must be from a different path.

Test 10 is "empty directory" — it probably passes valid counts like `--daily 1`. So daily=1, weekly="", monthly="". Then `10#` for weekly and monthly with empty → error, but daily=1 is fine. Then `(( 1 || "" || "" ))` = 1 = true, continues. Then discovery finds no snapshots, bases empty. Then grouping loop: `${bases[@]:-}` → empty string → skip. Then retention: `for n in "${!group_bases[@]}"` — group_bases empty, so loop doesn't run. Then output: bases empty → `kept + deleted == 0` → print "kept 0, deleted 0". Then exit.

So where's the `bad array subscript`? Hmm. Maybe it's from `mapfile -t recs < <(...)` when group_bases is empty — but the loop doesn't run. 

Actually, maybe the `bad array subscript` is a pre-existing issue that I need to look at more carefully. Let me reconsider the grouping loop:

```bash
for base in "${bases[@]:-}"; do
	[[ -n $base ]] && continue
	n=${name_of["$base"]}
```

If bases is empty, `${bases[@]:-}` → "". base="". `[[ -n "" ]]` → false. `&& continue` → not executed. Fall through. `n=${name_of[""]}` → "bad array subscript" error!

THAT's the bug. When base is empty, `[[ -n $base ]] && continue` does NOT continue (because the `[[ ]]` is false, so `&&` short-circuits and continue isn't run). Then execution falls through to `n=${name_of["$base"]}` with empty base → error.

So I need to restructure to actually skip empty base. Use:
```bash
for base in "${bases[@]:-}"; do
	[[ -n $base ]] || continue
	n=${name_of["$base"]}
```

`|| continue` means: if `[[ -n $base ]]` is false, continue. That correctly skips empty.

Actually, the cleanest is to not use `${bases[@]:-}` at all and handle empty arrays properly. But `${bases[@]:-}` is a trick to avoid unbound errors. Since I don't have `set -u`, I can just use `"${bases[@]}"` and it's fine when empty (expands to nothing). Let me remove the `:-`.

Actually with `set -u`, empty array expansion `"${bases[@]}"` errors in older bash. But I don't have set -u. So `"${bases[@]}"` is safe. Let me use that to avoid the empty-string artifact.

Wait, but in bash 4.3 and earlier, `"${arr[@]}"` with empty array under `set -u` errors. Without set -u, it's fine. Let me just use `"${bases[@]}"`.

Similarly for other loops.

Let me also reconsider: `for b in ${group_bases["$n"]}` — this word-splits on IFS. Since names can contain spaces, this is a problem! The group_bases values contain newlines separating entries, and word-splitting splits on spaces too. So a name with spaces would be split incorrectly.

Hmm, this is a real bug. Let me reconsider the grouping. I store group_bases as newline-separated. Then `for b in ${group_bases["$n"]}` word-splits on IFS (space, tab, newline). Names with spaces break.

I need to iterate over newline-separated entries without splitting on spaces. Use a while-read loop:
```bash
while IFS= read -r b; do
	...
done <<< "${group_bases["$n"]}"
```

But `<<<` adds a trailing newline, and if the last line has no newline it's fine. Actually here-string adds a newline. Let me use that.

Alternatively, store group_bases differently. Let me use a while-read approach.

Actually, let me reconsider the whole approach. Instead of newline-joined strings, I could process each group by iterating over bases and checking name. But that's O(n²). For correctness it's fine.

Let me use a cleaner approach: iterate over bases, and for each group name, collect matching bases.

Actually, let me just fix the word-splitting issue by using `while IFS= read -r`.

Let me rewrite the retention section:

```bash
for n in "${!group_bases[@]}"; do
	# read bases for this group, newline-separated
	mapfile -t grp < <(printf '%s\n' "${group_bases["$n"]}" | sed '/^$/d')
	
	# build "DATE base" records, sort newest-first
	mapfile -t recs < <(
		for b in "${grp[@]}"; do
			printf '%s %s\n' "${date_of[$b]}" "$b"
		done | sort -r
	)
	...
done
```

Hmm, but `group_bases["$n"]` is newline-joined. `printf '%s\n'` adds one more newline. Then sed removes empty lines. Then mapfile reads. Actually simpler:

```bash
mapfile -t grp <<< "${group_bases["$n"]}"
```

`<<<` appends a newline. mapfile splits on newline. If group_bases has entries "a\nb", then `<<<` makes "a\nb\n", mapfile gives ("a" "b"). Good. No trailing empty because the appended newline terminates the last line.

Wait, mapfile with default: input "a\nb\n" → lines "a", "b". Good, no empty element.

But if group_bases is just "a" (single entry), `<<<` makes "a\n", mapfile gives ("a"). Good.

So:
```bash
mapfile -t grp <<< "${group_bases["$n"]}"
```

This avoids word-splitting. 

Then `for b in "${grp[@]}"` iterates correctly.

Let me also double check the `recs` building. `printf '%s %s\n' "${date_of[$b]}" "$b"` — date then space then base. Then sort -r. Then parse: `d=${rec%% *}` (everything before first space = date), `b=${rec#* }` (everything after first space = base). Since dates have no spaces and bases might have spaces, `%% *` removes from first space, `#* ` removes up to first space. Good, this correctly separates date from base even if base has spaces.

OK let me also reconsider the daily keep:
```bash
for (( i = 0; i < daily && i < ${#recs[@]}; i++ )); do
	keep[${recs[i]#* }]=1
done
```
`recs[i]` is "DATE base", `${recs[i]#* }` = base. Good.

Now let me also handle the empty bases array in the output loop. With `"${bases[@]}"` (no :-), empty array → no iterations. Good.

Let me finalize. Let me also reconsider `(( kept++ ))` returning false when kept=0. This is fine, doesn't crash. But to be safe I could use `kept=$((kept+1))`. Let me use that to avoid any subtlety.

Actually `(( kept++ ))` when kept=0 returns exit status 1 (because post-increment returns old value 0). In a loop without set -e, this is fine. But let me use `((++kept))` or `kept=$((kept+1))` to be safe. I'll use `kept=$((kept+1))`.

Let me write the final version.

One more: the `find` with `-maxdepth 1`. GNU find supports -maxdepth. Good.

Also, the `date -d` for week: `+%G-W%V`. %G is ISO year, %V is ISO week. Good.

Let me also reconsider: for weekly/monthly, I iterate over `recs` (sorted newest-first) and keep the first (newest) per week/month. Then I sort the week/month keys descending and keep the first N. This keeps the newest snapshot among the N most recent weeks. Correct.

Let me write it all out.

Actually, let me reconsider whether I even need the `grp` array. I could iterate recs directly. But recs is per-group. Let me keep group_bases and read into grp.

Let me finalize the script.

Also need to double-check: `mapfile -t grp <<< "${group_bases["$n"]}"`. If group_bases["$n"] contains a trailing newline? No, I build it as `base` joined by `$'\n'`, no trailing newline. So `<<<` adds one, mapfile reads N lines. Good.

Let me write final.

Actually, one concern with `<<<`: if the value contains a literal newline in the middle (which it does, separating entries), that's fine. mapfile splits on all newlines.

Let me write the complete final script.

Let me reconsider the output sorting. I prepend base + tab, sort, then strip. Since LC_ALL=C, sort is byte order. The base is the sort key. Good. But what if two bases are identical? Can't happen, names are unique.

Also, the final "kept K, deleted D" line is printed after the sorted lines. Good.

Let me finalize.

Let me reconsider: should I worry about `printf '%s\n' "${out[@]}"` when out is empty? That only happens when kept+deleted==0, which is handled by the if branch. In the else branch, out is non-empty. Good. But to be safe, guard.

Actually in the else branch, out has at least one element (since kept+deleted > 0). Fine.

Let me write the final version now.