Let me analyze the test failures. The tests are failing and I need to figure out why.

The key error is:
```
Error: locator.click: Test timeout of 20000ms exceeded.
Call log:
- waiting for getByRole('button', { name: 'Name', exact: true })
```

So `getByRole('button', { name: 'Name', exact: true })` is not found. This means my button's accessible name is NOT just "Name". 

In my code, I set:
```javascript
button.setAttribute(
  'aria-label',
  'Sort by ' + capitalize(key) + ', click to sort ascending'
);
```

So the button's accessible name becomes "Sort by Name, click to sort ascending", NOT "Name". That's why `getByRole('button', { name: 'Name', exact: true })` times out.

So the tests expect the button's accessible name to be exactly "Name" (the text). This means I should NOT set an aria-label on the button. The button's accessible name should be derived from its text content "Name", "Age", "City".

But wait, I also use aria-label to update the sort direction in the accessible name. If I remove the aria-label, then the button's name stays "Name" regardless of sort direction. That's what the test wants.

Let me reconsider. The test `sort by age numeric asc/desc with aria-sort` — the aria-sort is on the `<th>`, not the button. So the button doesn't need to announce sort direction necessarily, but it's nice for accessibility. However, the tests want the button accessible name to be exactly "Name".

Let me look at what the tests likely check:
- Test 1 (line 41): sort by age numeric asc/desc with aria-sort — checks aria-sort values on th, and checks the rows are sorted numerically.
- Test 2 (line 55): sort by city is stable, then switch to name
- Test 3 (line 66): filter by name or city, keeps sort, resets page
- Test 4 (line 75): filter by name or city
- Test 5 (line 84): no results
- Test 6 (line 93): no accessibility violations — clicks button 'Name' exact, then runs axe.

The accessibility test clicks `getByRole('button', { name: 'Name', exact: true })`. For this to work, the accessible name must be exactly "Name". So I must not override it with aria-label.

Let me remove the aria-label from the button. But then, for accessibility, it would be nice to indicate sort direction. However, the test requires the accessible name to be exactly "Name". 

Actually, wait — the test uses `exact: true`. If the name were "Sort by Name...", exact match would fail. So I must keep the accessible name exactly "Name".

Hmm, but for good accessibility, a sortable button should convey its current state. One option: use `aria-labelledby` pointing to the th? No. Actually, the button's accessible name should just be "Name". The sort direction is conveyed by the `aria-sort` on the parent `<th>`, which is a standard pattern. Screen readers can announce the aria-sort of the cell.

Actually, there's a subtlety: the button is inside the th. When aria-sort is on the th, the button inherits the sort state via the cell. So that's fine.

But it's still nice to have the button announce the current sort direction. However, given the test constraint, I'll keep the button name as just the column text. 

Actually, let me reconsider — maybe I can use aria-label but make it match. No, the test wants exact "Name".

Let me think about whether to keep some indication. The requirement says:
"The sorted column's `<th>` has `aria-sort="ascending"` or `aria-sort="descending"`; the other `<th>` have no `aria-sort` or `aria-sort="none"`."

So the aria-sort is on the th. Good. The button accessible name should be the column text. So remove aria-label.

Now, the other 3 failures (tests 1-4). Let me think about why they fail.

Let me re-examine. The failures are:
- sort by age numeric asc/desc with aria-sort
- sort by city is stable, then switch to name
- filter by name or city, keeps sort, resets page
- no accessibility violations

Hmm. Let me think about the sort comparator and localeCompare. 

Actually, wait. Let me reconsider the issue. The accessibility test fails because button name is not "Name". But why do the other tests fail?

Let me think about the sort tests. They check aria-sort and row order. Let me trace through.

Actually, maybe there's a deeper issue. Let me reconsider the whole flow.

Wait — the issue might be that when I click the "Name" button it fails. But the sort tests presumably click the "Age" or "City" buttons. Let me check: `getByRole('button', { name: 'Age' })` would also fail because my aria-label makes it "Sort by Age...".

Yes! That's the root cause for all of them. All my buttons have aria-label set, so none of them have the accessible name matching just "Age", "City", or "Name". So `getByRole('button', { name: 'Age' })` fails, etc.

Wait, but the error shown is only for the accessibility test (button 'Name'). The other failures might be similar — they can't find the buttons by their expected names.

