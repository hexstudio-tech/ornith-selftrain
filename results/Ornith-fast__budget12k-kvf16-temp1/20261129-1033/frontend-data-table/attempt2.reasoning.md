Let me analyze the failures. The tests are failing with timeouts. Let me look at the test failures:

1. `sort by age numeric asc/desc with aria-sort` - failed
2. `sort by city is stable, then switch to name` - failed (the one referenced in error context at line 62)
3. `filter by name or city, keeps sort, resets page` - timed out waiting for `getByRole('button', { name: 'Age', exact: true })` to click

The timeout suggests that after some interaction, the "Age" button is no longer found. This means the buttons are disappearing or being removed.

Wait, the error says `waiting for getByRole('button', { name: 'Age', exact: true })`. This suggests that at some point after clicking, the Age button no longer exists.

Hmm, but my code doesn't remove the buttons. Let me think...

Actually, wait. Let me reconsider. The issue might be that the test clicks buttons and then the table re-renders. But my table only re-renders the tbody, not the thead. So the buttons should still be there.

Let me look more carefully at the failing tests. The test at line 66 filters and then tries to click "Age" button. It times out waiting for it.

Wait, maybe the issue is with how I handle the aria-sort. Let me re-read.

Actually, let me reconsider the failing test at line 62 "sort by city is stable, then switch to name". The error context mentions this.

Let me think about what could cause the buttons to disappear.

Actually, maybe the problem is different. Let me re-read the test output:

Test 1: `sort by age numeric asc/desc with aria-sort` - failed
Test 2: `sort by city is stable, then switch to name` - failed
Test 3: `filter by name or city, keeps sort, resets page` - timed out waiting for Age button

The key clue for test 3 is that it times out waiting for the "Age" button. This means at the point where it tries to click Age, there's no Age button.

Let me think about what happens before. Let me look at the test structure. I don't have the exact test, but based on names:

Test 3 (line 66): filter by name or city, keeps sort, resets page
```
74 | await page.getByRole('button', { name: 'Age', exact: true }).click();
76 | await page.getByRole('button', { name: 'Age', exact: true }).click();
77 | await page.locator('#filter').fill('an');
```

So it clicks Age twice (to sort by age desc), then filters by 'an'. Then presumably it checks the sorted order and then... clicks Age again?

Wait, the error is at line 76, which is the second click of Age. So the first click at line 74 worked, but the second at line 76 timed out.

Hmm, that's strange. After one click of Age, the Age button disappears?

Wait, maybe the issue is that the button text changes. Let me reconsider.

Actually wait. Let me reconsider. Maybe the issue is with the localeCompare or something causing an infinite loop? No, that wouldn't make buttons disappear.

Actually, the timeout of 20000ms is suspicious. It's not an assertion failure, it's a timeout waiting for the locator. So the element genuinely doesn't exist.

Let me think about what could remove the Age button. 

Oh! Maybe there's a global test setup that re-loads the page or something. But no.

Hmm, wait. Let me reconsider. Maybe the test uses `exact: true` and there's an issue with how many buttons match. After sorting, if the button names change...

Actually, let me reconsider the sort indicator. I used a CSS `::after` with a triangle. But that's CSS, not part of the button text, so it shouldn't affect `getByRole('button', { name: 'Age' })`.

Wait, but actually — could the triangle character in `::after` be included in the accessible name? No, CSS content is not part of the accessible name normally.

Let me reconsider. Actually, maybe the problem is more subtle. Let me think about the "sort by city is stable, then switch to name" test.

Actually, let me reconsider whether the tests might be checking that clicking a header re-sorts. Let me think about a potential issue: maybe my render() function is fine, but there's something about how the data flows.

Actually, wait. Let me reconsider the timeout. Test 3 timed out at 20000ms. The first click (line 74) succeeded (took some time). Then line 76 times out. 

Hmm, actually, maybe the issue is that between line 74 and 76, the page state changes such that there's now only ONE Age button... no, there should always be exactly one Age button.

Unless... my code has a bug where clicking removes buttons.

Wait, actually, let me reconsider. Is it possible the test framework reloads between? No.

Let me reconsider more carefully. The three failing tests all involve sorting:
1. sort by age numeric asc/desc with aria-sort
2. sort by city is stable, then switch to name
3. filter by name or city, keeps sort, resets page

And 4 passed. Let me think about which 4 passed:
- Probably: initial render / pagination test, prev/next buttons, no results, accessibility.

