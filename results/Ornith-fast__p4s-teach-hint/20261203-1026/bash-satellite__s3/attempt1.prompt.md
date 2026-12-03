# Task

# Instructions

Imagine you need to transmit a binary tree to a satellite approaching Alpha Centauri and you have limited bandwidth.
Since the tree has no repeating items it can be uniquely represented by its [pre-order and in-order traversals][wiki].

Write the software for the satellite to rebuild the tree from the traversals.

A pre-order traversal reads the value of the current node before (hence "pre") reading the left subtree in pre-order.
Afterwards the right subtree is read in pre-order.

An in-order traversal reads the left subtree in-order then the current node and finally the right subtree in-order.
So in order from left to right.

For example the pre-order traversal of this tree is [a, i, x, f, r].
The in-order traversal of this tree is [i, a, f, x, r].

```text
  a
 / \
i   x
   / \
  f   r
```

Note: the first item in the pre-order traversal is always the root.

[wiki]: https://en.wikipedia.org/wiki/Tree_traversal


# Editable files

satellite.sh
```
#!/usr/bin/env bash

# The following comments should help you get started:
# - Bash is flexible. You may use functions or write a "raw" script.
#
# - Complex code can be made easier to read by breaking it up
#   into functions, however this is sometimes overkill in bash.
#
# - You can find links about good style and other resources
#   for Bash in './README.md'. It came with this exercise.
#
#   Example:
#   # other functions here
#   # ...
#   # ...
#
#   main () {
#     # your main function code here
#   }
#
#   # call main with all of the positional arguments
#   main "$@"
#
# *** PLEASE REMOVE THESE COMMENTS BEFORE SUBMITTING YOUR SOLUTION ***
```


Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.

# Worked example

The files below pass all the tests. Use them to understand what is needed, then solve the task yourself: think through the design, the types and the pitfalls step by step, as if you had only the task. Never mention this example.

satellite.sh
```
#!/usr/bin/env bash

buildTree() {
    local -a preorder inorder
    
    # read the space-separated items into an array
    read -ra preorder <<< "$1"
    read -ra inorder  <<< "$2"

    validate preorder inorder

    if (( ${#preorder[@]} == 0 )); then
        echo "{}"
        return
    fi

    local root=${preorder[0]}
    local idx
    idx=$( indexOf "$root" "${inorder[@]}" )
    (( idx == -1 )) && die "should not happen"

    local leftInorder=(  "${inorder[@]: 0 : $idx}" )
    local rightInorder=( "${inorder[@]: $idx+1}" )

    local leftPreorder=(  "${preorder[@]: 1 : $idx}" )
    local rightPreorder=( "${preorder[@]: $idx+1}" )

    # I hate hardcoding the name of a recursive function
    local func=${FUNCNAME[0]}

    printf '{"v": "%s", "l": %s, "r": %s}' \
        "$root" \
        "$( "$func" "${leftPreorder[*]}" "${leftInorder[*]}" )" \
        "$( "$func" "${rightPreorder[*]}" "${rightInorder[*]}" )"
}

validate() {
    local -n _preorder=$1  _inorder=$2

    if (( ${#_preorder[@]} != ${#_inorder[@]} )); then
        die "Traversals must have the same length"
    fi

    local -A seen

    for elem in "${_preorder[@]}"; do
        if [[ ${seen["$elem"]} ]]; then
            die "Traversals must contain unique items"
        fi
        seen["$elem"]=1
        if (( $(indexOf "$elem" "${_inorder[@]}") == -1 )); then
            die "Traversals must have the same elements"
        fi
    done
}

indexOf() {
    local needle=$1
    local haystack=( "${@:2}" )
    local i

    for (( i=0; i < ${#haystack[@]}; i++ )); do
        if [[ $needle == "${haystack[i]}" ]]; then
            echo "$i"
            return
        fi
    done

    echo "-1"   # not found
}

die() { echo "$*" >&2; exit 1; }

buildTree "$@"
```
