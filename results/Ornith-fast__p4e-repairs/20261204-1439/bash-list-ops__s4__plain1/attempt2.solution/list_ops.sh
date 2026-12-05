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
    local -n __list="$1"
    shift
    __list+=( "$@" )
}

# Return only the list elements that pass the given function.
list::filter () {
    local __name="$1"
    local __predicate="$2"
    local __item
    local -a __result=()
    local -n __list="$__name"
    for __item in "${__list[@]}"; do
        if "$__predicate" "$__item"; then
            __result+=( "$__item" )
        fi
    done
    eval "${__name}=()"
    for __item in "${__result[@]}"; do
        eval "${__name}+=(\"\$__item\")"
    done
}

# Transform the list elements, using the given function,
# into a new list.
list::map () {
    local __name="$1"
    local __function="$2"
    local __item
    local -a __result=()
    local -n __list="$__name"
    for __item in "${__list[@]}"; do
        __result+=( "$(__function "$__item")" )
    done
    eval "${__name}=()"
    for __item in "${__result[@]}"; do
        eval "${__name}+=(\"\$__item\")"
    done
}

# Left-fold the list using the function and the initial value.
list::foldl () {
    local __function="$1"
    local __initial="$2"
    local -n __list="$3"
    local __accumulator="$__initial"
    local __item
    for __item in "${__list[@]}"; do
        __accumulator="$($__function "$__accumulator" "$__item")"
    done
    printf '%s' "$__accumulator"
}

# Right-fold the list using the function and the initial value.
list::foldr () {
    local __function="$1"
    local __initial="$2"
    local -n __list="$3"
    local __accumulator="$__initial"
    local __item
    local __size=${#__list[@]}
    local __i
    for (( __i = __size - 1; __i >= 0; __i-- )); do
        __item="${__list[__i]}"
        __accumulator="$($__function "$__accumulator" "$__item")"
    done
    printf '%s' "$__accumulator"
}

# Return the list reversed
list::reverse () {
    local __name="$1"
    local __item
    local -a __result=()
    local -n __list="$__name"
    for __item in "${__list[@]}"; do
        __result=( "$__item" "${__result[@]}" )
    done
    eval "${__name}=()"
    for __item in "${__result[@]}"; do
        eval "${__name}+=(\"\$__item\")"
    done
}
