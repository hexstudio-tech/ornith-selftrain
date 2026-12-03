# Task

# Instructions

Implement basic list operations.

In functional languages list operations like `length`, `map`, and `reduce` are very common.
Implement a series of basic list operations, without using existing functions.

The precise number and names of the operations to be implemented will be track dependent to avoid conflicts with existing names, but the general operations you will implement include:

- `append` (_given two lists, add all items in the second list to the end of the first list_);
- `concatenate` (_given a series of lists, combine all items in all lists into one flattened list_);
- `filter` (_given a predicate and a list, return the list of all items for which `predicate(item)` is True_);
- `length` (_given a list, return the total number of items within it_);
- `map` (_given a function and a list, return the list of the results of applying `function(item)` on all items_);
- `foldl` (_given a function, a list, and an initial accumulator, fold (reduce) each item into the accumulator from the left_);
- `foldr` (_given a function, a list, and an initial accumulator, fold (reduce) each item into the accumulator from the right_);
- `reverse` (_given a list, return a list with all the original items, but in reversed order_).

Note, the ordering in which arguments are passed to the fold functions (`foldl`, `foldr`) is significant.

# Dummy header

## Library of Functions

This is the first exercise we've seen where the solution we're writing
is not a "main" script. We're writing a library to be "source"d into
other scripts that will invoke our functions.

### Bash namerefs

This exercise requires the use of `nameref` variables. This requires a bash
version of at least 4.0. If you're using the default bash on MacOS, you'll
need to install another version: see [Installing Bash](https://exercism.io/tracks/bash/installation)

Namerefs are a way to pass a variable to a function _by reference_. That
way, the variable can be modified in the function and the updated value is
available in the calling scope. Here's an example:
```bash
prependElements() {
    local -n __array=$1
    shift
    __array=( "$@" "${__array[@]}" )
}

my_array=( a b c )
echo "before: ${my_array[*]}"    # => before: a b c

prependElements my_array d e f
echo "after: ${my_array[*]}"     # => after: d e f a b c
```


# Editable files

list_ops.sh
```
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
    echo "Implement me" >&2
    return 1
}

# Return only the list elements that pass the given function.
list::filter () {
    echo "Implement me" >&2
    return 1
}

# Transform the list elements, using the given function,
# into a new list.
list::map () {
    echo "Implement me" >&2
    return 1
}

# Left-fold the list using the function and the initial value.
list::foldl () {
    echo "Implement me" >&2
    return 1
}

# Right-fold the list using the function and the initial value.
list::foldr () {
    echo "Implement me" >&2
    return 1
}

# Return the list reversed
list::reverse () {
    echo "Implement me" >&2
    return 1
}
```


Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.