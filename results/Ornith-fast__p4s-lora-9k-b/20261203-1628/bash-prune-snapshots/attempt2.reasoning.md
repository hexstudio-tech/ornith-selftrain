The error is "unexpected EOF while looking for matching `)'". This is a syntax error in the script. Let me look at the script. The issue is likely with the ternary expression in arithmetic:

```bash
wlimit=$(( weekly < ${#wdesc[@]} ? weekly : ${#wdesc[@] })
```

Wait, that looks fine. Let me look more carefully.

Actually the error is at line 187. Let me count lines. The issue might be with the regex or something. Let me look for unbalanced parentheses.

Actually, the problem could be the `read -r -a idxs <<<"${group_indices[$name]}"`. That's fine.

Let me look at the arithmetic ternary again:
```bash
wlimit=$(( weekly < ${#wdesc[@]} ? weekly : ${#wdesc[@] })
```

Hmm, `${#wdesc[@]}` inside `$(( ))`. That should be fine.

Wait, the error "unexpected EOF while looking for matching `)`" suggests an unmatched parenthesis somewhere. Let me search.

Actually, I bet the issue is the regex in the `[[ =~ ]]`:
```bash
if [[ "$base" =~ ^(.*)(_([0-9]{4})-([0-9]{2})-([0-9]{2})\.tar\.gz)$ ]]; then
```

The parentheses here are part of the regex, but they're inside `[[ ]]`. Bash should handle this fine since it's within `[[ ]]` and the regex is unquoted. Actually, the parentheses in an unquoted regex within `[[ =~ ]]` are fine because bash doesn't parse them as command substitution inside `[[ ]]`.

Hmm, but wait. Let me reconsider. The error is at line 187. Let me count the lines in my script.

Actually, let me reconsider. The problem might be that the test harness is running with a different bash or the script has an issue. Let me count lines.

Let me count more carefully. Actually, I think the real issue might be something subtle. Let me re-examine.

The error "unexpected EOF while looking for matching `)" at line 187. My script is about 230 lines. Let me find line 187.

Actually, I can't easily count. Let me think about what could cause an unmatched paren.

One candidate: the `read -r -a idxs <<<"${group_indices[$name]}"`. No parens there.

Another: `mapfile -t sorted_lines < <( ... | LC_ALL=C sort -r )`. The `< <(...)` process substitution. That has parens but they're matched.

Hmm, let me look at:
```bash
wlimit=$(( weekly < ${#wdesc[@]} ? weekly : ${#wdesc[@] })
```

This is `$(( ... ))`. Inside, `${#wdesc[@]}`. The `(( ))` arithmetic context. `${#wdesc[@]}` expands to a number. Fine.

Wait, actually maybe the issue is the ternary with `<` and `?` and `:`. That's valid arithmetic.

Let me reconsider. Maybe the problem is that the whole script has a syntax issue that only manifests at EOF. Let me look at the very end:

```bash
if (( dry_run == 0 )); then
    for bn in "${sorted_names[@]}"; do
        if [[ "${status_by_name[$bn]}" == delete ]]; then
            rm -- "${dir}/${bn}"
        fi
    done
fi

exit 0
```

That looks fine.

Hmm, let me reconsider the regex. Actually, I wonder if the issue is that when the script is being parsed, the `[[ "$base" =~ ^(.*)._... ]]` — the regex contains `(` and `)`. In bash, within `[[ ]]`, the parsing is different from `(( ))`. The `=~` operator's right side is an ERE. Bash does NOT do paren matching on the regex inside `[[ ]]`. So that should be fine.

Wait, but actually there might be an issue. Let me reconsider. Actually I recall that bash's parser does handle `[[ ]]` specially and does not require balanced parens inside. So that's fine.

Let me think about line 187 specifically. Let me count the lines of my script precisely.

Let me rewrite and count:

