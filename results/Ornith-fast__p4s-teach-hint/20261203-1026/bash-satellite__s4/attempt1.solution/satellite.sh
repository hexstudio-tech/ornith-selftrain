#!/usr/bin/env bash

die() {
    echo "$*" >&2
    exit 1
}

indexOf() {
    local needle=$1
    local -a haystack=("${@:2}")
    local i
    for (( i=0; i < ${#haystack[@]}; i++ )); do
        if [[ $needle == "${haystack[i]}" ]]; then
            echo "$i"
            return 0
        fi
    done
    echo "-1"
    return 0
}

validate() {
    local -n _pre=$1
    local -n _in=$2

    if (( ${#_pre[@]} != ${#_in[@]} )); then
        die "Traversals must have the same length"
    fi

    local -A seen
    local elem
    for elem in "${_pre[@]}"; do
        if [[ -n ${seen["$elem"]} ]]; then
            die "Traversals must contain unique items"
        fi
        seen["$elem"]=1
        if (( $(indexOf "$elem" "${_in[@]}") == -1 )); then
            die "Traversals must have the same elements"
        fi
    done
}

buildTree() {
    local -a preorder inorder

    read -ra preorder <<< "$1"
    read -ra inorder  <<< "$2"

    validate preorder inorder

    if (( ${#preorder[@]} == 0 )); then
        printf '{}\n'
        return
    fi

    local root=${preorder[0]}
    local idx
    idx=$(indexOf "$root" "${inorder[@]}")
    (( idx == -1 )) && die "should not happen"

    local leftInorder=(  "${inorder[@]: 0 : $idx}" )
    local rightInorder=( "${inorder[@]: $idx+1}" )

    local leftPreorder=(  "${preorder[@]: 1 : $idx}" )
    local rightPreorder=( "${preorder[@]: $idx+1}" )

    printf '{"v": "%s", "l": %s, "r": %s}' \
        "$root" \
        "$(buildTree "${leftPreorder[*]}" "${leftInorder[*]}")" \
        "$(buildTree "${rightPreorder[*]}" "${rightInorder[*]}")"
}

buildTree "$@"
