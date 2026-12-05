#!/usr/bin/env bash
set -o pipefail

usage() { echo "usage: log-report.sh [-n N] [-s] [--] [FILE...]" >&2; exit 2; }

top=10 status=0
while (($#)); do
	case $1 in
		-n) [[ $# -ge 2 && $2 =~ ^[0-9]+$ && $((10#$2)) -ge 1 ]] || usage; top=$((10#$2)); shift 2 ;;
		-s) status=1; shift ;;
		--) shift; break ;;
		-?*) usage ;;
		*) break ;;
	esac
done
(($#)) || set -- -
for f in "$@"; do
	[[ $f == - || -r $f && ! -d $f ]] || { echo "log-report.sh: cannot read $f" >&2; exit 1; }
done

data=$(for f in "$@"; do if [[ $f == - ]]; then cat; else cat -- "$f"; fi; done) || exit 1

LC_ALL=C awk -v top="$top" -v mode="$status" '
	NF == 5 && $4 ~ /^[0-9][0-9][0-9]$/ && ($5 ~ /^[0-9]+$/ || $5 == "-") {
		p = $3; sub(/\?.*/, "", p)
		count[p]++; bytes[p] += ($5 == "-" ? 0 : $5)
		cls[substr($4, 1, 1) "xx"]++
		next
	}
	{ bad++ }
	END {
		if (mode) { for (c in cls) print c, cls[c] | "LC_ALL=C sort" }
		else { for (p in count) printf "%d %d %s\n", count[p], bytes[p], p | "LC_ALL=C sort -k1,1nr -k3 | head -n " top }
		close("LC_ALL=C sort"); close("LC_ALL=C sort -k1,1nr -k3 | head -n " top)
		if (bad) printf "skipped %d bad line%s\n", bad, (bad == 1 ? "" : "s") > "/dev/stderr"
	}' <<<"$data"
