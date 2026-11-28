Let me analyze the failing tests. The error is:

```
Call log:
    - waiting for getByRole('button', { name: 'Age', exact: true })
    > 76 |   await page.getByRole('button', { name: 'Age', exact: true }).click();
```

So the test is trying to find a button with name "Age" but it can't find it. Why? Because my CSS adds a sort direction arrow after the button text:

```css
thead th[aria-sort="ascending"] button::after {
  content: " \2191";
}

thead th[aria-sort="descending"] button::after {
  content: " \2193";
}
```

Wait, but the error says "waiting for getByRole('button', { name: 'Age', exact: true })". This means the button's accessible name is no longer "Age" — it's now "Age ↑" because the `::after` content is included in the accessible name computation.

Actually, `::after` content is normally included in the accessible name for buttons. So when the Age column is sorted ascending, the button text becomes "Age ↑", and `getByRole('button', { name: 'Age', exact: true })` fails because the name is now "Age ↑".

That's the bug! The arrow in `::after` modifies the accessible name of the button. When the test clicks "Age" the first time, it works (name is "Age"). Then the aria-sort becomes "ascending", so the name becomes "Age ↑". Then it tries to click "Age" again but the name is "Age ↑", so it times out.

I need to fix this. The aria-sort arrow should not affect the button's accessible name.

Options:
1. Use a visually-hidden span inside the button for the arrow, but then the accessible name would be "Age ↑" too.
2. Put the arrow outside the button. But the requirement says each `<th>` contains a `<button>` with that text. So the button should only contain the column text.
3. Use `aria-label` on the button to override the accessible name. E.g., `aria-label="Age"`. But then screen readers would read "Age" always, which is fine. Actually, wait — the aria-sort is on the `<th>`, not the button, so screen readers reading the th would announce the sort state. The button's accessible name being "Age" is what we want.

Actually, the cleanest fix is to move the arrow indicator outside the button, OR use `aria-label` on the button.

Let me think about what's the best approach. The requirement says:
- "each containing a `<button>` with that text" — so the button text should be "Name", "Age", "City".
- "The sorted column's `<th>` has `aria-sort="ascending"` or `aria-sort="descending"`"

So the aria-sort is on the th. The arrow indicator is a nice-to-have visual but it's breaking the accessible name.

Best fix: Move the sort arrow to be outside the button, inside the th. But then the HTML structure would be `<th><button>Name</button><span class="arrow">↑</span></th>`. That's fine — the th contains the button, and the arrow is a separate visual element.

Alternatively, use `aria-label="Age"` on the button so the accessible name stays "Age" regardless of the arrow. But that might be considered hacky, and the visible text should still show the arrow.

Actually, let me reconsider. The test uses `getByRole('button', { name: 'Age', exact: true })`. This checks the accessible name of the button. If I add `aria-label="Age"` to the button, the accessible name becomes "Age" (aria-label overrides), so the test would pass. But is that good practice? The button has visible text "Age" and aria-label "Age" — that's redundant but consistent.

Hmm, but actually a cleaner approach that's also accessible: keep the arrow as a separate element outside the button. Let me do that.

Actually, let me reconsider the whole approach. Let me put the arrow indicator outside the button:

```html
<th scope="col">
  <button type="button" data-sort="name">Name</button>
  <span class="sort-indicator" aria-hidden="true"></span>
</th>
```

Wait, but aria-sort on the th already communicates the sort state to assistive tech. So the visible arrow is just a visual aid. I could add `aria-hidden="true"` to the arrow span for good measure.

Then in CSS:
```css
thead th[aria-sort="ascending"] .sort-indicator::before {
  content: " \2191";
}
thead th[aria-sort="descending"] .sort-indicator::before {
  content: " \2193";
}
```

This way the button's accessible name stays "Age" always. 

But wait, there's another issue. Let me re-read the test failures:

1. `sort by age numeric asc/desc with aria-sort` — failed
2. `sort by city is stable, then switch to name` — failed
3. `filter by name or city, keeps sort, resets page` — failed (timeout)

