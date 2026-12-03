The error `unexpected EOF while looking for matching ')'` at line 187 points to unbalanced parentheses. Looking at my arithmetic ternary lines:

```bash
wlimit=$(( weekly < ${#wdesc[@]} ? weekly : ${#wdesc[@] })
```

`$((` opens **two** parens but there's only **one** closing `)` at the end. Bash reads until it finds the matching `)`, hits EOF, and reports the error (which coincidentally gives exit status 2, so the "invalid usage" test still passed). Let me fix both affected lines.

```bash
#!/usr/bin/env bash

# prune.sh - delete old backup snapshots per a retention policy

set -u

err() {
    printf '%s\n' "$1" >&2
}

daily=0
weekly=0
monthly=0
dry_run=0
dirs=()

# ---- parse arguments ----
while [[ $# -gt 0 ]]; do
    arg="$1"
    if [[ "$arg" == "--" ]]; then
        shift
        while [[ $# -gt 0 ]]; do
            dirs+=("$1")
            shift
        done
        break
    fi
    case "$arg" in
        --dry-run)
            dry_run=1
            shift
            ;;
        --daily)
            if [[ $# -lt 2 ]]; then
                err "prune.sh: option --daily requires an argument"
                exit 2
            fi
            daily="$2"
            shift 2
            ;;
        --weekly)
            if [[ $# -lt 2 ]]; then
                err "prune.sh: option --weekly requires an argument"
                exit 2
            fi
            weekly="$2"
            shift 2
            ;;
        --monthly)
            if [[ $# -lt 2 ]]; then
                err "prune.sh: option --monthly requires an argument"
                exit 2
            fi
            monthly="$2"
            shift 2
            ;;
        -*)
            err "prune.sh: unknown option: $arg"
            exit 2
            ;;
        *)
            dirs+=("$arg")
            shift
            ;;
    esac
done

# ---- validate counts ----
for n in "$daily" "$weekly" "$monthly"; do
    if [[ ! "$n" =~ ^[0-9]+$ ]]; then
        err "prune.sh: count must be made only of digits: '$n'"
        exit 2
    fi
done

# force base-10 (leading zeros allowed, e.g. 08 == 8)
daily=$((10#$daily))
weekly=$((10#$weekly))
monthly=$((10#$monthly))

if (( daily == 0 && weekly == 0 && monthly == 0 )); then
    err "prune.sh: at least one of --daily, --weekly, --monthly must be non-zero"
    exit 2
fi

# ---- validate DIR ----
if (( ${#dirs[@]} == 0 )); then
    err "prune.sh: no directory given"
    exit 2
fi
if (( ${#dirs[@]} > 1 )); then
    err "prune.sh: more than one directory given"
    exit 2
fi
dir="${dirs[0]}"
if [[ ! -d "$dir" ]]; then
    err "prune.sh: not a directory: $dir"
    exit 2
fi

# ---- collect snapshots ----
names=()
dates=()
weeks=()
months=()
bases=()

while IFS= read -r -d '' file; do
    base="${file##*/}"
    if [[ "$base" =~ ^(.*)(_([0-9]{4})-([0-9]{2})-([0-9]{2})\.tar\.gz)$ ]]; then
        name="${BASH_REMATCH[1]}"
        year="${BASH_REMATCH[3]}"
        month="${BASH_REMATCH[4]}"
        day="${BASH_REMATCH[5]}"
        [[ -z "$name" ]] && continue
        # validate that the date exists in the calendar
        norm=$(date -d "$year-$month-$day" +%Y-%m-%d 2>/dev/null) || continue
        [[ "$norm" == "$year-$month-$day" ]] || continue
        wk=$(date -d "$year-$month-$day" +%G-W%V 2>/dev/null)
        names+=("$name")
        dates+=("$year-$month-$day")
        weeks+=("$wk")
        months+=("$year-$month")
        bases+=("$base")
    fi
done < <(find "$dir" -maxdepth 1 -type f -print0)

# ---- group indices by name ----
declare -A group_indices
for i in "${!bases[@]}"; do
    name="${names[$i]}"
    if [[ -n "${group_indices[$name]+x}" ]]; then
        group_indices["$name"]+=" $i"
    else
        group_indices["$name"]="$i"
    fi
done

declare -A keep

for name in "${!group_indices[@]}"; do
    # split the space-separated index list
    read -r -a idxs <<<"${group_indices[$name]}"

    # sort indices by date descending (newest first)
    mapfile -t sorted_lines < <(
        for i in "${idxs[@]}"; do
            printf '%s\t%s\n' "${dates[$i]}" "$i"
        done | LC_ALL=C sort -r
    )
    sorted_idx=()
    for line in "${sorted_lines[@]}"; do
        sorted_idx+=("${line##*$'\t'}")
    done

    # daily: keep the N newest
    for ((k=0; k<daily && k<${#sorted_idx[@]}; k++)); do
        keep["${sorted_idx[$k]}"]=1
    done

    # weekly: N most recent distinct weeks, keep newest of each
    if (( weekly > 0 )); then
        mapfile -t wdesc < <(
            for i in "${idxs[@]}"; do
                printf '%s\n' "${weeks[$i]}"
            done | LC_ALL=C sort -u -r
        )
        if (( ${#wdesc[@]} < weekly )); then
            wlimit=${#wdesc[@]}
        else
            wlimit=weekly
        fi
        for ((w=0; w<wlimit; w++)); do
            tw="${wdesc[$w]}"
            for i in "${sorted_idx[@]}"; do
                if [[ "${weeks[$i]}" == "$tw" ]]; then
                    keep["$i"]=1
                    break
                fi
            done
        done
    fi

    # monthly: N most recent distinct months, keep newest of each
    if (( monthly > 0 )); then
        mapfile -t mdesc < <(
            for i in "${idxs[@]}"; do
                printf '%s\n' "${months[$i]}"
            done | LC_ALL=C sort -u -r
        )
        if (( ${#mdesc[@]} < monthly )); then
            mlimit=${#mdesc[@]}
        else
            mlimit=monthly
        fi
        for ((m=0; m<mlimit; m++)); do
            tm="${mdesc[$m]}"
            for i in "${sorted_idx[@]}"; do
                if [[ "${months[$i]}" == "$tm" ]]; then
                    keep["$i"]=1
                    break
                fi
            done
        done
    fi
done

# ---- build status lookup ----
declare -A status_by_name
kept=0
deleted=0
for i in "${!bases[@]}"; do
    if [[ -n "${keep[$i]+x}" ]]; then
        status_by_name["${bases[$i]}"]="keep"
        kept=$((kept+1))
    else
        status_by_name["${bases[$i]}"]="delete"
        deleted=$((deleted+1))
    fi
done

# ---- output sorted by file name in byte order ----
mapfile -d '' -t sorted_names < <(
    for i in "${!bases[@]}"; do
        printf '%s\0' "${bases[$i]}"
    done | LC_ALL=C sort -z
)

for bn in "${sorted_names[@]}"; do
    printf '%s %s\n' "${status_by_name[$bn]}" "$bn"
done

printf 'kept %d, deleted %d\n' "$kept" "$deleted"

# ---- act ----
if (( dry_run == 0 )); then
    for bn in "${sorted_names[@]}"; do
        if [[ "${status_by_name[$bn]}" == delete ]]; then
            rm -- "${dir}/${bn}"
        fi
    done
fi

exit 0
```