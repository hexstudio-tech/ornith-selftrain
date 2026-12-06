Let me analyze this task carefully.

I need to write `todo.sh`, a to-do list script. Let me break down the requirements.

## File handling
- Uses `$TODO_FILE` if set and non-empty, otherwise `todo.txt` in current directory.
- A missing file is an empty list; file is created when something is saved.

## File format
- One task per line: `ID<TAB>STATE<TAB>TEXT`
- `STATE` is either `open` or `done`
- In increasing order of `ID`

## Commands

### `todo.sh add WORD...`
- Words joined by single spaces are the text
- Tabs and line breaks in it become spaces
- Spaces at both ends are removed
- New id is 1 more than the largest id in the file (1 for empty list)
- Prints `added ID`
- Empty text is error `todo: empty text`

Wait, let me re-read. "the words joined by single spaces are the text; tabs and line breaks in it become spaces, and spaces at both ends are removed."

So the arguments are joined. But also tabs and line breaks become spaces. Hmm, this is about the raw input. Let me think about how arguments work.

When you call `todo.sh add WORD...`, the shell passes arguments. But tabs and line breaks could appear... Actually, I think this is describing the processing of the text. Let me think.

Actually, the phrase "the words joined by single spaces are the text" suggests we take all the arguments (words) and join them with single spaces. But then "tabs and line breaks in it become spaces" — this suggests that within the input, there might be tabs or line breaks.

Hmm, but if we're joining arguments with single spaces, where do tabs and line breaks come from?

Let me reconsider. Maybe the approach is:
- Take all arguments
- Join them (with what separator?)
- Then replace tabs and line breaks with spaces
- Trim leading/trailing spaces
- Collapse? No, it says "joined by single spaces"

Actually wait. Let me think about this differently. The classic `todo.txt` `add` command takes all arguments and joins them with spaces. So `todo.sh add buy milk` becomes text "buy milk".

The "tabs and line breaks in it become spaces" part — maybe this is about handling the case where arguments contain tabs or newlines? Or maybe it's about the raw command line.

Actually, I think the cleanest interpretation:
- Concatenate all the words (arguments) 
- The separator between words becomes a single space
- But if the original had tabs or line breaks... 

Hmm, let me think about how a shell would even pass tabs and line breaks. If someone does `todo.sh add foo$'\t'bar`, then `$'\t'bar` is a single argument containing a tab. So an argument could contain a tab.

So maybe the logic is:
- Join all arguments with single spaces
- Replace any tabs and line breaks (that might be within arguments) with spaces
- Trim leading/trailing spaces

But wait, if we join with single spaces first, and then replace tabs with spaces, we'd get multiple spaces. Then do we collapse? The spec doesn't say to collapse multiple spaces. It says "the words joined by single spaces".

Hmm, let me reconsider. Maybe the intended behavior:
- Take the raw text (all arguments somehow combined)
- Replace tabs and line breaks with spaces
- Join words with single spaces (collapse multiple spaces)
- Trim ends

Actually, I think the most sensible interpretation that handles all cases:

The text is formed by taking all the arguments. We join them with single spaces. But actually, let me reconsider the whole thing.

Let me re-read very carefully: "the words joined by single spaces are the text; tabs and line breaks in it become spaces, and spaces at both ends are removed."

I think this means:
1. Take the words (arguments).
2. Join them by single spaces → this is the initial text.
3. But wait, "tabs and line breaks in it become spaces" — "in it" refers to the text.

Hmm, this is a bit circular. Let me think about it as a pipeline:

Actually, I bet the intended implementation is something like:
- Combine all arguments into one string (with spaces between them, as the shell would naturally do with `"$*"`)
- Then translate tabs and newlines to spaces
- Then collapse multiple consecutive spaces? No...
- Then trim leading/trailing whitespace

Wait, but "the words joined by single spaces" strongly implies collapsing. If I have arguments "a", "b", "c", joining by single spaces gives "a b c".

