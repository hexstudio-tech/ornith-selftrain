Let me analyze the remaining failures:

**Test 1**: `daily keeps the newest N and deletes the rest` — `[ ! -e d/db_2026-01-01.tar.gz ]` failed. This means the file was NOT deleted. So the deletion isn't happening.

**Test 6**: `names with spaces, glob characters, leading dash and dot` — `[ "$(ls -A d | wc -l)" -eq 5 ]` failed. This means the wrong number of files remain.

**Test 11**: `DIR after -- may start with a dash` — status 0, output "kept 0, deleted 0". So the DIR starting with dash isn't being recognized.

Let me look at these one by one.

**Test 11 issue**: DIR after `--` may start with a dash. My parsing handles `--` by shifting and adding all remaining args as dirs. Let me check... Actually wait, the issue might be that the test passes the dir like `-- -d` or something. Let me think.

Actually, wait. Let me reconsider. The test 11 says "DIR after -- may start with a dash". The command is probably something like:
```
bash prune.sh --dry-run --daily 1 -- -d
```
Wait no. Let me think about what the test does.

Actually the issue could be the order. Let me reconsider. The test might be:
```
out "delete db_2026-01-01.tar.gz" "keep db_2026-01-02.tar.gz" "kept 1, deleted 1"
```
with status 0. But my script outputs "kept 0, deleted 0". So the DIR wasn't found.

Hmm, why would DIR starting with dash after `--` not work? Let me re-read my parsing:

```bash
--)
    shift
    while (( $# )); do
        dirs+=("$1")
        shift
    done
    break
    ;;
```

This looks correct. After `--`, all args are added as dirs. So `-- -d` would add `-d` as a dir.

Wait, but maybe the test uses a directory name that starts with dash but the dir is created. Let me think about the test setup. Actually maybe the issue is different.

Hmm, wait. Let me reconsider. Maybe the test for #11 is:
```
bash prune.sh --dry-run --daily 1 -- -d
```
where `-d` is the directory. But actually maybe the directory is something else.

Actually, let me reconsider test 1 and test 6 first since those are deletion failures.

**Test 1 issue**: The file `db_2026-01-01.tar.gz` should be deleted but wasn't. 

