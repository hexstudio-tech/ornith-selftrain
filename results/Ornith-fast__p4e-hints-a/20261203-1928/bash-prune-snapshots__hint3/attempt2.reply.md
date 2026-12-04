Looking at the errors, I can identify several bugs:

1. **`10#: invalid integer constant`** — when the option is missing, the value is empty, and `10#` with empty string is invalid. I need to default empty → 0 *before* the `10#` conversion.
2. **`bad array subscript`** — the `"${bases[@]:-}"` trick injects a spurious empty element when `bases` is empty, producing an empty group name. Remove the `:-`.
3. **syntax error at `done`** — the output `if/else` block is missing its `fi`.
4. **line 139 subscript** — same empty-subject issue from the empty element.

Let me rewrite cleanly:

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

# ---- group by name (unique names, discovery order) --------------------------

declare -A seen_name=()
names=()
for base in "${bases[@]}"; do
	n=${name_of["$base"]}
	if [[ -z ${seen_name["$n"]+x} ]]; then
		seen_name["$n"]=1
		names+=("$n")
	fi
done

# ---- apply retention policy -------------------------------------------------

declare -A keep=()

for n in "${names[@]}"; do
	# collect this group's records: "DATE<TAB>base", sort newest-first
	# (dates are distinct within a group, so ordering is well-defined)
	recs=()
	for base in "${bases[@]}"; do
		[[ ${name_of["$base"]} == "$n" ]] && recs+=("${date_of[$base]}"$'\t'"$base")
	done
	mapfile -t recs_sorted < <(printf '%s\n' "${recs[@]}" | sort -r)

	# DAILY: keep the N newest
	if (( daily > 0 )); then
		for (( i = 0; i < daily && i < ${#recs_sorted[@]}; i++ )); do
			keep["${recs_sorted[i]#*$'\t'}"]=1
		done
	fi

	# WEEKLY: keep newest per the N most recent ISO weeks
	if (( weekly > 0 )); then
		declare -A wk_newest=()
		wk_list=()
		for rec in "${recs_sorted[@]}"; do
			d=${rec%%$'\t'*}
			b=${rec#*$'\t'}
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
			keep["${wk_newest[$wk]}"]=1
			(( wk_kept++ ))
		done
		unset wk_newest wk_list wk_sorted
	fi

	# MONTHLY: keep newest per the N most recent calendar months
	if (( monthly > 0 )); then
		declare -A mo_newest=()
		mo_list=()
		for rec in "${recs_sorted[@]}"; do
			d=${rec%%$'\t'*}
			b=${rec#*$'\t'}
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
			keep["${mo_newest[$mo]}"]=1
			(( mo_kept++ ))
		done
		unset mo_newest mo_list mo_sorted
	fi
done

# ---- output -----------------------------------------------------------------

kept=0
deleted=0

if (( ${#bases[@]} == 0 )); then
	printf '%s\n' "kept 0, deleted 0"
	exit 0
fi

mapfile -t sorted_bases < <(printf '%s\n' "${bases[@]}" | sort)
out=()
for base in "${sorted_bases[@]}"; do
	if [[ -n ${keep["$base"]+x} ]]; then
		out+=("keep $base")
		(( kept++ ))
	else
		out+=("delete $base")
		(( deleted++ ))
fi
done

printf '%s\n' "${out[@]}"
printf '%s\n' "kept $kept, deleted $deleted"

# ---- delete -----------------------------------------------------------------

if (( dry_run == 0 )); then
	for base in "${bases[@]}"; do
		[[ -n ${keep["$base"]+x} ]] && continue
		rm -f -- "$dir/$base"
	done
fi

exit 0
```

Key fixes:
- **`10#${daily:-0}`**: defaults empty to `0` before the base conversion, so a missing option (empty) is valid and becomes 0.
- **Removed `"${bases[@]:-}"`**: iterating `"${bases[@]}"` on an empty array yields nothing (no spurious empty element), eliminating the bad-subscript errors from empty group names.
- **Added the missing `fi`** before the output loop's `done`, fixing the syntax error.
- **`keep["${recs_sorted[i]#*$'\t'}"]=1`**: quoted the subscript so names with spaces/globs are safe.
- **`find -- "$dir"`**: handles a DIR that starts with a dash.