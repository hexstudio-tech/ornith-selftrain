#!/usr/bin/env bats

bats_require_minimum_version 1.5.0

setup() {
  SCRIPT="$BATS_TEST_DIRNAME/env-merge.sh"
  cd "$BATS_TEST_TMPDIR"
}

merge() { run --separate-stderr bash "$SCRIPT" "$@"; }
show() { echo "status $status"; echo "out: $output"; echo "err: $stderr"; return 1; }
out() { [ "$status" -eq 0 ] && [ "$output" = "$(printf '%s\n' "$@")" ] || show; }
err() { [ "$status" -eq 1 ] && [ -z "$output" ] && [ "$stderr" = "$(printf '%s\n' "$@")" ] || show; }
usage() { [ "$status" -eq 2 ] && [ -z "$output" ] && [ -n "$stderr" ] || show; }

@test "one file, sorted by name in byte order" {
  printf 'b=2\nA=1\n_x=3\nB=4\na1=5\n' > f
  merge f
  out A=1 B=4 _x=3 a1=5 b=2
}

@test "the last value wins" {
  printf 'A=1\nB=1\nA=2\n' > one
  printf 'B=3\nC=\n' > two
  merge one two
  out A=2 B=3 C=
  merge two one
  out A=2 B=1 C=
}

@test "comments, blank lines, export and a last line without newline" {
  printf '# c\n\n \t \n\t # c\nexport A=1\nB=2' > f
  merge f
  out A=1 B=2
}

@test "quotes are removed only in pairs" {
  printf '%s\n' "A='x y'" 'B="x y"' "C='x\"" "D='" "E=''" 'F="a"b"' 'G=a"b"' "H=\"'q'\"" > f
  merge f
  out "A=x y" "B=x y" "C='x\"" "D='" E= 'F=a"b' 'G=a"b"' "H='q'"
}

@test "values are never interpreted" {
  printf '%s\n' 'A=$(touch pwned)' 'B=`touch pwned`' 'C=$HOME' 'D=a\nb\\' 'E= x # y ' 'F=a=b=c' 'G=*' 'H=%s -n' > f
  merge f
  out 'A=$(touch pwned)' 'B=`touch pwned`' 'C=$HOME' 'D=a\nb\\' 'E= x # y ' 'F=a=b=c' 'G=*' 'H=%s -n'
  [ ! -e pwned ]
}

@test "names used by the shell are safe" {
  printf 'PATH=/nowhere\nIFS=x\nBASH_ENV=f\nHOME=\nLC_ALL=xx\n' > f
  merge f
  out BASH_ENV=f HOME= IFS=x LC_ALL=xx PATH=/nowhere
}

@test "--export can be read back by a shell" {
  printf '%s\n' "A=it's \$(x) \"y\"" "B=''''" "C=a\\" > f
  merge f --export
  out "export A='it'\\''s \$(x) \"y\"'" "export B=''\\'''\\'''" "export C='a\\'"
  eval "$output"
  [ "$A" = "it's \$(x) \"y\"" ] && [ "$B" = "''" ] && [ "$C" = 'a\' ]
}

@test "every invalid line is reported, and only them" {
  printf 'A=1\n B=2\nC =3\n1D=4\nE\n' > one
  printf 'export  F=1\nG=ok\nh-i=1\nexport J\n=x' > two
  merge --require NOPE one two
  err "one:2: invalid line" "one:3: invalid line" "one:4: invalid line" "one:5: invalid line" \
    "two:1: invalid line" "two:3: invalid line" "two:4: invalid line" "two:5: invalid line"
}

@test "required names" {
  printf "A=1\nB=\nC=''\n" > f
  merge --require A f
  out A=1 B= C=
  merge --require Z --require A f --require C --require B
  err "missing: Z" "missing: C" "missing: B"
}

@test "file names with spaces and leading dashes" {
  printf 'A=1\n' > '-a b'
  printf 'bad\n' > 'a * b'
  merge -- '-a b'
  out A=1
  merge 'a * b'
  err 'a * b:1: invalid line'
}

@test "no names, no output" {
  printf '# only a comment\n' > f
  : > empty
  merge f empty
  [ "$status" -eq 0 ] && [ -z "$output" ] && [ -z "$stderr" ] || show
}

@test "wrong usage" {
  printf 'A=1\n' > f
  merge; usage
  merge --export; usage
  merge --nope f; usage
  merge f --require; usage
  merge f missing-file; usage
  merge f .; usage
}
