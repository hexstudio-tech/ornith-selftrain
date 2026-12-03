#!/usr/bin/env bash

# Rebuild a binary tree from its pre-order and in-order traversals.
# Output is nested JSON: {"v": value, "l": <left>, "r": <right>}, {} for empty.

buildTree() {
    local -a preorder inorder

    # read the space-separated items into arrays
    read -ra preorder <<< "$1"
    read -ra inorder  <<< "$2"

    validate preorder inorder

    if (( ${#preorder[@]} == 0 )); then
        echo "{}"
        return
    fi

    local root="${preorder[0]}"
    local idx
    idx=$(indexOf "$root" "${inorder[@]}")

    # root splits inorder into left / right; the left count is `idx`,
    # which is also how many pre-order entries (after the root) are left-subtree.
    local leftInorder=(  "${inorder[@]:0:idx}" )
    local rightInorder=( "${inorder[@]:idx+1}" )
    local leftPreorder=(  "${preorder[@]:1:idx}" )
    local rightPreorder=( "${preorder[@]:idx+1}" )

    local func="${FUNCNAME[0]}"

    printf '{"v": "%s", "l": %s, "r": %s}' \
        "$root" \
        "$("$func" "${leftPreorder[*]}" "${leftInorder[*]}")" \
        "$("$func" "${rightPreorder[*]}" "${rightInorder[*]}")"
}

validate() {
    local -n _pre="$1"
    local -n _in="$2"

    if (( ${#_pre[@]} != ${#_in[@]} )); then
        die "Traversals must have the same length"
    fi

    local -A seen

    # every pre-order item must appear exactly once in both traversals
    local elem i
    for elem in "${_pre[@]}"; do
        if [[ -n "${seen[$elem]:-}" ]]; then
            die "Traversals must contain unique items"
        fi
        seen["$elem"]=1

        # also confirm the item exists in the in-order traversal
        i=$(indexOf "$elem" "${_in[@]}")
        if (( i == -1 )); then
            die "Traversals must have the same elements"
        fi
    done
}

indexOf() {
    local needle="$1"
    shift
    local -a haystack=("$@")
    local i

    for (( i=0; i < ${#haystack[@]}; i++ )); do
        if [[ "$needle" == "${haystack[i]}" ]]; then
            echo "$i"
            return
        fi
    done

    echo "-1"   # not found
}

die() {
    echo "$*" >&2
    exit 1
}

main() {
    buildTree "$@"
}

main "$@"
