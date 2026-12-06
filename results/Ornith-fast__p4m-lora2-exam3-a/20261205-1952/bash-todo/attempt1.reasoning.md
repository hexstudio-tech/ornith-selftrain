Let me analyze this task carefully.

I need to write `todo.sh`, a to-do list script. Let me break down the requirements.

## File handling
- Uses `$TODO_FILE` or `todo.txt` in current directory if unset/empty.
- Missing file = empty list; file created when something is saved.

## File format
- One task per line: `ID<TAB>STATE<TAB>TEXT`
- STATE is `open` or `done`
- In increasing order of ID.

## Commands

### `todo.sh add WORD...`
- Words joined by single spaces = text
- Tabs and line breaks become spaces
- Spaces at both ends removed
- New id = 1 + largest id in file (1 for empty list)
- Prints `added ID`
- Empty text = error `todo: empty text`

### `todo.sh list [--all]`
- Prints open tasks as `ID. [ ] TEXT`
- With `--all` also done ones as `ID. [x] TEXT`
- In order of id
- Nothing for empty list

### `todo.sh done ID...`
- Marks tasks as done (marking done task again is fine)
- `todo.sh rm ID...` removes them
- Print nothing

### `todo.sh clear`
- Removes done tasks
- Prints `removed K`

## Storage
- Text stored and printed exactly: `%`, `\`, `*` and words like `-n` or `-e` are just text.
- This means I must be careful with echo, printf, etc. Use printf '%s' or similar.

## Errors
- ID not a whole number without leading zeros and at least 1: `todo: bad id ID`
- ID not in list: `todo: no task ID`
- For `done` and `rm`: all ids checked first, in order, first problem reported; on error file not changed
- Errors to stderr with exit status 1
- Missing/unknown command, or wrong arguments (option other than `--all` for list, any argument for clear, no id for done or rm): usage message on stderr with exit status 2

Let me think about the details.

### ID validation
- Must be a whole number
- Without leading zeros
- At least 1
- So valid: `1`, `2`, `10`, `123`
- Invalid: `0`, `01`, `007`, `abc`, `-1`, `1.5`, empty

Regex: `^[1-9][0-9]*$`

### `add` command
- `add WORD...` — one or more words
- Words joined by single spaces
- Tabs and line breaks become spaces
- Leading/trailing spaces removed

Wait, the words come from `$@`. When bash splits arguments, tabs and line breaks between words... Actually the arguments are already split. Let me think.

`todo.sh add WORD...` — the words are the arguments `$@`. They're joined by single spaces. But the spec says "tabs and line breaks in it become spaces". Hmm, this suggests that the text might contain tabs and line breaks. But if words are separate arguments, how would tabs and line breaks get in?

Actually, I think the point is: when we join the arguments with spaces, we should also normalize any tabs/newlines that might be within the arguments. But typically arguments won't contain newlines unless quoted.

Let me re-read: "the words joined by single spaces are the text; tabs and line breaks in it become spaces, and spaces at both ends are removed."

So the process:
1. Take the words (arguments)
2. Join by single spaces
3. Replace tabs and line breaks with spaces
4. Trim leading/trailing spaces

Since we join by single spaces, and then replace tabs/newlines with spaces, this handles the case where an argument contains a tab or newline.

Actually, I think the safest approach: join all args with a single space, then use a method to replace tabs and newlines with spaces, then trim.

Let me think about how to do this in bash.

```bash
text="$*"
```

`$*` joins positional parameters with the first character of IFS, which by default is space. So `$*` joins with single spaces. Good.

But wait, if IFS has been changed... Let me set IFS appropriately. Actually for joining, I can do:

```bash
text="$*"
```

with default IFS. But to be safe, I could set `IFS=' '`.

Then replace tabs and newlines with spaces:
```bash
text="${text//$'\t'/ }"
text="${text//$'\n'/ }"
```

Then trim leading/trailing spaces:
```bash
text="${text#"${text%%[![:space:]]*}"}"  # trim leading
text="${text%"${text##*[![:space:]]}"}"  # trim trailing
```

Hmm, but the spec says "spaces at both ends are removed". Does it mean only spaces, or all whitespace? Let me just remove spaces. Actually after replacing tabs/newlines with spaces, trimming spaces is fine. But leading/trailing could also be tabs/newlines if... no, we already replaced them. Let me just trim spaces.

Actually, let me reconsider. The trimming should remove leading/trailing spaces. Let me use a simpler approach.

Actually, let me reconsider the whole thing. Let me use a more robust approach.

For empty text check: after processing, if text is empty, error `todo: empty text`.

### Finding largest id
Read the file, parse IDs, find max. If file missing or empty, max is 0, so new id = 1.

### Adding
Append `ID\tSTATE\tTEXT` to file. STATE is `open`.

Wait, but the file must be in increasing order of ID. Since new id is always largest, appending keeps order. Good.

### `list` command
- `list [--all]`
- Options: only `--all` allowed. Any other option → usage error (exit 2).
- Print open tasks as `ID. [ ] TEXT`
- With `--all`, also done as `ID. [x] TEXT`
- Order by id
- Nothing for empty list

So without `--all`, only open tasks printed. With `--all`, all tasks printed.

Format: `ID. [ ] TEXT` — note the period after ID, space, then bracket.

### `done` and `rm`
- `done ID...` marks done
- `rm ID...` removes
- No ids → usage error (exit 2)
- All ids checked first, in order, first problem reported
- On error, file not changed
- Print nothing on success

ID validation: bad id → `todo: bad id ID`, not in list → `todo: no task ID`.

For each id in order:
- If bad format → error `todo: bad id ID` (where ID is the literal argument)
- If not in list → error `todo: no task ID`

"all ids are checked first, in order, and the first problem is reported" — so we validate all ids before making any changes. If any is bad, report the first problem.

### `clear`
- Removes done tasks
- Prints `removed K` where K is number removed
- Any argument → usage error (exit 2)

### Usage messages
- Missing/unknown command, wrong arguments → usage message on stderr, exit 2.

What's the usage message format? The spec says "print a usage message". Let me create a reasonable usage message. Since exact format isn't specified, I'll write something reasonable.

Let me think about what a usage message looks like:
```
Usage: todo.sh COMMAND [ARGS]
```

Let me now write the script.

```bash
#!/usr/bin/env bash

set -u

# Determine file
if [ -n "${TODO_FILE:-}" ]; then
    FILE="$TODO_FILE"
else
    FILE="todo.txt"
fi

err() {
    echo "$1" >&2
    exit 1
}

usage() {
    echo "Usage: todo.sh COMMAND [ARGS]" >&2
    exit 2
}

# ... commands
```

Let me think about parsing IDs and reading the file.

Let me write helper functions.

```bash
is_valid_id() {
    case "$1" in
        ''|*[!0-9]*) return 1 ;;  # contains non-digit or empty
    esac
    # no leading zeros, at least 1
    case "$1" in
        0) return 1 ;;
        0*) return 1 ;;
    esac
    return 0
}
```

Wait, `is_valid_id` should check:
- Non-empty
- All digits
- No leading zeros
- At least 1 (so not "0")

`^[1-9][0-9]*$` covers all of this. Let me use that.

```bash
is_valid_id() {
    case "$1" in
        [1-9]*)
            case "$1" in
                *[!0-9]*) return 1 ;;
            esac
            return 0
            ;;
    esac
    return 1
}
```

Hmm, let me simplify. `[1-9]*` ensures first char is 1-9. Then `*[!0-9]*` checks no non-digit follows. That works.

Actually simpler:
```bash
is_valid_id() {
    case "$1" in
        [1-9][0-9]*) return 0 ;;
        *) return 1 ;;
    esac
}
```

Wait, `[1-9][0-9]*` requires at least 2 chars. `1` alone wouldn't match. Let me use:
```bash
is_valid_id() {
    case "$1" in
        [1-9]*)
            case "$1" in
                *[!0-9]*) return 1 ;;
            esac
            return 0
            ;;
    esac
    return 1
}
```

This handles `1` (matches `[1-9]*`, then no non-digit, return 0). Good.

Now, reading the file. Let me parse lines. Each line is `ID\tSTATE\tTEXT`.

I'll read with `IFS=$'\t'` and `read -r id state text`.

But careful: `read` with IFS=tab will split on tabs. The text might contain tabs? The spec says text is stored exactly. But when we add, we replace tabs with spaces. So text won't contain tabs. Good, so splitting on tab is safe.

Actually wait, let me re-read: "tabs and line breaks in it become spaces". So when adding, tabs in the input become spaces. So stored text has no tabs. Good.

But what about reading? If I use `read -r id state text` with IFS=$'\t', then text gets everything after the second tab. That's correct.

Let me think about the max id and building a lookup.

For `done`/`rm`, I need to check if an id exists. Let me build an associative array of ids present.

```bash
declare -A present
while IFS=$'\t' read -r id state text; do
    [ -z "$id" ] && continue
    present["$id"]=1