```
1  #!/usr/bin/env bash
2  
3  # prune.sh - delete old backup snapshots per a retention policy
4  
5  set -u
6  
7  err() {
8      printf '%s\n' "$1" >&2
9  }
10  
11  daily=0
12  weekly=0
13  monthly=0
14  dry_run=0
15  dirs=()
16  
17  # ---- parse arguments ----
18  while [[ $# -gt 0 ]]; do
19      arg="$1"
20      if [[ "$arg" == "--" ]]; then
21          shift
22          while [[ $# -gt 0 ]]; do
23              dirs+=("$1")
24              shift
25          done
26          break
27      fi
28      case "$arg" in
29          --dry-run)
30              dry_run=1
31              shift
32              ;;
33          --daily)
34              if [[ $# -lt 2 ]]; then
35                  err "prune.sh: option --daily requires an argument"
36                  exit 2
37              fi
38              daily="$2"
39              shift 2
40              ;;
41          --weekly)
42              if [[ $# -lt 2 ]]; then
43                  err "prune.sh: option --weekly requires an argument"
44                  exit 2
45              fi
46              weekly="$2"
47              shift 2
48              ;;
49          --monthly)
50              if [[ $# -lt 2 ]]; then
51                  err "prune.sh: option --monthly requires an argument"
52                  exit 2
53              fi
54              monthly="$2"
55              shift 2
56              ;;
57          -*)
58              err "prune.sh: unknown option: $arg"
59              exit 2
60              ;;
61          *)
62              dirs+=("$arg")
63              shift
64              ;;
65      esac
66  done
67  
68  # ---- validate counts ----
69  for n in "$daily" "$weekly" "$monthly"; do
70      if [[ ! "$n" =~ ^[0-9]+$ ]]; then
71          err "prune.sh: count must be made only of digits: '$n'"
72          exit 2
73      fi
74  done
75  
76  # force base-10
77  daily=$((10#$daily))
78  weekly=$((10#$weekly))
79  monthly=$((10#$monthly))
80  
81  if (( daily == 0 && weekly == 0 && monthly == 0 )); then
82      err "prune.sh: at least one of --daily, --weekly, --monthly must be non-zero"
83      exit 2
84  fi
85  
86  # ---- validate DIR ----
87  if (( ${#dirs[@]} == 0 )); then
88      err "prune.sh: no directory given"
89      exit 2
90  fi
91  if (( ${#dirs[@]} > 1 )); then
92      err "prune.sh: more than one directory given"
93      exit 2
94  fi
95  dir="${dirs[0]}"
96  if [[ ! -d "$dir" ]]; then
97      err "prune.sh: not a directory: $dir"
98      exit 2
99  fi
100 
101 # ---- collect snapshots ----
102 names=()
103 dates=()
104 weeks=()
105 months=()
106 bases=()
107 
108 while IFS= read -r -d '' file; do
109     base="${file##*/}"
110     if [[ "$base" =~ ^(.*)(_([0-9]{4})-([0-9]{2})-([0-9]{2})\.tar\.gz)$ ]]; then
111         name="${BASH_REMATCH[1]}"
112         year="${BASH_REMATCH[3]}"
113         month="${BASH_REMATCH[4]}"
114         day="${BASH_REMATCH[5]}"
115         [[ -z "$name" ]] && continue
116         norm=$(date -d "$year-$month-$day" +%Y-%m-%d 2>/dev/null) || continue
117         [[ "$norm" == "$year-$month-$day" ]] || continue
118         wk=$(date -d "$year-$month-$day" +%G-W%V 2>/dev/null)
119         names+=("$name")
120         dates+=("$year-$month-$day")
121         weeks+=("$wk")
122         months+=("$year-$month")
123         bases+=("$base")
124     fi
125 done < <(find "$dir" -maxdepth 1 -type f -print0)
126 
127 # ---- group indices by name ----
128 declare -A group_indices
129 for i in "${!bases[@]}"; do
130     name="${names[$i]}"
131     if [[ -n "${group_indices[$name]+x}" ]]; then
132         group_indices["$name"]+=" $i"
133     else
134         group_indices["$name"]="$i"
135     fi
136 done
137 
138 declare -A keep
139 
140 for name in "${!group_indices[@]}"; do
141     read -r -a idxs <<<"${group_indices[$name]}"
142 
143     mapfile -t sorted_lines < <(
144         for i in "${idxs[@]}"; do
145             printf '%s\t%s\n' "${dates[$i]}" "$i"
146         done | LC_ALL=C sort -r
147     )
148     sorted_idx=()
149     for line in "${sorted_lines[@]}"; do
150         sorted_idx+=("${line##*$'\t'}")
151     done
152 
153     for ((k=0; k<daily && k<${#sorted_idx[@]}; k++)); do
154         keep["${sorted_idx[$k]}"]=1
155     done
156 
157     if (( weekly > 0 )); then
158         mapfile -t wdesc < <(
159             for i in "${idxs[@]}"; do
160                 printf '%s\n' "${weeks[$i]}"
161             done | LC_ALL=C sort -u -r
162         )
163         wlimit=$(( weekly < ${#wdesc[@]} ? weekly : ${#wdesc[@] })
164         for ((w=0; w<wlimit; w++)); do
165             tw="${wdesc[$w]}"
166             for i in "${sorted_idx[@]}"; do
167                 if [[ "${weeks[$i]}" == "$tw" ]]; then
168                     keep["$i"]=1
169                     break
170                 fi
171             done
172         done
173     fi
174 
175     if (( monthly > 0 )); then
176         mapfile -t mdesc < <(
177             for i in "${idxs[@]}"; do
178                 printf '%s\n' "${months[$i]}"
179             done | LC_ALL=C sort -u -r
180         )
181         mlimit=$(( monthly < ${#mdesc[@]} ? monthly : ${#mdesc[@] })
182         for ((m=0; m<mlimit; m++)); do
183             tm="${mdesc[$m]}"
184             for i in "${sorted_idx[@]}"; do
185                 if [[ "${months[$i]}" == "$tm" ]]; then
186                     keep["$i"]=1
187                     break
188                 fi
189             done
190         done
191     fi
192 done
193 
194 # ---- build status lookup ----
195 declare -A status_by_name
196 kept=0
197 deleted=0
198 for i in "${!bases[@]}"; do
199     if [[ -n "${keep[$i]+x}" ]]; then
200         status_by_name["${bases[$i]}"]="keep"
201         kept=$((kept+1))
202     else
203         status_by_name["${bases[$i]}"]="delete"
204         deleted=$((deleted+1))
205     fi
206 done
207 
208 mapfile -d '' -t sorted_names < <(
209     for i in "${!bases[@]}"; do
210         printf '%s\0' "${bases[$i]}"
211     done | LC_ALL=C sort -z
212 )
213 
214 for bn in "${sorted_names[@]}"; do
215     printf '%s %s\n' "${status_by_name[$bn]}" "$bn"
216 done
217 
218 printf 'kept %d, deleted %d\n' "$kept" "$deleted"
219 
220 if (( dry_run == 0 )); then
221     for bn in "${sorted_names[@]}"; do
222         if [[ "${status_by_name[$bn]}" == delete ]]; then
223             rm -- "${dir}/${bn}"
224         fi
225     done
226 fi
227 
228 exit 0
```

