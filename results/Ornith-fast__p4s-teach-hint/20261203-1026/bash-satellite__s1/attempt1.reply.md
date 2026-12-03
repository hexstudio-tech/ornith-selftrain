Looking at this task, I need to:
1. Parse two space-separated traversals
2. Validate they're consistent (same length, same elements, unique items)
3. Recursively rebuild the tree and emit JSON

Let me trace through the logic carefully — the first pre-order element is always the root; finding it in the in-order array splits left/right subtrees, and the split size tells me how to slice the pre-order array.

satellite.sh
```bash
#!/usr/bin/env bash

die() {
    echo "$*" >&2
    exit 1
}

# indexOf <needle> <haystack...>
# Echoes the index of needle in the remaining args, or -1 if absent.
indexOf() {
    local needle="$1"
    shift
    local -a arr=("$@")
    local i
    for (( i = 0; i < ${#arr[@]}; i++ )); do
        if [[ "${arr[i]}" == "$needle" ]]; then
            echo "$i"
            return
        fi
    done
    echo "-1"
}

# validate <preorder-name> <inorder-name>
validate() {
    local -n _pre="$1"
    local -n _in="$2"

    if (( ${#_pre[@]} != ${#_in[@]} )); then
        die "Traversals must have the same length"
    fi

    local -A seen
    local elem pos
    for elem in "${_pre[@]}"; do
        if [[ -n "${seen[$elem]:-}" ]]; then
            die "Traversals must contain unique items"
        fi
        seen["$elem"]=1

        pos=$(indexOf "$elem" "${_in[@]}")
        if (( pos == -1 )); then
            die "Traversals must have the same elements"
        fi
    done
}

buildTree() {
    local -a pre in

    # Read the space-separated traversals into arrays.
    read -ra pre <<< "$1"
    read -ra in <<< "$2"

    validate pre in

    # An empty traversal represents an empty subtree.
    if (( ${#pre[@]} == 0 )); then
        echo "{}"
        return
    fi

    local root="${pre[0]}"

    # Locate the root within the in-order traversal. Everything to its
    # left belongs to the left subtree; everything to its right to the right.
    local idx
    idx=$(indexOf "$root" "${in[@]}")

    local leftIn=(  "${in[@]:0:idx}" )
    local rightIn=( "${in[@]:idx+1}" )

    # The left subtree has exactly `idx` nodes, so slice the pre-order the
    # same way (after consuming the root at index 0).
    local leftPre=(  "${pre[@]:1:idx}" )
    local rightPre=( "${pre[@]:idx+1}" )

    printf '{"v": "%s", "l": %s, "r": %s}' \
        "$root" \
        "$(buildTree "${leftPre[*]}" "${leftIn[*]}")" \
        "$(buildTree "${rightPre[*]}" "${rightIn[*]}")"
}

main() {
    buildTree "$@"
}

main "$@"
```