#!/usr/bin/env bats

bats_require_minimum_version 1.5.0

setup() {
  SCRIPT="$BATS_TEST_DIRNAME/log-report.sh"
  cd "$BATS_TEST_TMPDIR"
}

rep() { run --separate-stderr bash "$SCRIPT" "$@"; }
show() { echo "status $status"; echo "out: $output"; echo "err: $stderr"; return 1; }
out() { [ "$status" -eq 0 ] && [ "$output" = "$(printf '%s\n' "$@")" ] || show; }
usage() { [ "$status" -eq 2 ] && [ -z "$output" ] && [ -n "$stderr" ] || show; }

line() { printf '2026-03-01T10:00:00 %s %s %s %s\n' "$@"; }

@test "counts and bytes per path, largest count first" {
  { line GET /a 200 10; line GET /b 200 5; line POST /a 201 7; line GET /c 404 -; line GET /b 200 1; line GET /a 500 0; } > log
  rep log
  out "3 17 /a" "2 6 /b" "1 0 /c"
  [ -z "$stderr" ] || show
}

@test "ties are sorted by path in byte order" {
  { line GET /b 200 1; line GET /B 200 1; line GET /a 200 1; line GET /a 200 1; } > log
  rep log
  out "2 2 /a" "1 1 /B" "1 1 /b"
}

@test "the query string is not part of the path" {
  { line GET '/s?q=1' 200 1; line GET '/s?q=2?x' 200 2; line GET /s 200 3; line GET '/?' 200 0; } > log
  rep log
  out "3 6 /s" "1 0 /"
}

@test "only the first N lines" {
  for p in a b c d e f g h i j k l; do line GET /$p 200 1; done > log
  line GET /z 200 1 >> log; line GET /z 200 1 >> log
  rep log
  [ "${#lines[@]}" -eq 10 ] && [ "${lines[0]}" = "2 2 /z" ] && [ "${lines[9]}" = "1 1 /i" ] || show
  rep -n 2 log
  out "2 2 /z" "1 1 /a"
  rep -n 010 log
  [ "${#lines[@]}" -eq 10 ] || show
}

@test "bad lines are skipped and counted" {
  { line GET /a 200 1; echo; echo "garbage"; line GET /a 20 1; line GET /a 200 1k; echo "a b c 200 1 extra"; line GET /b 999 -; } > log
  rep log
  out "1 1 /a" "1 0 /b"
  [ "$stderr" = "skipped 5 bad lines" ] || show
  printf 'x\n' > one
  rep one
  [ "$status" -eq 0 ] && [ -z "$output" ] && [ "$stderr" = "skipped 1 bad line" ] || show
}

@test "several spaces between fields" {
  printf '2026-03-01T10:00:00   GET  /a   200 3\n' > log
  rep log
  out "1 3 /a"
}

@test "status classes" {
  { line GET /a 200 1; line GET /a 204 1; line GET /b 404 1; line GET /c 301 1; line GET /d 500 1; } > log
  rep -s log
  out "2xx 2" "3xx 1" "4xx 1" "5xx 1"
}

@test "several files and standard input" {
  line GET /a 200 1 > one
  line GET /b 200 2 > two
  rep one two
  out "1 1 /a" "1 2 /b"
  run --separate-stderr bash -c "line() { printf '2026 %s %s %s %s\n' \"\$@\"; }; line GET /c 200 4 | bash '$SCRIPT' one - two"
  out "1 1 /a" "1 2 /b" "1 4 /c"
  run --separate-stderr bash -c "printf '2026 GET /s 200 1\n' | bash '$SCRIPT'"
  out "1 1 /s"
}

@test "strange paths are printed as they are" {
  { line GET '/*' 200 1; line GET '%s%d' 200 1; line GET '\n' 200 1; line GET '-n' 200 1; } > log
  touch a b c
  rep log
  out "1 1 %s%d" "1 1 -n" "1 1 /*" '1 1 \n'
  rep -- log
  out "1 1 %s%d" "1 1 -n" "1 1 /*" '1 1 \n'
}

@test "files whose names start with a dash" {
  line GET /x 200 1 > ./-n
  rep -- -n
  out "1 1 /x"
}

@test "usage errors" {
  line GET /a 200 1 > log
  rep -x log; usage
  rep -n log; usage
  rep -n 0 log; usage
  rep -n abc log; usage
  rep -n -3 log; usage
  rep -n; usage
}

@test "unreadable files" {
  line GET /a 200 1 > log
  rep log missing
  [ "$status" -eq 1 ] && [ -z "$output" ] && [ "$stderr" = "log-report.sh: cannot read missing" ] || show
  mkdir dir
  rep dir
  [ "$status" -eq 1 ] && [ -z "$output" ] && [ "$stderr" = "log-report.sh: cannot read dir" ] || show
}
