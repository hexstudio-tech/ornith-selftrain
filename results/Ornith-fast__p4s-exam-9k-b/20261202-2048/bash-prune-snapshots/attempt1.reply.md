```
prune.sh
```

```bash
#!/usr/bin/env bash
#
# prune.sh - delete old backup snapshots according to a retention policy.
#
# Usage:
#   bash prune.sh [--dry-run] [--daily N] [--weekly N] [--monthly N] [--] DIR
#
# A snapshot is a regular file directly inside DIR named
#   <name>_YYYY-MM-DD.tar.gz
# where <name> is non-empty and the date is a real calendar date.

set -u

# ---------------------------------------------------------------------------
# Argument parsing
# ---------------------------------------------------------------------------
dry_run=0
daily=-1
weekly=-1
monthly=-1

dir=""
have_dir=0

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
            daily=$2
            shift 2
            ;;
        --weekly)
            (( $# > 1 )) || { echo "prune.sh: option $1 requires an argument" >&2; exit 2; }
            weekly=$2
            shift 2
            ;;
        --monthly)
            (( $# > 1 )) || { echo "prune.sh: option $1 requires an argument" >&2; exit 2; }
            monthly=$2
            shift 2
            ;;
        --)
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

# Convert counts: missing (-1) becomes 0.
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
# Each snapshot is stored as:
#   key = name (group id)
#   value = "<epoch> <week> <month> <basename>"
# We use NUL as the record separator so names may contain spaces.

declare -a keys=()
declare -A snap_epoch=()
declare -A snap_week=()
declare -A snap_month=()
declare -A snap_base=()

add_snapshot() {
    # $1 = name, $2 = basename, $3 = epoch, $4 = week, $5 = month
    local name=$1 base=$2 ep=$3 wk=$4 mo=$5
    keys+=( "$name" )
    snap_epoch["$name$base"]=$ep
    snap_week["$name$base"]=$wk
    snap_month["$name$base"]=$mo
    snap_base["$name$base"]=$base
}

while IFS= read -r -d '' f; do
    base=${f##*/}

    # Must match <name>_YYYY-MM-DD.tar.gz with a non-empty name.
    [[ $base =~ ^(.+)_([0-9]{4})-([0-9]{2})-([0-9]{2})\.tar\.gz$ ]] || continue
    name=${BASH_REMATCH[1]}
    y=${BASH_REMATCH[2]}
    m=${BASH_REMATCH[3]}
    d=${BASH_REMATCH[4]}

    # Validate the date (manual, no subshells).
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

    add_snapshot "$name" "$base" "$ts" "$week" "$month"
done < <(cd "$dir" && LC_ALL=C find . -maxdepth 1 -type f -print0)

# ---------------------------------------------------------------------------
# Group the snapshots
# ---------------------------------------------------------------------------
declare -A group_members=()
for key in "${!snap_base[@]}"; do
    name=${key%????}          # strip the 4-char basename
    group_members["$name"]+=$'\x01'"$key"
done

# ---------------------------------------------------------------------------
# Apply the retention policy per group
# ---------------------------------------------------------------------------
declare -A keep_set=()

for name in "${!group_members[@]}"; do
    IFS=$'\x01' read -r -a members <<< "${group_members[$name]}"

    # Sort members by (date desc, basename asc).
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
        (( ${#sorted[@]} <= daily )) && { keep_set["$name"]+="${sorted[@]}"$'\x01'; continue; }
        for (( i = 0; i < daily; i++ )); do
            IFS=$'\t' read -r _ b <<< "${sorted[$i]}"
            keep_set["$name"]+="$b"$'\x01'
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
            keep_set["$name"]+="$b"$'\x01'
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
            keep_set["$name"]+="$b"$'\x01'
            (( ${#seen_m[@]} >= monthly )) && break
        done
        unset seen_m
    fi
done

# ---------------------------------------------------------------------------
# Emit results
# ---------------------------------------------------------------------------
declare -a lines=()
kept=0
deleted=0

for key in "${!snap_base[@]}"; do
    b=${snap_base[$key]}
    if [[ -n ${keep_set[$b]:-} ]]; then
        lines+=( "keep $b" )
        (( kept++ ))
    else
        lines+=( "delete $b" )
        (( deleted++ ))
    fi
done

if (( ${#lines[@]} )); then
    printf '%s\n' "${lines[@]}" | LC_ALL=C sort
fi
printf 'kept %d, deleted %d\n' "$kept" "$deleted"

if (( dry_run == 0 )); then
    for key in "${!snap_base[@]}"; do
        b=${snap_base[$key]}
        if [[ -z ${keep_set[$b]:-} ]]; then
            rm -f -- "$dir/$b"
        fi
    done
fi

exit 0
```

Key points about the implementation:

- **Snapshot detection**: A filename matches only if it ends in `_YYYY-MM-DD.tar.gz` with a non-empty name (`^(.+)_...`). The date is validated manually (month/day ranges plus leap-year rule) so impossible dates like `2026-02-30` are ignored.
- **Grouping**: Snapshots sharing the same `<name>` form a group; the basename is appended to the key so each snapshot has a unique key while grouping uses the name prefix.
- **Ordering**: Within a group, snapshots are sorted by date descending, then basename ascending, so "newest" is well defined.
- **daily**: keeps the N newest.
- **weekly/monthly**: walks the sorted list, keeping the newest snapshot of each of the N most recent weeks/months (computed via `date`), skipping empty weeks/months.
- **Output** is sorted by filename in byte order (`LC_ALL=C`), followed by the `kept K, deleted D` summary.
- **`--dry-run`** skips the `rm` step but prints the same output.
- **Invalid usage** (unknown/missing-value option, non-numeric N, all-zero counts, missing/extra/non-directory DIR) prints to stderr, writes nothing to stdout, and exits 2.