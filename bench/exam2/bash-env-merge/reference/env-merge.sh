#!/usr/bin/env bash
export LC_ALL=C

die() { printf 'env-merge.sh: %s\n' "$1" >&2; exit 2; }

export_mode=0 only_files=0
files=() required=()
while (($#)); do
  if ((only_files)); then files+=("$1"); shift; continue; fi
  case $1 in
    --) only_files=1 ;;
    --export) export_mode=1 ;;
    --require)
      (($# >= 2)) || die "--require needs a name"
      required+=("$2")
      shift ;;
    -*) die "unknown option: $1" ;;
    *) files+=("$1") ;;
  esac
  shift
done
((${#files[@]})) || die "no file given"
for file in "${files[@]}"; do
  [[ -f $file && -r $file ]] || die "cannot read: $file"
done

declare -A value=()
errors=()
for file in "${files[@]}"; do
  number=0
  while IFS= read -r line || [[ -n $line ]]; do
    number=$((number + 1))
    [[ $line =~ ^[[:blank:]]*(#.*)?$ ]] && continue
    if [[ $line =~ ^(export )?([A-Za-z_][A-Za-z0-9_]*)=(.*)$ ]]; then
      name=${BASH_REMATCH[2]} text=${BASH_REMATCH[3]}
      if ((${#text} >= 2)) && [[ ${text:0:1} == [\'\"] && ${text:0:1} == "${text: -1}" ]]; then
        text=${text:1:${#text}-2}
      fi
      value[$name]=$text
    else
      errors+=("$file:$number: invalid line")
    fi
  done < "$file"
done
if ((${#errors[@]} == 0)); then
  for name in "${required[@]}"; do
    # a loop, because the name may be any text and Bash rejects an empty key
    found=0
    for known in "${!value[@]}"; do [[ $known == "$name" && -n ${value[$known]} ]] && found=1; done
    ((found)) || errors+=("missing: $name")
  done
fi
if ((${#errors[@]})); then
  printf '%s\n' "${errors[@]}" >&2
  exit 1
fi

((${#value[@]})) || exit 0
mapfile -t names < <(printf '%s\n' "${!value[@]}" | sort)
quote="'" escaped="'\\''"
for name in "${names[@]}"; do
  if ((export_mode)); then
    printf "export %s='%s'\n" "$name" "${value[$name]//"$quote"/"$escaped"}"
  else
    printf '%s=%s\n' "$name" "${value[$name]}"
  fi
done