All three involve clicking the "Age" button after it's been sorted. The common issue is the accessible name change due to `::after` content.

Let me verify: In test 1, they click Age to sort ascending, then check aria-sort. Then maybe click again. Let me think... Actually the timeout in test 3 is at line 76 which is the second click of Age. So yes, the issue is that after the first click, the button name changes.

Actually wait, let me reconsider. Does `::after` content affect the accessible name of a button? Yes, for most elements, generated content (`::before`/`::after`) is included in the accessible name computation. So "Age ↑" would be the accessible name.

So the fix is to not put the arrow inside the button. Let me move it out.

Let me also double check: are there other potential issues? Let me think about the aria-sort values. The requirement says:
"The sorted column's `<th>` has `aria-sort="ascending"` or `aria-sort="descending"`; the other `<th>` have no `aria-sort` or `aria-sort="none"`."

I set `aria-sort="none"` for non-sorted columns. That's allowed. Good.

Now let me reconsider — maybe the tests check that non-sorted th have NO aria-sort attribute (not "none"). Let me re-read: "the other `<th>` have no `aria-sort` or `aria-sort="none"`." So both are acceptable. I'll keep "none" but actually, to be safe, maybe I should just set it to "none" or remove it. Let me keep "none" since it's explicitly allowed.

Hmm, wait. Let me reconsider. Actually there might be a subtle issue. Let me think about whether the aria-sort="none" on non-sorted columns could cause an accessibility violation. Some axe rules check aria-sort. Actually, aria-sort="none" is valid. Let me not worry.

Now, the main fix is the accessible name issue. Let me restructure.

Actually, let me reconsider whether I even need the visual arrows. They're nice but not required. However, removing them entirely would be simplest and safest. But the requirement doesn't ask for arrows, so I could just remove them. But keeping a visual indicator is good UX. Let me keep it but move it outside the button.

Let me rewrite the CSS and HTML.

New HTML:
```html
<thead>
  <tr>
    <th scope="col">
      <button type="button" data-sort="name">Name</button>
      <span class="sort-indicator" aria-hidden="true"></span>
    </th>
    <th scope="col">
      <button type="button" data-sort="age">Age</button>
      <span class="sort-indicator" aria-hidden="true"></span>
    </th>
    <th scope="col">
      <button type="button" data-sort="city">City</button>
      <span class="sort-indicator" aria-hidden="true"></span>
    </th>
  </tr>
</thead>
```

New CSS:
```css
thead th {
  ...
  white-space: nowrap;
}

thead th[aria-sort="ascending"] .sort-indicator::before {
  content: " \2191";
}

thead th[aria-sort="descending"] .sort-indicator::before {
  content: " \2193";
}
```

Wait, but `aria-sort="none"` is set on non-sorted columns. So the selector `thead th[aria-sort="ascending"]` only matches sorted-ascending. Good. But I should make sure the arrow doesn't show for "none" or "descending" incorrectly. The selectors are specific enough.

Actually, let me reconsider. When a column has aria-sort="none", neither selector matches, so no arrow. Good.

Hmm, but wait — there's a concern. What if the test checks that the button's accessible name includes the arrow for the sorted column? No, the test uses `exact: true` and expects "Age", so it wants just "Age". So removing the arrow from the button name is correct.

Let me also reconsider: the test `sort by city is stable, then switch to name`. Let me think about what it does:
- Click City (sort ascending by city, stable)
- Check order is stable
- Click Name (switch sort key to name)
- Check order

When clicking City first, aria-sort becomes "ascending" on city th. The arrow moves to the city indicator, not the city button. So city button name stays "City". Good.

Then clicking Name — the test might click Name button. Its name is "Name". Good.

OK so the fix is solid. Let me also double-check the stable sort logic.

For stable sort, I use `_index` as tiebreaker. When sorting by city, equal cities keep original order. Good. When switching to name, all names are unique in the data, so no tiebreaker needed, but it's fine.

