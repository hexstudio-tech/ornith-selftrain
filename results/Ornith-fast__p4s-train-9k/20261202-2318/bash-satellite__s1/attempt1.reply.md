Looking at this task, I need to rebuild a binary tree from pre-order and in-order traversals, then output the reconstructed tree's pre-order traversal.

**Algorithm:** The first element of pre-order is the root. Finding it in the in-order traversal splits it into left/right subtrees. The left subtree size (from in-order) tells me how to split the pre-order. Recurse on each.

I also need to validate: equal lengths and identical element sets.

Let me verify my logic against the examples:
- `[a i x f r]` / `[i a f x r]` → root `a`, left-in `[i]`, right-in `[f x r]` → reconstructs to `[a i x f r]` ✓
- Empty tree → `[]` ✓
- Mismatched lengths/contents → non-zero exit ✓

Here's my complete solution:

satellite.sh
```bash
#!/usr/bin/env bash

# Rebuild a binary tree from pre-order and in-order traversals,
# then output the reconstructed tree's pre-order traversal.

declare -a RESULT

# Join array elements with single spaces.
join() {
  local out=""
  local first=1
  local x
  for x in "$@"; do
    if [ "$first" -eq 1 ]; then
      out="$x"
      first=0
    else
      out="$out $x"
    fi
  done
  printf '%s' "$out"
}

# Recursively collect the pre-order traversal of the reconstructed tree.
# $1 = space-separated pre-order of current subtree
# $2 = space-separated in-order of current subtree
collect_preorder() {
  local pre="$1"
  local in="$2"

  if [ -z "$pre" ]; then
    return
  fi

  # First element of pre-order is the root.
  local root="${pre%% *}"
  RESULT+=("$root")

  # Split in-order into left and right subtrees around the root.
  local in_arr=()
  read -a in_arr <<< "$in"

  local left_in=()
  local right_in=()
  local after_root=0
  local i
  for i in "${in_arr[@]}"; do
    if [ "$after_root" -eq 1 ]; then
      right_in+=("$i")
    fi
    if [ "$i" = "$root" ]; then
      after_root=1
    else
      left_in+=("$i")
    fi
  done

  local left_count=${#left_in[@]}

  # Split pre-order: root, then left subtree (left_count items), then right.
  local pre_arr=()
  read -a pre_arr <<< "$pre"

  local left_pre=()
  local right_pre=()
  local count=0
  for i in "${pre_arr[@]}"; do
    if [ "$count" -eq 0 ]; then
      count=$((count + 1))
      continue
    fi
    if [ "$count" -le "$left_count" ]; then
      left_pre+=("$i")
    else
      right_pre+=("$i")
    fi
    count=$((count + 1))
  done

  collect_preorder "$(join "${left_pre[@]}")" "$(join "${left_in[@]}")"
  collect_preorder "$(join "${right_pre[@]}")" "$(join "${right_in[@]}")"
}

main() {
  local pre_str="$1"
  local in_str="$2"

  # Strip surrounding brackets.
  pre_str="${pre_str#[}"
  pre_str="${pre_str%]}"
  in_str="${in_str#[}"
  in_str="${in_str%]}"

  local pre=()
  local in_order=()
  read -a pre <<< "$pre_str"
  read -a in_order <<< "$in_str"

  # Both traversals must have the same length.
  if [ "${#pre[@]}" -ne "${#in_order[@]}" ]; then
    echo "traversals must have the same length"
    exit 1
  fi

  # Both traversals must contain the same set of elements.
  if [ "${#pre[@]}" -gt 0 ]; then
    local pre_sorted in_sorted
    pre_sorted=$(printf '%s\n' "${pre[@]}" | sort)
    in_sorted=$(printf '%s\n' "${in_order[@]}" | sort)
    if [ "$pre_sorted" != "$in_sorted" ]; then
      echo "traversals must have the same elements"
      exit 1
    fi
  fi

  # Empty tree.
  if [ "${#pre[@]}" -eq 0 ]; then
    echo "[]"
    return
  fi

  RESULT=()
  collect_preorder "$(join "${pre[@]}")" "$(join "${in_order[@]}")"

  echo "[$(join "${RESULT[@]}")]"
}

main "$@"
```