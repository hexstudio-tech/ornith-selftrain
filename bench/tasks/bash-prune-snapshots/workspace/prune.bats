#!/usr/bin/env bats

setup() {
  SCRIPT="$BATS_TEST_DIRNAME/prune.sh"
  cd "$BATS_TEST_TMPDIR"
  mkdir d
}

snap() { local f; for f in "$@"; do : > "d/$f.tar.gz"; done; }
prune() { run --separate-stderr bash "$SCRIPT" "$@"; }
out() { [ "$status" -eq 0 ] && [ "$output" = "$(printf '%s\n' "$@")" ] || { echo "status $status"; echo "$output"; echo "$stderr"; return 1; }; }
refused() { # status 2, message on stderr only, nothing deleted
  [ "$status" -eq 2 ] && [ -z "$output" ] && [ -n "$stderr" ] && [ -e d/db_2026-01-01.tar.gz ] && [ -e d/db_2026-01-02.tar.gz ] ||
    { echo "status $status, stdout: $output, stderr: $stderr"; return 1; }
}

bats_require_minimum_version 1.5.0

@test "daily keeps the newest N and deletes the rest" {
  snap db_2026-01-01 db_2026-01-02 db_2026-01-05
  prune --daily 2 d
  out "delete db_2026-01-01.tar.gz" "keep db_2026-01-02.tar.gz" "keep db_2026-01-05.tar.gz" "kept 2, deleted 1"
  [ ! -e d/db_2026-01-01.tar.gz ]
  [ -e d/db_2026-01-02.tar.gz ]
  [ -e d/db_2026-01-05.tar.gz ]
}

@test "weekly uses ISO weeks, also across the year boundary" {
  # 2025-12-29 .. 2026-01-04 is one ISO week (2026-W01)
  snap db_2025-12-28 db_2025-12-29 db_2026-01-01 db_2026-01-04 db_2026-01-05
  prune --weekly 2 d
  out "delete db_2025-12-28.tar.gz" "delete db_2025-12-29.tar.gz" "delete db_2026-01-01.tar.gz" \
    "keep db_2026-01-04.tar.gz" "keep db_2026-01-05.tar.gz" "kept 2, deleted 3"
}

@test "monthly skips empty months without counting them" {
  snap db_2025-03-10 db_2025-03-20 db_2025-07-01 db_2026-01-31
  prune --monthly 3 d
  out "delete db_2025-03-10.tar.gz" "keep db_2025-03-20.tar.gz" "keep db_2025-07-01.tar.gz" \
    "keep db_2026-01-31.tar.gz" "kept 3, deleted 1"
}

@test "rules are combined as a union" {
  snap db_2026-01-15 db_2026-01-31 db_2026-02-10 db_2026-02-11 db_2026-02-12
  prune --daily 2 --monthly 2 d
  out "delete db_2026-01-15.tar.gz" "keep db_2026-01-31.tar.gz" "delete db_2026-02-10.tar.gz" \
    "keep db_2026-02-11.tar.gz" "keep db_2026-02-12.tar.gz" "kept 3, deleted 2"
}

@test "each name is its own group, even when one is a prefix of another" {
  snap db_2026-01-01 db_2026-01-02 db_eu_2026-01-01 db_eu_2026-01-02
  prune --daily 1 d
  out "delete db_2026-01-01.tar.gz" "keep db_2026-01-02.tar.gz" "delete db_eu_2026-01-01.tar.gz" \
    "keep db_eu_2026-01-02.tar.gz" "kept 2, deleted 2"
}

@test "names with spaces, glob characters, leading dash and dot" {
  snap "my  db_2026-01-01" "my  db_2026-01-02" "*_2026-01-01" "*_2026-01-02" "[a]_2026-01-01" "-rf_2026-01-01" \
    "-rf_2026-01-02" ".hid_2026-01-01" ".hid_2026-01-02"
  prune --daily 1 d
  out "delete *_2026-01-01.tar.gz" "keep *_2026-01-02.tar.gz" "delete -rf_2026-01-01.tar.gz" "keep -rf_2026-01-02.tar.gz" \
    "delete .hid_2026-01-01.tar.gz" "keep .hid_2026-01-02.tar.gz" "keep [a]_2026-01-01.tar.gz" \
    "delete my  db_2026-01-01.tar.gz" "keep my  db_2026-01-02.tar.gz" "kept 5, deleted 4"
  [ "$(ls -A d | wc -l)" -eq 5 ]
}

@test "other files, directories and impossible dates are never touched" {
  snap db_2026-01-01 db_2026-01-02 db_2026-02-30 db_2026-13-01 _2026-01-01 db_2026-1-1 db-2026-01-01
  touch d/notes.txt d/db_2026-01-01.tar.gz.part
  mkdir d/dir_2025-01-01.tar.gz d/sub
  touch d/sub/db_2020-01-01.tar.gz
  prune --daily 1 d
  out "delete db_2026-01-01.tar.gz" "keep db_2026-01-02.tar.gz" "kept 1, deleted 1"
  [ "$(find d -mindepth 1 | wc -l)" -eq 11 ]
}

@test "dry run prints the same and deletes nothing" {
  snap db_2026-01-01 db_2026-01-02
  prune d --daily 1 --dry-run
  out "delete db_2026-01-01.tar.gz" "keep db_2026-01-02.tar.gz" "kept 1, deleted 1"
  [ -e d/db_2026-01-01.tar.gz ]
}

@test "numbers with leading zeros are decimal" {
  snap db_2026-01-0{1..9}
  prune --daily 08 d
  [ "$status" -eq 0 ]
  [ "${lines[0]}" = "delete db_2026-01-01.tar.gz" ]
  [ "${lines[9]}" = "kept 8, deleted 1" ]
}

@test "empty directory" {
  prune --daily 1 d
  out "kept 0, deleted 0"
}

@test "DIR after -- may start with a dash" {
  mv d -- -d
  : > ./-d/db_2026-01-01.tar.gz
  : > ./-d/db_2026-01-02.tar.gz
  prune --daily 1 -- -d
  out "delete db_2026-01-01.tar.gz" "keep db_2026-01-02.tar.gz" "kept 1, deleted 1"
  [ ! -e ./-d/db_2026-01-01.tar.gz ]
}

@test "invalid usage is refused and deletes nothing" {
  snap db_2026-01-01 db_2026-01-02
  prune d; refused
  prune --daily 0 --weekly 00 d; refused
  prune --daily -1 d; refused
  prune --daily 1x d; refused
  prune --daily "" d; refused
  prune d --daily; refused
  prune --daily 1 --yearly 1 d; refused
  prune --daily 1; refused
  prune --daily 1 d d; refused
  prune --daily 1 missing; refused
  prune --daily 1 d/db_2026-01-01.tar.gz; refused
}
