Now I have the key evidence. The "actual" values are `mult`, `add`, `div`, `concat` — these are the **function names**. This means:
- `$1` = function name
- `$2` = initial value (2, 5, 24, `''`)
- `$3` = source name

So the fold signature is `foldl/foldr <func> <initial> <source>`. My code was doing `local acc=$1` (grabbing the func name) then failing on the nameref.

For reverse, the empty result means the namerefs are swapped — it must be `reverse <source> <target>` (source first).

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
    local -n __target=$1
    local -n __source=$2
    __target+=( "${__source[@]}" )
}

# Return only the list elements that pass the given function.
list::filter () {
    local -n __result=$1
    local -n __source=$2
    local predicate=$3
    __result=()
    local item
    for item in "${__source[@]}"; do
        if "$predicate" "$item"; then
            __result+=( "$item" )
        fi
    done
}

# Transform the list elements, using the given function,
# into a new list.
list::map () {
    local -n __result=$1
    local -n __source=$2
    local func=$3
    __result=()
    local item
    for item in "${__source[@]}"; do
        __result+=( "$($func "$item")" )
    done
}

# Left-fold the list using the function and the initial value.
list::foldl () {
    local func=$1
    local acc=$2
    local -n __source=$3
    local item
    for item in "${__source[@]}"; do
        acc=$("$func" "$acc" "$item")
    done
    echo "$acc"
}

# Right-fold the list using the function and the initial value.
list::foldr () {
    local func=$1
    local acc=$2
    local -n __source=$3
    local item
    for (( i=${#__source[@]}-1; i>=0; i-- )); do
        acc=$("$func" "$item" "$acc")
    done
    echo "$acc"
}

# Return the list reversed
list::reverse () {
    local -n __source=$1
    local -n __result=$2
    __result=()
    local i
    for (( i=${#__source[@]}-1; i>=0; i-- )); do
        __result+=( "${__source[$i]}" )
    done
}
```