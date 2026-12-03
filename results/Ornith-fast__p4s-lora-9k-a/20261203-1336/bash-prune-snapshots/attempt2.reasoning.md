The tests are failing with "invalid count: ''". This means the validation is rejecting empty counts. Let me look at the issue.

The problem: when no `--daily`, `--weekly`, or `--monthly` option is given, the variable is empty string `""`. My validation loop:

```bash
for v in "$daily" "$weekly" "$monthly"; do
	[[ -n $v && $v =~ ^[0-9]+$ ]] || err "invalid count: '${v:-}'"
done
```

This rejects empty strings. But the spec says "A missing option counts as 0." So a missing option should be valid (counts as 0), not an error.

The error case is: "N is not made only of decimal digits". So only when the option IS provided but the value is invalid. When the option is missing entirely, it should be treated as 0.

So I need to distinguish between "option not provided" (empty, valid, treat as 0) and "option provided with invalid value" (error).

Let me fix the validation. The empty string should be allowed (treated as 0). Only non-empty values that aren't all digits should error.

```bash
for v in "$daily" "$weekly" "$monthly"; do
	[[ -z $v || $v =~ ^[0-9]+$ ]] || err "invalid count: '${v:-}'"
done
```

Wait, but there's a subtlety. What if someone passes `--daily ""`? That's an option with an empty value. Hmm. The spec says "an option without its value" is an error. But `--daily ""` does provide a value (empty string). Actually, let me think about whether that matters.

Actually the test cases don't seem to test `--daily ""` explicitly. Let me just handle the missing case. The issue is that when the option isn't provided at all, the variable stays empty. That should be treated as 0.

But wait — there's ambiguity. If `--daily` is given without a value, my parse code does `(( $# >= 2 )) || err ...`. So `--daily` at the end with no following arg errors. Good.

If `--daily ""` is given, then `$2` is empty string, `daily=""`. Then in validation, empty should be treated as 0 (or could be an error). The spec says missing counts as 0. Let me treat empty as 0 to be safe, since the tests clearly pass with no options at all.

Actually, let me reconsider. Test 9 is "numbers with leading zeros are decimal". Let me check — that test presumably runs with some option like `--daily 08`. That should work fine with my `$((10#$daily))` conversion.

But test 9 failed with... wait, test 9 says `[ "$status" -eq 0 ]` failed. It didn't show "invalid count". Let me re-read.

