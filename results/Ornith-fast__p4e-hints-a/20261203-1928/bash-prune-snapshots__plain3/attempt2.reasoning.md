The test 11 fails: "DIR after -- may start with a dash". The output is `kept 0, deleted 0` with status 0, meaning no snapshots were found. This means the DIR starting with a dash wasn't handled correctly.

Let me look at my argument parsing. After `--`, every argument is a DIR even if it starts with `-`. My code handles `--` correctly:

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

Wait, but the issue is that the DIR starts with a dash. Let me think about what the test does. The test probably runs something like:

```
bash prune.sh --dry-run --daily 1 -- -dir
```

Hmm, but wait. Let me reconsider. The issue might be that `find "$dir"` with a dir starting with `-`... no, it's quoted.

Actually, wait. Let me reconsider. The test says status 0 and `kept 0, deleted 0`. So the script ran successfully but found no snapshots. That means the DIR wasn't found or wasn't scanned.

Let me think about the DIR. If the DIR is something like `-foo`, then after `--`, it's added to dirs. Then `dir=${dirs[0]}` = `-foo`. Then `[[ -d $dir ]]` checks if `-foo` is a directory. That should work.

Hmm, but maybe the test uses a directory name that's created with a leading dash, like the test creates a temp dir. Let me think...

Actually, maybe the issue is different. Let me reconsider the test. The test is:
```
not ok 11 DIR after -- may start with a dash
```

The test probably creates a directory with a name starting with `-` and passes it after `--`. 

Wait, but my parsing handles `--` correctly. Let me re-examine.

Actually, maybe the problem is that the test passes the DIR WITHOUT `--`? No, the test name says "DIR after --".

Hmm, let me think about this differently. Maybe the issue is with how `find` handles the directory. If `dir` starts with `-`, then `find "$dir" ...` — the `$dir` is quoted so it's passed as a single argument. But `find` might interpret `-foo` as an option!

Actually yes! `find -foo -maxdepth 1 ...` — find would try to interpret `-foo` as an option. But wait, it's quoted: `find "$dir"`. Quoting doesn't prevent find from interpreting it as an option — quoting just prevents shell word splitting/globbing. The argument `-foo` is still passed to find as a single argument, and find sees it starting with `-` and treats it as an option.

So I need to add `--` before the directory in find: `find "$dir" -- -maxdepth 1 ...`? No wait.

Actually the correct way is `find -- "$dir" ...`? No. Let me think.

`find` supports `--` to end option parsing. So `find -- "$dir" -maxdepth 1 -type f -print0`. But actually, does find support `--`? GNU find does support `--`.

Wait, but actually the issue might be simpler. Let me reconsider.

Actually, let me reconsider the whole thing. The test creates a directory. How does it create a directory with a leading dash? Probably using mktemp or a relative path.

Hmm, actually maybe the test does something like:

```bash
tmp=$(mktemp -d)
cd "$tmp"
mkdir -- -mydir   # or mkdir ./-mydir
...
bash prune.sh -- -mydir
```

Wait, but if the DIR is `-mydir` (relative), then `find -mydir` would fail. Let me add `--` to find.

Actually, let me reconsider. The most robust fix is to use `find -- "$dir" ...`. Let me check: GNU find accepts `--` to signal end of options. So `find -- "-mydir" -maxdepth 1 -type f -print0` should work.

But wait, there's a subtlety. If dir is `/` (root), then `find -- / ...` works fine.

Let me also double check: the test output shows `kept 0, deleted 0` which means `bases` is empty. So find found nothing. This is consistent with find treating `-mydir` as an option and erroring out (or finding nothing).

Actually, if find errors, it prints to stderr and finds nothing. Let me add `--`.

Let me update the find line:

```bash
done < <(find -- "$dir" -maxdepth 1 -type f -print0 2>/dev/null)
```

Wait, but does `find -- "$dir"` work when dir doesn't start with `-`? Yes, `--` just ends option parsing, and then `"$dir"` is treated as a path. That's fine.

Hmm, but actually there might be another issue. Let me reconsider whether the test even uses `--`.

The test name is "DIR after -- may start with a dash". So it does use `--`. Good.

But wait, maybe the issue is not find but something else. Let me reconsider.

Actually, let me reconsider. Maybe the directory is created as a subdirectory. Let me think about how bats tests typically work. They probably do:

```bash
setup() {
  tmpdir=$(mktemp -d)
  ...
}
```

And then for test 11, they might create a dir like `-testdir` inside tmpdir and cd into tmpdir, then run `bash prune.sh -- -testdir`.

Hmm, but if they cd into tmpdir and the dir is `-testdir`, then `find -- "-testdir"` should work with my fix.

Actually wait, let me reconsider. Maybe the dir is absolute. Let me not assume.

Actually, the safest and most correct fix is to add `--` to find. Let me do that.

But hold on — let me reconsider if there's another issue. The test expects:
```
out "delete db_2026-01-01.tar.gz" "keep db_2026-01-02.tar.gz" "kept 1, deleted 1"
```

So there are 2 snapshots: db_2026-01-01 and db_2026-01-02, with daily 1, keep the newest (01-02), delete 01-01. That matches.

The output was `kept 0, deleted 0`, so no snapshots found. This strongly suggests find failed to scan the directory because of the leading dash.

Let me add `--` to find.

Actually, wait. Let me reconsider. There's a subtle issue with `find -- "$dir"`. When dir is a normal path like `/tmp/xxx`, `find -- /tmp/xxx` works. When dir is `-testdir`, `find -- -testdir` works. Good.

But actually, I realize there might be an even subtler issue. Let me reconsider the argument parsing once more.

The test runs `bash prune.sh --dry-run --daily 1 -- -testdir`. Let me trace:
- `--dry-run` → dry_run=1
- `--daily` → daily=1
- `--` → shift, then `-testdir` added to dirs
- dirs=("-testdir")

Then `dir=-testdir`, `[[ -d -testdir ]]`. Hmm, `[[ -d -testdir ]]` — does this work? In `[[ ]]`, `-d -testdir` tests if `-testdir` is a directory. Actually, `[[ -d X ]]` where X is `-testdir`... Let me think. `[[ -d -testdir ]]` — the `-d` is the operator, `-testdir` is the operand. This should work fine because `[[ ]]` doesn't do option parsing.

Actually, `[[ -d "$dir" ]]` is fine.

Then `dir=${dir%/}` = `-testdir`. `[[ -n $dir ]]` is true.

Then `find -- "-testdir" -maxdepth 1 -type f -print0`. With my fix, this should find the files.

So the fix is to add `--` to find. Let me do that.

Actually, let me reconsider whether the issue could be elsewhere. The output `kept 0, deleted 0` means bases is empty. So either find found nothing, or the regex didn't match. Since the files are named `db_2026-01-01.tar.gz`, the regex should match. So it's find.

Let me add `--` to find.

Actually, I want to be careful. Let me reconsider: is it possible the test passes the dir WITHOUT `--` but the dir starts with `-`? No, the test name explicitly says "after --".

OK here's another thought. What if the test does NOT use `--` and instead the dir is passed directly? Then my parser would hit the `-*)` case and error with "unknown option", giving status 2. But the test shows status 0, so that's not it. The test uses `--`.

So the fix is definitely the find command. Let me add `--`.

Let me write the updated script.

Actually, let me reconsider one more time. Could there be an issue where `find -- "$dir"` fails for some reason? Let me think about GNU find behavior. `find -- PATH ...` — the `--` ends option processing, PATH is the starting point. This is standard. Good.

Let me finalize.