Let me trace through. With `--daily 1`, we have group `db` with snapshots `db_2026-01-01`, `db_2026-01-02`, `db_2026-01-05` (from test 1's expected output: delete db_2026-01-01, keep db_2026-01-02, keep db_2026-01-05). Wait, that's daily 2 then. Let me re-read.

Test 1 expected: `delete db_2026-01-01.tar.gz`, `keep db_2026-01-02.tar.gz`, `keep db_2026-01-05.tar.gz`. So daily 2 keeps the 2 newest (01-02 and 01-05), deletes 01-01.

The deletion failed. Why? Let me look at the deletion loop:

```bash
if (( dry_run == 0 )); then
	for base in "${bases[@]}"; do
		[[ -n $base ]] || continue
		[[ -n ${keep["$base"]+x} ]] || continue
		rm -f -- "$dir/$base"
	done
fi
```

Hmm, this looks fine. Unless `bases` is empty or `keep` isn't populated.

Wait, maybe the issue is the `mapfile -t grp <<< "${group_bases["$n"]}"`. If the group has a single element, `<<<` adds a trailing newline, and mapfile reads one line. That's fine.

Actually, wait. Let me reconsider. The problem might be that the deletion DID happen in test 1 but the test checks something else. No, `[ ! -e d/db_2026-01-01.tar.gz ]` failed means the file still exists.

Hmm, let me reconsider. Maybe the issue is that `keep` associative array isn't being set correctly. Let me trace the daily logic:

```bash
mapfile -t recs < <(
    for b in "${grp[@]}"; do
        printf '%s %s\n' "${date_of[$b]}" "$b"
    done | sort -r
)
```

For group `db` with bases `db_2026-01-01.tar.gz`, `db_2026-01-02.tar.gz`, `db_2026-01-05.tar.gz`:
- recs = ["2026-01-05 db_2026-01-05.tar.gz", "2026-01-02 db_2026-01-02.tar.gz", "2026-01-01 db_2026-01-01.tar.gz"]

```bash
if (( daily > 0 )); then
    for (( i = 0; i < daily && i < ${#recs[@]}; i++ )); do
        keep[${recs[i]#* }]=1
    done
fi
```

With daily=2:
- i=0: keep[db_2026-01-05.tar.gz]=1
- i=1: keep[db_2026-01-02.tar.gz]=1

So keep has the two newest. Then deletion: db_2026-01-01.tar.gz not in keep, so delete. That should work.

Wait, unless the issue is the `grp` array. Let me reconsider `mapfile -t grp <<< "${group_bases["$n"]}"`.

Actually, hold on. Let me reconsider whether the group iteration even works. The `for n in "${!group_bases[@]}"` iterates over keys. For each, `mapfile -t grp <<< "${group_bases["$n"]}"`.

Hmm, this should be fine.

Wait, maybe the real issue is something more subtle. Let me reconsider test 11 first, because if test 11 has status 0 and "kept 0, deleted 0", that suggests the whole script ran but found no snapshots. That's a different issue than test 1.

Actually, let me reconsider. Test 1 and test 6 are deletion failures. Test 11 is a "no snapshots found" failure.

Let me focus on test 11. The command is likely:
```
bash prune.sh --dry-run --daily 1 -- -d
```
Wait, but if `-d` is a directory that exists... Actually the test probably creates a dir. Hmm.

Actually, wait. Let me reconsider. Maybe the test does NOT use `--`. Let me re-read: "DIR after -- may start with a dash". So the command uses `--`. 

Hmm, but my parsing handles `--`. Unless... the issue is that the test passes the dir BEFORE `--`? No, it says "after --".

Wait, let me reconsider. Maybe the problem is that when there's `--dry-run` and the dir starts with dash, but actually the issue is something else entirely.

Actually, let me reconsider. Let me look at the actual test file to understand. But I don't have it. Let me infer from the error.

Test 11: status 0, output "kept 0, deleted 0". So the script ran successfully but found no snapshots. This means the DIR wasn't parsed correctly, OR the DIR doesn't exist so `find` found nothing.

If the dir is `-d` and it's after `--`, my parser adds `-d` to dirs. Then `[[ -d $dir ]]` checks if `-d` is a directory. If the test created a directory named `-d`, this would pass. Then `find -d ...` — wait, `find "$dir"` where `$dir` is `-d`. That would be interpreted as an option by find!

Ah, that's the bug! `find "$dir" -maxdepth 1` where `$dir="-d"` — find interprets `-d` as an option.

But wait, I have `dir=${dir%/}` and then `find "$dir"`. If dir is `-d`, find sees `-d`.

Hmm, but actually the fix would be to use `find -- "$dir"` or `find "./$dir"`. But actually, the more robust approach: since dir starts with `-`, I should prefix. Actually `find` supports `--` to end options? Let me think. GNU find supports `find PATH...`. Actually, to be safe, I can do `find . -maxdepth 1 ...` and then strip the `./` prefix. But that changes behavior.

Actually, let me reconsider. The cleanest fix: use `find -- "$dir"` — does find support `--`? Let me check. GNU findutils: `find [-H] [-L] [-P] [-D debugopts] [-Olevel] [starting-point...] [expression]`. Hmm, I'm not 100% sure `--` works. Actually, GNU find does support `--` to terminate option processing. Let me verify... Actually I recall that find does accept `--`.

Wait, but actually the issue might be different. Let me reconsider test 11 more carefully.

Actually, hold on. Let me reconsider. Maybe the dir passed is not `-d` but something like `./-d` or the test creates a subdir. Let me think about what makes "kept 0, deleted 0".

If `find "$dir"` fails because `-d` is treated as an option, find would print an error to stderr and exit non-zero, and bases would be empty. That gives "kept 0, deleted 0". That matches!

So the fix is to make find handle dirs starting with `-`. Options:
1. `find -- "$dir"` 
2. Prefix with `./` if it starts with `-`: but dir could be `/` or absolute.

Actually, the safest: if dir starts with `-`, prepend `./`. But that changes the base computation. Hmm.

Actually, let me reconsider the whole find approach. Let me use `find -- "$dir"`. Let me verify GNU find supports `--`.

From GNU findutils manual: "find [-H] [-L] [-P] [-D debugopts] [-Olevel] [path...] [expression]". And there's a note that paths starting with `-` can be handled. Actually, I believe GNU find does support `--`. Let me just use it.

Actually, I'm now fairly confident GNU find supports `--`. From the manual: "The -H, -L and -P options... To specify a path that begins with '-', you can either prefix it with './' or use '--'."

Yes, GNU find supports `--`. So `find -- "$dir"` should work.

But wait, there's still the issue of the base stripping. If dir is `-d` and I do `find -- "$dir"`, the output paths are `-d/db_...`. Then `base=${path#"$dir"/}` = `db_...`. Good.

Now for test 1 and test 6, let me reconsider.

**Test 1**: deletion failed. Let me reconsider. Actually, maybe the issue is the same find problem but with a normal dir. No, test 1 uses `d` as dir.

Hmm wait. Let me reconsider. Actually maybe test 1's failure is because of the deletion loop iterating over `bases` which includes... no.

Let me reconsider test 6: `[ "$(ls -A d | wc -l)" -eq 5 ]` failed. This checks the number of files remaining. Expected 5 files remain. Let me think about what test 6 does.

Test 6: "names with spaces, glob characters, leading dash and dot". Expected output:
```
delete *_2026-01-01.tar.gz
keep *_2026-01-02.tar.gz
delete -rf_2026-01-01.tar.gz
keep -rf_2026-01-02.tar.gz
...
```
So there are multiple groups. The test creates files with tricky names. After deletion, 5 files should remain.

The failure `[ "$(ls -A d | wc -l)" -eq 5 ]` means the count isn't 5. So either too many or too few files remain.

Hmm. This could be a deletion issue too. Let me think about what could go wrong with tricky names.

Actually, wait. Let me reconsider. Maybe the deletion is failing for ALL tests due to some issue, and test 1, 6, 11 are just the ones checking deletion.

Let me reconsider the deletion loop:
```bash
if (( dry_run == 0 )); then
	for base in "${bases[@]}"; do
		[[ -n $base ]] || continue
		[[ -n ${keep["$base"]+x} ]] || continue
		rm -f -- "$dir/$base"
	done
fi
```

This looks correct. `rm -f -- "$dir/$base"`.

Hmm, wait. But if `bases` is empty (because find failed), then nothing gets deleted but also nothing gets output. But test 1 has output (it's checking deletion, and presumably output is correct). Actually test 1 only shows `[ ! -e d/db_2026-01-01.tar.gz ]` failed. So the output was probably correct but deletion failed.

Wait, that's strange. If output is correct, then `bases` is populated and `keep` is populated. So why wouldn't deletion work?

Let me reconsider. Oh! Maybe the issue is that `keep` uses the base as key, but the deletion check uses base. Let me re-examine.

Actually, wait. Let me reconsider the daily logic once more. Actually, let me reconsider whether `recs[i]#* ` correctly extracts the base.

`recs[0]="2026-01-05 db_2026-01-05.tar.gz"`. `recs[0]#* ` removes everything up to and including the first space. Result: `db_2026-01-05.tar.gz`. Good.

But wait — what if the base contains a space? Then `recs[i]#* ` would only remove up to the first space, which is the space between date and base. Since the date has no space, the first space is the separator. So `#* ` correctly gives the base. Good.

Hmm, so why would deletion fail?

Let me reconsider. Actually, maybe the deletion IS working but the test for test 1 is checking something about the ORDER or the actual file. Let me re-read: `[ ! -e d/db_2026-01-01.tar.gz ]` — this checks that db_2026-01-01.tar.gz does NOT exist. It failed, meaning it DOES exist. So it wasn't deleted.

Wait, could it be that the file was created by the test in a way that... no.

Let me reconsider. Maybe the issue is that `rm -f -- "$dir/$base"` where `$base` has special chars. For test 1, base is `db_2026-01-01.tar.gz`, no special chars. So `rm -f -- d/db_2026-01-01.tar.gz` should work.

Hmm, unless `dir` is wrong. Let me reconsider. `dir=${dirs[0]}`. For test 1, dirs=(d). dir=d. Then `dir=${dir%/}` → d. `[[ -n $dir ]]` → true. So dir=d.

`rm -f -- "$dir/$base"` = `rm -f -- d/db_2026-01-01.tar.gz`. That should delete the file.

Wait, unless the test runs the script from a different directory. The bats test probably does `cd` into a temp dir. Hmm.

Actually, let me reconsider. Maybe the deletion works but there's a subtle issue with how I'm checking. Let me re-read the deletion loop once more...

Actually, wait. I bet the issue is different. Let me reconsider the whole flow. Let me re-examine: maybe `keep` is being populated but the deletion loop's `[[ -n ${keep["$base"]+x} ]]` check has an issue.

`[[ -n ${keep["$base"]+x} ]]` — if keep[base] is set, `${keep["$base"]+x}` = "x", so `-n "x"` is true, so `|| continue` doesn't trigger, so we DON'T continue, so we delete. Good.

If keep[base] is not set, `${keep["$base"]+x}` = "", so `-n ""` is false, so `|| continue` triggers, so we skip. Good.

Hmm, this all looks correct.

Wait, let me reconsider. Maybe the problem is that the script has a syntax error or runtime error that causes it to exit before deletion. Let me look at line 197 syntax error from before — that was fixed. But maybe there's still an issue.

Actually, wait. Let me reconsider test 1 more carefully. The output for test 1 — is it correct? The error only shows `[ ! -e ... ]` failed. In bats, if the `out` function failed, it would show that. But here it shows the deletion check failed. So `out` passed (output correct) but deletion check failed.

So output is correct but deletion failed. This means `keep` is correct (output correct) but the deletion loop didn't delete.

OH WAIT. I think I see it. The deletion loop iterates over `bases`, but maybe the issue is that `bases` array, when accessed with `"${bases[@]}"`, has an issue. Let me reconsider.

Actually, no. Let me reconsider — maybe the deletion loop is fine but there's an issue with `rm`. Let me think about `rm -f -- "$dir/$base"`.

Hmm, actually, wait. What if the test creates the files and the script is supposed to delete them, but the deletion happens and then... no.

Let me step back and reconsider. Actually, maybe the issue is that the script is exiting early due to `set -e` or an error. But I didn't set `set -e`.

Actually, let me reconsider. Let me re-read the deletion code. Actually, I wonder if the issue is that the deletion loop is placed AFTER the output, and something in the output section causes an early exit.

Wait, no. Let me reconsider test 11 again. Test 11 shows "kept 0, deleted 0" and status 0. That's the empty output. This strongly suggests find found nothing because of the `-d` issue.

For test 1, the dir is `d` (no dash), so find works. So why no deletion?

Hmm, let me reconsider. Actually, maybe test 1's deletion failure is a DIFFERENT root cause. Let me think about the order of operations.

Actually, you know what, let me reconsider. Maybe the issue is that the deletion loop and the output are fine, but there's a bug where `keep` gets reset or `bases` gets cleared.

Wait, actually — I just realized. Let me reconsider the `mapfile -t grp <<< "${group_bases["$n"]}"`. When I do this inside the loop, and then later use `bases`... no, `bases` isn't touched.

Hmm, let me reconsider. Actually, let me reconsider whether the deletion loop even runs. `if (( dry_run == 0 ))`. For test 1, is dry_run 0? The test for test 1 probably doesn't use --dry-run. So dry_run=0, deletion runs.

OK here's another thought. What if the deletion works, but the test checks the file existence and the file was RECREATED or the test setup is different. No, that doesn't make sense.

Let me take yet another approach. Let me actually simulate the script mentally for test 1.

Test 1 setup (inferred): creates dir `d` with files `db_2026-01-01.tar.gz`, `db_2026-01-02.tar.gz`, `db_2026-01-05.tar.gz`. Runs `bash prune.sh --daily 2 -- d` (or similar).

Wait, actually the expected output is:
```
delete db_2026-01-01.tar.gz
keep db_2026-01-02.tar.gz
keep db_2026-01-05.tar.gz
kept 2, deleted 1
```
So daily 2.

find -maxdepth 1 -type f -print0 → finds the 3 files.
For each, base = db_2026-01-0X.tar.gz, date valid.
bases = (db_2026-01-01.tar.gz, db_2026-01-02.tar.gz, db_2026-01-05.tar.gz)
date_of and name_of populated.

Grouping: all have name `db`. group_bases[db] = "db_2026-01-01.tar.gz\ndb_2026-01-02.tar.gz\ndb_2026-01-05.tar.gz"

Wait, the order of insertion. `for base in "${bases[@]}"`: db_2026-01-01 first, then db_2026-01-02, then db_2026-01-05. So group_bases[db] = "db_2026-01-01.tar.gz" then + "\ndb_2026-01-02.tar.gz" then + "\ndb_2026-01-05.tar.gz". So = "db_2026-01-01.tar.gz\ndb_2026-01-02.tar.gz\ndb_2026-01-05.tar.gz".

Processing group db:
mapfile -t grp <<< "..." → grp = (db_2026-01-01.tar.gz, db_2026-01-02.tar.gz, db_2026-01-05.tar.gz)

recs: for each b, printf "%s %s\n" date base, sort -r.
- 2026-01-01 db_2026-01-01.tar.gz
- 2026-01-02 db_2026-01-02.tar.gz
- 2026-01-05 db_2026-01-05.tar.gz
sort -r → 
- 2026-01-05 db_2026-01-05.tar.gz
- 2026-01-02 db_2026-01-02.tar.gz
- 2026-01-01 db_2026-01-01.tar.gz

daily=2:
- i=0: keep[db_2026-01-05.tar.gz]=1
- i=1: keep[db_2026-01-02.tar.gz]=1

Output:
for base in bases:
- db_2026-01-01.tar.gz: not in keep → "db_2026-01-01.tar.gz\tdelete db_2026-01-01.tar.gz", deleted=1
- db_2026-01-02.tar.gz: in keep → "keep...", kept=1
- db_2026-01-05.tar.gz: in keep → "keep...", kept=2

sorted by base:
- db_2026-01-01.tar.gz → delete
- db_2026-01-02.tar.gz → keep
- db_2026-01-05.tar.gz → keep

Output:
```
delete db_2026-01-01.tar.gz
keep db_2026-01-02.tar.gz
keep db_2026-01-05.tar.gz
kept 2, deleted 1
```

Deletion:
for base in bases:
- db_2026-01-01.tar.gz: not in keep → rm -f -- d/db_2026-01-01.tar.gz
- others in keep, skip.

So db_2026-01-01.tar.gz should be deleted. But test says it wasn't.

Hmm. This is puzzling. Unless... the deletion loop isn't running, or `keep` is empty at deletion time.

OH. I think I see it now. The `keep` associative array — is it possible that the loop `for n in "${!group_bases[@]}"` runs in a subshell? No, it's not a pipe.

Wait, but `mapfile -t recs < <(...)` uses process substitution, not a pipe. So recs is set in the current shell. Good.

Hmm, but the `keep` array is set inside the loop. The loop `for n in "${!group_bases[@]}"` is in the current shell. So keep should persist.

Wait, unless... Let me reconsider. Is there something that clears `keep`? No.

Let me reconsider. Actually, maybe the issue is that the deletion loop references `keep` but `keep` was declared with `declare -A keep=()` at the top, and it's fine.

Hmm, let me reconsider test 11 once more, because it gives a clue. Test 11: "kept 0, deleted 0", status 0. This means bases is empty. Why? Because find failed on `-d`.

So for test 11, the find issue is real. Let me fix that with `find -- "$dir"`.

But for test 1, dir is `d`, find works. So why no deletion?

Wait, unless test 1 ALSO has the find issue for a different reason. Let me reconsider. Actually, maybe test 1's dir is created and the script is run, but the deletion... 

Hold on. Let me reconsider. Maybe the deletion IS working but the test setup for test 1 creates the files AFTER or the check is on a different path. No.

Actually, let me reconsider. Let me re-read the test 1 error:
```
not ok 1 daily keeps the newest N and deletes the rest
# (in test file ./prune.bats, line 23)
#   `[ ! -e d/db_2026-01-01.tar.gz ]' failed
```

So line 23 checks `[ ! -e d/db_2026-01-01.tar.gz ]`. This failed, meaning the file EXISTS. So it wasn't deleted.

Hmm. Let me think about whether `rm -f -- "$dir/$base"` could fail. If `dir=d` and `base=db_2026-01-01.tar.gz`, then `rm -f -- d/db_2026-01-01.tar.gz`. This should work if the file exists and we have permission.

Wait, unless the file path is wrong. What if `dir` has a trailing slash issue? dir=d (no trailing slash). So path is d/db_2026-01-01.tar.gz. Correct.

Hmm, I'm stuck on why test 1 deletion fails. Let me reconsider the possibility that the deletion loop has a bug that I'm not seeing.

Actually, WAIT. Let me reconsider. Maybe the issue is that the deletion loop is fine, but the script ERRORS OUT before reaching the deletion loop, due to some issue in the output section.

Let me look at the output section:
```bash
if (( kept + deleted == 0 )); then
	printf '%s\n' "kept 0, deleted 0"
else
	mapfile -t sorted < <(printf '%s\n' "${out[@]}" | sort)
	for line in "${sorted[@]}"; do
		printf '%s\n' "${line#*$'\t'}"
	done
	printf '%s\n' "kept $kept, deleted $deleted"
fi
```

This looks fine. No early exit.

Hmm. Let me reconsider. Actually, maybe the issue is `set -e` is somehow active, or the script has `set -u`. I didn't set those.

Actually, let me reconsider the possibility that the deletion works but there's a race or the file is recreated. No.

OK let me take a completely different approach. Let me reconsider whether maybe the deletion loop is actually correct but the TEST for test 1 is checking a scenario where the script is supposed to delete but the deletion happens in a subshell or something.

Actually, hold on. Let me reconsider. What if the issue is that `rm -f -- "$dir/$base"` — the `--` and the path. If `$dir/$base` somehow becomes just `-something`... no, dir=d.

Hmm, let me reconsider. Actually, maybe the real issue is that the deletion loop is fine, but the SCRIPT EXITS EARLY due to an unhandled error somewhere, and the deletion loop is never reached. But then test 1's output would be wrong too. Unless the output is printed and then an error occurs... no, output is before deletion.

Wait, actually, the output IS printed before deletion. So if output is correct (test 1's `out` passed), then the script reached the deletion loop. Unless the deletion loop itself errors.

Let me reconsider the deletion loop for a subtle bug:
```bash
if (( dry_run == 0 )); then
	for base in "${bases[@]}"; do
		[[ -n $base ]] || continue
		[[ -n ${keep["$base"]+x} ]] || continue
		rm -f -- "$dir/$base"
	done
fi
```

Hmm, `for base in "${bases[@]}"`. If bases has 3 elements, this iterates 3 times. For each, checks. For db_2026-01-01, deletes.

Wait, unless `bases` is empty at this point. Did something clear bases? Let me check. `bases` is populated in the find loop. Then grouping uses `for base in "${bases[@]}"`. Then processing. Then output uses `for base in "${bases[@]}"`. Then deletion uses `for base in "${bases[@]}"`. bases is never modified. So it should have 3 elements.

I'm really confused about test 1. Let me look at test 6 for more clues.

Test 6: `[ "$(ls -A d | wc -l)" -eq 5 ]` failed. So the number of files in `d` isn't 5.

Let me think about test 6. It has tricky names. Let me infer the setup. Files like:
- `*_2026-01-01.tar.gz`
- `*_2026-01-02.tar.gz`
- `-rf_2026-01-01.tar.gz`
- `-rf_2026-01-02.tar.gz`
- maybe more

And the test checks that after running, 5 files remain. So some were deleted.

If deletion is broken (not deleting anything), then all files remain, count > 5. If deletion over-deletes, count < 5.

Hmm. Let me reconsider. Actually, maybe the deletion IS working for test 6 but the count is wrong because of how tricky names are handled.

Actually, wait. Let me reconsider. Maybe the deletion works, but the issue is that `rm -f -- "$dir/$base"` fails for tricky names. For example, `base="-rf_2026-01-01.tar.gz"`. Then `rm -f -- d/-rf_2026-01-01.tar.gz`. The `--` handles the leading dash. So `d/-rf_2026-01-01.tar.gz` — wait, the path is `d/-rf_2026-01-01.tar.gz`, which starts with `d/`, so it doesn't start with `-`. So rm is fine.

Hmm.

OK, I think I need to actually reconsider the whole thing. Let me reconsider whether the deletion loop is even being reached.

Actually, you know what — let me reconsider. Maybe the issue is that the script has a bug that causes it to exit with status 2 (invalid usage) in some cases, but the tests 1, 6 are checking deletion after a successful run.

Wait, test 1 doesn't show a status error. It just shows the deletion check failed. So the script exited 0 but didn't delete.

Let me reconsider. Hmm.

Actually, let me reconsider the possibility that `keep` is being populated in a subshell. The line:
```bash
mapfile -t recs < <(
    for b in "${grp[@]}"; do
        printf '%s %s\n' "${date_of[$b]}" "$b"
    done | sort -r
)
```
This is fine, process substitution.

But the daily loop:
```bash
if (( daily > 0 )); then
    for (( i = 0; i < daily && i < ${#recs[@]}; i++ )); do
        keep[${recs[i]#* }]=1
    done
fi
```
This is in the current shell. keep is set. Good.

Hmm. OK let me think about this differently. Let me reconsider whether maybe there's an issue with how I compute `keep` keys vs how I check them in deletion.

In daily: `keep[${recs[i]#* }]=1`. recs[i] = "2026-01-05 db_2026-01-05.tar.gz". `recs[i]#* ` = "db_2026-01-05.tar.gz". So keep["db_2026-01-05.tar.gz"]=1.

In deletion: `[[ -n ${keep["$base"]+x} ]]`. base = "db_2026-01-05.tar.gz". keep["db_2026-01-05.tar.gz"] is set. So -n "x" true, don't continue, delete. Wait, that means it WOULD delete db_2026-01-05, but that's a keep! 

WAIT. I have the logic backwards!

`[[ -n ${keep["$base"]+x} ]] || continue`

If keep[base] is set (it's a KEEP), then `${keep["$base"]+x}` = "x", `-n "x"` is true, so `|| continue` does NOT trigger (because the left side is true). So we DON'T continue, so we proceed to `rm`. That DELETES a keep!

That's the bug! The logic is inverted.

Let me re-examine:
```bash
[[ -n ${keep["$base"]+x} ]] || continue
rm -f -- "$dir/$base"
```

If keep[base] is set → `-n "x"` true → `|| continue` doesn't fire → rm executes → DELETES a keep. WRONG.

If keep[base] is not set → `-n ""` false → `|| continue` fires → skip → NOT deleted. WRONG (should delete).

So the deletion logic is completely inverted! I need to fix this.

The correct logic: delete if NOT in keep.
```bash
[[ -n ${keep["$base"]+x} ]] && continue   # if in keep, skip
rm -f -- "$dir/$base"
```

Or:
```bash
[[ -z ${keep["$base"]+x} ]] && rm -f -- "$dir/$base"
```

Let me use the second form. `[[ -z ${keep["$base"]+x} ]]` — if keep[base] not set, `${...+x}` = "", -z true, rm. If keep[base] set, `${...+x}` = "x", -z false, skip. Correct!

Wait, but then why did test 2, 3, 4, 5 pass? Those are weekly/monthly/union tests. Let me reconsider.

Hmm, actually test 2, 3, 4, 5 passed. If deletion logic is inverted, they should have failed too. Unless those tests don't check deletion, only output.

Let me reconsider. Test 2: "weekly uses ISO weeks". The error isn't shown as failed, so it passed. But does test 2 check deletion? If it only checks output, then inverted deletion wouldn't matter.

Actually, looking at the results:
- ok 2 weekly — passed (probably only checks output)
- ok 3 monthly — passed
- ok 4 union — passed
- ok 5 group — passed
- ok 7 other files — passed
- ok 8 dry run — passed
- ok 9 leading zeros — passed
- ok 10 empty dir — passed
- ok 12 invalid usage — passed

Failed:
- not ok 1 daily (checks deletion)
- not ok 6 names with tricky chars (checks deletion via count)
- not ok 11 DIR after -- (checks output, but find failed)

So tests 2-5, 7-10, 12 only check OUTPUT, not deletion. Only tests 1, 6, 11 check deletion (or in 11's case, find).

So the inverted deletion logic explains tests 1 and 6 failures! And the find issue explains test 11.

Wait, but test 6 checks count via `ls -A d | wc -l`. If deletion is inverted (deletes keeps, skips deletes), then the count would be wrong. Let me verify.

For test 6, if deletion deletes the keeps instead of the deletes, then the wrong files remain. The count would be wrong. Hence test 6 fails.

And test 1: db_2026-01-01 should be deleted but isn't (it's a delete, but inverted logic skips it). And db_2026-01-02/05 (keeps) get deleted. So `[ ! -e d/db_2026-01-01.tar.gz ]` fails because db_2026-01-01 still exists.

So the fix is the deletion logic inversion.

Now for test 11, the find issue with `-d`. Let me fix with `find -- "$dir"`.

Wait, but actually, let me reconsider test 11. The output was "kept 0, deleted 0". That means bases is empty. Because find failed on `-d`. So I need `find -- "$dir"`.

But wait, will `find -- "$dir"` work? Let me double check GNU find supports `--`. Yes, GNU find supports `--` to terminate option processing.

Actually, let me reconsider. There might be an even simpler issue. Let me reconsider test 11's command. It's probably:
```
bash prune.sh --dry

Time is up. Stop thinking and write the final answer now.