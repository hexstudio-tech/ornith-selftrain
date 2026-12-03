Looking at this task, I need to carefully handle: argument parsing with validation, snapshot filename parsing (with tricky names containing spaces/globs/underscores), date validation, grouping, and the three retention rules (daily/weekly/monthly).

Let me write the script:

```
prune.sh
```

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

for v in "$daily" "$weekly" "$monthly"; do
	[[ -n $v && $v =~ ^[0-9]+$ ]] || err "invalid count: '${v:-}'"
done

daily=$((10#$daily))
weekly=$((10#$weekly))
monthly=$((10#$monthly))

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
	base=${path#"$dir"/}
	if [[ $base =~ ^(.+)_([0-9]{4}-[0-9]{2}-[0-9]{2})\.tar\.gz$ ]]; then
		n=${BASH_REMATCH[1]}
		d=${BASH_REMATCH[2]}
		# validate that the date is a real calendar date
		norm=$(date -d "$d" +%Y-%m-%d 2>/dev/null) || continue
		[[ $norm == $d ]] || continue
		date_of["$base"]=$d
		name_of["$base"]=$n
		bases+=("$base")
	fi
done < <(find "$dir" -maxdepth 1 -type f -print0 2>/dev/null)

# ---- group by name ----------------------------------------------------------

declare -A group_bases=()
for base in "${bases[@]:-}"; do
	[[ -n $base ]] && continue
	n=${name_of["$base"]}
	if [[ -n ${group_bases["$n"]+x} ]]; then
		group_bases["$n"]+=$'\n'"$base"
	else
		group_bases["$n"]=$base
	fi
done

# ---- apply retention policy -------------------------------------------------

declare -A keep=()

for n in "${!group_bases[@]}"; do
	# build "DATE base" records and sort newest-first (dates are distinct)
	mapfile -t recs < <(
		IFS=$'\n'
		for b in ${group_bases["$n"]}; do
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
		declare -A wk_seen=()
		wk_order=()
		IFS=$'\n'
		for b in ${group_bases["$n"]}; do
			wk=$(date -d "${date_of[$b]}" +%G-W%V)
			if [[ -z ${wk_seen[$wk]+x} ]]; then
				wk_seen[$wk]=1
				wk_order+=("$wk"$'\t'"${date_of[$b]}"$'\t'"$b")
			fi
		done
		unset IFS
		mapfile -t wk_sorted < <(printf '%s\n' "${wk_order[@]}" | sort -r)
		wk_kept=0
		for rec in "${wk_sorted[@]}"; do
			(( wk_kept >= weekly )) && break
			b=${rec#*$'\t'$'\t'}
			keep["$b"]=1
			(( wk_kept++ ))
		done
		unset wk_seen wk_order wk_sorted
	fi

	# MONTHLY: keep newest per the N most recent calendar months
	if (( monthly > 0 )); then
		declare -A mo_seen=()
		mo_order=()
		IFS=$'\n'
		for b in ${group_bases["$n"]}; do
			mo=$(date -d "${date_of[$b]}" +%Y-%m)
			if [[ -z ${mo_seen[$mo]+x} ]]; then
				mo_seen[$mo]=1
				mo_order+=("$mo"$'\t'"${date_of[$b]}"$'\t'"$b")
			fi
		done
		unset IFS
		mapfile -t mo_sorted < <(printf '%s\n' "${mo_order[@]}" | sort -r)
		mo_kept=0
		for rec in "${mo_sorted[@]}"; do
			(( mo_kept >= monthly )) && break
			b=${rec#*$'\t'$'\t'}
			keep["$b"]=1
			(( mo_kept++ ))
		done
		unset mo_seen mo_order mo_sorted
	fi
done

# ---- output -----------------------------------------------------------------

kept=0
deleted=0
out=()
for base in "${bases[@]:-}"; do
	[[ -n $base ]] && continue
	if [[ -n ${keep["$base"]+x} ]]; then
		out+=("keep $base")
		(( kept++ ))
	else
		out+=("delete $base")
		(( deleted++ ))
	done

if (( kept + deleted == 0 )); then
	printf '%s\n' "kept 0, deleted 0"
else
	printf '%s\n' "${out[@]}"
	printf '%s\n' "kept $kept, deleted $deleted"
fi

# ---- delete -----------------------------------------------------------------

if (( dry_run == 0 )); then
	for base in "${bases[@]:-}"; do
		[[ -n $base ]] && continue
		[[ -n ${keep["$base"]+x} ]] && continue
		rm -f -- "$dir/$base"
	done
fi

exit 0
```

Let me verify a few key design decisions:

1. **Filename parsing**: The regex `^(.+)_([0-9]{4}-[0-9]{2}-[0-9]{2})\.tar\.gz$` with greedy `.+` correctly extracts the group name (which may contain underscores) and the trailing date. Empty names are rejected since `.+` requires ≥1 char before the separator `_`.

2. **Date validation**: `date -d` rejects impossible dates like `2026-02-30`, and the round-trip check catches any rollover.

3. **Grouping**: Uses newline-separated lists keyed by group name (safe since names can't contain newlines).

4. **Sorting**: Dates are fixed-width `YYYY-MM-DD`, so lexical sort equals chronological sort.

5. **Edge cases**: empty `bases` array handled with `${bases[@]:-}`, `--` forwards everything as DIRs, counts validated as digits, all-zero rejected.