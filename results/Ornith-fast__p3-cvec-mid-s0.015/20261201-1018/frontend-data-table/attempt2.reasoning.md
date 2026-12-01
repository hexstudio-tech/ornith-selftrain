Let me analyze the failing tests. The key error is:

```
    Error: locator.click: Test timeout of 20000ms exceeded.
    Call log:
      - waiting for getByRole('button', { name: 'Age', exact: true })
```

This is a critical clue. The test is trying to click a button with name 'Age', but it can't find it. This suggests that after sorting, the button text changes.

Wait, I added `::after` pseudo-elements with arrows (▲/▼) to the buttons. The button's accessible name would be "Age ▲" or "Age ▼", not "Age". So `getByRole('button', { name: 'Age', exact: true })` fails because the accessible name is now "Age ▲".

That's the bug! The sort arrows are appended to the button's accessible name via `::after`, which breaks the exact text match.

Let me fix this. I should move the sort indicator OUTSIDE the button, or put it on the `<th>` instead.

Let me put the arrows on the `<th>` element itself, not the button. That way the button keeps its clean "Name"/"Age"/"City" accessible name.

Let me update the CSS:

```css
th[aria-sort="ascending"]::after {
  content: " ▲";
  margin-left: 0.35rem;
}

th[aria-sort="descending"]::after {
  content: " ▼";
  margin-left: 0.35rem;
}
```

And remove the button-based arrows.

Let me double check the other failing tests:
- sort by age numeric asc/desc with aria-sort
- sort by city is stable, then switch to name
- filter by name or city, keeps sort, resets page

All three involve clicking buttons after some state change, so they'd all fail due to the accessible name issue.

Let me verify: In the first test "sort by age numeric asc/desc with aria-sort", it probably:
1. Clicks Age button (asc)
2. Clicks Age button again (desc)

After first click, button name becomes "Age ▲", so second click fails.

In "filter by name or city, keeps sort, resets page":
1. Click Age (asc)
2. Click Age (desc) - fails here because name is now "Age ▼"

Yes, that's the issue.

Let me also reconsider the "stable sort" test:
- sort by city (asc)
- check stability
- switch to name

After sorting by city, the City button becomes "City ▲". If the test then checks the table content, that's fine. Then switches to name - clicks Name button. But wait, the test does `getByRole('button', { name: 'Age', exact: true })` in the filter test.

Actually the stable sort test might click the City button and then the Name button. Clicking City first is fine (name "City"), then switching to Name - clicking Name button (name "Name") is fine. But if it needs to click City again or something... Let me think.

Actually the error shown is only for the filter test at line 76. But the stable sort test also failed. Let me think about what could go wrong there.

For "sort by city is stable, then switch to name":
1. Click City button → sorts by city asc. City button name = "City ▲"
2. Verify stability (check row order)
3. Switch to name → click Name button → sorts by name.

Hmm, clicking Name button should work since its name is "Name". Unless the test clicks City button twice (to toggle to descending), which would fail on second click.

Actually, let me reconsider. The test might do:
1. Click City (asc)
2. Check stable order
3. Click City again (desc) — this would fail because name is "City ▼"
4. Click Name

Or it might just switch to name directly. Either way, the arrow-in-button is the root cause.

Let me also make sure I handle the case where the button text is exactly matched. With arrows on `<th>`, buttons keep clean names.

Let me also double-check: are there any other issues? Let me re-read the requirements.

Actually, let me reconsider whether the arrow should be inside a span or on the th. Putting it on the th as `::after` is cleanest. The accessible name of the button stays "Name"/"Age"/"City".

But wait — will the arrow on the th affect anything else? The th accessible name isn't used by tests typically. Let me check the aria-sort test. It probably checks `aria-sort` attribute values, not the th name. So that's fine.

Let me also verify the contrast for the disabled buttons. `#4a525b` is a medium-dark gray. White text on `#4a525b`:
- `#4a525b` → RGB (74, 82, 91)
- Relative luminance: Let me compute.
  - R: 74/255 = 0.2902 → ((0.2902+0.055)/1.055)^2.4 = (0.3272)^2.4. Let me compute: ln(0.3272) = -1.117, ×2.4 = -2.681, e^-2.681 = 0.0685
  - G: 82/255 = 0.3216 → ((0.3216+0.055)/1.055)^2.4 = (0.3570)^2.4. ln(0.3570)=-1.030, ×2.4=-2.472, e^-2.472=0.0843
  - B: 91/255 = 0.3569 → ((0.3569+0.055)/1.055)^2.4 = (0.3904)^2.4. ln(0.3904)=-0.9405, ×2.4=-2.257, e^-2.257=0.1047
  - L = 0.2126×0.0685 + 0.7152×0.0843 + 0.0722×0.1047 = 0.01456 + 0.06030 + 0.00756 = 0.08242
