The tests failed:
```
1..12
not ok 1 test_encode_encode_with_two_rails
# (from function `assert_success' in file ./bats-extra.bash, line 414,
#  in test file ./rail_fence_cipher.bats, line 11)
#   `assert_success' failed
#
# -- command failed --
# status : 1
# output : usage: rail_fence_cipher.sh <encode|decode> <rails> <message>
# --
#
not ok 2 test_encode_encode_with_three_rails
# (from function `assert_success' in file ./bats-extra.bash, line 414,
#  in test file ./rail_fence_cipher.bats, line 18)
#   `assert_success' failed
#
# -- command failed --
# status : 1
# output : usage: rail_fence_cipher.sh <encode|decode> <rails> <message>
# --
#
not ok 3 test_encode_encode_with_ending_in_the_middle
# (from function `assert_success' in file ./bats-extra.bash, line 414,
#  in test file ./rail_fence_cipher.bats, line 25)
#   `assert_success' failed
#
# -- command failed --
# status : 1
# output : usage: rail_fence_cipher.sh <encode|decode> <rails> <message>
# --
#
not ok 4 test_decode_decode_with_three_rails
# (from function `assert_success' in file ./bats-extra.bash, line 414,
#  in test file ./rail_fence_cipher.bats, line 32)
#   `assert_success' failed
#
# -- command failed --
# status : 1
# output : usage: rail_fence_cipher.sh <encode|decode> <rails> <message>
# --
#
not ok 5 test_decode_decode_with_five_rails
# (from function `assert_success' in file ./bats-extra.bash, line 414,
#  in test file ./rail_fence_cipher.bats, line 39)
#   `assert_success' failed
#
# -- command failed --
# status : 1
# output : usage: rail_fence_cipher.sh <encode|decode> <rails> <message>
# --
#
not ok 6 test_decode_decode_with_six_rails
# (from function `assert_success' in file ./bats-extra.bash, line 414,
#  in test file ./rail_fence_cipher.bats, line 46)
#   `assert_success' failed
#
# -- command failed --
# status : 1
# output : usage: rail_fence_cipher.sh <encode|decode> <rails> <message>
# --
#
not ok 7 test_encode_with_more_rails_than_text
# (from function `assert_success' in file ./bats-extra.bash, line 414,
#  in test file ./rail_fence_cipher.bats, line 55)
#   `assert_success' failed
#
# -- command failed --
# status : 1
# output : usage: rail_fence_cipher.sh <encode|decode> <rails> <message>
# --
#
not ok 8 test_decode_with_more_rails_than_text
# (from function `assert_success' in file ./bats-extra.bash, line 414,
#  in test file ./rail_fence_cipher.bats, line 62)
#   `assert_success' failed
#
# -- command failed --
# status : 1
# output : usage: rail_fence_cipher.sh <encode|decode> <rails> <message>
# --
#
not ok 9 test_decode_the_encoded_text_yields_the_original
# (from function `assert_success' in file ./bats-extra.bash, line 414,
#  in test file ./rail_fence_cipher.bats, line 71)
#   `assert_success' failed
#
# -- command failed --
# status : 1
# output : usage: rail_fence_cipher.sh <encode|decode> <rails> <message>
# --
#
ok 10 test_no_options
ok 11 test_zero_rails
ok 12 test_negative_rails

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.