#!/usr/bin/env bats

bats_require_minimum_version 1.5.0

setup() {
  SCRIPT="$BATS_TEST_DIRNAME/todo.sh"
  cd "$BATS_TEST_TMPDIR"
  unset TODO_FILE
}

todo() { run --separate-stderr bash "$SCRIPT" "$@"; }
show() { echo "status $status"; echo "out: $output"; echo "err: $stderr"; return 1; }
out() { [ "$status" -eq 0 ] && [ "$output" = "$(printf '%s\n' "$@")" ] && [ -z "$stderr" ] || show; }
quiet() { [ "$status" -eq 0 ] && [ -z "$output" ] && [ -z "$stderr" ] || show; }
err() { [ "$status" -eq 1 ] && [ -z "$output" ] && [ "$stderr" = "$1" ] || show; }
usage() { [ "$status" -eq 2 ] && [ -z "$output" ] && [ -n "$stderr" ] || show; }

@test "add and list" {
  todo add buy milk; out "added 1"
  todo add call   Bob; out "added 2"
  todo list; out "1. [ ] buy milk" "2. [ ] call Bob"
  [ "$(cat todo.txt)" = "$(printf '1\topen\tbuy milk\n2\topen\tcall Bob')" ] || show
}

@test "an empty list prints nothing" {
  todo list; quiet
  todo list --all; quiet
  [ ! -e todo.txt ] || show
}

@test "the text is cleaned and kept exactly" {
  todo add "  tabs	and" $'new\nline  '; out "added 1"
  todo add '100%' 'a\nb' '*' -n -e; out "added 2"
  todo add -- x; out "added 3"
  todo list; out "1. [ ] tabs and new line" '2. [ ] 100% a\nb * -n -e' "3. [ ] -- x"
}

@test "empty texts" {
  todo add; err "todo: empty text"
  todo add "   " "	"; err "todo: empty text"
  [ ! -e todo.txt ] || show
}

@test "done, list --all and clear" {
  for t in a b c d; do todo add $t; done
  todo done 2 4; quiet
  todo done 2; quiet
  todo list; out "1. [ ] a" "3. [ ] c"
  todo list --all; out "1. [ ] a" "2. [x] b" "3. [ ] c" "4. [x] d"
  todo clear; out "removed 2"
  todo clear; out "removed 0"
  todo list --all; out "1. [ ] a" "3. [ ] c"
}

@test "remove, and new ids after the largest one" {
  for t in a b c; do todo add $t; done
  todo rm 3 1; quiet
  todo list; out "2. [ ] b"
  todo add d; out "added 3"
  todo rm 2 3; quiet
  todo add e; out "added 1"
}

@test "ids are checked before anything changes" {
  for t in a b; do todo add $t; done
  cp todo.txt before
  todo done 1 7; err "todo: no task 7"
  todo rm 2 x 9; err "todo: bad id x"
  todo rm 01; err "todo: bad id 01"
  todo done 0; err "todo: bad id 0"
  todo done -1; err "todo: bad id -1"
  todo rm 1 1; quiet
  todo list; out "2. [ ] b"
  todo rm 2 2 5; err "todo: no task 5"
  cmp -s todo.txt <(printf '2\topen\tb\n') || show
}

@test "the file can be chosen" {
  export TODO_FILE="$BATS_TEST_TMPDIR/sub dir/my list"
  mkdir "sub dir"
  todo add x; out "added 1"
  [ -f "sub dir/my list" ] && [ ! -e todo.txt ] || show
  TODO_FILE= todo add y; out "added 1"
  [ -f todo.txt ] || show
}

@test "usage errors" {
  todo; usage
  todo nope; usage
  todo list --done; usage
  todo list --all extra; usage
  todo clear now; usage
  todo done; usage
  todo rm; usage
}