But where do tabs and line breaks come from if we're joining arguments? They'd come from within individual arguments. Like if an argument is "foo\tbar" (with a literal tab).

So the pipeline might be:
1. Join arguments with single spaces: `"$*"` gives "a b c" but if an arg has a tab, it's preserved.
2. Replace tabs and newlines with spaces.
3. Trim leading/trailing spaces.

But this doesn't collapse multiple spaces within an argument. Hmm.

Actually, let me reconsider. Maybe the simplest and most robust interpretation:

The text is the concatenation of all arguments separated by single spaces. Then, any tabs or newlines within this text are converted to spaces. Then leading/trailing spaces are removed.

I'll go with: `text="$*"` then `text="${text//$'\t'/ }"` and `text="${text//$'\n'/ }"`, then trim.

But wait, there's a subtlety. What if there are already multiple spaces in an argument? Like `todo.sh add "a  b"`. Then `$*` gives "a  b" (two spaces). The spec says "words joined by single spaces". If "a  b" is one word (one argument), then... hmm.

Actually, I think the key insight is that "words" are the arguments. So `todo.sh add a b c` has words a, b, c. Joining by single spaces: "a b c".

But the "tabs and line breaks become spaces" handles the edge case where an argument itself contains a tab or newline.

Let me just go with a robust approach. Actually, let me reconsider whether we should collapse all whitespace.

Hmm, "the words joined by single spaces" — I'll interpret "words" as the arguments. So I join arguments with single spaces. This naturally collapses the argument boundaries to single spaces. But within an argument, spaces are preserved (they're part of the word).

Then "tabs and line breaks in it become spaces" — convert tabs/newlines to spaces.

Then "spaces at both ends are removed" — trim.

I think this is the right interpretation. Let me not overthink and handle the common cases.

Actually, wait. Let me reconsider once more. There might be a subtlety with how the test harness passes arguments. Let me think about what tests might check:

1. `todo.sh add buy milk` → text = "buy milk", id = 1
2. `todo.sh add` (no words) → empty text error
3. `todo.sh add   ` (only spaces) → empty text error
4. Tabs/newlines handled

Let me think about the trimming. If I do `text="$*"`, and arguments are "buy", "milk", then `text = "buy milk"`. Good.

For trimming leading/trailing spaces, I need to handle the case where an argument is empty or has spaces. Actually `"$*"` joins with the first char of IFS (default space). So `todo.sh add "  buy  " milk` → `"$*"` = "  buy  milk". Then trim → "buy milk". Hmm, but the leading spaces are within the first argument.

Wait, but the spec says "spaces at both ends are removed". So leading/trailing spaces of the whole text are removed. Internal spaces preserved.

OK here's my plan for `add`:
```bash
# Join arguments with single space
text="$*"
# Replace tabs and newlines with spaces
text="${text//$'\t'/ }"
text="${text//$'\n'/ }"
# Trim leading/trailing spaces
text="${text#"${text%%[![:space:]]*}"}"
text="${text%"${text##*[![:space:]]}"}"
```

Wait, but there's an issue. If there are no arguments, `"$*"` is empty, so text is empty → error. Good.

But actually, I realize the trimming with `${text%%[![:space:]]*}` might not handle all whitespace. Let me use a more explicit approach. Actually `[![:space:]]` matches any non-whitespace char. `${text%%[![:space:]]*}` removes the longest suffix matching `[![:space:]]*`, which is from the first non-space char to the end. So what remains is the leading whitespace. Then `${text#...}` removes that leading whitespace. Good.

Similarly for trailing.

Hmm, but actually let me reconsider. The `[:space:]` includes space, tab, newline, etc. But we've already converted tabs and newlines to spaces. So it's fine.

Actually, let me reconsider the order. Should I convert tabs/newlines to spaces BEFORE trimming? Yes, because a leading tab should be trimmed too. Let me convert first, then trim. Since after conversion everything is spaces, trimming with space works.

Actually, let me just trim all whitespace at the end. Let me use a cleaner method.