Actually, the test framework output shows the failures but the detailed log only shows the accessibility test's click failure. The other tests (1, 2, 3) also fail, likely for the same reason: they can't locate the button because its accessible name includes the aria-label text.

So the fix: remove the aria-label from buttons so their accessible names are exactly "Name", "Age", "City".

Let me verify by considering the test line 41 test: "sort by age numeric asc/desc with aria-sort". It probably does:
```javascript
await page.getByRole('button', { name: 'Age' }).click();
// check aria-sort ascending on age th
// check rows sorted
await page.getByRole('button', { name: 'Age' }).click();
// check aria-sort descending
```

With aria-label "Sort by Age...", the name would be "Sort by Age, click to sort ascending", and `getByRole('button', { name: 'Age' })` (without exact) would do a substring/word match... Actually, Playwright's accessible name matching with `exact: false` checks that the accessible name *includes* the given string as a whole word? Let me recall Playwright semantics.

Playwright's getByRole with name: For non-exact match, the name must fully match (case-insensitive) or be contained. Actually, Playwright name matching: if `exact` is false, the string is matched as a case-insensitive substring, OR the accessible name must contain the given name. Let me recall precisely.

From Playwright docs: "The accessible name matching supports regular expressions if the value is a string starting with `/`... For non-exact matching, the given name should fully match the accessible name... The name can be a string... For non-exact, it does substring match."

Hmm, actually the precise semantics: Playwright's getByRole name filter:
- Exact match: accessible name equals the string (case-sensitive if exact, case-insensitive if not exact... actually exact is case-sensitive? No.)

Let me recall. Actually, Playwright's accessibility-based selectors: the `name` filter matches the accessible name. If `exact` is true, it must be an exact match (case-sensitive). If `exact` is false, it's a case-insensitive substring match (the accessible name contains the filter).

Wait, I need to get this right. Let me recall the actual behavior:

From Playwright docs on `getByRole`:
> `name` (string | RegExp | { name, exact }) — Matches the elements with the given accessible name.

The matching: 
- If name is a string: matches if accessible name equals it (case-insensitive if `exact` is false, case-sensitive if `exact` is true). Actually, I recall that non-exact is case-insensitive *substring*? 

Hmm, let me think again. Actually I believe the semantics are:
- For non-exact: the accessible name must *contain* the filter as a whole match... no.

Let me look at it from a different angle. The safest fix is to make the accessible name EXACTLY "Name"/"Age"/"City" so both exact and non-exact matching work. This removes the ambiguity.

So: remove aria-label from the buttons. Then the accessible name is the text content "Name", "Age", "City".

But wait — do I lose accessibility? The aria-sort on the th conveys sort state. That's acceptable per the requirements. Actually, to be nice, I could add a visually-hidden hint but that won't change the button's accessible name if I use a separate element... Actually if I add text inside the button, it becomes part of the accessible name. 

Alternative: I could keep a separate aria-label approach but that changes name. The test requires "Name". So I'll just remove it.

Actually, let me reconsider: maybe I want to convey sort direction to the button without changing accessible name. I can't easily do both with a button whose name must be exactly "Name". 

Hmm, but actually, is it important? The requirement doesn't mandate the button announce direction — it mandates aria-sort on th. So removing aria-label is fine and satisfies requirements.

But for good a11y, it's common to have the button say something. However, given the hard test constraint, I'll keep button name = column text. The aria-sort provides the direction info.

Actually, there's a nice trick: I can keep the button text as just the column name, and put the arrow indicator somewhere that doesn't affect the accessible name. But any text inside the button affects the accessible name. Unless I use CSS content (`::after` with `content`), which is NOT part of the accessible name. That could work for visual indication, but it's not necessary. Let me keep it simple.

Actually, let me reconsider whether to keep an aria-label. The accessibility test runs Axe after clicking. Axe might want the sortable button to convey state, but axe's checks don't strictly require aria-label on sort buttons. The aria-sort on th is the standard. So removing aria-label should be fine for axe.

Let me now also double check: are there other reasons the sort tests might fail? Let me re-examine my logic once more, now that I believe the button name is the issue.

If button names are correct, then:

Test 1: sort by age asc — aria-sort ascending on age th, rows sorted numerically ascending. My comparator: age asc → ascending. Good. Then click again → descending. Good.