So line 187 is `break`. Hmm, that's inside the monthly loop. The error says "unexpected EOF while looking for matching `)`". 

Wait, the issue is the arithmetic `(( ... ))` with the ternary. Let me look at line 163 and 181:

```bash
wlimit=$(( weekly < ${#wdesc[@]} ? weekly : ${#wdesc[@] })
```

Hmm, this has `${#wdesc[@]}` which contains `@` and `[` and `]`. Inside `$(( ))`, the `#` is... wait. In arithmetic context, `${#wdesc[@]}` — the `#` here is part of the parameter expansion `${#arr[@]}` which gives the length. But inside `$(( ))`, does bash expand `${#wdesc[@]}` correctly?

Actually, `$(( ))` does expand parameters. `${#wdesc[@]}` should expand to the length. Let me think... Actually, inside `$(( ))`, the content is arithmetic. Parameter expansion still happens. `${#wdesc[@]}` expands to the number of elements. That should work.

Hmm, but wait. The error is about an unmatched `)`. Let me reconsider.

Actually, I bet the issue is the ternary operator combined with `${#wdesc[@]}`. Let me think about how bash parses `$(( weekly < ${#wdesc[@]} ? weekly : ${#wdesc[@] })`.

The outer `$(( ))` — bash needs to find the matching `)`. Inside, we have `${#wdesc[@]}`. The `#` ... hmm.

