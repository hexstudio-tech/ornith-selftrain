#!/usr/bin/env bash
file=${TODO_FILE:-todo.txt}

usage() { echo "usage: todo.sh add WORD... | list [--all] | done ID... | rm ID... | clear" >&2; exit 2; }
die() { printf 'todo: %s\n' "$1" >&2; exit 1; }

ids=() states=() texts=()
if [[ -f $file ]]; then
	while IFS=$'\t' read -r id state text; do
		ids+=("$id") states+=("$state") texts+=("$text")
	done < "$file"
fi

save() {
	local i tmp
	tmp=$(mktemp "$file.XXXXXX") || exit 1
	for i in "${!ids[@]}"; do
		printf '%s\t%s\t%s\n' "${ids[i]}" "${states[i]}" "${texts[i]}"
	done > "$tmp" && mv -f "$tmp" "$file"
}

find_ids() {  # sets targets to the indexes of the given ids, or fails
	targets=()
	local a i
	for a in "$@"; do
		[[ $a =~ ^[1-9][0-9]*$ ]] || die "bad id $a"
		for i in "${!ids[@]}"; do
			[[ ${ids[i]} == "$a" ]] && { targets+=("$i"); continue 2; }
		done
		die "no task $a"
	done
}

cmd=${1-}
(($#)) && shift
case $cmd in
	add)
		text="$*"
		text=${text//$'\t'/ }
		text=${text//$'\n'/ }
		text=${text//$'\r'/ }
		text="${text#"${text%%[! ]*}"}"
		text="${text%"${text##*[! ]}"}"
		[[ -n $text ]] || die "empty text"
		next=1
		for i in "${ids[@]}"; do ((i >= next)) && next=$((i + 1)); done
		ids+=("$next") states+=(open) texts+=("$text")
		save
		printf 'added %s\n' "$next"
		;;
	list)
		all=0
		if (($#)); then [[ $# -eq 1 && $1 == --all ]] || usage; all=1; fi
		for i in "${!ids[@]}"; do
			if [[ ${states[i]} == open ]]; then
				printf '%s. [ ] %s\n' "${ids[i]}" "${texts[i]}"
			elif ((all)); then
				printf '%s. [x] %s\n' "${ids[i]}" "${texts[i]}"
			fi
		done
		;;
	done | rm)
		(($#)) || usage
		find_ids "$@"
		for i in "${targets[@]}"; do
			if [[ $cmd == done ]]; then states[i]=done; else unset 'ids[i]' 'states[i]' 'texts[i]'; fi
		done
		save
		;;
	clear)
		(($#)) && usage
		removed=0
		for i in "${!ids[@]}"; do
			[[ ${states[i]} == done ]] && { unset 'ids[i]' 'states[i]' 'texts[i]'; ((removed++)); }
		done
		save
		printf 'removed %s\n' "$removed"
		;;
	*) usage ;;
esac