done < "$FILE"
```

But wait, if the file doesn't exist, I need to handle that. Let me check `[ -f "$FILE" ]`.

Let me now think about the overall structure.

```bash
#!/usr/bin/env bash

set -u

if [ -n "${TODO_FILE:-}" ]; then
    FILE="$TODO_FILE"
else
    FILE="todo.txt"
fi

err() {
    printf '%s\n' "$1" >&2
    exit 1
}

usage() {
    printf 'Usage: todo.sh COMMAND [ARGS]\n' >&2
    exit 2
}

is_valid_id() {
    case "$1" in
        [1-9]*)
            case "$1" in
                *[!0-9]*) return 1 ;;
            esac
            return 0
            ;;
    esac
    return 1
}
```

Now the main dispatch.

```bash
cmd="${1:-}"
shift || true

case "$cmd" in
    add) ... ;;
    list) ... ;;
    done) ... ;;
    rm) ... ;;
    clear) ... ;;
    *) usage ;;
esac
```

Wait, but `shift` when there are no args would fail. Let me handle. Actually if `$1` is unset, `shift` fails with set -u? No, shift just returns non-zero if no args. With `set -e` it would exit, but I'm not using set -e. Let me use `shift 2>/dev/null || true` or check.

Actually, let me be careful with `set -u`. If `$1` is unset, referencing `$1` errors. Let me use `${1:-}`.

Let me restructure:

```bash
cmd="${1:-}"
if [ "$#" -gt 0 ]; then
    shift