Actually wait. I think the real problem might be different. Let me reconsider.

Actually, I recall that `$(( ))` arithmetic with `${#arr[@]}` works fine. Let me think about the ternary.

Actually, maybe the issue is that inside `$(( ))`, the `?` and `:` ternary works, but there might be an issue with how the whole thing is parsed.

Hmm, let me reconsider. Actually, I wonder if the problem is simpler. Let me re-examine.

Wait — the error is "unexpected EOF while looking for matching `)`". This is a classic error when there's an unbalanced parenthesis. Let me look for parens that aren't matched.

Line 163: `wlimit=$(( weekly < ${#wdesc[@]} ? weekly : ${#wdesc[@] })`

Let me count parens: `$(( ` opens two `(`. Then `${#wdesc[@]}` has no parens. Then `? weekly : ${#wdesc[@]}` no parens. Then `)` closes one. Then `)` closes the other. So `$(( ... ))` = `((` ... `))`. That's balanced: `((` + `))`. 

Wait: `$(( weekly < ${#wdesc[@]} ? weekly : ${#wdesc[@] })`. Let me count the `(` and `)`:
- `$((` = two open parens
- `${#wdesc[@]}` = no parens (has `[` `]`)
- `? weekly : ${#wdesc[@]}` = no parens
- `)` = one close paren

So we have `((` and one `)`. That's unbalanced! We need two `)`.

Wait, let me look again: `$(( weekly < ${#wdesc[@]} ? weekly : ${#wdesc[@] })`. 

Hmm, `$((` is dollar, open, open. Then at the end `)`. So that's only ONE closing paren. We need TWO. 

Oh! I see the bug. The line is:
```bash
wlimit=$(( weekly < ${#wdesc[@]} ? weekly : ${#wdesc[@] })
```

Count the closing parens at the end: `... ${#wdesc[@] })`. There's just one `)`. But `$((` opened two. So it's unbalanced!

Wait, but that would be a syntax error that bash would catch immediately, not at EOF. Actually, bash parses the whole script... no, bash parses and executes line by line for the most part, but it does parse compound commands. Actually the error "unexpected EOF while looking for matching `)" suggests bash was parsing something and hit EOF.

Hmm, actually bash reads and executes. When it reads a simple command like `wlimit=$(( ... ))`, it needs to find the matching `)`. If it doesn't, it continues reading (shows continuation prompt) until EOF. Hence "unexpected EOF while looking for matching `)`".

But wait, that would fail on line 163, not line 187. Unless... the error line number refers to where EOF was reached.

Hmm, actually the error says line 187. Let me recount the parens on line 163.

`wlimit=$(( weekly < ${#wdesc[@]} ? weekly : ${#wdesc[@] })`

Breaking down:
- `wlimit=`
- `$((` — dollar sign, then `((`
- ` weekly < ${#wdesc[@]} ? weekly : ${#wdesc[@] }`
- `)`

So the `$((` needs two closing parens `))`. But there's only one `)` at the end. So this is unbalanced by one `)`.

Wait, is that right? Let me very carefully count. The arithmetic expansion syntax is `$(( expression ))`. So it's `$` + `(` + `(` + expression + `)` + `)`.

In my line: `$(( weekly < ${#wdesc[@]} ? weekly : ${#wdesc[@] })`

After `$((`, the expression is ` weekly < ${#wdesc[@]} ? weekly : ${#wdesc[@] }`. Then there's one `)`. 

So yes, only one closing paren. This is the bug! I need `))` at the end.

Wait, but let me double check by looking at the original text I wrote:

```bash
wlimit=$(( weekly < ${#wdesc[@]} ? weekly : ${#wdesc[@] })
```

Yeah. `$((` ... `)`. Only one close. Bug confirmed.

