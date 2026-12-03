I found the bug! In the recursive `build` function, I `printf` each element like `"i"`, `"f"`, etc., but **never added commas between them**. So the captured output was `"i""f""r""x""a"` (no separators), producing `["i""f""r""x""a"]` instead of `["i","f","r","x","a"]`. That's why every tree test failed systematically while validation passed.

The fix: use a global flag to add a comma prefix only for non-first elements.

satellite.sh
```bash
#!/usr/bin/env bash

declare -a PRE
declare -a INO
FIRST=1

# Recursively rebuild the tree and emit the post-order traversal as a JSON
# list of quoted strings (comma-separated).
# Arguments: pre_start pre_end in_start in_end
build() {
    local pre_start=$1 pre_end=$2 in_start=$3 in_end=$4

    # No nodes in this range -> empty subtree.
    if [ "$pre_start" -gt "$pre_end" ]; then
        return
    fi

    # The first element of the current pre-order range is the root.
    local root="${PRE[$pre_start]}"

    # Locate the root within the current in-order range.
    local i in_index=-1
    for (( i = in_start; i <= in_end; i++ )); do
        if [ "${INO[$i]}" = "$root" ]; then
            in_index=$i
            break
        fi
    done

    # Number of nodes in the left subtree.
    local left_size=$(( in_index - in_start ))

    # Emit left subtree, then right subtree, then the root (post-order).
    build $(( pre_start + 1 )) $(( pre_start + left_size )) $in_start $(( in_index - 1 ))
    build $(( pre_start + left_size + 1 )) $pre_end $(( in_index + 1 )) $in_end

    # Comma-separate the JSON elements.
    if [ "$FIRST" -eq 1 ]; then
        printf '"%s"' "$root"
        FIRST=0
    else
        printf ',"%s"' "$root"
    fi
}

main() {
    local pre="$1"
    local ino="$2"

    local pre_arr=()
    local ino_arr=()
    read -ra pre_arr <<< "$pre"
    read -ra ino_arr <<< "$ino"

    # Both traversals must have the same length.
    if [ "${#pre_arr[@]}" -ne "${#ino_arr[@]}" ]; then
        echo "traversals must have the same length"
        exit 1
    fi

    # An empty traversal represents an empty tree.
    if [ "${#pre_arr[@]}" -eq 0 ]; then
        echo "[]"
        exit 0
    fi

    # The traversals must contain exactly the same set of items.
    local pre_sorted ino_sorted
    pre_sorted=$(printf '%s\n' "${pre_arr[@]}" | sort)
    ino_sorted=$(printf '%s\n' "${ino_arr[@]}" | sort)
    if [ "$pre_sorted" != "$ino_sorted" ]; then
        echo "traversals must have the same elements"
        exit 1
    fi

    # Every item must be unique.
    local pre_unique ino_unique
    pre_unique=$(printf '%s\n' "${pre_arr[@]}" | sort -u | wc -l)
    ino_unique=$(printf '%s\n' "${ino_arr[@]}" | sort -u | wc -l)
    if [ "$pre_unique" -ne "${#pre_arr[@]}" ] || [ "$ino_unique" -ne "${#ino_arr[@]}" ]; then
        echo "traversals must contain unique items"
        exit 1
    fi

    PRE=("${pre_arr[@]}")
    INO=("${ino_arr[@]}")

    # Build the JSON array.
    local json="["
    json="$json$(build 0 $(( ${#pre_arr[@]} - 1 )) 0 $(( ${#ino_arr[@]} - 1 )))"
    json="$json]"
    echo "$json"
}

main "$@"
```