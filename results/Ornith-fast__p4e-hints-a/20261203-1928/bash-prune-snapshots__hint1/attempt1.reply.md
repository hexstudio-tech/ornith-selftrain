Looking at the errors and reviewer notes, I've identified several bugs:

1. **`10#` error**: `daily`/`weekly`/`monthly` are empty when options are missing → `$((10#))` fails. Need `10#${var:-0}`.
2. **Syntax error (missing `fi`)**: the output `if/else` block was never closed.
3. **`bad array subscript`**: `[[ -n $base ]] && continue` runs the body when base *is* empty (backwards logic). Using `"${bases[@]}"` on an empty array yields zero iterations, so I removed the guard.
4. **Line 125 (space/`*` in name)**: `for b in ${group_bases[...]}` word-splits on spaces. I now group via a tab-delimited sorted list and split on tabs only.
5. **Line 103 (`find` with dash DIR)**: use `find -- "$dir"`.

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
done < <(find -- "$dir" -maxdepth 1 -type f -print0 2>/dev/null)

# ---- apply retention policy -------------------------------------------------

declare -A keep=()

if (( ${#bases[@]} > 0 )); then
	# build "name<TAB>date<TAB>base" records, sort by name asc then date desc
	records=()
	for base in "${bases[@]}"; do
		records+=("${name_of[$base]}"$'\t'"${date_of[$base]}"$'\t'"$base")
	done
	mapfile -t sorted < <(printf '%s\n' "${records[@]}" | sort -t$'\t' -k1,1 -k2,2r)

	n=${#sorted[@]}
	i=0
	while (( i < n )); do
		cur_name=${sorted[i]%%$'\t'*}
		group=()
		while (( i < n )) && [[ ${sorted[i]%%$'\t'*} == "$cur_name" ]]; do
			group+=("${sorted[i]}")
			i=$(( i + 1 ))
		done

		# DAILY: keep the N newest
		if (( daily > 0 )); then
			for (( j = 0; j < daily && j < ${#group[@]}; j++ )); do
				base=${group[j]##*$'\t'}
				keep["$base"]=1
			done
		fi

		# WEEKLY: keep newest per the N most recent ISO weeks
		if (( weekly > 0 )); then
			declare -A wk_seen=()
			wk_count=0
			for rec in "${group[@]}"; do
				date=${rec#*$'\t'}
				date=${date%%$'\t'*}
				wk=$(date -d "$date" +%G-W%V)
				if [[ -z ${wk_seen[$wk]+x} ]]; then
					wk_seen[$wk]=1
					if (( wk_count < weekly )); then
						base=${rec##*$'\t'}
						keep["$base"]=1
						wk_count=$(( wk_count + 1 ))
					fi
				fi
			done
			unset wk_seen
		fi

		# MONTHLY: keep newest per the N most recent calendar months
		if (( monthly > 0 )); then
			declare -A mo_seen=()
			mo_count=0
			for rec in "${group[@]}"; do
				date=${rec#*$'\t'}
				date=${date%%$'\t'*}
				mo=$(date -d "$date" +%Y-%m)
				if [[ -z ${mo_seen[$mo]+x} ]]; then
					mo_seen[$mo]=1
					if (( mo_count < monthly )); then
						base=${rec##*$'\t'}
						keep["$base"]=1
						mo_count=$(( mo_count + 1 ))
					fi
				fi
			done
			unset mo_seen
		fi
	done
fi

# ---- output -----------------------------------------------------------------

kept=0
deleted=0
out=()
for base in "${bases[@]}"; do
	if [[ -n ${keep["$base"]+x} ]]; then
		out+=("$base"$'\t'"keep $base")
		kept=$(( kept + 1 ))
	else
		out+=("$base"$'\t'"delete $base")
		deleted=$(( deleted + 1 ))
	fi
done

if (( kept + deleted == 0 )); then
	printf '%s\n' "kept 0, deleted 0"
else
	mapfile -t sorted_out < <(printf '%s\n' "${out[@]}" | sort -t$'\t' -k1,1)
	for line in "${sorted_out[@]}"; do
		printf '%s\n' "${line#*$'\t'}"
	done
	printf '%s\n' "kept $kept, deleted $deleted"
fi

# ---- delete -----------------------------------------------------------------

if (( dry_run == 0 )); then
	for base in "${bases[@]}"; do
		[[ -n ${keep["$base"]+x} ]] && continue
		rm -f -- "$dir/$base"
	done
fi

exit 0
```