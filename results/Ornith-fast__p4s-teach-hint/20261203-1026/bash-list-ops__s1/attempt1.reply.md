# Analysis

Let me work through the design of each operation, paying attention to the two calling conventions used in this track:

- **List-returning functions** (`append`, `filter`, `map`, `reverse`) take a **nameref** to the destination array and populate it (bash can't truly return arrays).
- **Scalar-returning functions** (`foldl`, `foldr`) `echo` their single result.

Key pitfalls I'm accounting for:
- **Namerefs** must be declared `local -n` and cannot collide with a caller's variable name.
- **Quoting function names** (`"$funcname"`) so they're treated as one word.
- **Empty-list edge cases**: `${#__list[@]}` is `0`, loops simply don't run, and the initial accumulator is returned unchanged.
- **`foldl` vs `foldr` argument order**: `foldl` calls `func(acc, elem)` left-to-right; `foldr` calls `func(elem, acc)` right-to-left.

# Solution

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
# Usage: list::append <list_name> <element...>
list::append () {
    local -n __list=$1
    shift
    __list+=( "$@" )
}

# Return only the list elements that pass the given function.
# Usage: list::filter <predicate_func> <list_name> <result_name>
list::filter () {
    local funcname=$1
    local -n __list=$2
    local -n __result=$3
    local element

    for element in "${__list[@]}"; do
        if "$funcname" "$element"; then
            __result+=("$element")
        fi
    done
}

# Transform the list elements, using the given function,
# into a new list.
# Usage: list::map <func> <list_name> <result_name>
list::map () {
    local funcname=$1
    local -n __list=$2
    local -n __result=$3
    local element

    for element in "${__list[@]}"; do
        __result+=( "$("$funcname" "$element")" )
    done
}

# Left-fold the list using the function and the initial value.
# Usage: list::foldl <func> <initial_value> <list_name>
list::foldl () {
    local funcname=$1 acc=$2
    local -n __list=$3
    local element

    for element in "${__list[@]}"; do
        acc="$("$funcname" "$acc" "$element")"
    done
    echo "$acc"
}

# Right-fold the list using the function and the initial value.
# Usage: list::foldr <func> <initial_value> <list_name>
list::foldr () {
    local funcname=$1 acc=$2
    local -n __list=$3
    local i

    for (( i = ${#__list[@]} - 1; i >= 0; i-- )); do
        acc="$("$funcname" "${__list[i]}" "$acc")"
    done
    echo "$acc"
}

# Return the list reversed
# Usage: list::reverse <list_name> <result_name>
list::reverse () {
    local -n __list=$1
    local -n __result=$2
    local -i size=${#__list[@]}
    local i

    for (( i = 0; i < size; i++ )); do
        __result[i]=${__list[-1 - i]}
    done
}
```