Hmm wait, but actually let me reconsider. Is it possible I wrote `))`? Let me look at the exact string: `${#wdesc[@] })`. The `})` — that's the close of `${...}` then `)`. So `${#wdesc[@]}` closes with `}`, then `)`. So only one `)`.

Yes, this is the bug. I need to add one more `)`.

So line 163 should be:
```bash
wlimit=$(( weekly < ${#wdesc[@]} ? weekly : ${#wdesc[@]} ))
```

And line 181 should be:
```bash
mlimit=$(( monthly < ${#mdesc[@]} ? monthly : ${#mdesc[@]} ))
```

Wait, let me check line 181 too:
```bash
mlimit=$(( monthly < ${#mdesc[@]} ? monthly : ${#mdesc[@] })
```
Same issue. Only one `)`.

So both need fixing. Let me fix both.

Actually, wait. Let me reconsider whether the ternary is even necessary. I could simplify to avoid the issue. But let me just fix the paren count.

Actually, let me reconsider the whole approach. The ternary `weekly < ${#wdesc[@]} ? weekly : ${#wdesc[@]}` — this caps weekly at the number of distinct weeks. That's correct.

But actually, I realize there might be a simpler issue. Let me just fix the parentheses.

Let me rewrite those two lines correctly:
```bash
wlimit=$(( weekly < ${#wdesc[@]} ? weekly : ${#wdesc[@]} ))
mlimit=$(( monthly < ${#mdesc[@]} ? monthly : ${#mdesc[@]} ))
```

Now let me double-check the paren count:
`$(( weekly < ${#wdesc[@]} ? weekly : ${#wdesc[@]} ))`
- `$((` = 2 opens
- `${#wdesc[@]}` = balanced (brackets)
- `${#wdesc[@]}` = balanced
- `))` = 2 closes

Balanced. 

Now, is there any other place with this issue? Let me check all `$(( ))` usages:
- Line 77: `daily=$((10#$daily))` — `$((` + `10#$daily` + `))`. Balanced. Good.
- Line 78, 79: same. Good.
- Line 153: `for ((k=0; k<daily && k<${#sorted_idx[@]}; k++))` — this is a C-style for loop `(( ... ))`. `$((` no, it's `((`. Let me count: `((k=0; k<daily && k<${#sorted_idx[@]}; k++))`. Opens `((`, then `${#sorted_idx[@]}` balanced, then `))`. Balanced. Good.
- Line 163, 181: the buggy ones.
- Line 201: `kept=$((kept+1))` — balanced.
- Line 204: `deleted=$((deleted+1))` — balanced.

So only lines 163 and 181 need fixing.

Wait, but the error was at line 187. Let me reconsider. When bash hits line 163 with unbalanced parens, it would show a continuation prompt and keep reading. It would read lines 164, 165, ... until EOF. Then report "unexpected EOF while looking for matching `)`" at the last line read. But the error says line 187.

Hmm, that doesn't quite match. Unless bash reads the whole compound command. Actually, when bash is reading a script and encounters an incomplete command, it reads until it can complete. For `wlimit=$(( ... ))`, it reads until it finds the matching `)`. 

But wait — actually bash reads input in "chunks". For a script file, it reads line by line but a single logical command can span multiple lines. When it hits `wlimit=$(( weekly < ${#wdesc[@]} ? weekly : ${#wdesc[@] })`, the command isn't complete (unbalanced parens), so bash continues reading the next line as part of the same command. It keeps reading until it finds a matching `)` or EOF.

So it would read line 164 onwards. Line 164 is `for ((w=0; w<wlimit; w++)); do`. This has `((` and `))` — balanced. Then line 165 `tw="${wdesc[$w]}"` — no parens. Line 166 `for i in "${sorted_idx[@]}"; do` — no parens. ... continuing until EOF. At EOF, bash reports the error. The line number reported would be... the last line? But it says 187.

Hmm, actually maybe bash reports the line where it detected EOF. Let me not overthink. The fix is clear: add the missing `)`.

