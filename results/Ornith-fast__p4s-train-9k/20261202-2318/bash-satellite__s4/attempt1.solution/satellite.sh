#!/usr/bin/env bash

# Global arrays holding the traversals (inherited by recursive subshells)
pre_arr=()
in_arr=()

# build(pre_start pre_end in_start in_end)
# Echoes the pre-order representation of the subtree, or returns 1 on error.
build() {
    local pre_start=$1 pre_end=$2 in_start=$3 in_end=$4

    # Empty range => no node.
    if (( pre_start > pre_end )); then
        return 0
    fi

    # First element of the pre-order slice is always the root.
    local root=${pre_arr[pre_start]}

    # Locate the root within the in-order slice; everything left of it
    # belongs to the left subtree, everything right to the right subtree.
    local i root_index=-1
    for (( i = in_start; i <= in_end; i++ )); do
        if [[ "${in_arr[i]}" == "$root" ]]; then
            root_index=$i
            break
        fi
    done

    if (( root_index == -1 )); then
        echo "pre-order and in-order traversals are inconsistent" >&2
        return 1
    fi

    local left_size=$(( root_index - in_start ))

    local left_result right_result
    left_result=$(build $(( pre_start + 1 )) $(( pre_start + left_size )) $in_start $(( root_index - 1 ))) || return 1
    right_result=$(build $(( pre_start + left_size + 1 )) $pre_end $(( root_index + 1 )) $in_end) || return 1

    if [ -z "$left_result" ] && [ -z "$right_result" ]; then
        printf '%s\n' "$root"
    elif [ -z "$left_result" ]; then
        printf '%s %s\n' "$root" "$right_result"
    elif [ -z "$right_result" ]; then
        printf '%s %s\n' "$root" "$left_result"
    else
        printf '%s %s %s\n' "$root" "$left_result" "$right_result"
    fi
}

main() {
    local preorder="$1"
    local inorder="$2"

    read -r -a pre_arr <<< "$preorder"
    read -r -a in_arr <<< "$inorder"

    # Both traversals must describe the same number of nodes.
    if (( ${#pre_arr[@]} != ${#in_arr[@]} )); then
        echo "traversals must have the same length" >&2
        return 1
    fi

    # The tree has no repeating items; reject duplicates.
    local i j
    for (( i = 0; i < ${#in_arr[@]}; i++ )); do
        for (( j = i + 1; j < ${#in_arr[@]}; j++ )); do
            if [[ "${in_arr[i]}" == "${in_arr[j]}" ]]; then
                echo "traversals must contain unique items" >&2
                return 1
            fi
        done
    done
    for (( i = 0; i < ${#pre_arr[@]}; i++ )); do
        for (( j = i + 1; j < ${#pre_arr[@]}; j++ )); do
            if [[ "${pre_arr[i]}" == "${pre_arr[j]}" ]]; then
                echo "traversals must contain unique items" >&2
                return 1
            fi
        done
    done

    local result
    result=$(build 0 $(( ${#pre_arr[@]} - 1 )) 0 $(( ${#in_arr[@]} - 1 ))) || return 1

    printf '%s\n' "$result"
}

main "$@"