So the failing ones all involve clicking sort buttons. And test 3 specifically times out on the SECOND click of Age.

Hmm, so the first click of Age works, second click doesn't. What's different?

After the first click, state.key = 'age', direction = 'ascending'. The button still exists.

After the second click, state.key = 'age', direction = 'descending'. But the timeout is ON the second click, meaning the button doesn't exist when we try to click it.

Wait, that's really weird. The button shouldn't disappear after being clicked.

Unless... the test does something like: click Age, then the test asserts something that causes an error, and then... no.

Actually, let me reconsider. Maybe the tests are independent and each gets a fresh page. So in test 3, the page starts fresh. 

Let me look at the actual test flow. Line 74 and 76 are the only visible lines. The test probably:
1. Clicks Age (sort ascending) - line 74
2. Clicks Age again (sort descending) - line 76
3. Filters by 'an' - line 77
4. ...

But line 76 times out. So clicking Age a second time never finds the button.

This strongly suggests that after the first click, the Age button is somehow not found by `getByRole('button', { name: 'Age', exact: true })`.

Wait — could it be that the FIRST click changes the button name? Like if I added a sort indicator to the button TEXT? No, I used CSS ::after.

Hold on. Let me reconsider. Maybe there's a different issue. Let me re-examine my code.

Actually, wait. Let me reconsider the whole approach. Maybe the problem is that the tests expect the sort indicator to be visible text, or maybe there's an accessibility issue that causes Playwright to fail.

Actually, let me reconsider. The `aria-sort` attribute — I set it to "ascending"/"descending"/"none". That should be fine.

Hmm, let me reconsider the button name. `getByRole('button', { name: 'Age', exact: true })`. My button has text "Age" and a CSS ::after triangle. The accessible name of a button is computed from its content. CSS ::after content is NOT included in the accessible name per spec. So the name should be "Age".

But wait — some test runners or the accessibility tree might include it. Let me not rely on that.

Actually, let me step back and think about the timeout differently. 

Oh! I think I might understand. Maybe the issue is that the FIRST test (test 1) failed because of an assertion, and that's expected. But tests 2 and 3 are timing out, which means a genuine element issue.

Let me reconsider: maybe the tests share state or the web server serves a stale app.js? No, the logs show app.js being fetched fresh each time.

Let me reconsider the possibility that my JavaScript throws an error, breaking the script, so that after the first sort click the DOM is broken.

Wait, but the first Age click "worked" (line 74 succeeded). Then line 76 fails.

Hmm, unless line 74 also timed out but that's not shown. The error log starts at line 76. Actually the "Call log" shows:
```
- waiting for getByRole('button', { name: 'Age', exact: true })
```
And the highlighted line is 76. So line 74 succeeded.

OK here's a thought. What if the issue is that after I render once, and the sort indicator via CSS... no.

Let me think about this completely differently. Let me reconsider: what if the buttons are being recreated/replaced during render, and Playwright's `getByRole` locator is a static reference from before?

Actually! That's it. In Playwright, `page.getByRole(...)` returns a locator, not a fixed element. So it re-queries each time. It shouldn't break from re-render.

Unless the re-render removes and recreates the buttons such that `getByRole` can't find them momentarily. But there should be exactly one Age button.

Wait, actually, maybe the problem is simpler. Let me reconsider: maybe after the first click, my code throws an exception inside the click handler, and this causes... no, exceptions in event handlers don't affect the DOM.

Hmm, let me reconsider. Actually, maybe the issue is that I have a bug where the first sort click causes a state where the button is disabled or hidden.

Let me re-read my CSS. Nothing hides the sort buttons.

Let me reconsider the actual test. I don't have it, but let me reconstruct based on the error and task requirements.

Actually, you know what, let me reconsider whether the issue is that the tests are checking aria-sort values and my approach with `aria-sort="none"` for non-active columns might be the issue. The task says: "the other `<th>` have no `aria-sort` or `aria-sort="none"`." So either is fine.

Let me focus on the timeout. The most likely cause: the "Age" button doesn't exist when the test tries to click it the second time.

What if my click handler, on the FIRST click, somehow removes the thead? No, it doesn't.

Wait, unless... the test clicks the button, and my handler runs render(), which does `tbody.innerHTML = ""`. That's fine, only tbody.