Let me reconsider: maybe I should collapse. Hmm. Let me re-read one more time.

"the words joined by single spaces are the text; tabs and line breaks in it become spaces, and spaces at both ends are removed."

OK so I'm now fairly confident:
1. Words (arguments) joined by single spaces = text
2. Tabs and line breaks in it become spaces
3. Spaces at both ends removed

So the order is: join, then convert tabs/newlines, then trim. I'll go with that.

But actually, wait. There's a question of whether "words" means arguments or whitespace-separated tokens. Let me think about `todo.sh add a	b` where there's a literal tab between a and b as a single argument. Then it's one word "a\tb". Joined by single spaces (just itself) = "a\tb". Then tab becomes space = "a b". Then trim = "a b". 

And `todo.sh add a b` (two args) = "a b". Same result. Good, consistent.

What about `todo.sh add a  b` (one arg "a  b" with two spaces)? Joined = "a  b". No tabs/newlines. Trim = "a  b". So internal double space preserved. Is that right? The spec says "words joined by single spaces". If "a  b" is one word, then it stays as is. I think that's the intended behavior — spaces within a word are preserved.

Hmm, but actually, would a test do that? Maybe. Let me preserve internal spaces as-is.

OK let me move on.

### `todo.sh list [--all]`
- Prints open tasks as `ID. [ ] TEXT`
- With `--all`, also done ones as `ID. [x] TEXT`
- In order of id
- Nothing for empty list

So format: `ID. [ ] TEXT` for open, `ID. [x] TEXT` for done.

Note the format: `ID.` then space then `[ ]` or `[x]` then space then TEXT.

### `todo.sh done ID...`
- Marks tasks as done (marking done again is fine)
- Prints nothing

### `todo.sh rm ID...`
- Removes them
- Prints nothing

### `todo.sh clear`
- Removes done tasks
- Prints `removed K`

## Errors

- ID not a whole number without leading zeros and at least 1: `todo: bad id ID`
  - So valid ID regex: `^[1-9][0-9]*$`
- ID not in list: `todo: no task ID`

For `done` and `rm`: all ids checked first, in order, first problem reported; on error file not changed.

Errors to stderr, exit status 1.

Missing/unknown command, or wrong arguments: usage message on stderr, exit status 2.
- option other than `--all` for `list`
- any argument for `clear`
- no id for `done` or `rm`

Let me now think about the structure.

```bash
#!/usr/bin/env bash

# Determine file
if [ -n "$TODO_FILE" ]; then
    file="$TODO_FILE"
else
    file="todo.txt"
fi
```

Wait, "or `todo.txt` in the current directory if that variable is unset or empty." So if TODO_FILE is set but empty, use todo.txt. If unset, use todo.txt. Good, `-n` check handles both.

Now let me think about reading the file.

```bash
# Read tasks into arrays
ids=()
states=()
texts=()
if [ -f "$file" ]; then
    while IFS=$'\t' read -r id state text; do
        # skip empty lines?
        ids+=("$id")
        states+=("$state")
        texts+=("$text")
    done < "$file"
fi
```

Hmm, but `read` with IFS=tab. If text contains tabs... but text shouldn't contain tabs since we converted them to spaces. And the format is `ID<TAB>STATE<TAB>TEXT`. So splitting on tab gives 3 fields. But what if text is empty? Then read might not populate text properly. Let me handle that.

Actually, `IFS=$'\t' read -r id state text` — with 3 variables and IFS=tab, the first tab separates id, second separates state, and the rest (including any tabs) goes to text. Since text has no tabs, this is fine. If text is empty, `text` will be empty. Good.

But there's a subtlety: the last line might not have a trailing newline. `read` returns non-zero at EOF but still populates variables if there's content. So I need `while ... read ... || [ -n "$id" ]`. Let me handle that.

Actually, the standard idiom:
```bash
while IFS=$'\t' read -r id state text || [ -n "$id" ]; do
    ...
done < "$file"
```

