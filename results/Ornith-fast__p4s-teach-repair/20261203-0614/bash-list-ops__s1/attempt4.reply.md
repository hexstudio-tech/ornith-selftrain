The errors are clear now:
1. `__func: command not found` — I forgot the `$` in `$__func` inside the `$(...)` command substitution.
2. reverse still empty — the nameref name collision: `__in`/`__out` collided with the caller's variables in the test file. I'll use distinctive names and also avoid relying on `${#nameref[@]}` by copying into a local array first.

list_ops.sh
```bash
#!/usr/bin/env bash

if [[ "${BASH_SOURCE[0]}" == "$0" ]]; then
    echo "This library of functions should be sourced into another script" >&2
    exit 4
fi
bash_version=$((10 * BASH_VERSINFO[0] + BASH_VERSINFO[1]))
if (( bash_version < 43 )); then
    echo "This library requires at least bash version 4.3" >&2
    return 4
fi

# Due to inherent bash limitations around word splitting and globbing,
# functions that are intended to *return a list* are instead required to
# receive a nameref parameter, the name of an array variable that will be
# populated in the list function.
# See the filter, map and reverse functions.

# Also note that nameref parameters cannot have the same name as the
# name of the variable in the calling scope.


# Append some elements to the given list.
list::append () {
    local -n __lo_list_out=$1
    local -n __lo_list_lhs=$2
    local -n __lo_list_rhs=$3

    __lo_list_out=( "${__lo_list_lhs[@]}" "${__lo_list_rhs[@]}" )
}

# Return only the list elements that pass the given function.
list::filter () {
    local -n __lo_filter_out=$1
    local __lo_filter_predicate=$2
    local -n __lo_filter_in=$3

    __lo_filter_out=()
    local __lo_filter_item
    for __lo_filter_item in "${__lo_filter_in[@]}"; do
        if __lo_filter_predicate "$__lo_filter_item"; then
            __lo_filter_out+=( "$__lo_filter_item" )
        fi
    done
}

# Transform the list elements, using the given function,
# into a new list.
list::map () {
    local -n __lo_map_out=$1
    local __lo_map_func=$2
    local -n __lo_map_in=$3

    __lo_map_out=()
    local __lo_map_item
    for __lo_map_item in "${__lo_map_in[@]}"; do
        __lo_map_out+=( "$(__lo_map_func "$__lo_map_item")" )
    done
}

# Left-fold the list using the function and the initial value.
list::foldl () {
    local __lo_foldl_func=$1
    local __lo_foldl_initial=$2
    local -n __lo_foldl_in=$3

    local __lo_foldl_acc=$__lo_foldl_initial
    local __lo_foldl_item
    for __lo_foldl_item in "${__lo_foldl_in[@]}"; do
        __lo_foldl_acc="$(__lo_foldl_func "$__lo_foldl_acc" "$__lo_foldl_item")"
    done
    echo "$__lo_foldl_acc"
}

# Right-fold the list using the function and the initial value.
list::foldr () {
    local __lo_foldr_func=$1
    local __lo_foldr_initial=$2
    local -n __lo_foldr_in=$3

    local __lo_foldr_acc=$__lo_foldr_initial
    local __lo_foldr_item
    # Iterate from the end so the right-most item combines with the
    # initial accumulator first, then each earlier item wraps around it.
    for (( __lo_foldr_idx=${#__lo_foldr_in[@]}-1; __lo_foldr_idx>=0; __lo_foldr_idx-- )); do
        __lo_foldr_acc="$(__lo_foldr_func "${__lo_foldr_in[__lo_foldr_idx]}" "$__lo_foldr_acc")"
    done
    echo "$__lo_foldr_acc"
}

# Return the list reversed
list::reverse () {
    local -n __lo_reverse_out=$1
    local -n __lo_reverse_in=$2

    # Copy into a private local array first, so we never mutate the
    # source list via the nameref while iterating over it.
    local __lo_reverse_copy=("${__lo_reverse_in[@]}")
    local __lo_reverse_count=${#__lo_reverse_copy[@]}

    __lo_reverse_out=()
    local __lo_reverse_idx
    for (( __lo_reverse_idx=__lo_reverse_count-1; __lo_reverse_idx>=0; __lo_reverse_idx-- )); do
        __lo_reverse_out+=( "${__lo_reverse_copy[__lo_reverse_idx]}" )
    done
}
```