Looking at the failures, I can identify two bugs:

1. **Arithmetic error (`line 96: -`)**: When `BYTES` is `-`, my guard `[ "$bytes" = "-" ] || bytes=$((10#$bytes))` correctly *skips* the conversion, leaving `bytes` as the literal string `-`. Then the sum `${path_bytes[...] + bytes}` tries to compute `0 + -`, which is an arithmetic error. I need to actually *convert* `-` to `0`.

2. **Test 8 usage error**: My case statement has `-|-*)` which rejects `-` as an unknown option. But `-` is a valid filename meaning stdin. I must only reject options that *start with* `-`.

Let me fix both:

path/log-report.sh
```bash
#!/usr/bin/env bash

# log-report.sh [-n N] [-s] [--] [FILE...]

usage() {
	echo "usage: log-report.sh [-n N] [-s] [--] [FILE...]" >&2
}

n=10
status_only=0
files=()

# ---- argument parsing ----
while [ $# -gt 0 ]; do
	case "$1" in
		-n)
			[ $# -ge 2 ] || { usage; exit 2; }
			n="$2"
			shift 2
			;;
		-n*)
			n="${1#-n}"
			shift
			;;
		-s)
			status_only=1
			shift
			;;
		--)
			shift
			while [ $# -gt 0 ]; do
				files+=("$1")
				shift
			done
			break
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

# validate n
case "$n" in
	''|*[!0-9]*)
		usage
		exit 2
		;;
esac
n_val=$((10#$n))
[ "$n_val" -ge 1 ] || { usage; exit 2; }
n="$n_val"

# ---- read files ----
declare -A path_count
declare -A path_bytes
declare -A status_count
bad=0

process_line() {
	local line="$1"
	local -a f
	IFS=' ' read -r -a f <<< "$line"
	[ "${#f[@]}" -eq 5 ] || { bad=$((bad+1)); return; }

	local status="${f[3]}"
	local bytes="${f[4]}"

	# status must be exactly 3 digits
	case "$status" in
		*[!0-9]*|"") return ;;
	esac
	[ "${#status}" -eq 3 ] || { bad=$((bad+1)); return; }

	# bytes must be all digits or exactly "-"
	case "$bytes" in
		-|"") ;;
		*[!0-9]*) bad=$((bad+1)); return ;;
	esac
	[ -n "$bytes" ] || { bad=$((bad+1)); return; }
	if [ "$bytes" = "-" ]; then
		bytes=0
	else
		bytes=$((10#$bytes))
	fi

	local path="${f[2]}"
	path="${path%%\?*}"

	if [ "$status_only" -eq 1 ]; then
		local class="${status:0:1}xx"
		status_count["$class"]=$(( ${status_count["$class"]:-0} + 1 ))
	else
		path_count["$path"]=$(( ${path_count["$path"]:-0} + 1 ))
		path_bytes["$path"]=$(( ${path_bytes["$path"]:-0} + bytes ))
	fi
}

read_file() {
	local file="$1"
	local line
	if [ ! -r "$file" ] || [ -d "$file" ]; then
		echo "log-report.sh: cannot read $file" >&2
		exit 1
	fi
	while IFS= read -r line || [ -n "$line" ]; do
		process_line "$line"
	done < "$file"
}

if [ "${#files[@]}" -eq 0 ]; then
	read_file "-"
else
	for f in "${files[@]}"; do
		read_file "$f"
	done
fi

# ---- output ----
if [ "$status_only" -eq 1 ]; then
	for k in "${!status_count[@]}"; do
		printf '%s %s\n' "$k" "${status_count[$k]}"
	done | LC_ALL=C sort
else
	for k in "${!path_count[@]}"; do
		printf '%s\t%s\t%s\n' "${path_count[$k]}" "${path_bytes[$k]}" "$k"
	done | LC_ALL=C sort -t$'\t' -k1,1nr -k3,3 | head -n "$n" | \
		awk -F'\t' '{ printf "%s %s %s\n", $1, $2, $3 }'
fi

# ---- skipped message (last thing on stderr) ----
if [ "$bad" -gt 0 ]; then
	if [ "$bad" -eq 1 ]; then
		echo "skipped 1 bad line" >&2
	else
		echo "skipped $bad bad lines" >&2
	fi
fi

exit 0
```