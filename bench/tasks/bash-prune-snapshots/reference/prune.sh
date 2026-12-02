#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

die() { echo "prune.sh: $1" >&2; exit 2; }

dry=0 only_dirs=0
dirs=()
declare -A limit=([daily]=0 [weekly]=0 [monthly]=0)
while (($#)); do
  if ((only_dirs)); then dirs+=("$1"); shift; continue; fi
  case $1 in
    --) only_dirs=1 ;;
    --dry-run) dry=1 ;;
    --daily | --weekly | --monthly)
      (($# >= 2)) || die "$1 needs a value"
      [[ $2 =~ ^[0-9]+$ ]] || die "invalid number: $2"
      limit[${1#--}]=$((10#$2))
      shift ;;
    -*) die "unknown option: $1" ;;
    *) dirs+=("$1") ;;
  esac
  shift
done
((${#dirs[@]} == 1)) || die "exactly one DIR is required"
dir=${dirs[0]}
[[ -n $dir && -d $dir ]] || die "not a directory: $dir"
((limit[daily] + limit[weekly] + limit[monthly] > 0)) || die "refusing to delete everything"
[[ $dir == /* ]] || dir=./$dir

shopt -s nullglob dotglob
files=()
for path in "$dir"/*; do
  file=${path##*/}
  [[ -f $path && ! -L $path && $file =~ ^.+_([0-9]{4}-[0-9]{2}-[0-9]{2})\.tar\.gz$ ]] || continue
  date -d "${BASH_REMATCH[1]}" >/dev/null 2>&1 && files+=("$file")
done

declare -A keep=() seen=() used=()
for ((i = ${#files[@]} - 1; i >= 0; i--)); do # byte order, so each group is walked from its newest snapshot
  file=${files[i]}
  stem=${file%.tar.gz} day=${file: -17:10}
  name=${stem%_*}
  for rule in daily weekly monthly; do
    case $rule in
      daily) period=$day ;;
      weekly) period=$(date -d "$day" +%G-%V) ;;
      monthly) period=${day%-*} ;;
    esac
    key="$rule/$period/$name" count="$rule/$name"
    [[ -z ${seen["$key"]-} ]] || continue
    seen["$key"]=1
    n=${used["$count"]-0}
    ((n < limit[$rule])) || continue
    used["$count"]=$((n + 1))
    keep["$file"]=1
  done
done

kept=0 deleted=0
for file in "${files[@]}"; do
  if [[ -n ${keep["$file"]-} ]]; then
    printf 'keep %s\n' "$file"
    kept=$((kept + 1))
  else
    ((dry)) || rm -f -- "$dir/$file"
    printf 'delete %s\n' "$file"
    deleted=$((deleted + 1))
  fi
done
echo "kept $kept, deleted $deleted"