Actually, wait. Let me reconsider. Maybe bash does report the line where the unmatched paren is expected to close. Actually, the error message format is "line N: unexpected EOF while looking for matching `)`" where N is typically the line where the search started or where EOF was. Different bash versions report differently.

Regardless, the fix is to balance the parens. Let me apply it.

Actually, let me reconsider — maybe I should just simplify those lines to avoid the ternary entirely, making the code more robust:

```bash
if (( ${#wdesc[@]} < weekly )); then
    wlimit=${#wdesc[@]}
else
    wlimit=weekly
fi
```

That's clearer and avoids the paren issue. But the ternary fix is fine too. Let me use the ternary fix since it's minimal, but actually let me use the if/else to be safe and clear.

Hmm, actually, let me reconsider. The simplest fix is just adding the paren. But to be safe against any other parsing issues, let me rewrite those blocks cleanly.

Actually, let me just fix the two lines. That's the minimal change.

Let me also double check: are there other issues? The tests that failed all show "status 2" with the EOF error, except test 9 which shows `[ "$status" -eq 0 ]` failed — that's because the script errored out (status 2 instead of 0). And test 12 "invalid usage is refused" passed. So the only real bug is the paren issue causing the script to never run properly.

Wait, but if the script has a syntax error at parse time, it would fail for ALL tests. And indeed all tests except 12 failed. Test 12 tests invalid usage, which... hmm, but if the script has a syntax error, even the invalid usage test would fail. Unless the syntax error is only reached at runtime.

Actually, the paren issue is a runtime parse issue, not a top-level syntax error. Bash parses the script incrementally. The `while` loop at the top is parsed and executed first. Then the validation. Then... the script reaches line 163 inside the loop over groups. If there are no groups, the loop body never executes, so line 163 is never parsed!

Wait, that's interesting. Bash parses compound commands as it executes them. A `for ... do ... done` loop is parsed when encountered. But the body is parsed line by line as execution proceeds? Actually, bash reads and executes commands one at a time. For a loop, it reads the whole loop structure first (the `for ... done`), then executes the body.

Hmm, actually bash reads input in a way that it reads a complete command, executes it, then reads the next. For a `for` loop, it reads from `for` to `done` as one unit, then executes.

But the issue is: the `for name in "${!group_indices[@]}"` loop. If `group_indices` is empty, the loop body never executes. But bash still needs to parse the loop structure (from `for` to `done`) before it knows whether to execute the body.

Wait, no. Bash reads the `for` statement, including the body up to `done`, as a single command. It parses this whole thing. If there's a syntax error anywhere in the body, it's caught at parse time, before execution.

So if line 163 has a syntax error, bash would catch it when parsing the `for name ... done` loop, regardless of whether the loop executes. Hence ALL tests fail (except test 12 which... hmm).

Wait, but test 12 passed. Let me reconsider. Test 12 is "invalid usage is refused and deletes nothing". If the script has a syntax error, running it would produce the EOF error and exit with status 2 (I think syntax errors cause exit status 2 or 1). Let me check: when bash encounters a parse error, it prints the error and exits with status 2 (for the whole script invocation). So test 12 which checks for status 2 would still pass!

Yes! That explains it. Test 12 checks that invalid usage results in status 2. The syntax error also results in status 2. So test 12 passes coincidentally.

And all other tests fail because the script never runs correctly (status 2 instead of 0, and no output).

So the fix is definitely the paren issue. Let me fix lines 163 and 181.

Let me apply the fix. I'll rewrite the two lines with proper parentheses.

Actually, let me reconsider and just rewrite the whole script cleanly to be safe, fixing the parens.

Let me finalize the corrected script.

Actually, I realize I should double-check: is the ternary even valid in `$(( ))`? Yes, `$(( a < b ? a : b ))` is valid arithmetic. The issue was purely the missing `)`.

Let me write the corrected lines:
```bash
wlimit=$(( weekly < ${#wdesc[@]} ? weekly : ${#wdesc[@]} ))
```
```bash
mlimit=$(( monthly < ${#mdesc[@]} ? monthly : ${#mdesc[@]} ))
```

Let me now produce the full corrected script.