But this could double-process if the last line has content without newline. Let me think. If file ends with newline, the last `read` gets empty id and returns non-zero, loop exits. If file doesn't end with newline, last `read` gets content, returns non-zero but id is non-empty, so loop body runs once more. Good.

But wait, what about empty lines in the file? If there's a blank line, id would be empty. Should I skip it? Probably the file won't have blank lines if we always write correctly. But to be safe, maybe skip empty lines. Actually, let me not skip, to keep it simple, but handle the trailing newline case.

Hmm, actually if the file has a trailing newline (which it should, since we write with newline), then reading gives a final empty line which we skip via the `|| [ -n "$id" ]` check (empty id → condition false → loop exits). Good.

Let me reconsider. Let me just read all lines properly.

Now, for `add`:
- Find largest id. If file empty/missing, new id = 1.
- Check text not empty.
- Append line `ID\tSTATE\tTEXT\n` where STATE = "open".
- Print `added ID`.

Wait, but the file might not exist. We create it when saving. So for add, we always save (unless empty text error).

Let me compute max id:
```bash
maxid=0
for id in "${ids[@]}"; do
    if [ "$id" -gt "$maxid" ]; then
        maxid="$id"
    fi
done
newid=$((maxid + 1))
```

But ids are read as strings. Comparing with `-gt` works for numbers. But if ids are valid (they should be, since we wrote them), fine.

Actually, since ids are in increasing order, the last one is the max. But let me just compute max to be safe.

For `done ID...`:
- For each ID, validate format (`^[1-9][0-9]*$`). If bad, error `todo: bad id ID`.
- Check if ID exists in list. If not, error `todo: no task ID`.
- Check all first, in order, first problem reported.
- If all good, mark each as done.
- Save file.
- Print nothing.

For `rm ID...`:
- Similar validation.
- Remove matching tasks.
- Save file.

For `clear`:
- Remove done tasks.
- Print `removed K` where K is number of done tasks removed.

Let me think about validation order. "For `done` and `rm` all ids are checked first, in order, and the first problem is reported; on error the file is not changed."

So we iterate through the provided IDs in order. For each, first check format (bad id), then check existence (no task). The first problem found stops and reports.

Wait, "all ids are checked first, in order, and the first problem is reported". So we check id1, then id2, etc. For each id, we check... what order? Bad id first or no task first? I think for a given id, check bad id format first, then existence. Because "an ID that is not a whole number...: bad id" and "an ID that is not in the list: no task". 

Let me check each id in order: for id in ids: if not valid format → bad id error; elif not in list → no task error; else OK. First problem stops.

Now let me think about the usage messages. The spec says "print a usage message". It doesn't specify exact content, just "a usage message". So I have flexibility. Let me make reasonable usage messages.

Let me now think about argument parsing.

For `list`: options can be `--all`. Any other option → usage error. Also, `list` with extra non-option args? The spec says "an option other than `--all` for `list`". What about positional args for list? Probably also an error. Let me handle: list takes optional `--all`. If there's a non-option argument or an unknown option, usage error.

Hmm, actually let me re-read: "wrong arguments (an option other than `--all` for `list`, any argument for `clear`, no id for `done` or `rm`)". So:
- list: option other than `--all` → error. (What about non-option args? Not explicitly mentioned, but "wrong arguments" is the category. Let me treat any extra args as error.)
- clear: any argument → error.
- done/rm: no id → error.

Let me handle list carefully. `list` with no args → list open tasks. `list --all` → all. `list --foo` → error. `list foo` → error (wrong argument). Let me treat any argument to list that isn't exactly `--all` as an error. Actually, what about `list --all extra`? That's wrong arguments too. Let me just: if more than one arg, or the single arg isn't `--all`, error.

Hmm, but what if someone does `list --all`? That's fine. What about multiple `--all`? `list --all --all`? Probably error. Let me just check: args must be empty or exactly `["--all"]`.