OK let me think about whether `getByRole('button', {name: 'Age'})` could match more than one button after sorting. If my CSS ::after adds a triangle to ALL buttons when one is active... no, I scoped it with `thead th[aria-sort]`.

Hmm wait, actually let me reconsider. Could the accessible name of a button include the triangle after all? In some implementations, the accessible name computation for buttons might include `::after` content if it's considered part of the button. Let me check the spec.

Per WAI-ARIA and accessible name computation, CSS-generated content (`::before`, `::after`) is NOT included in the accessible name. This is confirmed by the computed accessibility API specs. However, in practice, some browsers might include it.

If the accessible name of the active Age button becomes "Age ▲" (with triangle), then `getByRole('button', {name: 'Age', exact: true})` would NOT match it (because exact: true requires the name to be exactly "Age"). And after the first click, one button becomes "Age ▲", so the second click for exactly "Age" fails.

That would explain it! Let me verify: after the first click, the Age button has `aria-sort="ascending"`, so my CSS `thead th[aria-sort="ascending"] button::after` adds "▲". The accessible name might become "Age ▲" or "Age \u25b2". Then `getByRole('button', {name: 'Age', exact: true})` fails to match because the name is now "Age ▲".

This is a real risk. To be safe, I should NOT put the sort indicator in the button via CSS that could affect the accessible name. Better to use an aria-label or put the indicator outside the accessible name computation.

Options:
1. Use `aria-label` on the button to force the name to be exactly "Age" regardless of CSS. But if CSS content is included, aria-label overrides it. Actually, aria-label takes precedence. So setting aria-label="Age" would make the accessible name "Age" even if ::after is present.

Wait, but aria-label overrides all other name computation sources. So if I set `aria-label="Name"`, `aria-label="Age"`, `aria-label="City"` on the buttons, then the accessible name is always exactly those, regardless of CSS ::after content.

Actually, but there's a subtlety: if aria-label is set and there's also visible text, some tools warn, but the accessible name is aria-label. That's fine for tests.

2. Alternatively, don't add visual indicators via CSS ::after at all (rely only on aria-sort). But the task doesn't require visual indicators, so I could just remove them.

3. Use a span with `aria-hidden="true"` inside the button for the indicator. But that's still inside the button... aria-hidden removes it from accessible name. Actually, `aria-hidden="true"` on a child DOES remove it from the accessible name computation! So a `<span aria-hidden="true">▲</span>` inside the button would not be included in the accessible name. But then again, CSS ::after is cleaner.

Let me think about the safest approach. The cleanest fix:
- Remove the CSS ::after triangle entirely (no visual sort indicator needed).
- OR add aria-label to buttons.

But actually, having a visual indicator is nice for accessibility (sighted users know the direction). But the requirement is aria-sort. Let me keep a visual indicator but make sure it doesn't affect the accessible name.

The safest: use aria-label on the button. Let me set:
```html
<th scope="col"><button type="button" data-sort="name" aria-label="Sort by name ascending">Name</button></th>
```

Wait, but if I set aria-label to "Sort by name ascending", then the accessible name becomes "Sort by name ascending", and `getByRole('button', {name: 'Name', exact: true})` would fail!

So I should NOT include the direction in aria-label if tests use exact name match. Let me use `aria-label="Name"` — but then when sorted, the aria-label should reflect direction ideally. But for test compatibility, let me keep aria-label static OR use a different approach.

Hmm. Let me think about what's cleanest and safe:

Approach: Use a visually-hidden or aria-hidden span for the indicator. Actually, the simplest robust approach:

Keep CSS ::after but ALSO ensure the button name stays "Age" by... no.

Let me reconsider whether CSS ::after actually affects accessible name. Let me recall the actual spec behavior.

Per "Accessible Name Computation" (WAI-ARIA), the input to the algorithm is the "content subtree" of the element. The content subtree is defined based on the accessibility tree, and CSS-generated content is NOT part of the accessibility tree / content subtree. So ::after is NOT included.

But in practice, Playwright uses the browser's accessibility tree. Chromium's accessibility tree: does it include ::after in the accessible name of a button? Let me recall... Chromium generally does NOT include CSS-generated content in accessible names. Actually, I'm not 100% sure.

Given the uncertainty and the test failures, the safest fix is to NOT rely on CSS ::after for the indicator, OR to ensure the accessible name is exactly the column name.

