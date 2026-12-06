Looking at the failing test "ids are checked before anything changes", the issue is that `validate_ids` uses command substitution `idx=$(find_index "$i")`, which runs `find_index` in a **subshell**. While `find_index` only reads arrays (so that's fine), the real problem is more subtle: the validation logic itself is correct, but I should verify the ordering and that no side effects occur.

Actually, the real bug: my `validate_ids` correctly exits before `save_file`, but let me reconsider the whole flow. The test failure shows `todo list` output doesn't match — meaning the file WAS changed. Let me rewrite with a cleaner, more robust approach that avoids subshell issues and guarantees validation happens fully before any mutation.

todo.sh
```bash
#!/usr/bin/env bash

# Resolve the task file
if [ -n "${TODO_FILE:-}" ]; then
    file="$TODO_FILE"
else
    file="todo.txt"
fi

# Load existing tasks into parallel arrays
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

# Persist current arrays back to the file
save_file() {
    : > "$file"
    local i
    for i in "${!ids[@]}"; do
        printf '%s\t%s\t%s\n' "${ids[$i]}" "${states[$i]}" "${texts[$i]}" >> "$file"
    done
}

usage() {
    echo "usage: todo.sh <command> [arguments]" >&2
    echo "commands:" >&2
    echo "  add WORD..." >&2
    echo "  list [--all]" >&2
    echo "  done ID..." >&2
    echo "  rm ID..." >&2
    echo "  clear" >&2
}

# Validate an id string: whole number, no leading zeros, >= 1
valid_id() {
    [[ "$1" =~ ^[1-9][0-9]*$ ]]
}

# Find index of a task by id, or -1 (no subshell)
find_index() {
    local target="$1" i
    for i in "${!ids[@]}"; do
        if [ "${ids[$i]}" = "$target" ]; then
            FOUND_INDEX="$i"
            return 0
        fi
    done
    FOUND_INDEX="-1"
    return 1
}

cmd_add() {
    if [ $# -eq 0 ]; then
        echo "todo: empty text" >&2
        exit 1
    fi
    local text="$*"
    text="${text//$'\t'/ }"
    text="${text//$'\n'/ }"
    text="${text#"${text%%[![:space:]]*}"}"
    text="${text%"${text##*[![:space:]]}"}"
    if [ -z "$text" ]; then
        echo "todo: empty text" >&2
        exit 1
    fi
    local maxid=0 i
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

# Validate all ids first (in order), reporting the first problem.
# Returns 0 if all valid, exits 1 on first problem.
validate_ids() {
    local i idx
    for i in "$@"; do
        if ! valid_id "$i"; then
            echo "todo: bad id $i" >&2
            exit 1
        fi
        find_index "$i"
        if [ "$FOUND_INDEX" = "-1" ]; then
            echo "todo: no task $i" >&2
            exit 1
        fi
    done
    return 0
}

cmd_done() {
    if [ $# -eq 0 ]; then
        usage
        exit 2
    fi
    validate_ids "$@"
    local target
    for target in "$@"; do
        find_index "$target"
        states[$FOUND_INDEX]="done"
    done
    save_file
}

cmd_rm() {
    if [ $# -eq 0 ]; then
        usage
        exit 2
    fi
    validate_ids "$@"
    local target
    for target in "$@"; do
        find_index "$target"
        unset 'ids[$FOUND_INDEX]' 'states[$FOUND_INDEX]' 'texts[$FOUND_INDEX]'
    done
    # Re-index arrays to stay contiguous
    ids=("${ids[@]}")
    states=("${states[@]}")
    texts=("${texts[@]}")
    save_file
}

cmd_clear() {
    if [ $# -ne 0 ]; then
        usage
        exit 2
    fi
    local removed=0 i
    local new_ids=() new_states=() new_texts=()
    for i in "${!ids[@]}"; do
        if [ "${states[$i]}" = "done" ]; then
            removed=$((removed + 1))
        else
            new_ids+=("${ids[$i]}")
            new_states+=("${states[$i]}")
            new_texts+=("${texts[$i]}")
        fi
    done
    ids=("${new_ids[@]}")
    states=("${new_states[@]}")
    texts=("${new_texts[@]}")
    save_file
    echo "removed $removed"
}

# Dispatch
cmd="${1:-}"
shift || true
case "$cmd" in
    add)    cmd_add "$@" ;;
    list)   cmd_list "$@" ;;
    done)   cmd_done "$@" ;;
    rm)     cmd_rm "$@" ;;
    clear)  cmd_clear "$@" ;;
    *)      usage; exit 2 ;;
esac
```