Actually, let me reconsider whether there are any other subtle bugs that might cause test failures after fixing the parens. Let me re-examine the logic.

Test 2: "weekly uses ISO weeks, also across the year boundary". Tests weekly grouping across year boundary. My logic: collect weeks per group, sort unique descending, keep newest of each of the N most recent weeks. Should work.

Test 3: "monthly skips empty months without counting them". My logic collects distinct months present, sorts descending, keeps N. Empty months aren't counted. Good.

Test 4: "rules are combined as a union". Union of daily, weekly, monthly. I set keep=1 for each rule's selections. Union. Good.

Test 5: "each name is its own group, even when one is a prefix of another". Grouping by exact name. `db` and `db_eu` are different keys. Good.

Test 6: "names with spaces, glob characters, leading dash and dot". My regex captures name as `.*`. For `*_2026-01-01.tar.gz`, name=`*`. For `-rf_2026-01-01.tar.gz`, name=`-rf`. Good. And I handle them as array elements and assoc array keys properly (quoted). Good.

Test 7: "other files, directories and impossible dates are never touched". `find -maxdepth 1 -type f` excludes directories. Impossible dates like `2026-02-30` fail the `date` validation. Good.

Test 8: "dry run prints the same and deletes nothing". dry_run skips deletion. Good.

Test 9: "numbers with leading zeros are decimal". `10#` handles this. Good.

Test 10: "empty directory". No snapshots, prints `kept 0, deleted 0`. Good.

Test 11: "DIR after -- may start with a dash". `--` handling collects remaining as dirs. Good.

Test 12: passed.

So the only bug is the paren issue. Let me fix it.

Wait, let me also double-check the `read -r -a idxs <<<"${group_indices[$name]}"`. The group_indices value is space-separated indices like "0 3 5". `read -a` splits on IFS (whitespace) into array. Good. But what if there are no indices? That can't happen since we only add to group_indices when there's at least one.

Also, `mapfile -t sorted_lines < <(...)` — reads sorted lines. Each line is `date\tindex`. Then `sorted_idx+=("${line##*$'\t'}")` extracts the index after the last tab. Good.

Hmm, one concern: `sort -r` on `date\tindex` lines. Sorting by the whole line descending. Since date is first and formatted as YYYY-MM-DD, lexicographic sort = chronological sort. Descending = newest first. Good. The index part doesn't affect ordering since dates are unique within a group (can two snapshots have the same date? The filename includes the date, so within a group, each date appears at most once). Good.

Actually wait, could two snapshots in the same group have the same date? The name is the same, and the date is part of the filename. So `db_2026-01-01.tar.gz` — only one such file. So dates are unique within a group. Good.

Let me also verify the weekly logic more carefully. For each of the N most recent distinct weeks, keep the newest snapshot in that week. I sort sorted_idx (newest first) and for each target week, find the first (newest) snapshot whose week matches. Good.

But there's a subtle issue: I iterate `for i in "${sorted_idx[@]}"` and break on first match. Since sorted_idx is newest-first, the first match is the newest. Good.

Alright, the logic is sound. Let me just fix the parens.

Let me also reconsider: the `wlimit` and `mlimit` — I cap at the number of distinct weeks/months. Then loop `for ((w=0; w<wlimit; w++))`. Good.

Let me write the final corrected script.

One more thing: let me make sure the `mapfile -d ''` works. `mapfile -d '' -t sorted_names` reads null-delimited. Good for Bash 5.

Let me finalize.

Actually, let me reconsider the output sorting once more. I build `status_by_name` assoc array, then sort basenames null-delimited, then print. This handles any characters in names. Good.

But wait, there's a subtle issue with assoc array keys and special characters. If a basename contains `]` or other chars, does the assoc array lookup work? Let me think. `status_by_name["${bases[$i]}"]="keep"` — the key is the quoted expansion, so it's literal. Lookup `status_by_name["$bn"]` — also literal. Bash assoc array keys can contain almost any character. Good.

Actually, there's one potential issue: if a basename contains a `]`... no, that's fine for assoc arrays. The key is taken literally when quoted.

OK let me finalize.

Let me write out the complete corrected file.