fi
```

Now let me handle each command.

### add

```bash
add)
    if [ "$#" -eq 0 ]; then
        usage
    fi
    text="$*"
    # replace tabs and newlines with spaces
    text="${text//$'\t'/ }"
    text="${text//$'\n'/ }"
    # trim leading/trailing spaces
    text="${text#"${text%%[![:space:]]*}"}"
    text="${text%"${text##*[![:space:]]}"}"
    if [ -z "$text" ]; then
        err "todo: empty text"
    fi
    # find max id
    max=0
    if [ -f "$FILE" ]; then
        while IFS=$'\t' read -r id state t; do
            if [ -n "$id" ] && [ "$id" -gt "$max" ] 2>/dev/null; then
                max="$id"
            fi
        done < "$FILE"
    fi
    newid=$((max + 1))
    printf '%s\t%s\t%s\n' "$newid" "open" "$text" >> "$FILE"
    printf 'added %s\n' "$newid"
    ;;
```

Wait, the trimming with `[![:space:]]` — after replacing tabs/newlines with spaces, the only whitespace is spaces. But `[:space:]` includes tabs, newlines, etc. That's fine. Actually let me just trim spaces since we've replaced everything. But using `[:space:]` is also fine and more robust.

Hmm, actually there's a subtlety. The trim `${text%%[![:space:]]*}` gives the leading whitespace. Then `${text#...}` removes it. Let me verify.

`text="  hello  "`
`${text%%[![:space:]]*}` — this removes the longest match of `[![:space:]]*` from the end. The longest match starting from a non-space... Actually `%%` removes from the end. `[![:space:]]*` matches a non-space char followed by anything. The longest such suffix... hmm.

Let me think. `%%pattern` removes the longest matching suffix. Pattern is `[![:space:]]*`. For `"  hello  "`, we want to find the longest suffix matching `[![:space:]]*`. A suffix matching `[![:space:]]*` must start with a non-space. The longest such suffix is `"hello  "` (starts at 'h'). So `${text%%[![:space:]]*}` = `"  "` (the leading spaces). Then `${text#"  "}` = `"hello  "`. Good, leading trimmed.

Then `${text##*[![:space:]]}` — `##` removes longest prefix matching `*[![:space:]]`. For `"hello  "`, `*[![:space:]]` matches up to the last non-space. Longest prefix is `"hello"`. So `${text##*[![:space:]]}` = `"  "` (trailing spaces). Then `${text%"  "}` = `"hello"`. 

But wait, I need to apply trailing trim to the already-leading-trimmed text. Let me redo:

```bash
text="${text#"${text%%[![:space:]]*}"}"   # trim leading
text="${text%"${text##*[![:space:]]}"}"   # trim trailing
```

After first line, text = `"hello  "`. Second line: `${text##*[![:space:]]}` = `"  "`, then `${text%"  "}` = `"hello"`. 

But there's an edge case: if text is all spaces, e.g., `"   "`. Then `${text%%[![:space:]]*}` — there's no non-space char, so the pattern `[![:space:]]*` doesn't match anything, so `%%` removes nothing, text stays `"   "`. Then `${text#"   "}`... wait `${text%%[![:space:]]*}` for `"   "` = `"   "` (since no match removed, the whole thing? No).

Hmm, let me reconsider. If pattern doesn't match, `%%` removes nothing, so `${text%%[![:space:]]*}` = `"   "` (original). Then `${text#"   "}` = `""`. OK so leading trim gives empty. Then trailing trim on empty gives empty. text = "". Good, empty text detected.

Actually wait, let me reconsider `${text%%[![:space:]]*}` for `"   "`. The pattern `[![:space:]]*` needs at least one non-space char. Since there are none, no suffix matches, so nothing is removed. Result = `"   "`. Then `${text#"   "}` removes prefix `"   "`, giving `""`. Good.

OK the trim logic works. But actually, since I've already replaced tabs and newlines with spaces, I could just trim spaces. But `[:space:]` approach is fine.

Actually, let me simplify and just handle spaces since we've normalized. But to be safe with the `[:space:]` approach, it's fine.

Hmm, wait. There's a subtle issue. What if text contains only spaces after normalization? Then it's empty → error. Good.

Let me reconsider: the spec says "spaces at both ends are removed". So only spaces, not other whitespace. But since we replaced tabs/newlines with spaces first, and there's nothing else, trimming spaces is equivalent. Fine.

### list

```bash
list)
    all=0
    while [ "$#" -gt 0 ]; do
        case "$1" in
            --all) all=1 ;;
            *) usage ;;
        esac
        shift
    done
    if [ ! -f "$FILE" ]; then
        exit 0
    fi
    while IFS=$'\t' read -r id state text; do
        [ -z "$id" ] && continue
        if [ "$state" = "done" ] && [ "$all" -eq 0 ]; then
            continue
        fi
        if [ "$state" = "done" ]; then
            printf '%s. [x] %s\n' "$id" "$text"
        else
            printf '%s. [ ] %s\n' "$id" "$text"
        fi
    done < "$FILE"
    ;;
```

Wait, need to handle the case where `list` has no args — that's fine, prints open tasks. The while loop for options handles `--all` and errors on other options.

But what about `list --all extra`? The `--all` sets all=1, then `extra` → usage. Good.

### done / rm

```bash
done)
    if [ "$#" -eq 0 ]; then
        usage
    fi
    # validate all ids first
    for id in "$@"; do
        if ! is_valid_id "$id"; then
            err "todo: bad id $id"
        fi
    done
    # check presence
    if [ -f "$FILE" ]; then
        while IFS=$'\t' read -r id state text; do
            [ -z "$id" ] && continue
            for want in "$@"; do
                if [ "$id" = "$want" ]; then
                    present["$want"]=1
                fi
            done
        done < "$FILE"
    fi
    for want in "$@"; do
        if [ -z "${present[$want]:-}" ]; then
            err "todo: no task $want"
        fi
    done
    # make changes
    ...
    ;;
```

Hmm, this is getting complicated. Let me think about a cleaner approach.

Actually, let me build a lookup of present ids, then validate.

Wait, order of checks: "For done and rm all ids are checked first, in order, and the first problem is reported". So we iterate through the ids in order, and for each, check validity then... hmm, but "first problem" — does that mean we check id1 fully (validity + presence), then id2, etc.? Or do we check all validity first, then all presence?

Let me re-read: "For done and rm all ids are checked first, in order, and the first problem is reported; on error the file is not changed."

I think it means: iterate ids in order; for each id, if there's a problem (bad format or not in list), report it and stop. So we check id1: is it valid? If not, `todo: bad id id1`. If valid, is it in list? If not, `todo: no task id1`. If ok, move to id2. Etc.

So the check is per-id in order. Let me implement that.

```bash
done)
    if [ "$#" -eq 0 ]; then
        usage
    fi
    # Build presence map
    declare -A present=()
    if [ -f "$FILE" ]; then
        while IFS=$'\t' read -r id state text; do
            [ -z "$id" ] && continue
            present["$id"]=1
        done < "$FILE"
    fi
    # Validate in order
    for want in "$@"; do
        if ! is_valid_id "$want"; then
            err "todo: bad id $want"
        fi
        if [ -z "${present[$want]:-}" ]; then
            err "todo: no task $want"
        fi
    done
    # Make changes
    ...
    ;;
```

Wait, but there's a subtlety with the order of checks. Consider ids `["01", "99"]`. id1 = "01" is bad format → `todo: bad id 01`. Good.

Consider `["99", "01"]`. id1 = "99" valid but not in list → `todo: no task 99`. We report that first. Good, because we check in order and stop at first problem.

Now the question: within a single id, do we check validity before presence? Yes, "bad id" should be reported for a malformed id even if it's not in the list. E.g., id "abc" — is it "bad id abc" or "no task abc"? Since it's not a valid id format, it's "bad id abc". My code checks validity first. Good.

Now for making changes. For `done`, I need to mark tasks as done. For `rm`, remove them.

I need to rewrite the file. Let me read all lines, modify, write back.

For `done`:
```bash
tmp="$(mktemp)"
while IFS=$'\t' read -r id state text; do
    [ -z "$id" ] && continue
    for want in "$@"; do
        if [ "$id" = "$want" ]; then
            state="done"
            break
        fi
    done
    printf '%s\t%s\t%s\n' "$id" "$state" "$text" >> "$tmp"
done < "$FILE"
mv "$tmp" "$FILE"
```

For `rm`:
```bash
tmp="$(mktemp)"
while IFS=$'\t' read -r id state text; do
    [ -z "$id" ] && continue
    skip=0
    for want in "$@"; do
        if [ "$id" = "$want" ]; then
            skip=1
            break
        fi
    done
    [ "$skip" -eq 0 ] && printf '%s\t%s\t%s\n' "$id" "$state" "$text" >> "$tmp"
done < "$FILE"
mv "$tmp" "$FILE"
```

Hmm, but mktemp creates a file in /tmp by default. That should be fine. But maybe I should create the temp file in the same directory as FILE to ensure atomic mv. Let me use a temp file in the same dir. Actually, for simplicity, mktemp is fine. But let me consider: the FILE might be in a directory. Let me create temp there.

Actually, let me use a simpler approach without mktemp, to avoid dependencies. I can write to a temp file in the same directory.

Let me think. Actually mktemp is a standard utility, not really a "new dependency". But to be safe, let me create a temp file manually.

Hmm, but there's a concern: if FILE doesn't exist and we do `done`... but we already validated ids are present, so FILE must exist. Actually if FILE doesn't exist, present map is empty, so any id → "no task". So we won't reach the rewrite. Good.

But wait, for `done`, if FILE exists, we rewrite. Let me handle the temp file location.

Let me use:
```bash
tmp="${FILE}.tmp.$$"
```

But $$ is the PID, which is fine for uniqueness. Let me use that.

Actually, let me reconsider. Using mktemp is cleaner and avoids polluting. But the concern is atomic rename across filesystems. Since I'm using `${FILE}.tmp.$$`, it's in the same directory, so mv is atomic. Let me use that.

Let me write a helper to process:

Actually, let me just inline it.

### clear

```bash
clear)
    if [ "$#" -ne 0 ]; then
        usage
    fi
    if [ ! -f "$FILE" ]; then
        printf 'removed 0\n'
        exit 0
    fi
    tmp="${FILE}.tmp.$$"
    count=0
    while IFS=$'\t' read -r id state text; do
        [ -z "$id" ] && continue
        if [ "$state" = "done" ]; then
            count=$((count + 1))
        else
            printf '%s\t%s\t%s\n' "$id" "$state" "$text" >> "$tmp"
        fi
    done < "$FILE"
    mv "$tmp" "$FILE"
    printf 'removed %s\n' "$count"
    ;;
```

Wait, but if count is 0, should we still create the file? The spec says "A missing file is an empty list; the file is created when something is saved." For clear with no done tasks, nothing is saved (well, we rewrite the same content). Hmm. Let me think.

Actually, if clear removes 0 tasks, should the file be modified? If the file already exists, rewriting it with same content is fine. If the file doesn't exist, we shouldn't create it. Let me handle: if FILE doesn't exist, just print `removed 0` and exit. If it exists, rewrite (removing done tasks) and print count.

But actually, even if count is 0, if the file exists, rewriting it is harmless. But to be safe about "file is created when something is saved", if count is 0 and file exists, we're not really saving anything new. But rewriting existing content is fine. Let me just always rewrite if file exists.

Hmm, but there's a subtle issue: what if the file exists but is empty? Then count=0, we rewrite empty file. Fine.

Actually, let me reconsider whether to rewrite when count is 0. If the file exists and has only open tasks, clear should print `removed 0` and leave the file as is. Rewriting produces identical content, so it's fine. Let me just rewrite.

But wait — there's a subtle issue with the temp file and mv. If count is 0 and file exists, we create tmp, write all open tasks, mv tmp to FILE. This replaces FILE with identical content. Fine. But it changes the inode. Probably doesn't matter for the test.

Actually, let me be more careful. Let me only rewrite if count > 0, to avoid unnecessary file changes. Actually, let me reconsider — the test might check that the file content is exactly preserved. Rewriting with identical content preserves it. So either way is fine. Let me rewrite only when there's something to remove, to be safe.

Hmm, but actually there's another consideration. Let me just always rewrite if the file exists. It's simpler and correct.

Wait, actually, let me reconsider. If count == 0, I could skip the rewrite entirely. Let me do:

```bash
clear)
    if [ "$#" -ne 0 ]; then
        usage
    fi
    count=0
    if [ -f "$FILE" ]; then
        tmp="${FILE}.tmp.$$"
        : > "$tmp"
        while IFS=$'\t' read -r id state text; do
            [ -z "$id" ] && continue
            if [ "$state" = "done" ]; then
                count=$((count + 1))
            else
                printf '%s\t%s\t%s\n' "$id" "$state" "$text" >> "$tmp"
            fi
        done < "$FILE"
        mv "$tmp" "$FILE"
    fi
    printf 'removed %s\n' "$count"
    ;;
```

This only creates/rewrites the file if it exists. Good.

Now, let me reconsider the `done` and `rm` rewrite logic. Same pattern.

Let me also reconsider: for `done`, marking a done task again is fine. So if a task is already done, we just keep it done. My logic sets state="done" regardless. Good.

Now let me think about edge cases in reading the file.

Reading with `while IFS=$'\t' read -r id state text`. The last line: if the file ends with a newline, `read` returns non-zero on the last read but still populates variables. Actually, `read` returns non-zero when it hits EOF without a trailing newline, but it still assigns the partial line. The standard idiom `while read; do ...; done` would skip the last line if there's no trailing newline. But since we always write with trailing newline (`printf '...\n'`), every line has a trailing newline. So this is fine.

But to be safe, I could use `while ... || [ -n "$id" ]`. But since we control writing, it's fine. Let me add the safety anyway:

Actually, let me keep it simple since we always write newlines.

Hmm, wait. There's a subtle issue with `read` and the last field. If a line is `1\topen\thello`, then with IFS=tab, `read -r id state text` assigns id=1, state=open, text=hello. Good. If text contains spaces, they're preserved because IFS is only tab. Good.

But what if text is empty? Line `1\topen\t` — then id=1, state=open, text="". That's fine. But can text be empty? We prevent empty text on add. So no.

Now, let me reconsider the max id finding for add. I read all lines and find max id. IDs are integers, so numeric comparison. But I should ensure id is a valid integer before comparing. Since we control the file, ids are always valid. But let me be safe.

Actually, let me reconsider. The file is always in our format, so ids are valid positive integers. Numeric comparison `[ "$id" -gt "$max" ]` works. But if somehow the file has a weird id... Let me just trust our format. Actually, let me guard against non-numeric to avoid errors.

Let me reconsider the whole add max-id logic. Actually, I realize I could simplify by reading ids.

```bash
max=0
if [ -f "$FILE" ]; then
    while IFS=$'\t' read -r id state text; do
        case "$id" in
            ''|*[!0-9]*) continue ;;
        esac
        if [ "$id" -gt "$max" ]; then
            max="$id"
        fi
    done < "$FILE"
fi
newid=$((max + 1))
```

This is fine.

Now, let me reconsider the usage message. The spec doesn't specify exact text, just "print a usage message". Let me make it reasonable. But some tests might check for specific content. Hmm. Let me think about what's typical.

Actually, since the exact usage text isn't specified, I'll write a clear usage message. Let me include the command list.

```
Usage: todo.sh add WORD...
       todo.sh list [--all]
       todo.sh done ID...
       todo.sh rm ID...
       todo.sh clear
```

Hmm, but I'm not sure what the test expects. Let me keep it simple and generic. Actually, let me reconsider — the test probably just checks exit code 2 and that something is printed to stderr. Let me write a reasonable message.

Let me reconsider potential issues with `set -u`. I use `${TODO_FILE:-}`, `${present[$want]:-}`, `${1:-}`. These handle unset variables. Good.

Now, one concern: `declare -A present=()` inside a case branch. In bash, `declare -A` inside a function or block... Actually case branches aren't functions, so `declare -A present` at that scope affects the global. That's fine. But I should declare it fresh each time. Let me use `unset present; declare -A present` or just `declare -A present=()`. Actually `declare -A present=()` re-initializes. Let me test mentally: `declare -A present=()` creates an empty associative array. Good.

Wait, but if I run `done` then `rm` in the same script invocation — no, each invocation is a separate process. So no state leakage. Good.

Let me also reconsider: the `present` array uses string keys. IDs are strings like "1", "2". Fine.

Now, let me reconsider the `done`/`rm` change logic more carefully.

For `done`:
```bash
tmp="${FILE}.tmp.$$"
while IFS=$'\t' read -r id state text; do
    [ -z "$id" ] && continue
    for want in "$@"; do
        if [ "$id" = "$want" ]; then
            state="done"
            break
        fi
    done
    printf '%s\t%s\t%s\n' "$id" "$state" "$text" >> "$tmp"
done < "$FILE"
mv "$tmp" "$FILE"
```

Wait, there's an issue: the `for want in "$@"` loop inside the while loop. The while loop reads from FILE. The for loop iterates over "$@". This is fine. But the `break` breaks the for loop, not the while. Good.

But there's a subtle issue: the while loop's stdin is FILE (via `< "$FILE"`). The for loop doesn't read stdin. So no conflict. Good.

Hmm, but actually, there's a classic issue: if any command inside the while loop reads from stdin, it consumes the file. But `printf` and `[` don't read stdin. And `for want in "$@"` doesn't read stdin. So we're fine.

Let me reconsider `rm`:
```bash
tmp="${FILE}.tmp.$$"
while IFS=$'\t' read -r id state text; do
    [ -z "$id" ] && continue
    skip=0
    for want in "$@"; do
        if [ "$id" = "$want" ]; then
            skip=1
            break
        fi
    done
    [ "$skip" -eq 0 ] && printf '%s\t%s\t%s\n' "$id" "$state" "$text" >> "$tmp"
done < "$FILE"
mv "$tmp" "$FILE"
```

Good.

Now, one concern: what if `$FILE` doesn't exist when we do `done`/`rm`? We already validated ids present, so if FILE doesn't exist, present is empty, and any id → "no task". So we never reach the rewrite. But to be safe, let me guard. Actually, the validation ensures FILE exists (since present map is built from FILE). If FILE doesn't exist, present is empty, so "no task" error. Good. So the rewrite only happens when FILE exists.

But wait, there's a race: between validation and rewrite, FILE could change. Not a concern for tests.

Let me also double check: for `done`, after validation, we rewrite. But what if the file has tasks that aren't being done? They're preserved. Good.

Now let me reconsider the `add` command's handling of `$*`. 

`text="$*"` — joins args with IFS[0]. Default IFS is space-tab-newline, so IFS[0] is space. So `$*` joins with single spaces. Good. But to be safe, let me set IFS=' ' for this. Actually, `$*` uses the first char of IFS. If IFS is default (space tab newline), first char is space. So `$*` joins with space. Good. But if someone changed IFS... in this script IFS isn't changed globally except in the while loops (which are subshell-like via the while? No, while loops run in current shell unless piped). Wait, `while ... done < "$FILE"` runs in the current shell, and IFS is set only for the `read` command? No. `IFS=$'\t' read ...` — the IFS prefix applies to the `read` command only (it's a temporary assignment for that command). So IFS is not permanently changed. Good.

So `$*` uses default IFS first char = space. Good.

Actually, let me be extra safe and explicitly join. Let me set IFS=' ' at the start of add, or just use a manual join. Actually `$*` is fine. Let me keep it but set IFS explicitly to be safe:

Actually, let me reconsider. To join args with single spaces reliably:
```bash
text="$*"
```
with default IFS. This is standard and works. Let me keep it.

But wait, there's a subtlety: what if an argument itself contains a tab or newline? E.g., `todo.sh add $'a\tb' c`. Then `$*` = "a\tb c" (with the tab preserved from the argument). Then we replace tabs with spaces: "a b c". Good, that matches "tabs and line breaks in it become spaces".

And leading/trailing: if first arg is " x" (with leading space), then `$*` = " x c", trim → "x c". Good.

Now, the empty text check: if all args are spaces, e.g., `todo.sh add "   "`, then text = "   ", trim → "", error. Good.

But wait, `add` with no args → usage (exit 2). `add` with args that are all whitespace → empty text error (exit 1). Good.

Let me now also reconsider: the spec says "add WORD..." implying at least one word. If no words, usage error. My code checks `[ "$#" -eq 0 ]` → usage. Good.

Now let me reconsider the order of operations in add. Should I check empty text before or after finding max id? The spec says empty text is an error. Let me check empty text first (before modifying anything). Actually, order doesn't matter much since we don't modify on error. Let me check empty text first.

Now, let me reconsider the `list` command output format. `ID. [ ] TEXT`.

Time is up. Stop thinking and write the final answer now.