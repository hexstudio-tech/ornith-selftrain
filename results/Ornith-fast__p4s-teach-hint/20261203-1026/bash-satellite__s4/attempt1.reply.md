Looking at this task, I need to:
1. Parse two space-separated traversals (pre-order and in-order)
2. Validate them (same length, unique items, same elements)
3. Reconstruct the tree recursively (pre-order root → split in-order → recurse)
4. Emit JSON with `v` (value), `l` (left), `r` (right)

Let me trace the example: root `a` splits in-order `[i, a, f, x, r]` into left `[i]` and right `[f, x, r]`; pre-order `[i]` and `[x, f, r]` follow. Recursion handles the rest.

```bash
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
```

**Key design points:**
- **Root = first pre-order element** (pre-order visits root before subtrees).
- **Split in-order** at the root's position: everything left becomes the left subtree, everything right the right subtree. The left subtree's pre-order is the next `idx` elements after the root; the rest is the right subtree's pre-order.
- **Validation** runs first: equal length, no duplicates in pre-order, and every pre-order element present in in-order (equal length + uniqueness guarantees the multisets match).
- **Empty tree** → `{}`, handled before indexing.
- Recursion via `$(...)` naturally yields `{}` for leaf children since empty args produce empty arrays.