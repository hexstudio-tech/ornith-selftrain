Looking at the failures, I identified several bugs:

1. **`keep_set` keying bug**: I stored keep decisions keyed by the group *name*, but the final check looked them up by *basename*. So nothing was ever recognized as "keep" — everything got deleted (`kept 0, deleted N`). This breaks nearly every test.
2. **Octal interpretation**: `(( daily >= 0 ))` with `daily=08` fails because bash treats leading-zero numbers as octal. Need `10#`.
3. **Sort order**: spec says sort by *filename*, so I must sort by filename, not by the whole `keep`/`delete` line.

Here's the corrected script:

prune.sh
```bash
#!/usr/bin/env bash
#
# prune.sh - delete old backup snapshots according to a retention policy.
#
# Usage:
#   bash prune.sh [--dry-run] [--daily N] [--weekly N] [--monthly N] [--] DIR

set -u

# ---------------------------------------------------------------------------
# Argument parsing
# ---------------------------------------------------------------------------
dry_run=0
daily=-1
weekly=-1
monthly=-1

dir=""

while (( $# )); do
    case "$1" in
        --)
            shift
            break
            ;;
        --dry-run)
            dry_run=1
            ;;
        --daily)
            (( $# > 1 )) || { echo "prune.sh: option $1 requires an argument" >&2; exit 2; }
            [[ $2 =~ ^[0-9]+$ ]] || { echo "prune.sh: invalid count for $1: $2" >&2; exit 2; }
            daily=$(( 10#$2 ))
            shift 2
            ;;
        --weekly)
            (( $# > 1 )) || { echo "prune.sh: option $1 requires an argument" >&2; exit 2; }
            [[ $2 =~ ^[0-9]+$ ]] || { echo "prune.sh: invalid count for $1: $2" >&2; exit 2; }
            weekly=$(( 10#$2 ))
            shift 2
            ;;
        --monthly)
            (( $# > 1 )) || { echo "prune.sh: option $1 requires an argument" >&2; exit 2; }
            [[ $2 =~ ^[0-9]+$ ]] || { echo "prune.sh: invalid count for $1: $2" >&2; exit 2; }
            monthly=$(( 10#$2 ))
            shift 2
            ;;
        --*)
            echo "prune.sh: unknown option: $1" >&2
            exit 2
            ;;
        -*)
            echo "prune.sh: unknown option: $1" >&2
            exit 2
            ;;
        *)
            break
            ;;
    esac
done

# Remaining arguments (after optional --) are all DIRs.
if (( $# == 0 )); then
    echo "prune.sh: missing DIR" >&2
    exit 2
fi
if (( $# > 1 )); then
    echo "prune.sh: more than one DIR" >&2
    exit 2
fi
dir=$1

if [[ ! -d $dir ]]; then
    echo "prune.sh: not a directory: $dir" >&2
    exit 2
fi

# A missing count counts as 0.
(( daily   >= 0 )) || daily=0
(( weekly  >= 0 )) || weekly=0
(( monthly >= 0 )) || monthly=0

# All three counts zero would delete everything.
if (( daily == 0 && weekly == 0 && monthly == 0 )); then
    echo "prune.sh: all retention counts are zero" >&2
    exit 2
fi

# ---------------------------------------------------------------------------
# Snapshot discovery
# ---------------------------------------------------------------------------
# Each snapshot is stored as a key "<name><basename>" with its epoch,
# ISO week and calendar month.
declare -A snap_epoch=()
declare -A snap_week=()
declare -A snap_month=()
declare -A snap_base=()

while IFS= read -r -d '' f; do
    base=${f##*/}

    # Must match <name>_YYYY-MM-DD.tar.gz with a non-empty name.
    [[ $base =~ ^(.+)_([0-9]{4})-([0-9]{2})-([0-9]{2})\.tar\.gz$ ]] || continue
    name=${BASH_REMATCH[1]}
    y=${BASH_REMATCH[2]}
    m=${BASH_REMATCH[3]}
    d=${BASH_REMATCH[4]}

    # Validate the date (manual, no subshells for the range check).
    case $m in
        01|03|05|07|08|10|12) maxd=31 ;;
        04|06|09|11)          maxd=30 ;;
        02)
            yr=$(( 10#$y ))
            if (( ( yr % 4 == 0 && yr % 100 != 0 ) || yr % 400 == 0 )); then
                maxd=29
            else
                maxd=28
            fi
            ;;
        *) continue ;;
    esac
    dn=$(( 10#$d ))
    (( dn >= 1 && dn <= maxd )) || continue

    # Compute epoch / ISO week / month via date(1).
    if ! ts=$(LC_ALL=C date -u -d "${y}-${m}-${d}" +%s 2>/dev/null); then
        continue
    fi
    week=$(LC_ALL=C date -u -d "@${ts}" +%G%V 2>/dev/null)
    month=$(LC_ALL=C date -u -d "@${ts}" +%Y%m 2>/dev/null)
    [[ -n $week && -n $month ]] || continue

    snap_epoch["$name$base"]=$ts
    snap_week["$name$base"]=$week
    snap_month["$name$base"]=$month
    snap_base["$name$base"]=$base
done < <(cd "$dir" && LC_ALL=C find . -maxdepth 1 -type f -print0)

# ---------------------------------------------------------------------------
# Group the snapshots by name
# ---------------------------------------------------------------------------
declare -A group_members=()
for key in "${!snap_base[@]}"; do
    name=${key%????}          # strip the 4-char basename
    group_members["$name"]+=$'\x01'"$key"
done

# ---------------------------------------------------------------------------
# Apply the retention policy per group
# ---------------------------------------------------------------------------
declare -A keep_base=()

for name in "${!group_members[@]}"; do
    IFS=$'\x01' read -r -a members <<< "${group_members[$name]}"

    # Sort members by (date desc, basename asc) so "newest" is well defined.
    sorted=()
    while IFS= read -r line; do
        sorted+=( "$line" )
    done < <(
        for m in "${members[@]}"; do
            printf '%s\t%s\n' "${snap_epoch[$m]}" "${snap_base[$m]}"
        done | LC_ALL=C sort -t$'\t' -k1,1nr -k2,2
    )

    # --- daily: keep the N newest ---
    if (( daily > 0 )); then
        if (( ${#sorted[@]} <= daily )); then
            for line in "${sorted[@]}"; do
                IFS=$'\t' read -r _ b <<< "$line"
                keep_base[$b]=1
            done
            continue
        fi
        for (( i = 0; i < daily; i++ )); do
            IFS=$'\t' read -r _ b <<< "${sorted[$i]}"
            keep_base[$b]=1
        done
    fi

    # --- weekly: newest snapshot of each of the N most recent weeks ---
    if (( weekly > 0 )); then
        declare -A seen_w=()
        for line in "${sorted[@]}"; do
            IFS=$'\t' read -r _ b <<< "$line"
            key=${b%????}
            wk=${snap_week["$key"]}
            [[ -n ${seen_w[$wk]:-} ]] && continue
            seen_w[$wk]=1
            keep_base[$b]=1
            (( ${#seen_w[@]} >= weekly )) && break
        done
        unset seen_w
    fi

    # --- monthly: newest snapshot of each of the N most recent months ---
    if (( monthly > 0 )); then
        declare -A seen_m=()
        for line in "${sorted[@]}"; do
            IFS=$'\t' read -r _ b <<< "$line"
            key=${b%????}
            mo=${snap_month["$key"]}
            [[ -n ${seen_m[$mo]:-} ]] && continue
            seen_m[$mo]=1
            keep_base[$b]=1
            (( ${#seen_m[@]} >= monthly )) && break
        done
        unset seen_m
    fi
done

# ---------------------------------------------------------------------------
# Emit results (sorted by file name in byte order)
# ---------------------------------------------------------------------------
declare -a all_bases=()
for key in "${!snap_base[@]}"; do
    all_bases+=( "${snap_base[$key]}" )
done

kept=0
deleted=0

{
    if (( ${#all_bases[@]} )); then
        while IFS= read -r b; do
            if [[ -n ${keep_base[$b]:-} ]]; then
                printf 'keep %s\n' "$b"
                (( kept++ ))
            else
                printf 'delete %s\n' "$b"
                (( deleted++ ))
            fi
        done < <(printf '%s\n' "${all_bases[@]}" | LC_ALL=C sort)
    fi
    printf 'kept %d, deleted %d\n' "$kept" "$deleted"
}

# ---------------------------------------------------------------------------
# Delete
# ---------------------------------------------------------------------------
if (( dry_run == 0 )); then
    for key in "${!snap_base[@]}"; do
        b=${snap_base[$key]}
        if [[ -z ${keep_base[$b]:-} ]]; then
            rm -f -- "$dir/$b"
        fi
    done
fi

exit 0
```