- White luminance = 1.0
- Contrast = (1.0 + 0.05)/(0.08242 + 0.05) = 1.05/0.13242 = 7.93

That's above 4.5:1, so it passes AA for normal text. Good. Actually for disabled buttons, it's still readable.

Actually, let me reconsider — the contrast requirement is about not having violations. 7.93:1 is fine.

Now the accent button `#0b4a8c` with white text:
- RGB (11, 74, 140)
- R: 11/255 = 0.0431 → below 0.03928, so linearize: 0.0431/10.55 = 0.004085
- G: 74/255 = 0.2902 → ((0.2902+0.055)/1.055)^2.4 = 0.0685 (computed above)
- B: 140/255 = 0.5490 → ((0.5490+0.055)/1.055)^2.4 = (0.5725)^2.4. ln(0.5725)=-0.5578, ×2.4=-1.339, e^-1.339=0.2621
- L = 0.2126×0.004085 + 0.7152×0.0685 + 0.0722×0.2621 = 0.000868 + 0.048996 + 0.018924 = 0.068788
- Contrast = (1.05)/(0.068788+0.05) = 1.05/0.118788 = 8.84

Good, above 4.5:1.

Now let me focus on the main fix: moving arrows off the button.

Let me rewrite the CSS arrow section:

```css
/* Sort-direction arrows (on the th, not the button, so the button keeps a clean name) */
th[aria-sort="ascending"]::after {
  content: " ▲";
  margin-left: 0.35rem;
}

th[aria-sort="descending"]::after {
  content: " ▼";
  margin-left: 0.35rem;
}
```

Remove:
```css
th[aria-sort="ascending"] button::after {
  content: "\25B2";
  margin-left: 0.35rem;
}

th[aria-sort="descending"] button::after {
  content: "\25BC";
  margin-left: 0.35rem;
}
```

That's the key change. Let me verify the rest of the logic is correct.

Actually, wait. Let me reconsider the stable sort requirement more carefully.

"For equal values (e.g. same city) keep the original data order (stable sort)."

My `currentRows` does:
```js
var filtered = data.filter(matchesFilter); // preserves original order
if (state.sortKey) {
  filtered.sort(compare);
}
```

`Array.prototype.sort` in modern engines (V8, JavaScriptCore) is stable, so equal elements preserve their order in `filtered`, which is the original data order. Good.

Now let me reconsider the filter test that timed out. The issue is purely the button name. Once I fix the arrow, it should work.

But wait, let me reconsider — is there any chance the test uses `getByRole('button', { name: 'Age', exact: true })` and my button text is "Age"? Yes, the button contains just "Age" text. With the arrow on the th (not the button), the button's accessible name is "Age". 

Let me also double check: the button is `<button type="button" data-sort="age">Age</button>`. The accessible name is "Age". Good.

Now, one more consideration: the test "filter by name or city, keeps sort, resets page" at line 76:
```
75 | await page.getByRole('button', { name: 'Age', exact: true }).click();
76 | await page.getByRole('button', { name: 'Age', exact: true }).click();
```
After first click, sortKey='age', sortDir=1. Button name is now "Age ▲" (with old code) → second click fails. With fix, button name stays "Age" → works.

Let me also verify the aria-sort test. It likely checks:
- After sorting by age asc: `aria-sort="ascending"` on Age th.
- After sorting by age desc: `aria-sort="descending"`.
- Other th have no aria-sort or aria-sort="none".

My code sets `aria-sort` on the active th and removes it from others. Good.

Let me reconsider: "the other `<th>` have no `aria-sort` or `aria-sort="none"`". I remove aria-sort entirely. That satisfies "no aria-sort". Good.

Now let me also think about whether the test checks that filtering keeps sort. In the filter test, after setting up sort by age desc, it filters by 'an' and checks the rows are sorted by age desc and filtered. My code preserves sortKey during filtering (I only reset page). Good.

Let me reconsider "resets page" — after filtering, page goes to 1. Good.

Let me finalize. I'll rewrite style.css with the arrow fix, and keep index.html and app.js essentially the same (though I could leave them as-is since only CSS needs the fix). Actually, I only need to change style.css. But the instructions say "Reply with the COMPLETE new content of every file you change." I only changed style.css. But let me reconsider if there are any other issues.

Actually, let me reconsider the disabled button contrast more carefully, since there's an accessibility test. The accessibility test is likely axe-core checking WCAG 2.1 AA. Let me think about potential issues:

1. Color contrast — computed above, all pass.
2. The `aria-sort` — axe might check that aria-sort is valid. Values "ascending", "descending", "none", "ascending,descending", "none,ascending" are valid. I use "ascending"/"descending". Good.
3. The filter input has a label. Good.
4. Buttons have text. Good.

Wait, one potential issue: axe-core might complain about the `::after` content if it creates issues, but that's fine.

Another consideration: the "No results" row. When there are no results, I render a single `<td>` with colspan=3 and text "No results". The page-info shows "Page 1 of 1". Good.

Hmm, but let me reconsider — is there a concern that axe would flag the disabled buttons? No, disabled buttons aren't checked for contrast typically.

Let me reconsider the focus-visible outline. It's fine.

Actually, let me reconsider one thing about the accessibility test. It might check that all interactive elements have sufficient contrast, that there are no missing alt texts (none here), proper heading order (h1), etc. Should be fine.

Let me also reconsider: the test might check that the table has a `<caption>`. Yes, I have it.

Now, let me reconsider whether there might be an issue with the way I compute totalPages when there are 0 rows. `Math.max(1, Math.ceil(0/10)) = Math.max(1, 0) = 1`. Good. pageInfo = "Page 1 of 1". Good.

Let me also reconsider the "no results" filter. The test filters by something with no matches, e.g. "zzz". filtered is empty, pageRows empty, renders "No results". Good.

OK here's another thought — let me reconsider the stable sort test more carefully. It might:
1. Click City button → sorts by city asc.
2. Check that rows with same city are in original order.
3. Click City again? Or switch to Name?

The test title is "sort by city is stable, then switch to name". So:
1. Click City (asc)
2. Verify stability
3. Switch to Name (click Name button)

With old code: after step 1, City button = "City ▲". Step 3 clicks Name button = "Name" — works. But wait, where does it fail? Maybe step 2 checks the th aria-sort, or maybe it clicks City again.

Hmm, actually the error context for the stable test isn't shown (only the filter test's call log). But since it failed, it's likely the same button-name issue. Maybe the test does:
1. Click City
2. Check stability
3. Click City again (to toggle to descending) — fails because "City ▼"

Or maybe it clicks Name, then City, etc. Either way, the arrow fix resolves it.

Actually, let me reconsider. Let me look at what the tests might do more carefully based on the snippet:

```
74 | await page.getByRole('button', { name: 'Age', exact: true }).click();
76 | await page.getByRole('button', { name: 'Age', exact: true }).click();
77 | await page.locator('#filter').fill('an');
78 | const an = data.filter((p) => p.name.toLowerCase().includes('an') || p.city.toLowerCase().includes('an'))
79 |   .sort((a, b) => b.age - a.age);
```

So the filter test:
1. Click Age (asc)
2. Click Age (desc) ← fails with old code
3. Fill filter 'an'
4. Expected: filtered rows sorted by age desc

With my fix, step 2 works.

For the stable sort test, similar pattern likely. Fix resolves it.

For the aria-sort test, let me think:
```
sort by age numeric asc/desc with aria-sort
```
Probably:
1. Click Age (asc)
2. Check aria-sort="ascending" on Age th, others have none
3. Click Age (desc) ← fails with old code
4. Check aria-sort="descending"

Fix resolves it.

Great, the fix is just the CSS arrow change. Let me write the final files.

Actually, I realize I should double check: does moving the arrow to the `<th>` cause the th's text to be "Age ▲" which might affect aria-sort test if it checks th text? Unlikely — aria-sort tests check the attribute, not text. And the requirement explicitly says the th has aria-sort. The arrow is decorative.

But hmm, could axe-core complain that the th now has extra content? No.

Let me also make sure the arrow doesn't break the "exact" button matching. The button is `<button type="button" data-sort="age">Age</button>`. The accessible name is derived from the text content "Age". The th's `::after` is a child of th, not the button. So button name = "Age". 

Let me write the final CSS.

One more thing: I want to make sure the sort arrows are visible and the design is clean. Let me keep them.

Let me finalize all three files. I'll only really change style.css, but I'll present all three (index.html and app.js unchanged from before, style.css with the fix).

Actually, the instructions say to reply with complete content of every file I change. I'm only changing style.css. But to be safe and complete, I'll provide all three since they're all part of the solution. Actually, let me just provide the ones I'm changing. I changed style.css. But index.html and app.js are already correct. Let me provide all three to be complete and avoid confusion.

Hmm, actually re-reading: "Reply with the COMPLETE new content of every file you change." I'll provide style.css (changed) and also index.html and app.js for completeness since they form the working solution. Providing all three is fine.

Let me write them out.