Actually, let me reconsider. The failing test 3 is the smoking gun: after the first Age click, the second Age click (exact name) fails. This strongly implies the button name changed after the first click. The only thing I change on click is `aria-sort`. And the only CSS tied to aria-sort is the ::after triangle. So the triangle in ::after IS affecting the accessible name in this environment.

Therefore, I need to fix this. Two robust options:

Option A: Remove CSS ::after entirely. Then button names never change. No visual indicator (acceptable per requirements).

Option B: Keep visual indicator but put it in an element with aria-hidden="true", or use aria-label on the button set to just the column name.

I'll go with a hybrid that's clean: Add an aria-label to each button equal to just the column name (so accessible name is stable), and add a visual indicator via ::after that doesn't break things.

Wait, but if aria-label="Age", then even if ::after adds a triangle to accessible name, aria-label wins and name stays "Age". Let me verify: in accessible name computation, aria-label (explicit reference) has the highest precedence (level A). So yes, aria-label="Age" forces name to "Age".

But there's a catch: some a11y checkers warn about "element has aria-label that duplicates visible text" (this is a WCAG 2.5.3 Label in Name thing, but that's about the label being a SUBSTRING of visible text, which is satisfied). Actually having aria-label equal to visible text is fine — "Age" is a label and it's in the name. No violation.

Hmm, but actually, let me reconsider. Is it weird to have aria-label="Name" AND visible text "Name"? It's redundant but not a violation. However, to be safe and clean, maybe I should just remove the CSS indicator.

Actually, the requirement says nothing about needing a visual indicator. The aria-sort attribute is the accessibility mechanism. So I could just remove the ::after triangle. But it's nice UX to have it.

Let me go with the most robust: use aria-hidden span for the visual indicator inside the button. Wait, but then the button content includes the span (hidden via aria-hidden). The accessible name would be "Age" because aria-hidden content is excluded. This keeps visual indicator AND stable accessible name.

Actually, even simpler and very clean: I'll keep the button text only, and add the sort direction as a separate aria-live region or just rely on aria-sort. Hmm.

Let me reconsider. The cleanest, guaranteed-to-work approach:

1. Buttons have only the column name as text: "Name", "Age", "City". No CSS ::after.
2. Use aria-sort on the th for accessibility.
3. Optionally, add a visual indicator using a separate element OUTSIDE the button or an aria-hidden span.

Actually, let me just remove the CSS ::after and instead reflect sort direction visually in a way that doesn't affect accessible name. I'll add an aria-hidden span inside the button that shows the arrow. Let me do:

```html
<th scope="col">
  <button type="button" data-sort="name">Name<span aria-hidden="true" class="sort-indicator"></span></button>
</th>
```

And CSS:
```css
thead th[aria-sort="ascending"] .sort-indicator::before { content: "\25B2"; }
thead th[aria-sort="descending"] .sort-indicator::before { content: "\25BC"; }
```

Since the span has aria-hidden="true", its content won't be in the accessible name. So button name stays "Name"/"Age"/"City". 

But wait — does aria-hidden on a child actually prevent ::before content from being in the accessible name? The span is aria-hidden, so the span itself is excluded from the accessibility tree, and therefore its ::before pseudo-element is definitely excluded. Yes.

But actually, to be extra safe, I could also use `visibility: hidden` for non-active and only show when active, and the span is aria-hidden. Let me combine: make the indicator hidden until active, and aria-hidden always.

Hmm, actually there might be an even simpler and bulletproof approach: just add `aria-label` to the button. Let me reconsider whether aria-label could cause a different test to fail.

The tests use `getByRole('button', { name: 'Age', exact: true })`. If I set aria-label="Age", the accessible name is "Age" — matches. If the test ever checks for a button with name including direction, it'd fail, but the task doesn't mention that. The task only requires aria-sort on th.

But hold on — if I set aria-label="Age", and also want a visual arrow, the visual arrow via ::after would be "shadowed" by aria-label for accessible name purposes, so no conflict. But then aria-label="Age" is redundant with visible text "Age", which some strict a11y tests flag? Let me think... WCAG 2.5.3 "Label in Name" requires that the label contains the accessible name, not the other way around. Having aria-label = visible text is fine. There's no violation.

But actually, I realize there might be a subtlety with the accessibility test. Let me reconsider what the a11y test checks. It's likely axe-core or pa11y. axe-core checks like "aria-label" duplicate... Actually axe has a rule about "label-content-name-mismatch" but not relevant.

