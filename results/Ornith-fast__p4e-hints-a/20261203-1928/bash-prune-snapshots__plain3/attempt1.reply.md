Looking at the errors, I have several issues to fix:

1. `10#` fails on empty strings — need to default empty to `0` before arithmetic.
2. A syntax error (missing `fi`) in the output loop.
3. **"bad array subscript"** — `${bases[@]:-}` produces an empty string when the array is empty, and empty subscripts are invalid. Use length guards instead.
4. **Critical**: names can contain *spaces*, but `for b in ${group_bases["$n"]}` word-splits on spaces. Must iterate line-by-line safely.

prune.sh
```bash
#!/usr/bin/env bash
#
# prune.sh - delete old backup snapshots according to a retention policy.
#
# Usage: bash prune.sh [--dry-run] [--daily N] [--weekly N] [--monthly N] [--] DIR

export LC_ALL=C

err() {
	printf '%s\n' "$*" >&2
	exit 2
}

# ---- argument parsing -------------------------------------------------------

dry_run=0
daily=""
weekly=""
monthly=""
dirs=()

while (( $# )); do
	case "$1" in
	--)
		shift
		while (( $# )); do
			dirs+=("$1")
			shift
		done
		break
		;;
	--dry-run)
		dry_run=1
		shift
		;;
	--daily)
		(( $# >= 2 )) || err "option '--daily' requires an argument"
		daily=$2
		shift 2
		;;
	--weekly)
		(( $# >= 2 )) || err "option '--weekly' requires an argument"
		weekly=$2
		shift 2
		;;
	--monthly)
		(( $# >= 2 )) || err "option '--monthly' requires an argument"
		monthly=$2
		shift 2
		;;
	-*)
		err "unknown option: $1"
		;;
	*)
		dirs+=("$1")
		shift
		;;
	esac
done

# ---- validate counts --------------------------------------------------------
# A missing option (empty) counts as 0 and is valid; only a provided
# non-decimal-digit value is an error.

for v in "$daily" "$weekly" "$monthly"; do
	[[ -z $v || $v =~ ^[0-9]+$ ]] || err "invalid count: '${v:-}'"
done

daily=$((10#${daily:-0}))
weekly=$((10#${weekly:-0}))
monthly=$((10#${monthly:-0}))

(( daily || weekly || monthly )) || err "all retention counts are zero"

# ---- validate DIR -----------------------------------------------------------

(( ${#dirs[@]} == 1 )) || err "exactly one DIR is required"
dir=${dirs[0]}
[[ -d $dir ]] || err "not a directory: $dir"
dir=${dir%/}
[[ -n $dir ]] || dir=/

# ---- discover snapshots -----------------------------------------------------

declare -A date_of=()
declare -A name_of=()
bases=()

while IFS= read -r -d '' path; do
	if [[ $dir == / ]]; then
		base=${path#/}
	else
		base=${path#"$dir"/}
	fi
	if [[ $base =~ ^(.+)_([0-9]{4}-[0-9]{2}-[0-9]{2})\.tar\.gz$ ]]; then
		d=${BASH_REMATCH[2]}
		norm=$(date -d "$d" +%Y-%m-%d 2>/dev/null) || continue
		[[ $norm == $d ]] || continue
		date_of["$base"]=$d
		name_of["$base"]=${BASH_REMATCH[1]}
		bases+=("$base")
	fi
done < <(find "$dir" -maxdepth 1 -type f -print0 2>/dev/null)

# ---- group by name ----------------------------------------------------------

declare -A group_bases=()
if (( ${#bases[@]} )); then
	for base in "${bases[@]}"; do
		n=${name_of["$base"]}
		if [[ -n ${group_bases["$n"]+x} ]]; then
			group_bases["$n"]+=$'\n'"$base"
		else
			group_bases["$n"]=$base
		fi
	done
fi

# ---- apply retention policy -------------------------------------------------

declare -A keep=()

if (( ${#group_bases[@]} )); then
	for n in "${!group_bases[@]}"; do
		# read this group's members safely (names may contain spaces)
		mapfile -t members < <(printf '%s\n' "${group_bases["$n"]}")

		# build "DATE base" records, sort newest-first (dates are distinct)
		mapfile -t recs < <(
			for b in "${members[@]}"; do
				printf '%s %s\n' "${date_of[$b]}" "$b"
			done | sort -r
		)

		# DAILY: keep the N newest
		if (( daily > 0 )); then
			for (( i = 0; i < daily && i < ${#recs[@]}; i++ )); do
				keep[${recs[i]#* }]=1
			done
		fi

		# WEEKLY: keep newest per the N most recent ISO weeks
		if (( weekly > 0 )); then
			declare -A wk_newest=()
			wk_list=()
			for rec in "${recs[@]}"; do
				d=${rec%% *}
				b=${rec#* }
				wk=$(date -d "$d" +%G-W%V)
				if [[ -z ${wk_newest[$wk]+x} ]]; then
					wk_newest[$wk]=$b
					wk_list+=("$wk")
				fi
			done
			mapfile -t wk_sorted < <(printf '%s\n' "${wk_list[@]}" | sort -r)
			wk_kept=0
			for wk in "${wk_sorted[@]}"; do
				(( wk_kept >= weekly )) && break
				keep[${wk_newest[$wk]}]=1
				(( wk_kept++ ))
			done
			unset wk_newest wk_list wk_sorted
		fi

		# MONTHLY: keep newest per the N most recent calendar months
		if (( monthly > 0 )); then
			declare -A mo_newest=()
			mo_list=()
			for rec in "${recs[@]}"; do
				d=${rec%% *}
				b=${rec#* }
				mo=$(date -d "$d" +%Y-%m)
				if [[ -z ${mo_newest[$mo]+x} ]]; then
					mo_newest[$mo]=$b
					mo_list+=("$mo")
				fi
			done
			mapfile -t mo_sorted < <(printf '%s\n' "${mo_list[@]}" | sort -r)
			mo_kept=0
			for mo in "${mo_sorted[@]}"; do
				(( mo_kept >= monthly )) && break
				keep[${mo_newest[$mo]}]=1
				(( mo_kept++ ))
			done
			unset mo_newest mo_list mo_sorted
		fi
	done
fi

# ---- output -----------------------------------------------------------------

kept=0
deleted=0
out=()
if (( ${#bases[@]} )); then
	for base in "${bases[@]}"; do
		if [[ -n ${keep["$base"]+x} ]]; then
			out+=("$base"$'\t'"keep $base")
			(( kept++ ))
		else
			out+=("$base"$'\t'"delete $base")
			(( deleted++ ))
		fi
	done
fi

if (( kept + deleted == 0 )); then
	printf '%s\n' "kept 0, deleted 0"
else
	mapfile -t sorted < <(printf '%s\n' "${out[@]}" | sort)
	for line in "${sorted[@]}"; do
		printf '%s\n' "${line#*$'\t'}"
	done
	printf '%s\n' "kept $kept, deleted $deleted"
fi

# ---- delete -----------------------------------------------------------------

if (( dry_run == 0 )); then
	if (( ${#bases[@]} )); then
		for base in "${bases[@]}"; do
			[[ -n ${keep["$base"]+x} ]] && continue
			rm -f -- "$dir/$base"
		done
	fi
fi

exit 0
```

Key fixes:
- **`10#` guard**: `daily=$((10#${daily:-0}))` defaults empty to `0` before base conversion.
- **Syntax error**: the output loop now has a proper `fi`.
- **Bad subscript**: replaced `"${bases[@]:-}"` (which yields a spurious empty element) with length-guarded loops over `"${bases[@]}"`, so an empty array never produces an empty subscript.
- **Spaces in names**: group members are read via `mapfile` and iterated with `for b in "${members[@]}"` (quoted), so names containing spaces are no longer word-split.