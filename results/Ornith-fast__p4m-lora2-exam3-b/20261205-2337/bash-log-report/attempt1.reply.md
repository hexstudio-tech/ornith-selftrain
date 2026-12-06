Looking at this task, I need to carefully handle:
- Argument parsing (`-n N`, `-s`, `--`, files)
- Line validation (exactly 5 fields, 3-digit status, digits-or-`-` bytes)
- Aggregation by path (stripping query string) and by status class
- Sorting (count desc, then byte-order path asc)
- Error handling with specific exit codes

Let me write the implementation.

log-report.sh
```bash
#!/usr/bin/env bash

set -u

prog=log-report.sh

usage() {
    echo "Usage: $prog [-n N] [-s] [--] [FILE...]" >&2
}

n=10
status_mode=0
files=()

while [[ $# -gt 0 ]]; do
    case "$1" in
        --)
            shift
            break
            ;;
        -n)
            if [[ $# -lt 2 ]]; then
                usage
                exit 2
            fi
            opt="$2"
            if [[ ! "$opt" =~ ^[0-9]+$ ]] || (( 10#$opt < 1 )); then
                usage
                exit 2
            fi
            n="$opt"
            shift 2
            ;;
        -n*)
            opt="${1#-n}"
            if [[ ! "$opt" =~ ^[0-9]+$ ]] || (( 10#$opt < 1 )); then
                usage
                exit 2
            fi
            n="$opt"
            shift
            ;;
        -s)
            status_mode=1
            shift
            ;;
        -)
            files+=("-")
            shift
            ;;
        -*)
            usage
            exit 2
            ;;
        *)
            files+=("$1")
            shift
            ;;
    esac
done

declare -A path_count
declare -A path_bytes
declare -A status_count
skipped=0

accumulate() {
    local line="$1"
    local f1 f2 f3 f4 f5
    if [[ "$line" =~ ^[[:space:]]*([^[:space:]]+)[[:space:]]+([^[:space:]]+)[[:space:]]+([^[:space:]]+)[[:space:]]+([^[:space:]]+)[[:space:]]+([^[:space:]]+)[[:space:]]*$ ]]; then
        f1=${BASH_REMATCH[1]}
        f2=${BASH_REMATCH[2]}
        f3=${BASH_REMATCH[3]}
        f4=${BASH_REMATCH[4]}
        f5=${BASH_REMATCH[5]}
    else
        skipped=$((skipped + 1))
        return
    fi

    if [[ ! "$f4" =~ ^[0-9]{3}$ ]]; then
        skipped=$((skipped + 1))
        return
    fi
    if [[ ! "$f5" =~ ^[0-9]+$ && "$f5" != "-" ]]; then
        skipped=$((skipped + 1))
        return
    fi

    local path="${f3%%?*}"
    local bytes
    if [[ "$f5" == "-" ]]; then
        bytes=0
    else
        bytes=$((10#$f5))
    fi

    path_count["$path"]=$(( ${path_count["$path"]:-0} + 1 ))
    path_bytes["$path"]=$(( ${path_bytes["$path"]:-0} + bytes ))

    local cls="${f4:0:1}"
    status_count["$cls"]=$(( ${status_count["$cls"]:-0} + 1 ))
}

process_stream() {
    local line
    while IFS= read -r line || [[ -n "$line" ]]; do
        accumulate "$line"
    done
}

for file in "${files[@]}"; do
    if [[ "$file" == "-" ]]; then
        process_stream
    else
        if ! exec 3< "$file" 2>/dev/null; then
            echo "$prog: cannot read $file" >&2
            exit 1
        fi
        process_stream < 3
        exec 3<&-
    fi
done

if (( skipped > 0 )); then
    if (( skipped == 1 )); then
        echo "skipped 1 bad line" >&2
    else
        echo "skipped $skipped bad lines" >&2
    fi
fi

if (( status_mode == 1 )); then
    for cls in "${!status_count[@]}"; do
        printf '%sxx %s\n' "$cls" "${status_count[$cls]}"
    done | LC_ALL=C sort
else
    for path in "${!path_count[@]}"; do
        printf '%s %s %s\n' "${path_count[$path]}" "${path_bytes[$path]}" "$path"
    done | LC_ALL=C sort -t' ' -k1,1nr -k3,3 | head -n "$n"
fi

exit 0
```