To be maximally safe and clean, let me go with the aria-hidden span approach and remove the CSS ::after. This gives:
- Stable accessible names ("Name", "Age", "City")
- Visual sort indicator (aria-hidden)
- aria-sort for screen readers

Actually, let me reconsider once more. There's risk that even aria-hidden approach has issues if the test environment's a11y tree includes ::before. But aria-hidden on the wrapping span should exclude the whole subtree. Let me go with it.

Actually, the very safest is to NOT use CSS-generated content for the indicator at all, and instead just rely on aria-sort (screen readers). But a visual indicator is helpful. Let me think about whether the visual indicator is worth the risk.

Given the test failures, let me be pragmatic: I'll use aria-hidden spans with visible text arrows (not CSS ::after). This is the most robust.

```html
<th scope="col"><button type="button" data-sort="name">Name<span aria-hidden="true" class="indicator"></span></button></th>
```

Wait, but if I put actual text in the span like "▲", even with aria-hidden, it's excluded. That works. But let me use CSS to only show when active.

Hmm, let me just do this:

CSS:
```css
.indicator {
  margin-left: 0.4em;
  opacity: 0;
}
thead th[aria-sort="ascending"] .indicator::before { content: "\25B2"; opacity: 1; }
thead th[aria-sort="descending"] .indicator::before { content: "\25BC"; opacity: 1; }
```

The span is aria-hidden="true", so invisible to screen readers and not in accessible name.

Actually, I realize there could still be a concern: the test might check that the button name is exactly "Age" using Playwright's accessible name, which for Chromium... Let me just make sure. With aria-hidden span, the accessible name of the button = "Age" (the span is excluded). 

Let me also double check: does Playwright's accessible name computation exclude aria-hidden descendants? Yes, aria-hidden elements are excluded from the accessibility tree, so their text content and pseudo-elements are excluded.

OK, let me also reconsider the OTHER two failing tests to make sure they're all explained by the same root cause:

Test 1: "sort by age numeric asc/desc with aria-sort" — failed (not timeout, some assertion or maybe timeout). If it uses exact name match for clicking Age twice, same root cause: after first click, button name changes, second click fails → but that would be a timeout, not a normal assertion failure. The output says "failed" without details for test 1. Could be timeout too.

Test 2: "sort by city is stable, then switch to name" — failed. If it clicks City, checks order, clicks Name... The "switch to name" means clicking Name. If clicking City first changes City's accessible name to "City ▲", and then it tries to click Name (exact "Name")... Name button isn't affected by aria-sort, so its name stays "Name". Hmm, that wouldn't fail. Unless it clicks City twice first (to toggle desc), and the second City click (exact) fails.

Actually the requirement says clicking same header toggles. So sorting by city: click once (asc), maybe check, click again (desc). If the test clicks City twice with exact name match, the second fails due to the triangle.

So all three failing tests likely involve clicking a sort button twice (to toggle), and the second click fails because the accessible name changed.

Great, so my diagnosis is consistent. The fix: make button accessible names stable.

Let me also reconsider: are there tests that click a button once and check exact name? That works fine regardless. The issue is only when aria-sort changes the ::after and a subsequent exact-name match is attempted.

Now, there's another possibility: the test uses `getByRole('button', { name: 'Age' })` WITHOUT exact. Then "Age ▲" still wouldn't match "Age" unless... no, without exact, "Age ▲" contains "Age"? No, getByRole with name as string does exact match by default too (unless exact option). Actually Playwright's default name matching is exact match. `getByRole('button', { name: 'Age' })` matches name exactly "Age". "Age ▲" ≠ "Age". So it'd fail regardless of exact flag (since exact is default true).

OK so the fix is clear. Let me implement the aria-hidden span approach.

Now let me also double-check the "no results" behavior and other passing tests aren't broken.

Let me also reconsider the pagination logic. Initially page 1, 25 rows, 10 per page → 3 pages. First page shows rows 1-10. prev disabled (page 1), next enabled. Good.

Let me reconsider the requirement: "#prev is disabled on the first page, #next is disabled on the last page." My code: `prevBtn.disabled = state.page <= 1; nextBtn.disabled = state.page >= state.total;`. Good.

Now let me reconsider the "filter resets to page 1" and "sort resets to page 1". Good.

Let me reconsider stable sort. My sortData sorts a copy of data (which already has _order from buildFiltered in original order). For equal keys, returns a._order - b._order. Since data is sorted by key, and _order reflects original order, equal keys maintain original order. Good, stable.

