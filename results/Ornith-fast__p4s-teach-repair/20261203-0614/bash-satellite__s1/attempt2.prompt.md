The tests failed:
```
1..9
not ok 1 test_empty_tree
# (in test file ./satellite.bats, line 17)
#   `[[ "${output//[[:space:]]/}" == "${expectedJson//[[:space:]]/}" ]]' failed
not ok 2 test_tree_with_one_item
# (in test file ./satellite.bats, line 33)
#   `[[ "${output//[[:space:]]/}" == "${expectedJson//[[:space:]]/}" ]]' failed
not ok 3 test_tree_with_many_items
# (from function `assert_success' in file ./bats-extra.bash, line 414,
#  in test file ./satellite.bats, line 39)
#   `assert_success' failed
#
# -- command failed --
# status : 1
# output : preorder and inorder must contain the same items
# --
#
not ok 4 test_reject_traversals_of_different_length
# (from function `assert_output' in file ./bats-extra.bash, line 399,
#  in test file ./satellite.bats, line 73)
#   `assert_output "traversals must have the same length"' failed
#
# -- output differs --
# expected : traversals must have the same length
# actual   : preorder and inorder must contain the same items
# --
#
not ok 5 test_reject_inconsistent_traversals_of_same_length
# (from function `assert_output' in file ./bats-extra.bash, line 399,
#  in test file ./satellite.bats, line 81)
#   `assert_output "traversals must have the same elements"' failed
#
# -- output differs --
# expected : traversals must have the same elements
# actual   : preorder and inorder must contain the same items
# --
#
not ok 6 test_reject_traversals_with_repeated_items
# (from function `assert_output' in file ./bats-extra.bash, line 399,
#  in test file ./satellite.bats, line 89)
#   `assert_output "traversals must contain unique items"' failed
#
# -- output differs --
# expected : traversals must contain unique items
# actual   : preorder and inorder must contain the same items
# --
#
not ok 7 test_a_degenerate_binary_tree
# (from function `assert_success' in file ./bats-extra.bash, line 414,
#  in test file ./satellite.bats, line 95)
#   `assert_success' failed
#
# -- command failed --
# status : 1
# output : preorder and inorder must contain the same items
# --
#
not ok 8 test_another_degenerate_binary_tree
# (in test file ./satellite.bats, line 145)
#   `[[ "${output//[[:space:]]/}" == "${expectedJson//[[:space:]]/}" ]]' failed
not ok 9 test_tree_with_many_more_items
# (from function `assert_success' in file ./bats-extra.bash, line 414,
#  in test file ./satellite.bats, line 151)
#   `assert_success' failed
#
# -- command failed --
# status : 1
# output : preorder and inorder must contain the same items
# --
#

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.