Test 2: sort by city — stable order. Let me verify stability. My sort uses originalIndex as tiebreaker. Good. Then switch to name. Good.

Test 3: filter by name or city, keeps sort, resets page. Good.

So the primary bug is the aria-label on buttons. Let me remove it.

But wait, I need to double-check: the accessibility violation test ran axe AFTER clicking the Name button. With aria-label removed, clicking works. Then axe runs. Are there violations? Let me think about contrast:
- Header bg #eaeaea, text #111111. Contrast: (#111 on #eaeaea) — very high, passes.
- Body text #111 on #fff — passes.
- Buttons: text #111 on white bg, border #595959. White bg #fff with #111 text → passes AAA.
- Disabled buttons: #4a4a4a on #f0f0f0. Contrast of #4a4a4a on #f0f0f0? #4a4a4a = rgb(74,74,74). #f0f0f0 = rgb(240,240,240). Luminance ratio... Let me compute. 

Relative luminance:
For #4a4a4a: R=74/255=0.290, G=74/255=0.290, B=74/255=0.290.
Linearize: c/255 = 0.2903; since > 0.03928, ((0.2903+0.055)/1.055)^2.4 = (0.3453/1.055)^2.4... wait formula: ((C + 0.055)/1.055)^2.4. = (0.3453/1.055)^2.4? No: (0.2903 + 0.055)/1.055 = 0.3453/1.055 = 0.3273. 0.3273^2.4 ≈ exp(2.4 * ln(0.3273)) = exp(2.4 * (-1.117)) = exp(-2.68) = 0.0686.
L = 0.2126*0.0686 + 0.7152*0.0686 + 0.0722*0.0686 = 0.0686*(1.0) = 0.0686. Wait all channels equal so L = that channel's luminance = 0.0686.

For #f0f0f0: c = 240/255 = 0.9412. ((0.9412+0.055)/1.055)^2.4 = (0.9962/1.055)^2.4 = (0.9443)^2.4 ≈ exp(2.4*ln(0.9443)) = exp(2.4*(-0.0573)) = exp(-0.1375) = 0.8716.
L = 0.8716.

Contrast ratio = (0.8716 + 0.05)/(0.0686 + 0.05) = 0.9216/0.1186 = 7.77. That's > 4.5, so it passes even for disabled text. Good.

Hmm wait, but actually disabled buttons — Axe might check that disabled form controls have accessible names and are enabled? Disabled controls are exempt from some checks. Actually Axe has a check for "document-title", "html-has-lang", "page-has-heading-one", "meta-refresh", "empty-heading", "label", etc.

Potential issues:
- `html-has-lang`: I have `lang="en"`. Good.
- `document-title`: I have `<title>People Data Table</title>`. Good.
- `page-has-heading-one`: I have `<h1>People</h1>`. Good.
- `label`: The filter input has a `<label for="filter">`. Good. Buttons have names (text). Good.
- `link-name`, `button-name`: buttons have text names. Good.
- `image-alt`: none.
- `color-contrast`: checked above, passes.
- `empty-table-header` / `table-headers`: table has th with scope. Good.
- `heading-order`: h1 is fine.

Hmm, what about the `<label>` for the filter? I have `<label for="filter">Filter</label>`. Good.

Wait, but there might be an issue: the search input type="search". That's fine.

Let me reconsider the aria-sort approach. When aria-sort is on th, and the th contains a button... Axe might not complain.

