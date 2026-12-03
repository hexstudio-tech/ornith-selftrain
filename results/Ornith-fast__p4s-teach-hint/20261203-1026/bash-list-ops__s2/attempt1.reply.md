# Analysis

Let me work through the design of each function before writing the solution.

**Key constraints from the task:**
- Functions that "return a list" can't use command substitution (word splitting / globbing would corrupt data), so they take a **nameref** parameter pointing to an array variable they populate.
- `foldl`/`foldr` return a scalar accumulator, so echoing is acceptable there.
- Namerefs need bash ≥ 4.3, and the nameref's local name must not collide with the caller's variable name.

**Per-function reasoning:**

- `append` — the first arg is the list's name; `shift` it off, then `+=` the rest. Quoting `"$@"` preserves each element as a separate array item.
- `filter` — iterate, invoke the predicate; only append when it returns success (`&&`).
- `map` — iterate, invoke the function per element, capture its stdout into a new array element.
- `foldl` — walk left→right, threading the accumulator through the function, each call receiving `acc` then `element`.
- `foldr` — same but walk right→left; the function receives `element` then `acc` (note the swapped order, which is the whole point of folding from the right).
- `reverse` — copy elements into the result array using negative indices (`-1 - i`).

**Pitfalls handled:** quoting array expansions (`"${__list[@]}"`) to avoid globbing/word-splitting, using distinct nameref names (`__list`, `__result`, `__map_result`, `__reverse_result`) to avoid collisions with caller scope, and empty-list safety (loops simply don't run, leaving the initial accumulator intact for folds).

The provided reference solution removes the "must be sourced" guard clause (which would `exit` the sourcing shell in edge cases), so I match that.

list_ops.sh
```bash
#!/usr/bin/env bash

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
    local -n __list1=$1
    shift
    __list1+=( "$@" )
}

# Return only the list elements that pass the given function.
list::filter () {
    local funcname=$1
    local -n __list=$2
    local -n __result=$3

    for element in "${__list[@]}"; do
        $funcname "$element" && __result+=("$element")
    done
}

# Transform the list elements, using the given function,
# into a new list.
list::map () {
    local funcname=$1
    local -n __list=$2
    local -n __map_result=$3

    for element in "${__list[@]}"; do
        __map_result+=( "$($funcname "$element")" )
    done
}

# Left-fold the list using the function and the initial value.
list::foldl () {
    local funcname=$1 acc=$2
    local -n __list=$3

    for element in "${__list[@]}"; do
        acc=$( $funcname "$acc" "$element" )
    done
    echo "$acc"
}

# Right-fold the list using the function and the initial value.
list::foldr () {
    local funcname=$1 acc=$2
    local -n __list=$3

    for (( i = ${#__list[@]} - 1; i >=0; i-- )); do
        acc=$( $funcname "${__list[i]}" "$acc" )
    done
    echo "$acc"
}

# Return the list reversed
list::reverse () {
    local -n __list=$1
    local -n __reverse_result=$2
    local -i size=${#__list[@]}
    for (( i = 0; i < size; i++ )); do
        __reverse_result[i]=${__list[-1 - i]}
    done
}
```