Let me verify the age sort. Ages in data: 41, 30, 46, 62, 24, 25, 73, 55, 27, 44, 58, 75, 53, 34, 23, 26, 48, 47, 74, 36, 64, 56, 63, 68, 28. All unique. Good.

Now let me reconsider the test "sort by age numeric asc/desc with aria-sort". It clicks Age, checks aria-sort ascending, checks order, clicks again, checks aria-sort descending, checks order. With my fix, the button name stays "Age" so clicks work.

Let me now also reconsider: is there any issue with the initial render? Initially state.sortKey is null, so updateAriaSort sets all to "none". Good.

Wait, actually, let me reconsider whether setting aria-sort="none" on all initially could be an issue. The requirement says non-sorted columns can have no aria-sort or "none". Initially nothing is sorted, so "none" is fine.

Let me also verify the filter test. Test 66:
```js
await page.getByRole('button', { name: 'Age', exact: true }).click();  // sort ascending
await page.getByRole('button', { name: 'Age', exact: true }).click();  // sort descending (this times out)
await page.locator('#filter').fill('an');
```

With my fix, both clicks work because button name is always "Age". Good.

Now, let me make sure I don't break the other passing tests. The 4 passing tests probably include: initial render, pagination, no results, accessibility. Let me make sure my changes don't break those.

The accessibility test (test 93) passed already. Let me make sure my changes don't introduce violations. The `aria-hidden="true"` on the sort indicator is good. The arrows are visual only.

Actually, wait. Let me reconsider the accessibility. The sort indicator span with aria-hidden=true and ::before content — that's fine. But let me make sure the button still has a clear accessible name. Yes, "Name"/"Age"/"City".

Hmm, but one concern: when aria-sort is set on the th, screen readers announce the column as sortable with sort state. The button inside is the control. This is the standard pattern. Good.

Let me also think: should the th have `scope="col"` and the button inside? Yes, requirement says so.

Now let me also reconsider — do I need to handle the case where clicking a button that's already sorted should toggle? Yes, my sortBy does that.

Let me also reconsider pagination edge cases. When filtering results in fewer than 10 rows, totalPages = 1, both prev and next disabled. Good. When filtering results in 0 rows, I show "No results" and pageInfo = "Page 1 of 1". Good.

Wait, let me check: when data.length === 0, totalPages = Math.max(1, Math.ceil(0/10)) = Math.max(1, 0) = 1. pageInfo = "Page 1 of 1". Good. And pageData is empty, so "No results" row shows. Good.

Now, let me reconsider the "no results" test. It probably fills filter with something that matches nothing, then checks tbody has a single row with text "No results" and pageInfo "Page 1 of 1". My implementation does this. Good.

Let me now write the final files.

Actually, let me reconsider one more time about the arrow approach vs aria-label. There's a subtle accessibility consideration: if I keep the arrow as a separate span with aria-hidden, and the th has aria-sort, that's clean. Let me go with moving it outside.

But actually, wait. Let me reconsider whether the test might check for the presence of the arrow indicator or the aria-sort. The requirement explicitly mentions aria-sort, so tests likely check aria-sort attribute on th. My code sets that correctly.

Let me also reconsider: the test might check that the sorted th has aria-sort and the arrow. But since I moved the arrow outside, the aria-sort is still on the th. Good.

Let me finalize. I'll update index.html (add sort-indicator spans) and style.css (move arrows to sort-indicator). app.js doesn't need changes since the logic is fine.

Wait, actually, let me reconsider app.js updateAriaSort. It iterates ths and sets aria-sort based on data-sort matching sortKey. That's fine. No change needed.

Let me write the final code.

Actually, let me reconsider — should I keep the `::after` approach but with aria-label on the button? That would be a smaller change. But moving outside is cleaner and avoids any accessible name issues. Let me go with moving outside.

Hmm, but there's a concern: what if the test checks that the button contains the arrow or something? Unlikely. The requirement says button has "that text" (Name/Age/City). So button should just have the text. Moving arrow outside is correct.

Let me also double check the CSS for the sort indicator. I'll use ::before on the span. Or I could put the arrow directly. Let me use a clean approach.