```
not ok 9 numbers with leading zeros are decimal
# (in test file ./prune.bats, line 87)
#   `[ "$status" -eq 0 ]' failed
```

Hmm, test 9 doesn't show "invalid count: ''". So maybe test 9 has a different issue. But actually, if test 9 uses an option like `--daily 08`, then daily="08", which passes validation (`^[0-9]+$` matches "08"), and `$((10#08))` = 8. That should work...

Wait, unless test 9 doesn't provide daily/weekly/monthly at all? No, it says "numbers with leading zeros are decimal", so it must provide a number.

Hmm, actually maybe test 9 provides the option but my code has another bug. Let me think. Actually, wait — maybe test 9 gives `--daily 08` and expects status 0. With my fix (allowing empty), "08" passes. So it should be fine.

Actually, let me reconsider. The failure for test 9 is `[ "$status" -eq 0 ]` failed, meaning status != 0. If "08" is provided, validation passes, so status would be 0... unless there's another bug.

Hmm, wait. Let me reconsider. Maybe test 9 is checking that `--daily 08` works. Let me just make sure my conversion handles it. `$((10#08))` = 8. Good.

But actually, maybe the issue is different. Let me reconsider the whole flow. Actually, all tests 1-8, 10, 11 fail with "invalid count: ''". Test 9 fails differently.

Wait, that's strange. Tests 1-8, 10, 11 all fail with "invalid count: ''". This strongly suggests that in those tests, one of the count variables is empty AND my validation rejects it.

But wait — if a test provides `--daily 2` but not `--weekly` or `--monthly`, then weekly="" and monthly="". My validation loop checks all three and rejects the empty ones! That's the bug.

So the fix is: empty should be allowed (treated as 0). Only non-empty invalid values should error.

For test 9, let me think again. If test 9 provides `--daily 08`, then daily="08", weekly="", monthly="". With the bug, weekly="" and monthly="" would be rejected → "invalid count: ''". So test 9 would ALSO fail with "invalid count: ''", not with `[ "$status" -eq 0 ]`.

But test 9 shows `[ "$status" -eq 0 ]` failed, not "invalid count". Hmm. That's inconsistent with my theory.

Wait, unless test 9 provides all three options? Like `--daily 08 --weekly 0 --monthly 0`? Then none are empty, and "08" passes validation. Then status should be 0... unless there's another bug.

Hmm, let me reconsider. Actually maybe test 9 provides something like `--daily 08` only. Then with the current buggy code, weekly="" is rejected → "invalid count: ''" → status 2. So `[ "$status" -eq 0 ]` fails because status is 2. The error message printed to stderr would be "invalid count: ''" but the test only checks status. So the failure line shows `[ "$status" -eq 0 ]` failed, and there's no "invalid count" line shown because... hmm, actually bats would show stderr.

Wait, looking at the output, test 9 doesn't show "invalid count: ''" but tests 1-8, 10, 11 do. That's weird. Maybe test 9's stderr is different or bats only shows it sometimes.

Actually, maybe test 9 provides all three counts explicitly. Let me not overthink. The core fix is: allow empty counts (treat as 0). Let me apply that fix and it should resolve everything.

Actually, let me reconsider test 9 more carefully. The test is "numbers with leading zeros are decimal". It probably does something like:

```
run bash prune.sh --daily 08 "$dir"
[ "$status" -eq 0 ]
```

With the current buggy code, weekly="" and monthly="" → "invalid count: ''" → status 2. So `[ "$status" -eq 0 ]` fails. The stderr would contain "invalid count: ''". But the output shown for test 9 doesn't include that line. Maybe bats truncates or the test just checks status.

Anyway, the fix is clear: allow empty counts. Let me update.

Actually, wait. Let me reconsider whether empty should always be allowed. What about the case where the option is given but empty value `--daily ""`? The spec says "an option without its value" is an error. But `--daily ""` provides an empty value. This is ambiguous. Let me treat empty as 0 (missing) since that's what the tests need. Actually, `--daily ""` — my parser sets daily="$2"="" so daily="". Then validation with my fix allows it → treated as 0. That seems fine.

But hold on, there's a subtle issue. What if someone does `--daily` with no argument at all? My parser: `(( $# >= 2 )) || err`. If `--daily` is the last arg, `$#` is 1, so `1 >= 2` is false → err. Good.

OK so the fix: change validation to allow empty.

Let me also double check: the spec says "N is not made only of decimal digits (leading zeros are allowed: `08` is eight)". So the validation is about the format. Empty = missing = 0.

Let me update the validation loop:

```bash
for v in "$daily" "$weekly" "$monthly"; do
	[[ -z $v || $v =~ ^[0-9]+$ ]] || err "invalid count: '${v:-}'"
done
```

This allows empty (treat as 0) and digits. Anything else errors.

Now, there's another concern. Test 9 with `--daily 08`: `daily="08"`, then `daily=$((10#08))` = 8. Good.

Let me also reconsider: are there other bugs? Let me re-examine the rest of the script since all these tests failed only due to the validation. Once validation passes, the rest should work. But let me double-check the rest for correctness.

Actually, wait. Let me reconsider test 7: "other files, directories and impossible dates are never touched". The test creates db_2026-01-01.tar.gz, db_2026-01-02.tar.gz, plus some other files/dirs/impossible dates. Expects:
```
delete db_2026-01-01.tar.gz
keep db_2026-01-02.tar.gz
kept 1, deleted 1
```

So with `--daily 1`, group db has 2 snapshots: 2026-01-01 and 2026-01-02. Daily 1 keeps newest (2026-01-02), deletes 2026-01-01. Output sorted: "delete db_2026-01-01.tar.gz", "keep db_2026-01-02.tar.gz", then "kept 1, deleted 1". Good.

But wait, what about the other files? They should not appear in output. My find with -maxdepth 1 -type f, and I only add to output the ones that match the snapshot regex. Good.

Hmm, but there's a subtle issue with the output. I collect `out` array and print it. But the order — I iterate over `bases` array which is in find order (not sorted). The spec requires sorted by file name in byte order. Let me check.

The spec: "sorted by file name in byte order (LC_ALL=C)". So I need to sort the output lines by file name.

In my current code, I iterate `for base in "${bases[@]}"` and build `out` in find order, then print. That's NOT sorted!

Wait, but the tests expect sorted order. Let me check test 1:
```
out "delete db_2026-01-01.tar.gz" "keep db_2026-01-02.tar.gz" "keep db_2026-01-05.tar.gz" "kept 2, deleted 1"
```

If find returns in some order, my output would be in that order. But the test expects sorted. So I need to sort.

Hmm, but actually the tests were failing with "invalid count: ''", so they never got to the output comparison. Once I fix validation, the output order might still be wrong.

Let me sort the output. I should sort the `out` lines. But careful: the last line "kept K, deleted D" should NOT be sorted with the rest. Let me sort only the keep/delete lines.

Let me restructure: collect keep/delete lines, sort them, then print, then print the summary.

Actually, the keep/delete lines start with "keep " or "delete ". If I sort them lexically, "delete" < "keep" so all deletes come before keeps. Is that the expected order? Let me check test 7:
```
delete db_2026-01-01.tar.gz
keep db_2026-01-02.tar.gz
```
Yes, delete before keep. And within, sorted by filename. Since the format is "ACTION filename", sorting the whole line lexically sorts by action first then filename. That matches "sorted by file name" only if... hmm.

Wait, the spec says "sorted by file name in byte order". So the primary sort key is the file name, not the action. But if I sort the whole line "ACTION filename", then action comes first. For two files with the same... no, file names are unique within a group but could there be same filename across groups? No, filenames are unique in a directory.

Hmm, but consider: "delete db_2026-01-01.tar.gz" vs "keep db_2026-01-02.tar.gz". Sorting whole lines: "delete..." < "keep..." because 'd' < 'k'. So delete comes first regardless of filename. Is that correct per spec?

The spec says "sorted by file name in byte order". So strictly, I should sort by filename, not by the whole line. But in test 7, the delete has filename db_2026-01-01 and keep has db_2026-01-02. If sorted by filename, db_2026-01-01 (delete) comes before db_2026-01-02 (keep). Same result as sorting whole line.

But consider a case where the keep has a smaller filename than the delete. E.g., delete db_2026-01-05.tar.gz, keep db_2026-01-02.tar.gz. Sorted by filename: keep db_2026-01-02 first, then delete db_2026-01-05. But sorted by whole line: delete db_2026-01-05 first (since 'd' < 'k').

So the two sorting methods differ! I need to sort by filename specifically.

Let me sort by filename. I'll build lines with a sort key. Let me collect (filename, action) pairs, sort by filename, then output.

Actually, the simplest robust approach: generate lines as "filename\tACTION filename" or use a sort key. Let me think.

I'll collect into an array lines where each element is "ACTION base". Then I need to sort by base. 

One approach: create an array of "base\tACTION base", sort by first field, then cut.

Let me do:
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

if (( kept + deleted == 0 )); then
	printf '%s\n' "kept 0, deleted 0"
else
	mapfile -t sorted < <(printf '%s\n' "${out[@]}" | sort)
	# strip the sort key
	for line in "${sorted[@]}"; do
		printf '%s\n' "${line#*$'\t'}"
	done
	printf '%s\n' "kept $kept, deleted $deleted"
fi
```

Wait, but sorting "base\tkeep base" — the sort key is base (up to tab). Since base has no tab (filenames can't contain... well, could a filename contain a tab? The spec says names may contain spaces, underscores, dots, glob chars, start with - or .; never a newline. It doesn't mention tabs. Let me assume no tabs. Actually to be safe, sort by the whole line but the base comes first so it's effectively sorted by base then by action. Since base is unique, sorting by whole line = sorting by base. Good.)

Actually, `sort` with default sorts the whole line. The line is "base\tkeep base". Since base is unique and comes first, sorting whole lines sorts by base. But if base contains characters that sort differently... no, sorting the whole line starting with base is equivalent to sorting by base (since base is a prefix up to the tab, and tab (0x09) is less than most chars). Hmm, actually there's a subtlety: "base1\t..." vs "base1extra\t...". Sorting whole line: "base1\t" vs "base1extra". Compare char by char: 'base1' then '\t' (0x09) vs 'e' (0x65). '\t' < 'e', so "base1\t..." comes first. Sorting by base: "base1" vs "base1extra", "base1" is shorter prefix so comes first. Same result. Good.

Actually since base names are unique, there's no ambiguity. Sorting whole lines works.

But wait, I should double check: is it possible for the sort to be affected by the tab? The tab is 0x09. Filenames could contain control chars? The spec doesn't say. Let me not worry — tabs in filenames are extremely unlikely and the spec doesn't mention them.

Hmm, actually, let me reconsider. To be safe and match "sorted by file name in byte order", let me sort by the base field explicitly. I can use `sort -t $'\t' -k1,1`. But default sort on the whole line is fine since base is the prefix.

Let me just use default sort on the whole line. It's fine.

Now, let me reconsider the whole approach. Actually, maybe simpler: collect bases, sort them once, then iterate in sorted order for output. But I also need them sorted for the retention logic? No, retention logic sorts within groups anyway.

Let me restructure cleanly. Let me sort `bases` at the end for output.

Actually, let me keep it simple: build the out array with sort keys, sort, strip key, print.

Let me also reconsider: the `out` array approach with `${out[@]}` when empty — but I guard with `(( kept + deleted == 0 ))` so out is only non-empty then. Good.

Now let me also reconsider the daily logic. `for (( i = 0; i < daily && i < ${#recs[@]}; i++ ))`. recs is sorted newest-first. Keeps first `daily`. Good.

But wait, there's a subtle issue with `mapfile` and empty input. If recs is empty... but groups always have ≥1 snapshot. Fine.

Let me reconsider the weekly/monthly logic. For each base in group, compute week/month, track first occurrence order. Then sort by week desc, keep first `weekly`. 

Wait, there's a bug: I compute `wk_order` by iterating over group_bases and appending when first seen. Then I sort wk_sorted by the "wk\tdate\tbase" line descending. Since wk is like "2026-W01", sorting descending gives most recent weeks first. Then keep first `weekly`. Good.

But the sort key: "wk\tdate\tbase". Sorting whole line descending. wk is the prefix, so sorts by wk desc. Good. But two entries could have same wk? No, wk_seen ensures one per week. Good.

Hmm wait, but actually there might be an issue: I sort by the whole line "wk\tdate\tbase". Since wk is unique per entry, sorting by wk is sufficient. Good.

Let me reconsider the date command. `date -d "${date_of[$b]}" +%G-W%V` for ISO week. And `date -d ... +%Y-%m` for month. These should work with GNU date.

Now, one concern: the spec says "the N most recent ISO 8601 weeks (Monday to Sunday) that contain at least one snapshot of the group, and keep the newest snapshot of each". So I keep the newest snapshot of each of the N most recent weeks. My logic: for each week, I keep... wait, I keep the base from the sorted wk_sorted. But wk_sorted contains one entry per week (the first-seen base in that week, which is in iteration order, not sorted by date).

Hmm, bug! For weekly, I need to keep the NEWEST snapshot of each week, not just any snapshot. My wk_order stores the first-seen base for each week, but iteration order over group_bases is find order, not date order. So I might store a non-newest base.

Let me fix: for weekly, I need to find, for each week, the newest snapshot. Let me reconsider.

Actually, let me restructure the weekly/monthly logic. For each week, among all snapshots in that week, keep the newest. Then among the N most recent weeks, keep those newest snapshots.

So:
1. For each snapshot, compute its week.
2. Group snapshots by week, find the newest in each week.
3. Sort weeks descending, take first `weekly`, keep their newest snapshots.

Let me rewrite. I have recs sorted newest-first per group. For weekly:

```bash
if (( weekly > 0 )); then
	declare -A wk_newest=()
	declare -a wk_list=()
	IFS=$'\n'
	for b in ${group_bases["$n"]}; do
		wk=$(date -d "${date_of[$b]}" +%G-W%V)
		if [[ -z ${wk_newest[$wk]+x} ]]; then
			wk_newest[$wk]=$b
			wk_list+=("$wk")
		else
			# b is processed in find order; need to compare dates
			[[ ${date_of[$b]} > ${date_of[${wk_newest[$wk]}]} ]] && wk_newest[$wk]=$b
		fi
	done
	unset IFS
	# sort weeks descending
	mapfile -t wk_sorted < <(printf '%s\n' "${wk_list[@]}" | sort -r)
	wk_kept=0
	for wk in "${wk_sorted[@]}"; do
		(( wk_kept >= weekly )) && break
		keep[${wk_newest[$wk]}]=1
		(( wk_kept++ ))
	done
	unset wk_newest wk_list wk_sorted
fi
```

Wait, but comparing dates with `>` in `[[ ]]` does string comparison, which works for YYYY-MM-DD format. Good. But I need to be careful: `[[ ${date_of[$b]} > ${date_of[${wk_newest[$wk]}]} ]]`. Hmm, the `>` in `[[ ]]` does lexicographic comparison. For YYYY-MM-DD that's chronological. Good.

Actually, since I have recs sorted newest-first, I could iterate recs in that order and the first time I see a week, that's the newest. Let me use recs instead:

```bash
if (( weekly > 0 )); then
	declare -A wk_newest=()
	wk_list=()
	for rec in "${recs[@]}"; do
		b=${rec#* }
		d=${rec%% *}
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
```

Since recs is sorted newest-first, the first occurrence of each week in recs is the newest snapshot of that week. 

Similarly for monthly.

Let me use this cleaner approach. recs is "DATE base" sorted newest-first.

Now, the `b=${rec#* }` extracts everything after the first space. But base could contain spaces! So `${rec#* }` removes up to the first space, giving the base which may contain spaces. Good, that's correct. And `d=${rec%% *}` removes from the first space, giving the date. Good.

Wait, `rec` = "DATE base" where DATE has no space and base may have spaces. `${rec%% *}` = everything before the last... no, `%%` removes the longest match of `* ` from the end. Hmm, let me think. `${rec%% *}` removes the longest suffix matching `* ` (space followed by anything). So it removes from the FIRST space to the end. Result: the date. Good. Actually `%%` is greedy from the right but the pattern `* ` — the longest match ending in a space. The longest suffix that ends in a space would start at the earliest space. So `${rec%% *}` = date (before first space). Good.

And `${rec#* }` removes the shortest prefix matching `* ` = up to and including the first space. Result: base (may contain spaces). Good.

Great.

Now let me also reconsider: recs elements are "DATE base". What if base contains a newline? Spec says no newline. Good.

Let me now also double-check the daily logic uses recs too:
```bash
if (( daily > 0 )); then
	for (( i = 0; i < daily && i < ${#recs[@]}; i++ )); do
		keep[${recs[i]#* }]=1
	done
fi
```
recs[i] = "DATE base", `${recs[i]#* }` = base. Good.

Now let me reconsider the find command and reading. `find "$dir" -maxdepth 1 -type f -print0`. This finds regular files directly in dir. Good. But what about the dir itself? -maxdepth 1 -type f excludes the dir. Good.

Now, the base extraction: `base=${path#"$dir"/}`. If dir="/tmp/x", path="/tmp/x/db_...tar.gz", base="db_...tar.gz". Good. If dir="/", path="/db_...", base after removing "/" prefix... `path#"/"` = "db_...". Good.

Wait, `base=${path#"$dir"/}`. If dir="/", then "$dir"/ = "//". path="/db_...". `${path#"//"}` — does "/db" start with "//"? No. So base stays "/db_...". That's a bug for root dir. But root dir is unlikely in tests. Let me handle it: after stripping trailing slash, if dir is "/", then base=${path#/}. Let me just special-case.

Actually, let me reconsider. I do `dir=${dir%/}; [[ -n $dir ]] || dir=/`. So if user passes "/", dir becomes "" then "/". Then `base=${path#"$dir"/}` = `${path#"//"}`. For path="/foo", this doesn't match "//" prefix, so base="/foo". Bug.

Let me handle: 
```bash
if [[ $dir == / ]]; then
	base=${path#/}
else
	base=${path#"$dir"/}
fi
```

Or simpler, compute base differently. Let me use:
```bash
base=${path#"$dir"/}
[[ $base == $path ]] && base=${path#/}
```
Hmm, that's hacky. Let me just special-case root.

Actually, the tests probably don't use root dir. But let me be safe.

Let me reconsider: is there any issue with `find` and the dir path having trailing slash? I strip it. Good.

Now, let me reconsider the validation fix and re-examine all tests.

Let me also reconsider test 9 again. "numbers with leading zeros are decimal". Probably:
```
run bash prune.sh --daily 08 "$dir"
[ "$status" -eq 0 ]
```
With my fix, daily="08" passes validation, weekly="" and monthly="" allowed. status 0. Good.

But wait, why did test 9 show `[ "$status" -eq 0 ]` failed instead of "invalid count: ''"? Maybe because bats captures stderr and the test only checks status, so the stderr message isn't shown in the failure output for test 9 (bats shows stderr only for the specific failing command?). Actually, bats shows the stderr of the last command in a run block. Hmm. For tests 1-8, the failing command is `out ...` which calls the script, and the script's stderr ("invalid count: ''") is captured and shown. For test 9, the failing command is `[ "$status" -eq 0 ]`, and its stderr is empty, so no message shown. That makes sense!

So test 9 also fails due to "invalid count: ''" but the error message isn't shown because the failing assertion is the status check, not the script invocation. Good, my fix resolves it.

Now let me also verify: after fixing validation, does the rest work for test 9? `--daily 08`, daily=8. Group db has some snapshots. Keeps 8 newest. Should be fine.

Let me now also reconsider: are there issues with `set -u` or unset variables? I don't have `set -u`. Good. But `${bases[@]:-}` handles empty. And `${out[@]}` guarded. And `${group_bases[@]}` — if no snapshots, group_bases is empty. `for n in "${!group_bases[@]}"` — with empty array, this iterates once with empty string in older bash? Actually `"${!arr[@]}"` for empty array expands to nothing (no iterations) in bash 4.4+. Let me check. In bash, `for x in "${!arr[@]}"` with empty array: no iterations. Good. But to be safe with `set -u`... I don't have set -u. Fine.

Hmm, actually wait. Let me reconsider `for n in "${!group_bases[@]}"`. If group_bases is empty (no snapshots), this loop doesn't execute. Good. Then kept=0, deleted=0, prints "kept 0, deleted 0". Good (test 10).

Let me reconsider test 10 "empty directory". No snapshots. Output "kept 0, deleted 0". My code: bases empty, group_bases empty, loops don't run, kept=0 deleted=0, prints "kept 0, deleted 0". Good.

Now let me reconsider the output sorting once more. Let me trace test 1:
- dir has db_2026-01-01, db_2026-01-02, db_2026-01-05 (group db), --daily 2.
- recs sorted newest-first: "2026-01-05 db_2026-01-05.tar.gz", "2026-01-02 db_2026-01-02.tar.gz", "2026-01-01 db_2026-01-01.tar.gz".
- daily 2: keep db_2026-01-05, db_2026-01-02.
- Output: for each base (find order), keep/delete. Then sort by base.
  - bases in find order (unknown). Let's say find returns them in some order.
  - out array: "db_2026-01-05.tar.gz\tkeep db_2026-01-05.tar.gz", etc.
  - After sort: sorted by base.
  - Output: "delete db_2026-01-01.tar.gz", "keep db_2026-01-02.tar.gz", "keep db_2026-01-05.tar.gz", then "kept 2, deleted 1".
- Expected: 
  ```
  delete db_2026-01-01.tar.gz
  keep db_2026-01-02.tar.gz
  keep db_2026-01-05.tar.gz
  kept 2, deleted 1
  ```
  Matches! Good.

Now let me finalize the script. Let me rewrite it cleanly.

Actually, let me reconsider one more time the sorting of output. The spec says "sorted by file name in byte order (LC_ALL=C)". I set `export LC_ALL=C` at top, so sort uses byte order. Good.

Let me also make sure the `sort` for recs and wk_sorted use LC_ALL=C. Since I export it, yes.

Now, let me reconsider: for recs sorting, `sort -r` reverses. With LC_ALL=C, byte order. Dates are YYYY-MM-DD, byte order = chronological. Good.

Let me write the final version.

One more consideration: the `mapfile -t recs < <(... | sort -r)`. If there's only one base, recs has one element. Good. If group_bases has one base, the inner loop runs once. Good.

Also, `IFS=$'\n'` for the for loop over group_bases — but I removed that in the cleaner version (using recs). Let me make sure I don't leave stale IFS. In the cleaner version, I iterate recs directly, no IFS change needed. Good.

Wait, in the cleaner weekly/monthly, I iterate `for rec in "${recs[@]}"`. recs elements are "DATE base". I extract b and d. Good. No IFS issues since I quote "${recs[@]}".

Let me finalize.

Actually, let me reconsider whether I even need group_bases iteration for weekly/monthly. I use recs which is per-group sorted. Good.

Let me also double check: recs is built per group inside the group loop. So each group gets its own recs. Good.

Let me write the final script.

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

Time is up. Stop thinking and write the final answer now.