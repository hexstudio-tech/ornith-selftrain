The errors reveal two bugs: (1) line 71 `monthly=$((10#$monthly))` lacks the `${monthly:-0}` guard, so an empty value breaks `10#`; (2) the output loop's `if/else` is missing its `fi` before the loop's `done`, causing the syntax error. Let me rewrite the file cleanly.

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

findpath=$dir
[[ $findpath == -* ]] && findpath="./$findpath"

while IFS= read -r -d '' path; do
	if [[ $findpath == / ]]; then
		base=${path#/}
	else
		base=${path#"$findpath"/}
	fi
	if [[ $base =~ ^(.+)_([0-9]{4}-[0-9]{2}-[0-9]{2})\.tar\.gz$ ]]; then
		d=${BASH_REMATCH[2]}
		norm=$(date -d "$d" +%Y-%m-%d 2>/dev/null) || continue
		[[ $norm == $d ]] || continue
		date_of["$base"]=$d
		name_of["$base"]=${BASH_REMATCH[1]}
		bases+=("$base")
	fi
done < <(find "$findpath" -maxdepth 1 -type f -print0 2>/dev/null)

# ---- group by name ----------------------------------------------------------

declare -A seen_name=()
unique_names=()
for base in "${bases[@]}"; do
	n=${name_of["$base"]}
	if [[ -z ${seen_name["$n"]+x} ]]; then
		seen_name["$n"]=1
		unique_names+=("$n")
	fi
done

# ---- apply retention policy -------------------------------------------------

declare -A keep=()

for n in "${unique_names[@]}"; do
	# build records "date<US>base" for this group, sorted newest-first
	recs=()
	for base in "${bases[@]}"; do
		[[ ${name_of["$base"]} == "$n" ]] || continue
		recs+=("${date_of["$base"]}"$'\x1f'"$base")
	done
	mapfile -t recs < <(printf '%s\n' "${recs[@]}" | sort -r)

	# DAILY: keep the N newest
	if (( daily > 0 )); then
		for (( i = 0; i < daily && i < ${#recs[@]}; i++ )); do
			base=${recs[i]#*$'\x1f'}
			keep["$base"]=1
		done
	fi

	# WEEKLY: keep newest per the N most recent ISO weeks
	if (( weekly > 0 )); then
		declare -A wk_newest=()
		wk_order=()
		for rec in "${recs[@]}"; do
			d=${rec%%$'\x1f'*}
			base=${rec#*$'\x1f'}
			wk=$(date -d "$d" +%G-W%V)
			if [[ -z ${wk_newest[$wk]+x} ]]; then
				wk_newest[$wk]=$base
				wk_order+=("$wk")
			fi
		done
		mapfile -t wk_sorted < <(printf '%s\n' "${wk_order[@]}" | sort -r)
		wk_kept=0
		for wk in "${wk_sorted[@]}"; do
			(( wk_kept >= weekly )) && break
			keep[${wk_newest[$wk]}]=1
			(( wk_kept++ ))
		done
		unset wk_newest wk_order wk_sorted
	fi

	# MONTHLY: keep newest per the N most recent calendar months
	if (( monthly > 0 )); then
		declare -A mo_newest=()
		mo_order=()
		for rec in "${recs[@]}"; do
			d=${rec%%$'\x1f'*}
			base=${rec#*$'\x1f'}
			mo=$(date -d "$d" +%Y-%m)
			if [[ -z ${mo_newest[$mo]+x} ]]; then
				mo_newest[$mo]=$base
				mo_order+=("$mo")
			fi
		done
		mapfile -t mo_sorted < <(printf '%s\n' "${mo_order[@]}" | sort -r)
		mo_kept=0
		for mo in "${mo_sorted[@]}"; do
			(( mo_kept >= monthly )) && break
			keep[${mo_newest[$mo]}]=1
			(( mo_kept++ ))
		done
		unset mo_newest mo_order mo_sorted
	fi
done

# ---- output -----------------------------------------------------------------

kept=0
deleted=0
out=()
for base in "${bases[@]}"; do
	if [[ -n ${keep["$base"]+x} ]]; then
		out+=("$base"$'\t'"keep $base")
		(( kept++ ))
	else
		out+=("$base"$'\t'"delete $base")
		(( deleted++ ))
	fi
done

if (( kept + deleted == 0 )); then
	printf '%s\n' "kept 0, deleted 0"
else
	mapfile -t sorted < <(printf '%s\n' "${out[@]}" | sort -t $'\t' -k1,1)
	for line in "${sorted[@]}"; do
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