Actually, let me be a bit more lenient but correct. Let me parse: for list, iterate args; each must be `--all`; if any other, error. And if there are non-option args, error. Actually simplest: if `${#args[@]} -eq 0` → open only. If `${#args[@]} -eq 1` and arg is `--all` → all. Else error.

Let me go with that.

For `add`: requires at least one word. If no words → usage error? The spec says "no id for done or rm" is a usage error. For add, "An empty text is the error `todo: empty text`." So if `add` with no args, text is empty → `todo: empty text` error (exit 1), not usage error. Let me check: `todo.sh add` → no words → empty text → `todo: empty text`. Yes.

For `done`/`rm`: no id → usage error (exit 2).

For `clear`: any argument → usage error (exit 2).

For unknown command → usage error (exit 2).

Now let me think about the usage message format. Since it's not specified exactly, I'll write something reasonable. Let me include the program name.

Let me draft:

```bash
usage() {
    echo "usage: todo.sh <command> [args]" >&2
    echo "commands: add WORD..., list [--all], done ID..., rm ID..., clear" >&2
}
```

Hmm, but the tests might check for specific content. Since the spec just says "a usage message", I'll provide a reasonable one. Let me make it informative.

Actually, let me reconsider. The tests probably check exit status (2) and that something is printed to stderr. The exact content of usage is unlikely to be checked strictly. Let me provide a clear usage message.

Now let me think about the ID validation regex. `^[1-9][0-9]*$`. This ensures:
- At least 1 digit
- No leading zeros (first digit 1-9)
- All digits