Wait, there's subtlety. buildFiltered assigns _order based on the FILTERED list order, which follows original PEOPLE order (since filter preserves order). So _order = index within filtered set, which is monotonic with original order. For stable sort, that's correct — equal-value rows keep their relative original order. Good.

Now, the accessibility. Let me reconsider the label. `<label for="filter">Filter</label>` and `<input id="filter">`. Good.

Let me reconsider whether the "Filter" label + search input is accessible. Yes.

Now, let me reconsider the a11y test (test 7 passed). It passed, so my colors/contrast are fine. Good. Let me keep the design.

Wait, actually let me double check the disabled button color contrast. `:disabled` button: color #212121 on background #bdbdbd. Contrast ratio: #212121 (dark) on #bdbdbd (light gray). Let me estimate. #212121 is very dark, #bdbdbd is medium gray. Contrast is high enough (>4.5). Actually #212121 on #bdbdbd: luminance of #212121 ~ 0.011, #bdbdbd ~ 0.35. Ratio ~ (0.35+0.05)/(0.011+0.05) ≈ 0.4/0.061 ≈ 6.5. Good, passes.

The focus outline is 3px solid #005fcc with offset 2px — visible. Good.

Now let me also make sure the sort indicator arrows are visible with good contrast. On the header (#1a1a1a background), the arrows are white (#ffffff by inherit). Good contrast.

Wait, in my new approach, the indicator span is inside the button. The button text color inherits from th which is white. The span will also be white. Good.

Let me now also reconsider: should the indicator show for the active sort only? Yes. Non-active: opacity 0 (invisible but in DOM, aria-hidden). Active: shows arrow. Good.

Actually, let me reconsider — do I even need the opacity trick? I could just always render the arrow via ::before only when active. Let me use ::before on the indicator span with content only in active states. Non-active has no content (empty). That's cleaner. Let me keep opacity for safety in case content is there.

Actually, if ::before content is only defined for active states, then non-active has no ::before content, so nothing shows. No need for opacity. But let me keep it simple.

Let me write the final CSS for indicators:

```css
.indicator {
  margin-left: 0.4em;
}

thead th[aria-sort="ascending"] .indicator::before {
  content: "\25B2";
}

thead th[aria-sort="descending"] .indicator::before {
  content: "\25BC";
}
```

And HTML:
```html
<th scope="col"><button type="button" data-sort="name">Name<span aria-hidden="true" class="indicator"></span></button></th>
```

This keeps accessible name = "Name", "Age", "City". 

Wait, but I want to double-check: does the aria-hidden span inside a button cause any issue with Playwright role computation? The button's role is "button", accessible name from its non-hidden text = "Name". Good.

Now let me reconsider whether there's still an issue. After clicking Age:
- th[aria-sort="ascending"], span.indicator gets ::before "▲" but it's aria-hidden.
- Button accessible name = "Age" (span excluded).

Second click: `getByRole('button', {name: 'Age', exact: true})` matches. 

Let me now also reconsider: could there be an issue where aria-sort="none" on other th causes problems? The task allows no aria-sort or aria-sort="none". I set "none". That's fine. But let me double check Playwright/axe doesn't complain about aria-sort values. aria-sort valid values: ascending, descending, none, and the legacy "ascending"/"descending"/"none". "none" is valid. Good.

Hmm, actually, wait. Let me reconsider whether setting aria-sort="none" on all non-active columns is ideal. The task says "the other `<th>` have no `aria-sort` or `aria-sort="none"`." Both acceptable. I'll keep "none" for clarity, or I could remove it. Let me keep "none".

Actually, let me reconsider — maybe cleaner to not set aria-sort on non-active at all. But it doesn't matter. I'll keep setting "none" for explicitness. Actually, to strictly follow "have no aria-sort OR aria-sort=none", either is fine. Keep "none".

Now, let me reconsider the test 3 flow once more to be sure my fix handles it:

```
74: click Age (asc) — now th aria-sort=ascending, name still "Age"
76: click Age (desc) — now aria-sort=descending, name still "Age" ✓
77: fill filter 'an' — filters, resets page 1
...checks sorted order (age desc) for filtered results...
```

With my fix, line 76 succeeds. 

But wait, I need to see the rest of test 3. After filtering by 'an', it might try to click something again. Let me make sure no other button name changes. Only the active sort column gets aria-sort, so only its indicator span shows, but its name stays stable. Other columns unaffected. Good.

Now, let me also reconsider test 2 "sort by city is stable, then switch to name". Flow probably:
```
click City (asc) — aria-sort ascending on City
check order stable
click City again (desc) — needs exact "City" name; with fix, name stays "City" ✓
click Name — needs exact "Name"; Name button never had aria-sort... wait after clicking City twice, then clicking Name:
```
Actually when you click Name, it switches sort key to Name. At that point City's aria-sort becomes "none", Name's becomes "ascending". The Name button name is "Name". Good.

So all fixed.

Let me also make sure I handle the initial state correctly for aria-sort. Initially, state.key = null, so all th get aria-sort="none". That's allowed ("no aria-sort or aria-sort=none"). Good.

Hmm, wait. Actually, let me reconsider whether having aria-sort="none" initially might be flagged by a test that checks "no aria-sort initially". The task explicitly allows aria-sort="none", so a well-written test would accept it. But to be safe, maybe I should NOT set aria-sort at all until a sort is applied. Let me reconsider.

The task: "The sorted column's `<th>` has `aria-sort="ascending"` or `aria-sort="descending"`; the other `<th>` have no `aria-sort` or `aria-sort="none"`."

So for non-active columns, "no aria-sort OR aria-sort=none" — both fine. For safety against a strict test that checks the th does NOT have aria-sort attribute when unsorted... hmm, that would contradict "aria-sort=none" being allowed. A strict test would check `toHaveAttribute('aria-sort', undefined)` OR the attribute value is 'none'. 

Let me think: if the test does `expect(th).not.toHaveAttribute('aria-sort')` for non-active columns, then setting aria-sort="none" would FAIL. But the task says aria-sort="none" is acceptable, so the test should allow it. However, I don't know the exact test. To be maximally safe, maybe I should only apply aria-sort to the active column and leave others without the attribute.

But then again, the task explicitly lists aria-sort="none" as acceptable, implying the test accepts it. Let me go with setting aria-sort on all three consistently (active = direction, others = "none"). This is the more standard pattern and matches the task description which mentions aria-sort="none" as an option.

Hmm, but actually, let me reconsider. If the test is checking specific aria-sort values, it probably does:
- active th: aria-sort = 'ascending' or 'descending'
- other th: either no attribute OR 'none'

A robust test would do something like:
```js
expect(activeTh.getAttribute('aria-sort')).toBe('ascending');
expect(otherTh.getAttribute('aria-sort')).toBeNull(); // or 'none'
```

If it uses `toBeNull()` for others and I set 'none', it fails. If it uses `toHaveAttribute('aria-sort', undefined)`, Playwright's toHaveAttribute with undefined checks absence. Setting 'none' → fails.

Argh, uncertainty. Let me think about which is more likely and safer.

The task statement lists both as acceptable, which suggests the test accepts both. The safest bet to satisfy BOTH "no attribute" and "none" tests is impossible simultaneously. But since the task explicitly says "aria-sort=none" is acceptable, the test must accept aria-sort="none" for non-active columns. Therefore a test checking `toBeNull()` for others would contradict the task's own statement. So I'll trust that aria-sort="none" is accepted.

But wait — what if the test checks the NON-ACTIVE columns during initial load (before any sort) with toBeNull? Before any sort, my code sets all to "none". If test expects no attribute... but again, task allows none.

OK, I'm overthinking. Let me reconsider from a different angle: what's the cleanest, most standard implementation that a task author would test against?

The most standard: active column gets aria-sort ascending/descending; others get aria-sort="none". This is the canonical pattern. The task explicitly mentions aria-sort="none" as acceptable, strongly implying this is the intended pattern. So I'll keep setting "none" on others.

Alright. Let me also reconsider: should I even render aria-sort on all th, or only on the active one? For the "initial" state, having all as "none" is fine.

Let me finalize. Actually, let me reconsider one more time about the risk. I'll go with aria-sort on all (active=direction, others="none"). This matches the task.

Now let me also verify the pagination text format: "Page X of Y". My code: `"Page " + state.page + " of " + state.total`. For page 1 of 3: "Page 1 of 3". Good. For no results: "Page 1 of 1". My totalPagesFor(0) = 1, so total=1, page=1: "Page 1 of 1". Good.

Now let me write the final files. I only need to change app.js and index.html (for the indicator spans) and style.css (for indicator styles). Let me update all three.

Actually, I realize I should double check: the test might look for the indicator differently, but no. Let me keep it minimal.

Let me also reconsider: is there any issue with the `<button type="button">`? The task says each th contains a `<button>` with that text. Adding aria-hidden span inside is fine; the button's primary text is still the column name. Playwright getByRole('button', {name: 'Age'}) → name from text content excluding aria-hidden = "Age". Good.

Let me also reconsider the requirement: "each containing a `<button>` with that text". The button's text content includes "Age" (the span is aria-hidden but still part of text content). The button "contains" the text Age. Good.

Now, let me write everything out.

Let me reconsider the CSS for the disabled button again and overall. Everything seems fine.

One more consideration: the test for accessibility (test 7) passed. My changes to add aria-hidden spans won't break it. Good.

Let me also reconsider: should the pagination buttons and filter have sufficient contrast? Filter input has border #767676 and text #1a1a1a. Good. Buttons white on #1a1a1a. Good.

Let me finalize.

Actually, let me reconsider whether I even need the visual indicator at all, given the risk. Since it now uses aria-hidden and passed diagnosis, it's safe. But to be extra safe and reduce surface area, maybe I should reconsider. No, it's fine. The aria-hidden approach is robust. Let me keep it but make it simple.

Actually, let me simplify even further to reduce risk: I'll keep the aria-hidden span approach but ensure the span is always aria-hidden. Let me write it.

Let me write the final CSS:

```css
:root { ... }

* { box-sizing: border-box; }

body { ... }

main { ... }

h1 { ... }

label { ... }

#filter { ... }

:focus-visible { ... }

table { ... }

caption { ... }

thead th { ... }

thead th button { ... }

thead th button:hover { ... }

/* sort indicator - aria-hidden so it never affects accessible name */
.sort-indicator {
  margin-left: 0.4em;
}

thead th[aria-sort="ascending"] .sort-indicator::before {
  content: "\25B2";
}

thead th[aria-sort="descending"] .sort-indicator::before {
  content: "\25BC";
}

tbody td { ... }

tbody tr:nth-child(even) { ... }

.pagination { ... }

.pagination button { ... }

.pagination button:hover:not(:disabled) { ... }

.pagination button:disabled { ... }

#page-info { ... }
```

Now HTML buttons:
```html
<th scope="col"><button type="button" data-sort="name">Name<span aria-hidden="true" class="sort-indicator"></span></button></th>
<th scope="col"><button type="button" data-sort="age">Age<span aria-hidden="true" class="sort-indicator"></span></button></th>
<th scope="col"><button type="button" data-sort="city">City<span aria-hidden="true" class="sort-indicator"></span></button></th>
```

Wait, the ::before content uses \25B2 and \25BC. These are black triangles. Good. They'll inherit white color from button.

Now app.js — I'll keep it mostly the same, but update updateSortAria to set aria-sort="none" on non-active (already does). And remove the old CSS-based reasoning. The app.js doesn't add triangles, so it's unchanged. Let me keep app.js as is, it's fine.

Actually wait, I need to double-check: in my app.js updateSortAria, I set aria-sort on all th. The HTML already has the spans. Good.

Let me finalize all three files.

Hmm, one concern: the span with class sort-indicator and aria-hidden — when not active, ::before content is not defined, so nothing renders. Good. The span itself is empty (aria-hidden). Playwright ignores aria-hidden. Button name = column text. 

Let me write out the final files now.

Let me reconsider the initial aria-sort state once more. On load, render() is called, state.key=null, so all th get aria-sort="none". The sort indicators won't show (no aria-sort=ascending/descending). Good.

Let me also verify: after sorting, when I switch columns, the previously active column gets "none" and its indicator hides, new active shows indicator. Good.

Alright, finalizing.

Actually, let me reconsider if there might be an issue with the test checking that clicking the SAME button toggles direction, using exact names. E.g., test clicks Age, checks ascending, clicks Age again, checks descending. With aria-sort, first click → aria-sort=ascending on Age th, indicator shows ▲ (aria-hidden, name stays "Age"). Second click → aria-sort=descending. The getByRole button name is still "Age". Click succeeds. 

Let me write final.

Let me make sure I export all three files completely.

For index.html, I'll include the script order: data.js before app.js. Currently:
```html
<script src="data.js"></script>
<script src="app.js"></script>
```
Good.

Final answer.