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
    local -n __lop_list=$1
    shift
    __lop_list+=( "$@" )
}

# Return only the list elements that pass the given function.
list::filter () {
    local funcname=$1
    local -n __lop_list=$2
    local -n __lop_result=$3
    local element

    for element in "${__lop_list[@]}"; do
        if "$funcname" "$element"; then
            __lop_result+=("$element")
        fi
    done
}

# Transform the list elements, using the given function,
# into a new list.
list::map () {
    local funcname=$1
    local -n __lop_list=$2
    local -n __lop_result=$3
    local element

    for element in "${__lop_list[@]}"; do
        __lop_result+=( "$("$funcname" "$element")" )
    done
}

# Left-fold the list using the function and the initial value.
list::foldl () {
    local funcname=$1 acc=$2
    local -n __lop_list=$3
    local element

    for element in "${__lop_list[@]}"; do
        acc=$( "$funcname" "$acc" "$element" )
    done
    echo "$acc"
}

# Right-fold the list using the function and the initial value.
list::foldr () {
    local funcname=$1 acc=$2
    local -n __lop_list=$3
    local element i

    for (( i = ${#__lop_list[@]} - 1; i >= 0; i-- )); do
        acc=$( "$funcname" "${__lop_list[i]}" "$acc" )
    done
    echo "$acc"
}

# Return the list reversed
list::reverse () {
    local -n __lop_list=$1
    local -n __lop_result=$2
    local -i __lop_size=${#__lop_list[@]}
    local i

    for (( i = 0; i < __lop_size; i++ )); do
        __lop_result[i]=${__lop_list[-1 - i]}
    done
}