So "0" → bad (doesn't match, since [1-9] required for first). "01" → bad. "1" → good. "10" → good. "abc" → bad. "1a" → bad.

Let me use a case statement or regex.

```bash
is_valid_id() {
    case "$1" in
        [1-9]*([0-9]) ...) # need extglob
    ;;
    esac
}
```

Hmm, extglob. Let me just use a regex with `[[ ]]`:
```bash
if [[ "$id" =~ ^[1-9][0-9]*$ ]]; then
    # valid
else
    # bad
fi
```

That's clean.

Now, let me think about the overall flow.

```bash
#!/usr/bin/env bash

set -u  # maybe not, could cause issues

# Determine file
if [ -n "${TODO_FILE:-}" ]; then
    file="$TODO_FILE"
else
    file="todo.txt"
fi
```

Wait, `${TODO_FILE:-}` handles unset. But if set to empty, `-n ""` is false, so file="todo.txt". Good. Actually `${TODO_FILE:-}` gives empty if unset or empty. Then `-n` check. Let me just do:

```bash
if [ -n "${TODO_FILE:-}" ]; then
    file="$TODO_FILE"
else
    file="todo.txt"
fi
```

Now read the file.

```bash
ids=()
states=()
texts=()
if [ -f "$file" ]; then
    while IFS=$'\t' read -r id state text || [ -n "$id" ]; do
        [ -z "$id" ] && continue
        ids+=("$id")
        states+=("$state")
        texts+=("$text")
    done < "$file"
fi
```

Hmm, skipping empty id lines. But what if a line is malformed? Let me not overthink; assume well-formed file.

Actually, wait. There's a subtle issue with `read` and the last field. If text contains leading/trailing spaces, `IFS=$'\t'` means only tabs are separators, so spaces in text are preserved. Good. And `-r` prevents backslash interpretation. Good.

But there's another issue: if the text itself is empty (e.g., a line "1\topen\t"), then `read` with IFS=tab: id="1", state="open", text="". Good.

Now the commands.

Let me write helper functions.

```bash
save_file() {
    # Write ids, states, texts back to file
    : > "$file"
    local i
    for i in "${!ids[@]}"; do
        printf '%s\t%s\t%s\n' "${ids[$i]}" "${states[$i]}" "${texts[$i]}" >> "$file"
    done
}
```

Wait, but if there are no tasks, we should probably remove the file or leave it empty. The spec says "A missing file is an empty list; the file is created when something is saved." So after clear removes everything, should the file be removed or empty? Hmm. Let me think. If we save an empty list, the file would be empty (0 bytes). That's fine; reading an empty file gives empty list. But maybe we should remove it. The spec doesn't say. Let me leave it as empty file, or maybe remove it. Actually, an empty file is fine. But `: > "$file"` creates/truncates it. Let me keep it simple and just write whatever tasks remain.

Actually, wait, there's a subtlety. If the file doesn't exist and we do `: > "$file"`, it creates an empty file. That's fine.

Hmm, but for `clear` that removes all tasks, should we delete the file? Let me just write an empty file. Reading it gives empty list. Fine. Actually, let me reconsider — maybe deleting is cleaner but not required. I'll write empty file.

Wait, actually, let me reconsider. Let me not create the file if there are no tasks and it didn't exist before. But it's simpler to just always write. Let me just write.

Hmm, but there's a concern: if the original file didn't exist, and we do an operation that doesn't save (like `list`), we shouldn't create it. Right, `list` doesn't save. Only `add`, `done`, `rm`, `clear` save. And those always write. Fine.

Now `add`:

```bash
cmd_add() {
    if [ $# -eq 0 ]; then
        echo "todo: empty text" >&2
        exit 1
    fi
    local text="$*"
    text="${text//$'\t'/ }"
    text="${text//$'\n'/ }"
    # trim
    text="${text#"${text%%[![:space:]]*}"}"
    text="${text%"${text##*[![:space:]]}"}"
    if [ -z "$text" ]; then
        echo "todo: empty text" >&2
        exit 1
    fi
    # find max id
    local maxid=0
    local i
    for i in "${!ids[@]}"; do
        if [ "${ids[$i]}" -gt "$maxid" ]; then
            maxid="${ids[$i]}"
        fi
    done
    local newid=$((maxid + 1))
    ids+=("$newid")
    states+=("open")
    texts+=("$text")
    save_file
    echo "added $newid"
}
```

Wait, `"$*"` joins arguments with the first char of IFS. Default IFS includes space, tab, newline. So `"$*"` joins with space. Good. But if IFS has been changed... let me make sure IFS is default when using `"$*"`. Actually, in the function, IFS is whatever it is. Let me set IFS appropriately or use a explicit join.

Hmm, `"$*"` uses the first character of IFS. If IFS is default (" \t\n"), first char is space. So `"$*"` joins with space. Good. But to be safe, let me not change IFS globally, or save/restore.

Actually, I set `IFS=$'\t'` only within the `read` loop (as a prefix to read, which is local to that command). So globally IFS is default. Good. So `"$*"` joins with space.

But wait, there's a subtlety. What if an argument contains a newline? Like `todo.sh add $'a\nb'`. Then `$*` = "a\nb" (with newline). Then we convert newline to space → "a b". Good.

Let me double check the trim logic. 

`${text%%[![:space:]]*}` — removes longest matching suffix. Pattern `[![:space:]]*` matches a non-space char followed by anything. The longest suffix matching this starts at the first non-space char. So this gives the leading whitespace (everything before the first non-space). Then `${text#...}` removes that prefix. So leading whitespace removed. 

Wait, let me verify. `text="  abc  "`. `${text%%[![:space:]]*}`: we want the longest suffix that matches `[![:space:]]*`. The suffix "abc  " matches (starts with 'a', non-space). The suffix "bc  " matches. The longest is "abc  ". So removing it leaves "  " (leading spaces). Then `${text#"  "}` removes leading "  " → "abc  ". Good.

Then `${text%"${text##*[![:space:]]}"}`: `${text##*[![:space:]]}` — longest prefix matching `*[![:space:]]`. Pattern `*[![:space:]]` matches anything ending in a non-space. For "abc  ", the longest prefix ending in non-space is "abc". So this gives "abc". Then `${text%"abc"}` removes suffix "abc" → "  " ... wait that's wrong.

Let me redo. After trimming leading: text = "abc  ". Now trim trailing. `${text##*[![:space:]]}`: we want longest prefix matching `*[![:space:]]`. "abc  " — prefixes: "a", "ab", "abc", "abc ", "abc  ". Which match `*[![:space:]]` (ends in non-space)? "a" (ends 'a'), "ab" (ends 'b'), "abc" (ends 'c'). "abc " ends in space, no. "abc  " ends in space, no. Longest is "abc". So `${text##*[![:space:]]}` = "abc". Then `${text%"abc"}` removes suffix "abc" from "abc  " → "  ". That's wrong! We want to remove trailing spaces, not "abc".

I think I have the logic backwards. Let me reconsider.

The standard trim idiom:
```bash
# trim leading
text="${text#"${text%%[![:space:]]*}"}"
# trim trailing
text="${text%"${text##*[![:space:]]}"}"
```

Let me re-derive the trailing trim. We want to find the trailing whitespace and remove it.

`${text##*[![:space:]]}` gives the trailing whitespace. Let me verify: `text="abc  "`. `*[![:space:]]` matches a prefix ending in non-space. The longest such prefix is "abc" (since after that it's spaces). `${text##pattern}` removes the longest matching prefix. So it removes "abc", leaving "  ". So `${text##*[![:space:]]}` = "  " (trailing whitespace). 

Wait, I made an error before. `${text##*[![:space:]]}` removes the longest prefix matching `*[![:space:]]`. The longest prefix matching is "abc". Removing "abc" from "abc  " leaves "  ". Yes! So it gives "  ", the trailing whitespace. Then `${text%"  "}` removes trailing "  " → "abc". 

I made an arithmetic error before. Let me redo: `${text##*[![:space:]]}` for text="abc  ":
- Pattern: `*[![:space:]]`
- This matches any string that ends with a non-whitespace character.
- Longest prefix of "abc  " matching this: "abc" (ends with 'c', non-space). "abc " doesn't match (ends with space).
- So longest matching prefix = "abc".
- `${text##abc}` = "  ".
- So `${text##*[![:space:]]}` = "  ".

Then `${text%"  "}`: `${text%  }` removes trailing "  " from "abc  " → "abc". 

So the idiom is correct. I just miscalculated. Good.

But wait, there's an edge case: what if text is all whitespace? Like text="   ". Then `${text%%[![:space:]]*}`: longest suffix matching `[![:space:]]*` — there's no non-space char, so no suffix matches, so nothing is removed, result = "   ". Then `${text#"   "}` removes "   " → "". So text becomes "". Good, then we detect empty and error.

Actually wait, if text is all spaces, `${text%%[![:space:]]*}` — pattern `[![:space:]]*` requires at least one non-space char (the `[![:space:]]`). Since there's none, no match, so `%%` removes nothing, result = "   " (full text). Then `${text#"   "}` = `${text#"   "}` removes prefix "   " → "". Good.

But hold on, in our case, after joining with `"$*"`, if all arguments are empty strings or spaces... Let me think. `todo.sh add "   "` → one argument "   ". `$*` = "   ". Convert tabs/newlines (none). Trim → "". Empty → error. Good.

`todo.sh add` → no args → `$*` = "". We already check `$# -eq 0` → error. But also the trim would give "". Either way error.

OK good.

Now `list`:

```bash
cmd_list() {
    local all=0
    if [ $# -eq 0 ]; then
        all=0
    elif [ $# -eq 1 ] && [ "$1" = "--all" ]; then
        all=1
    else
        usage
        exit 2
    fi
    local i
    for i in "${!ids[@]}"; do
        if [ "$all" -eq 1 ] || [ "${states[$i]}" = "open" ]; then
            if [ "${states[$i]}" = "done" ]; then
                echo "${ids[$i]}. [x] ${texts[$i]}"
            else
                echo "${ids[$i]}. [ ] ${texts[$i]}"
            fi
        fi
    done
}
```

Wait, but the order should be by id. Since we read in file order which is increasing id order, and we don't reorder, this is fine. But after `done`/`rm`, we save in the same order. So order is preserved. Good.

Hmm, but what if the file is not in order? The spec says the file is in increasing id order, so we assume it. But to be safe, maybe sort? The spec guarantees it. Let me not sort.

Actually, wait. Let me reconsider. The spec says "in increasing order of ID" for the file, and list prints "in order of id". Since we preserve order, fine.

`done`:

```bash
cmd_done() {
    if [ $# -eq 0 ]; then
        usage
        exit 2
    fi
    # validate all first
    local i
    for i in "$@"; do
        if [[ ! "$i" =~ ^[1-9][0-9]*$ ]]; then
            echo "todo: bad id $i" >&2
            exit 1
        fi
    done
    for i in "$@"; do
        # check existence
        local found=0
        local j
        for j in "${!ids[@]}"; do
            if [ "${ids[$j]}" = "$i" ]; then
                found=1
                break
            fi
        done
        if [ "$found" -eq 0 ]; then
            echo "todo: no task $i" >&2
            exit 1
        fi
    done
    # all valid, mark done
    for i in "$@"; do
        for j in "${!ids[@]}"; do
            if [ "${ids[$j]}" = "$i" ]; then
                states[$j]="done"
                break
            fi
        done
    done
    save_file
}
```

Wait, "all ids are checked first, in order, and the first problem is reported". So I need to check all ids for bad format first? Or check each id fully (format then existence) in order?

Let me re-read: "For `done` and `rm` all ids are checked first, in order, and the first problem is reported; on error the file is not changed."

Hmm, "all ids are checked first, in order". I think this means: iterate through the ids in order, and for each, check it. The first problem (bad id or no task) is reported. So it's a single pass: for each id in order, check format then existence; first failure stops.

But wait, there's ambiguity. Let me think about which interpretation. "all ids are checked first" might mean all format checks happen, then all existence checks. Or it might mean we go through them in order.

Let me consider: `done 1 2 bad`. 
- Interpretation A (single pass): check 1 (ok), check 2 (ok), check "bad" (bad id) → report "todo: bad id bad".
- Interpretation B (format first): check all formats: 1 ok, 2 ok, bad → bad id → report.

Both give same result here.

Consider `done bad 5`:
- A: check "bad" → bad id → report.
- B: check all formats → "bad" → bad id → report.
Same.

Consider `done 5 99`:
- A: check 5 (ok), check 99 (no task) → report.
- B: format check: 5 ok, 99 ok. Existence check: 5 ok, 99 no task → report.
Same.

Consider `done 99 bad`:
- A: check 99 (no task) → report "todo: no task 99".
- B: format check: 99 ok, bad → bad id → report "todo: bad id bad".

These differ! In A, we report "no task 99" (first id's problem). In B, we report "bad id bad" (because format check comes first for all).

Which is correct? "all ids are checked first, in order, and the first problem is reported". Hmm. "checked first, in order" — I think this means we check them in order, and report the first problem. So interpretation A: go through ids in order, for each check format then existence, first problem reported.

But "all ids are checked first" is a bit ambiguous. Let me think about the natural reading. "all ids are checked first, in order, and the first problem is reported". I think "first" here modifies "in order" — i.e., we check all of them in order, and report the first problem encountered. So it's a single pass in order. Interpretation A.

Actually, re-reading: "all ids are checked first, in order, and the first problem is reported". The "first" in "first problem" suggests we go in order and report the first problem. So single pass. Interpretation A.

Let me go with A: single pass, for each id in order, check format then existence.

```bash
cmd_done() {
    if [ $# -eq 0 ]; then
        usage
        exit 2
    fi
    local i
    for i in "$@"; do
        if [[ ! "$i" =~ ^[1-9][0-9]*$ ]]; then
            echo "todo: bad id $i" >&2
            exit 1
        fi
        local found=0
        local j
        for j in "${!ids[@]}"; do
            if [ "${ids[$j

Time is up. Stop thinking and write the final answer now.