Actually, simpler: I can keep the arrow inside the button but use aria-label to override the accessible name. But that's less clean. Let me move outside.

Let me write it:

index.html thead:
```html
<thead>
  <tr>
    <th scope="col">
      <button type="button" data-sort="name">Name</button>
      <span class="sort-indicator" aria-hidden="true"></span>
    </th>
    <th scope="col">
      <button type="button" data-sort="age">Age</button>
      <span class="sort-indicator" aria-hidden="true"></span>
    </th>
    <th scope="col">
      <button type="button" data-sort="city">City</button>
      <span class="sort-indicator" aria-hidden="true"></span>
    </th>
  </tr>
</thead>
```

style.css:
```css
thead th[aria-sort="ascending"] .sort-indicator::before {
  content: "\2191";
}

thead th[aria-sort="descending"] .sort-indicator::before {
  content: "\2193";
}
```

And remove the old `::after` rules from button.

Let me also add some styling for the sort-indicator to align nicely. Actually, since it's ::before with content, I just need the span to be inline. Let me add a small margin.

Let me finalize all files.

Let me reconsider the CSS for the sort indicator. I want it to appear right after the button text. Since the span is block-level by default? No, span is inline. But I put it after the button in the th. The button is inline-block/inline. The span is inline. So they'll be on the same line. Good.

Actually, buttons are display:inline-block by default, so they don't wrap. The span after will be on the same line. Good.

Let me add:
```css
.sort-indicator {
  margin-left: 0.25rem;
}
```

Now, the arrow content "\2191" (↑) and "\2193" (↓). In CSS, I need to be careful with escaping. In a CSS string, "\2191" is fine. Let me use that.

Let me write the final complete files.

Let me reconsider whether there are any other issues. The tests that failed were all about the accessible name. Let me make sure my fix addresses all three.

Test 1 (sort by age): Click Age (asc), verify aria-sort, verify order. Click Age (desc), verify aria-sort, verify order. With fix, button name stays "Age". ✓

Test 2 (stable sort by city then name): Click City (asc), verify stable order. Click Name, verify order. With fix, button names stay "City" and "Name". ✓

Test 3 (filter): Click Age (asc), Click Age (desc), fill filter. With fix, both clicks work. ✓

Great. Let me write the final files.

One more consideration: I should make sure the sort indicator doesn't accidentally become part of the th's accessible name in a way that breaks things. Since it's aria-hidden, it won't. And it's not a button. Good.

Also, I should double-check: the requirement says "each containing a `<button>` with that text". So the th contains a button with text Name/Age/City. My structure has the button AND a span inside the th. The th still "contains a button with that text". The extra span is fine. ✓

Alright, finalizing.

Let me write clean, complete files.

Actually, let me reconsider whether I should keep aria-sort="none" or omit it. The axe-core accessibility test passed with "none" currently. But let me think — could the accessibility test be sensitive to aria-sort values? axe has a rule `aria-allowed-attr` and checks aria-sort is valid. aria-sort="none" is valid. So it's fine. I'll keep "none".

Hmm, but actually, wait. Let me reconsider. The accessibility test passed in the original run (test 93 passed). So my current aria-sort approach is fine. I just need to fix the accessible name issue. Let me keep everything else the same.

Let me write the final files now. I'll update index.html and style.css. app.js stays the same.

Actually, let me reconsider — do I even need to modify app.js? No, the logic is correct. Only the HTML/CSS need the restructure.

Let me produce the final answer.

Let me reconsider the CSS `::before` content escaping. In the original I used `" \2191"` (with a leading space and single quotes). Let me keep single quotes and a leading space: `content: " \2191";`. That works in CSS.

Final style.css sort indicator rules:
```css
thead th[aria-sort="ascending"] .sort-indicator::before {
  content: " \2191";
}

thead th[aria-sort="descending"] .sort-indicator::before {
  content: " \2193";
}
```

And I need to remove the old button `::after` rules.

Let me write everything out completely.