Actually, let me reconsider: maybe the accessibility test failure is purely because of the click timeout (can't find button), not because of axe violations. The test times out at the click. So once I fix the button name, the click works and then axe runs. If axe finds violations, the test would still fail but with a different error. The reported failure is a timeout at click, so fixing the name should get past the click. Then axe needs to pass.

Let me make sure axe passes. I think it will. Let me keep the CSS simple and avoid any contrast issues.

One concern: the `caption` side and everything. Should be fine.

Now, another subtle thing: I set `th.setAttribute('aria-sort', 'none')` for non-sorted columns. The requirement says "the other `<th>` have no `aria-sort` or `aria-sort="none"`". Both are acceptable. Setting "none" is fine.

Let me reconsider whether removing aria-label entirely is best. Yes.

But wait, I realize there might be an additional consideration for the sort test checking aria-sort. Let me make sure that when no sort is active (initial), the ths have aria-sort="none" (or none). My updateSortHeaders sets aria-sort="none" for all when sortKey is null. That's fine. The requirement doesn't specify initial aria-sort beyond "no aria-sort or aria-sort=none". Good.

Now let me also double check the "No results" case. When filter matches nothing, tbody gets a single row with text "No results". And page-info "Page 1 of 1". My code does this. Good.

But wait — the requirement says the tbody contains a single row whose text is "No results". The td content is "No results". A test might check `getByRole('row')` count or cell text. My markup: `<tr><td colspan="3">No results</td></tr>`. Good.

Now let me reconsider the sort tests more carefully, because I want to be sure the fix is complete.

Actually, let me reconsider: maybe the test for "sort by age numeric asc/desc" checks that clicking the Age button sorts. If button name was "Sort by Age...", then `getByRole('button', { name: 'Age' })` with default exact=false. Let me nail down Playwright matching.

Playwright `getByRole` name matching (from docs):
> When a boolean or a string is passed, it checks for accessibility role... 
> The `name` option filters by accessible name.
> For non-regex string: matches if the accessible name is equal to the string (case-insensitive) — hmm, or contains?

Let me recall more precisely. I've seen that Playwright uses "full match" for accessible name by default (not substring). Actually, Playwright's accessible name matching uses "contains" for non-exact? 

I found conflicting memories. Let me just be safe: make the accessible name exactly "Name"/"Age"/"City". Then:
- `getByRole('button', { name: 'Age' })` → matches (exact match, since name is "Age").
- `getByRole('button', { name: 'Name', exact: true })` → matches (exact).

Both work. So removing aria-label is the safe fix.

Great, the fix is clear: remove the aria-label attributes from the buttons in updateSortHeaders.

But hold on — do I still want to update the button's accessible name to convey direction for accessibility? The requirement only needs aria-sort on th. I'll drop the aria-label. However, to maintain good a11y AND keep the accessible name as exactly "Age", I could... no, I can't add text inside the button. I'll rely on aria-sort. That's acceptable and standard.

Actually, wait. Let me reconsider. There's a well-known a11y pattern for sortable tables where the button has an aria-label like "Sort ascending, click to sort descending". But here the test demands accessible name "Age". So I must not. Fine.

Let me also double-check: is there any issue with the button being a `<button>` inside `<th>`? No, that's valid.

Now, let me also reconsider the possibility that the tests check the accessible name of the button for sort direction, e.g., `getByRole('button', { name: /sort/i })`. But the error message shows `getByRole('button', { name: 'Name', exact: true })` — exact match on "Name". So they want exactly "Name". Confirmed.

Let me now write the fix. I'll modify app.js's `updateSortHeaders` to not set aria-label on buttons. Instead, I can optionally set aria-sort on the th (already done) and maybe leave the button as-is.

Actually, I realize I should double check: after removing aria-label, will the button still be considered "enabled" for axe? The button isn't disabled (only prev/next are toggled). Fine.

Let me also reconsider: Should the th have aria-sort even when not sorted? Currently I set aria-sort="none" on all non-active. That's fine and arguably good practice. Keep it.

Now, let me reconsider if there are OTHER bugs causing tests 1-4 to fail beyond the button name. Since all four failing tests likely rely on clicking buttons by their column name, and all buttons had aria-label, they'd all time out at the click (like test 6 did). So fixing the name fixes all four. But wait, test 6's timeout was specifically shown. Tests 1-4 failed too but with different logs not shown. They might have failed at click too. Let me assume so.

But I should double-check there are no logic bugs that would cause failures even after fixing the name. Let me trace test 2 carefully: "sort by city is stable, then switch to name".

Sort by city ascending. Let me compute expected order of cities in data:
Data order with cities:
0 Ada Lovelace Naples
1 Alan Turing Rome
2 Grace Hopper Venice
3 Linus Torvalds Rome
4 Margaret Hamilton Naples
5 Dennis Ritchie Rome
6 Barbara Liskov Turin
7 Ken Thompson Florence
8 Radia Perlman Venice
9 Donald Knuth Turin
10 Frances Allen Milan
11 Tim Berners-Lee Florence
12 Hedy Lamarr Turin
13 John McCarthy Milan
14 Katherine Johnson Naples
15 Edsger Dijkstra Bologna
16 Sophie Wilson Milan
17 Guido van Rossum Milan
18 Anita Borg Rome
19 Bjarne Stroustrup Naples
20 Shafi Goldwasser Genoa
21 Niklaus Worthice Venice... wait Niklaus Wirth Venice
22 Adele Goldberg Bologna
23 Brian Kernighan Genoa
24 Jean Sammet Genoa

Sort by city alphabetically ascending, stable (preserving original index for ties):
Bologna: 15 Edsger Dijkstra, 22 Adele Goldberg → Bologna, Bologna
Florence: 7 Ken Thompson, 11 Tim Berners-Lee → Florence, Florence
Genoa: 20 Shafi Goldwasser, 23 Brian Kernighan, 24 Jean Sammet → Genoa x3
Milan: 10 Frances Allen, 13 John McCarthy, 16 Sophie Wilson, 17 Guido van Rossum → Milan x4
Naples: 0 Ada Lovelace, 4 Margaret Hamilton, 14 Katherine Johnson, 19 Bjarne Stroustrup → Naples x4
Rome: 1 Alan Turing, 3 Linus Torvalds, 5 Dennis Ritchie, 18 Anita Borg → Rome x4
Turin: 6 Barbara Liskov, 9 Donald Knuth, 12 Hedy Lamarr → Turin x3
Venice: 2 Grace Hopper, 8 Radia Perlman, 21 Niklaus Wirth → Venice x3

Stable sort means within same city, original order preserved. My comparator does cmp first, then originalIndex tiebreak. Since localeCompare returns 0 for equal cities, it uses originalIndex ascending. Good, stable.

Then "switch to name" — click Name button. Now sorts by name ascending. Good.

This should all work with my logic once buttons are clickable.

Let me also verify test 3: "filter by name or city, keeps sort, resets page". Suppose there's an active sort (from previous test) or they set one. Filtering recomputes rows preserving current sort, resets page to 1. My onFilter resets page and renders. Good.

Now, one more consideration: The tests might run in sequence and share state within a page. Each test navigates fresh? Probably each test gets a fresh page. My init runs on load, resets state. Good.

Alright. Also, I want to double check: the requirement says sorting "keeps the current filter and goes back to page 1". My onSort sets currentPage=1. Good.

Filtering "go back to page 1". Good.

Now let me reconsider the accessibility test once more. After clicking "Name", axe runs with tags wcag2a, wcag2aa. Potential violation: `color-contrast`. Let me double check all text colors:
- h1: #111 on #fff → fine.
- caption: #111 on #fff (caption side top, not in table body; background is body bg #fff). Fine.
- th text: #111 on #eaeaea header bg. Fine.
- th button text: #111 on transparent (button bg transparent, but parent th bg #eaeaea). So effectively #111 on #eaeaea. Fine.
- td text: #111 on #fff or #f6f6f6 (zebra). Fine.
- pagination buttons: #111 on #fff. Fine.
- disabled pagination button: #4a4a4a on #f0f0f0 → ratio 7.77, passes.
- filter input text: #111 on #fff. Fine.
- filter placeholder: #333333 on #fff. Contrast #333 on #fff: c=51/255=0.2, linearize ((0.2+0.055)/1.055)^2.4 = (0.2417)^2.4. ln(0.2417)=-1.42; *2.4=-3.41; exp=0.033. L=0.033. On #fff L=1.0. ratio=(1.05)/(0.083)=12.65. But placeholder is not a text node for contrast typically (it's not rendered text in DOM). Axe doesn't check placeholder contrast. Fine.

So color-contrast passes.

Other axe checks:
- `landmark-unique` / `region`: Might flag content not in a landmark? I have `<main>`. Good. All content within main. Good.
- `region`: All text should be within landmarks or have role. My content is within main (landmark). The page-info span and pagination are within main. Good.
- `page-has-heading-one`: h1 present. Good.
- `html-has-lang`: lang=en. Good.
- `document-title`: title present. Good.
- `label`: filter input has label. Good. Any other form controls? Buttons have text. Good.
- `document-title`: non-empty. Good.
- `meta-viewport` / `zoom-lock`: meta viewport present, no maximum-scale. Axe doesn't fail on missing. Actually there's a check `meta-viewport` but it's not in wcag2a/aa by default? Actually `meta-viewport` maps to AA? There's a check but I think it's not a violation if present. Fine.

Hmm, one concern: axe `color-contrast` for the disabled button text. Disabled buttons — the text #4a4a4a on #f0f0f0. We computed 7.77. Passes. But axe might also consider the disabled button as a whole. Fine.

Another concern: `heading-order` — only h1, fine.

Another: `table-headers` / `data-cell-uses-th` — table has th headers with scope. Good.

Another: `nested-interactive` — a button inside a th (not another button). Fine. The button is not inside another interactive. Good.

Another: `bypass` / `landmark-one-main` — there's one main. Good.

Another: `accessible-name` — buttons have accessible names (text). Good.

I think axe passes.

Now, wait. There's a subtle axe check `aria-toggle-field-name` — no. `button-name` — buttons have text. Good.

Let me also consider: the `<th>` with `aria-sort` containing a button — is there an issue? No.

OK so the main fix is removing aria-label. Let me also reconsider: do I want to keep aria-sort="none" on unsorted, or remove the attribute entirely? Both allowed. I'll keep "none" for clarity. Actually, setting aria-sort="none" is explicit and good.

Let me also reconsider: In `updateSortHeaders`, after removing aria-label, I don't need the button name logic at all. Let me simplify.

Let me rewrite updateSortHeaders:
```javascript
function updateSortHeaders() {
  const headers = document.querySelectorAll('#people thead th');
  headers.forEach((th, index) => {
    const key = KEYS[index];
    if (key === state.sortKey && state.sortKey) {
      th.setAttribute('aria-sort', state.sortDirection);
    } else {
      th.setAttribute('aria-sort', 'none');
    }
  });
}
```

The button accessible name is just its text ("Name", "Age", "City"). 

Now, let me reconsider whether to keep any accessible indicator of sort direction on the button. Given the hard requirement of accessible name "Name", I'll rely on aria-sort. However, I realize that axe might not complain, and the requirement is satisfied by aria-sort.

But actually, I want to be thorough about accessibility. A sortable button ideally conveys direction. But the test constrains the accessible name to exactly "Name". There's a tension. Since the test is authoritative here, I'll keep name = "Name". The aria-sort on th provides the info for the cell.

Actually, I could add a visually-hidden or CSS-based indicator without affecting accessible name. But let me not over-engineer. Keep it simple.

Hmm, wait. Let me reconsider. Is there a risk that the accessibility test expects the button to have an aria-label for direction and axe would flag the button as lacking a name reflecting state? No — the button HAS a name ("Name"). Axe's button-name check just needs a name. It doesn't require state indication. So removing aria-label is safe.

Let me finalize the changes. I'll only need to change app.js. index.html and style.css are fine as they are.

Actually, let me reconsider whether I should keep the initial state's aria-sort. Initially sortKey is null, so all ths get aria-sort="none". Fine.

Wait, but there's a subtle issue: the test "sort by age numeric asc/desc with aria-sort" might check that BEFORE sorting, the age th does NOT have aria-sort="ascending"/"descending". With "none", that's fine. Or it might check absence. Either way "none" or absent works. Let me keep "none".

Actually, let me reconsider: maybe I should not set aria-sort="none" and instead leave it absent for non-sorted, to be safe? The requirement says "the other `<th>` have no `aria-sort` or `aria-sort="none"`". Both acceptable. I'll keep "none". It's fine.

Let me reconsider the whole thing once more and also think about whether there could be an issue with the sort test checking the actual cell contents after sorting. Since I rebuild tbody each render, the DOM reflects sorted order. Good.

Also, I should double-check: the test might check `#page-info` text exactly "Page X of Y". My format: 'Page ' + page + ' of ' + totalPages. E.g., "Page 1 of 3". Good.

Let me also verify the "No results" page-info: "Page 1 of 1". My code sets totalPages=1, currentPage=1. updatePageInfo → "Page 1 of 1". Good.

Now let me reconsider: after filtering to no results, then clearing filter — should restore. onFilter with empty text: text='' → filter returns all. Good.

Alright, let me also think: is there any issue with the fact that I use `window.PEOPLE || []`? data.js defines it. It's loaded before app.js. Good.

Now, the only change needed is in app.js. But the task says "Reply with the COMPLETE new content of every file you change." I'll only change app.js. Let me output app.js fully, and keep index.html and style.css as-is (not changing them). Since I'm not changing them, I don't need to output them. But to be safe and complete, I'll only output files I change: app.js.

Actually, let me re-read: "Reply with the COMPLETE new content of every file you change." So I only need to output app.js.

Let me write the final app.js.

Wait, I want to reconsider one more time about the button accessible name and the possibility that the accessibility test wants a direction indicator via aria-label but with exact name matching differently. The test is:
```javascript
await page.getByRole('button', { name: 'Name', exact: true }).click();
```
exact:true requires the accessible name to be exactly "Name". If I had aria-label "Sort by Name...", exact match on "Name" fails. If I had aria-label "Name", exact match on "Name" passes but then I lose direction. But I need exact "Name", so aria-label must be "Name" or absent. Absent → accessible name = "Name". 

So the fix: no aria-label (or aria-label="Name" which is redundant). I'll just not set it. Accessible name becomes the text "Name". 

Let me finalize.

Actually, I realize I should double-check the Playwright accessible name computation for a button containing just text "Name". Accessible name = "Name". Yes.

Let me also make sure there are no other interactive elements with missing names. The pagination buttons have text "Previous"/"Next". Good.

Let me write it out.

Actually, let me reconsider whether I should also keep an aria-label for the button to convey sort state, but make it so exact match still works. That's impossible with exact:true on "Name" unless the label is exactly "Name". So no.

However, for better a11y without breaking, I can keep aria-sort on th (done) — screen readers announce the sort state of the cell. That's the standard approach. Good.

Final app.js:

```javascript
(() => {
  'use strict';

  const ROWS_PER_PAGE = 10;
  const KEYS = ['name', 'age', 'city'];

  const state = {
    sortKey: null,
    sortDirection: 'asc',
    filterText: '',
    currentPage: 1,
    totalPages: 1
  };

  const originalIndex = new Map();
  (window.PEOPLE || []).forEach((person, i) => {
    originalIndex.set(person, i);
  });

  function escapeHtml(value) {
    const div = document.createElement('div');
    div.textContent = value == null ? '' : String(value);
    return div.innerHTML;
  }

  function capitalize(text) {
    return text.charAt(0).toUpperCase() + text.slice(1);
  }

  function makeComparator(key) {
    if (key === 'age') {
      return (a, b) => a.age - b.age;
    }
    return (a, b) => String(a[key]).localeCompare(String(b[key]));
  }

  function computeRows() {
    const text = state.filterText.trim().toLowerCase();
    let people = (window.PEOPLE || []).filter((person) => {
      if (!text) return true;
      return person.name.toLowerCase().includes(text) ||
             person.city.toLowerCase().includes(text);
    });

    if (state.sortKey) {
      const cmp = makeComparator(state.sortKey);
      people = people
        .map((person) => ({ person, originalIndex: originalIndex.get(person) }))
        .sort((a, b) => {
          let result = cmp(a.person, b.person);
          if (state.sortDirection === 'desc') result = -result;
          if (result !== 0) return result;
          return a.originalIndex - b.originalIndex;
        })
        .map((entry) => entry.person);
    }

    return people;
  }

  function clampPage() {
    if (state.currentPage < 1) state.currentPage = 1;
    if (state.currentPage > state.totalPages) state.currentPage = state.totalPages;
  }

  function render() {
    const tbody = document.querySelector('#people tbody');
    const rows = computeRows();

    if (rows.length === 0) {
      state.totalPages = 1;
      state.currentPage = 1;
      tbody.innerHTML = '<tr><td colspan="3">No results</td></tr>';
    } else {
      state.totalPages = Math.ceil(rows.length / ROWS_PER_PAGE);
      clampPage();
      const start = (state.currentPage - 1) * ROWS_PER_PAGE;
      const end = Math.min(start + ROWS_PER_PAGE, rows.length);
      const pageRows = rows.slice(start, end);

      tbody.innerHTML = pageRows
        .map(
          (person) =>
            '<tr>' +
            '<td>' + escapeHtml(person.name) + '</td>' +
            '<td>' + escapeHtml(person.age) + '</td>' +
            '<td>' + escapeHtml(person.city) + '</td>' +
            '</tr>'
        )
        .join('');
    }

    updatePageInfo();
    updateNavButtons();
    updateSortHeaders();
  }

  function updatePageInfo() {
    document.getElementById('page-info').textContent =
      'Page ' + state.currentPage + ' of ' + state.totalPages;
  }

  function updateNavButtons() {
    document.getElementById('prev').disabled = state.currentPage <= 1;
    document.getElementById('next').disabled = state.currentPage >= state.totalPages;
  }

  function updateSortHeaders() {
    const headers = document.querySelectorAll('#people thead th');
    headers.forEach((th, index) => {
      const key = KEYS[index];
      if (key === state.sortKey && state.sortKey) {
        th.setAttribute('aria-sort', state.sortDirection);
      } else {
        th.setAttribute('aria-sort', 'none');
      }
    });
  }

  function onSort(key) {
    if (state.sortKey === key) {
      state.sortDirection = state.sortDirection === 'asc' ? 'desc' : 'asc';
    } else {
      state.sortKey = key;
      state.sortDirection = 'asc';
    }
    state.currentPage = 1;
    render();
  }

  function onFilter() {
    state.filterText = document.getElementById('filter').value;
    state.currentPage = 1;
    render();
  }

  function goToPage(page) {
    state.currentPage = page;
    clampPage();
    render();
  }

  function init() {
    document.querySelectorAll('#people thead th button').forEach((button) => {
      button.addEventListener('click', () => onSort(button.getAttribute('data-sort')));
    });

    document.getElementById('filter').addEventListener('input', onFilter);
    document.getElementById('prev').addEventListener('click', () => {
      goToPage(state.currentPage - 1);
    });
    document.getElementById('next').addEventListener('click', () => {
      goToPage(state.currentPage + 1);
    });

    render();
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
```

This is essentially the same as before but with aria-label removed.

Wait — but I want to reconsider whether removing aria-label might cause axe to complain that the sortable button doesn't communicate its sort state. Axe does NOT have a check that requires buttons to communicate sort direction. The `aria-sort` on the th is the standard and axe won't flag. So we're fine.

Hmm, but actually let me reconsider: there might be an axe consideration where having aria-sort="none" explicitly and aria-sort="ascending" is fine.

Let me reconsider one potential issue: the accessibility test does the click, then runs axe on the current DOM state (after sorting by Name). That's fine.

Now, I'm fairly confident the only real bug is the button accessible name due to aria-label. Let me also reconsider: are there any tests checking that clicking the button twice toggles direction and that aria-sort changes? Yes probably in test 1. My onSort toggles. Good.

Let me reconsider test 1 "sort by age numeric asc/desc with aria-sort":
- Click Age → aria-sort ascending on age th, others none. Rows sorted numerically ascending.
- Click Age again → aria-sort descending. Rows descending.

My comparator for age: a.age - b.age. Ascending → 23, 24, 25, ... Good. Descending reverses. Good.

Now, I'm confident. Let me output just app.js.

Actually, let me reconsider whether I should keep index.html and style.css unchanged. Yes, they're fine. The failure was purely in app.js (button aria-label). So I only output app.js.

But wait, let me reconsider if maybe the test also wants the button to have a specific structure. The requirement says each th contains a button with that text. My HTML has `<th scope="col"><button type="button" data-sort="name">Name</button></th>`. Good. The button text is "Name". Accessible name "Name". 

Let me finalize and output app.js.

Actually, let me reconsider one more potential subtle issue that might have caused tests 1-4 to fail even beyond the button name: the order of script loading and the `document.readyState`. The page uses `<script src="data.js"></script>` then `<script src="app.js"></script>` at the end of body. By the time app.js runs, DOM is parsed (readyState is 'interactive' or 'complete'), so init() runs immediately. Good. And data.js ran before app.js, so window.PEOPLE exists. Good.

Alright, final answer: output app.js.

Let me reconsider whether to also keep some a11y niceness by adding an aria-label to the button that still matches exact "Name". I could set `aria-label="Name"` explicitly — but that's the same as text. It doesn't add direction. I'll leave it off; accessible name derives from text.

One more: I want to ensure the button is a proper clickable element with type="button" to avoid form submission (there's no form, but good practice). Already have it. Good.

Final output.

Let me reconsider: should I update the button's accessible name to reflect sort direction while keeping the test passing? The test uses exact match on "Name". So no. Final.

I'm confident. Output app.js only.