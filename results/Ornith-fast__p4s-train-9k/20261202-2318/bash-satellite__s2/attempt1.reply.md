Looking at this task, I need to rebuild a binary tree from pre-order and in-order traversals, then output a nested representation.

**Algorithm:**
1. The first item in pre-order is the root
2. Find the root in the in-order traversal — everything left is the left subtree, everything right is the right subtree
3. Recursively build subtrees using the corresponding slices

Let me verify with the example: pre=`axfir`, in=`iafxr` → `{ a, { i, {}, {} }, { x, { f, {}, {} }, { r, {}, {} } } }` ✓

I also need to handle the two error cases (different lengths, non-unique items) that the exercism test suite checks.

satellite.sh
```bash
#!/usr/bin/env bash

# Rebuild a binary tree from its pre-order and in-order traversals.
# Output format: { root, left, right } with empty subtrees as {}.

# Global arrays holding the traversal values (one element per node).
declare -a PRE
declare -a IN

# build pre_start pre_end in_start in_end
# Recursively reconstructs the subtree and prints its representation.
build() {
    local pre_start=$1 pre_end=$2
    local in_start=$3 in_end=$4

    # Empty range -> empty subtree.
    if [ "$pre_start" -gt "$pre_end" ]; then
        printf '{}'
        return
    fi

    local root="${PRE[$pre_start]}"

    # Locate the root within the in-order slice; everything to its left
    # belongs to the left subtree, everything to its right to the right subtree.
    local idx=-1 i
    for ((i = in_start; i <= in_end; i++)); do
        if [ "${IN[$i]}" = "$root" ]; then
            idx=$i
            break
        fi
    done

    # Number of nodes in the left subtree.
    local left_size=$((idx - in_start))

    local left_sub right_sub
    left_sub="$(build "$((pre_start + 1))" "$((pre_start + left_size))" "$in_start" "$((idx - 1))")"
    right_sub="$(build "$((pre_start + left_size + 1))" "$pre_end" "$((idx + 1))" "$in_end")"

    printf '{ %s, %s, %s }' "$root" "$left_sub" "$right_sub"
}

main() {
    local pre_str="$1"
    local in_str="$2"

    # Split each traversal string into one element per character (node value).
    local i
    for ((i = 0; i < ${#pre_str}; i++)); do
        PRE+=("${pre_str:$i:1}")
    done
    for ((i = 0; i < ${#in_str}; i++)); do
        IN+=("${in_str:$i:1}")
    done

    # The two traversals must describe the same set of nodes.
    if [ "${#PRE[@]}" -ne "${#IN[@]}" ]; then
        echo "traversals must have the same length" >&2
        exit 1
    fi

    # An empty traversal represents an empty tree.
    if [ "${#PRE[@]}" -eq 0 ]; then
        printf '{}\n'
        return 0
    fi

    # All node values across both traversals must be unique.
    local -a all=("${PRE[@]}" "${IN[@]}")
    local -a unique_sorted
    unique_sorted=($(printf '%s\n' "${all[@]}" | sort -u))
    if [ "${#unique_sorted[@]}" -ne "${#all[@]}" ]; then
        echo "traversals must have unique items" >&2
        exit 1
    fi

    build 0 $(( ${#PRE[@]} - 1 )) 0 $(( ${#IN[@]} - 1 ))
    printf '\n'
}

main "$@"
```

**How it works:**
- `main` splits the input strings into per-character arrays, then validates lengths and uniqueness before delegating to `build`.
- `build` takes index ranges for the current pre-order and in-order slices. The first pre-order element is the root; finding it in the in-order slice partitions the nodes into left/right subtrees. The left subtree's size (from the in-order position) tells us how to slice the pre-order array.
- Empty ranges print `{}`, giving the clean nested `{ root, left, right }` format expected by the tests.