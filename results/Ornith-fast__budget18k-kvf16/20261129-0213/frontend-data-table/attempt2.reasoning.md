Let me analyze the failures.

The key error is:
```
Error: locator.click: Test timeout of 20000ms exceeded.
Call log:
  - waiting for getByRole('button', { name: 'Name', exact: true })
```

This means the button with accessible name "Name" is not found. This is because I added `aria-label` to the buttons! The button text is "Name" but I added `aria-label="Sort by Name"` which overrides the accessible name to "Sort by Name", not "Name".

So `getByRole('button', { name: 'Name', exact: true })` fails because the accessible name is now "Sort by Name".

This is why the accessibility test and the sort tests fail — the accessible name changed.

Let me reconsider. The test `getByRole('button', { name: 'Name', exact: true })` expects the button's accessible name to be exactly "Name". But with `aria-label="Sort by Name"`, the accessible name becomes "Sort by Name".

So I need to remove the `aria-label` I added to the buttons. But then how do I convey sort state to screen readers?

The requirement says:
"The sorted column's `<th>` has `aria-sort="ascending"` or `aria-sort="descending"`; the other `<th>` have no `aria-sort` or `aria-sort="none"`."

So the `aria-sort` is on the `<th>`, not the button. I should keep the button text as "Name" (accessible name "Name").

For accessibility, the `aria-sort` on the `<th>` with `scope="col"` provides the sort state. The button just needs to be a button. But to be fully accessible, we might want to keep the button name as the column name.

Actually, let me think about what's needed for WCAG. The button has text "Name", so its accessible name is "Name". That's fine. The `aria-sort` on the `<th>` communicates sort state.

But wait — is there a WCAG requirement that the sort state be conveyed to screen reader users? WCAG 4.1.2 Name, Role, Value — for components with standard accessible properties, the properties should be exposed. `aria-sort` is a standard property. The button's role is a button, and its value... Hmm.

Actually, for the sort buttons, it's common to add aria-label or aria-current. But the test explicitly checks for button name "Name" exact. So I cannot add aria-label that changes the name.

Let me remove the aria-label on buttons. Keep the button text as the column name.

But then, is there a WCAG violation for the button not exposing sort direction? Let me think. The axe-core WCAG checks... Actually there isn't a specific rule that requires the button to expose aria-sort. The aria-sort on the th is fine.

Actually, wait. Let me reconsider. There might be an issue: if aria-sort is set on the th but the button doesn't expose it, is that a violation? No, aria-sort on th is a valid way. axe doesn't flag missing.

Let me remove the aria-label from buttons. Actually, I'll keep aria-sort on th (setAriaSort sets th aria-sort). Let me remove the btn.setAttribute('aria-label', ...) lines.

Now let me look at the other failures:
- sort by age numeric asc/desc with aria-sort
- sort by city is stable, then switch to name
- filter by name or city, keeps sort, resets page

These all might be failing due to the same root cause — the button name changed. Let me check. The sort tests probably click the button `getByRole('button', { name: 'Age' })` etc. With my aria-label, the name became "Sort by Age", so the click fails, causing timeout, causing test failure.

Actually wait, the sort tests would also fail with the same "waiting for button" timeout. But the error shown is only for the accessibility test. The others failed too (4 failed). They likely all have the same root cause: button name mismatch.

So the fix is: remove aria-label from buttons so they keep their text as the accessible name.

Let me also double check the "No results" test and "filter by name or city" test.

Let me reconsider the whole aria-sort approach. Let me set aria-sort on th only, and remove button aria-label.

Actually, let me reconsider whether removing aria-label from buttons could cause a WCAG violation. The button "Name" — a screen reader announces "Name, button". When sorted, the th has aria-sort="ascending". Screen readers should announce "Name, button, ascending" or similar. This is generally acceptable.

But some axe checks might complain that the sort state isn't exposed on the interactive control. Let me think... Actually there's no such rule in WCAG 2.1 AA baseline checks that axe enforces. The main ones are:
- aria-allowed-attr
- label-content-name-mismatch (this checks that aria-label matches text — if I had aria-label "Sort by Name" and text "Name", this would flag a mismatch! Actually this is a potential violation)

Wait, actually `label-content-name-mismatch` is a WCAG 2.5.3 (Level A) rule. It's not in the wcag2a/wcag2aa tags necessarily... Actually it might be. Hmm. But the test failed with timeout, not a violation, so that's not the issue for the failing tests. But it could be an issue for the accessibility test if I add aria-label.

Anyway, the cleanest fix: remove aria-label from buttons. Keep text only.

Let me rewrite setAriaSort to only set th aria-sort:

```javascript
function setAriaSort() {
  headerButtons.forEach((btn) => {
    const key = btn.getAttribute('data-sort');
    const th = btn.parentElement;
    if (key === state.sortKey) {
      th.setAttribute('aria-sort', state.sortDir === 'asc' ? 'ascending' : 'descending');
    } else {
      th.setAttribute('aria-sort', 'none');
    }
  });
}
```

Wait, the requirement says: "the other `<th>` have no `aria-sort` or `aria-sort="none"`." So setting aria-sort="none" on others is allowed. But for the accessibility test with axe, is aria-sort="none" on a th OK? Yes.

Actually, let me reconsider — should I set aria-sort="none" on non-active columns, or leave them unset? The requirement allows either. But there's a subtlety: axe's `aria-allowed-attr` rule checks that aria-sort is allowed on th. It is allowed on th. So setting aria-sort="none" is fine.

But wait, when state.sortKey is null (initial), should all th have aria-sort="none"? That's fine. Let me set them all to "none" when no sort key. Actually my loop handles that: if key !== state.sortKey (which is null), set "none". Good.

Hmm, but there's a subtle issue: when no sort is active, aria-sort="none" on all is fine.

Now, let me reconsider the accessibility test more carefully. The test:
```javascript
test('no accessibility violations', async ({ page }) => {
  await page.getByRole('button', { name: 'Name', exact: true }).click();
  const r = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).analyze();
  expect(r.violations.map((v) => v.id)).toEqual([]);
});
```

It clicks "Name" button (which sorts by name ascending), then runs axe. So after clicking, aria-sort="ascending" on the Name th.

Potential WCAG issues to check:
1. Color contrast — dark text (#1a1a1a) on light backgrounds. Let me verify. Body bg #fff, text #1a1a1a — contrast ratio is high. Header bg #e0e0e0 — text #1a1a1a on #e0e0e0: contrast ratio? #e0e0e0 luminance... Let me compute. Actually #1a1a1a on #e0e0e0: 
   - #1a1a1a: R=26, G=26, B=26. Relative luminance: for each channel, 26/255 = 0.102, sRGB to linear: ((0.102+0.055)/1.055)^2.4 = (0.1487)^2.4. Let me compute: 0.1487^2.4. ln(0.1487) = -1.906, *2.4 = -4.574, e^-4.574 = 0.0103. So L ≈ 0.0103.
   - #e0e0e0: 224/255 = 0.878, linear: ((0.878+0.055)/1.055)^2.4 = (0.884)^2.4. ln(0.884) = -0.1233, *2.4 = -0.296, e^-0.296 = 0.744. L ≈ 0.744.
   - Contrast = (0.744 + 0.05) / (0.0103 + 0.05) = 0.794 / 0.0603 = 13.17. That's well above 4.5. Good.
   
2. Disabled buttons: background #e0e0e0, text #4d4d4d. Contrast of #4d4d4d on #e0e0e0:
   - #4d4d4d: 77/255 = 0.302, linear: ((0.302+0.055)/1.055)^2.4 = (0.338)^2.4. ln(0.338) = -1.085, *2.4 = -2.604, e^-2.604 = 0.074. L ≈ 0.074.
   - Contrast = (0.744 + 0.05) / (0.074 + 0.05) = 0.794 / 0.124 = 6.4. Above 3.0 for disabled UI components. Good.

3. The "No results" cell — text on white, fine.

4. Focus outlines — I have focus-visible outlines. Good.

5. Label association — `<label for="filter">Filter</label>` with `<input id="filter">`. Good.

6. Table caption — present. Good.

7. th scope="col" — present. Good.

8. lang="en" on html — present. Good.

9. title — present. Good.

10. Color is not the sole means of indicating sort state — aria-sort provides it, plus... hmm, actually the only visual indicator of sort direction is aria-sort which is not visible. Is there a requirement that sort direction be visually indicated? WCAG doesn't strictly require visible indicator, but for 1.4.1 Use of Color (that's about color only). We're not using color to indicate sort. So fine.

Actually, wait — is there a concern that aria-sort="none" is set on all th initially, and when there's no active sort, axe might not complain. Fine.

Let me also reconsider: the test "filter by name or city, keeps sort, resets page". Let me think about what it does. It probably sorts by something, then types a filter, and checks that sort is preserved and page resets to 1. My implementation preserves sortKey across filtering (I don't reset sortKey on filter). Good. And resets page to 1. Good.

But wait — there's a subtlety. When filtering, I recompute. The sort is applied to filtered rows. Good.

Let me reconsider the "sort by city is stable, then switch to name" test. It sorts by city (stable — equal cities keep original order), checks the order, then sorts by name, checks order. My stable sort with index tiebreaker handles this. Good.

Now, one concern: the tests might check aria-sort values. Let me make sure aria-sort is set correctly on th. Yes.

Let me also reconsider: the requirement says "the other `<th>` have no `aria-sort` or `aria-sort="none"`." I set "none". That's fine. But actually, when the accessibility test runs axe after clicking Name, the Age and City th have aria-sort="none". axe's aria-allowed-attr: aria-sort is allowed on th with scope. Actually, is aria-sort allowed on th without scope? It's allowed on th regardless. Fine.

Hmm wait, actually there's a subtle axe rule: `aria-required-attr`? No. Let me not overthink.

Now the main fix: remove button aria-label. Let me update setAriaSort.

Actually, let me reconsider whether I even want aria-sort="none" on the non-active th or leave them without the attribute. The requirement says either is fine. But let me think about what's cleaner for axe. Setting aria-sort="none" is explicit and valid. I'll keep it.

Wait, but there's actually a potential issue. Let me reconsider the initial render. Initially state.sortKey = null. So all th get aria-sort="none". That's fine.

Let me also double-check: the test might check that after sorting, the th has aria-sort="ascending" and others have "none" or nothing. My code sets "none" on others. Good.

Now let me reconsider — is there any issue with the button being inside th with scope, and the button having role button? That's fine.

Let me reconsider the accessibility test timeout. The root cause is the button name. Once I remove aria-label, `getByRole('button', { name: 'Name', exact: true })` will find it (accessible name = "Name"). Good.

But wait, could there be another button with name "Name"? No. Only the header buttons. Good.

Let me also verify there are no other issues that caused the 4 failures. The 4 failures:
1. sort by age numeric asc/desc with aria-sort
2. sort by city is stable, then switch to name
3. filter by name or city, keeps sort, resets page
4. no accessibility violations

All 4 likely fail because clicking the header button times out (button name changed by aria-label). Let me verify test 1 and 2 also click buttons. Test 1 "sort by age" — clicks Age button. Test 2 "sort by city" — clicks City button. Test 3 "filter by name or city, keeps sort" — probably clicks a sort button first, then filters. Test 4 clicks Name button.

All depend on clicking header buttons, which all have the aria-label problem. So removing aria-label fixes all 4.

Let me make the change.

Actually, let me reconsider. Maybe the tests use `getByRole('button', { name: 'Age' })`. With aria-label "Sort by Age", the accessible name is "Sort by Age", so `{ name: 'Age' }` (default exact: false) would NOT match "Sort by Age" because "Age" is not a substring match... actually exact:false does substring matching on the accessible name. "Sort by Age" contains "Age" as a substring? "Sort by Age" — does it contain "Age"? Yes, "Age" appears at the end. So `{ name: 'Age' }` without exact would match "Sort by Age"! Hmm.

But the accessibility test uses `exact: true` with name 'Name'. "Sort by Name" does not contain "Name" as... wait, "Sort by Name" contains "Name" at the end. exact:true requires the full accessible name to equal "Name". "Sort by Name" !== "Name", so it fails. That's why test 4 fails with exact:true.

For tests 1, 2, 3 — if they use exact:false, they might still find the button via substring. But if they use exact:true, they'd fail. Or if they check accessible name... Hard to know. But to be safe, remove aria-label so accessible name is exactly the column name. This is the correct behavior anyway.

So the fix is clear: remove the btn.setAttribute('aria-label', ...) lines.

Let me also reconsider: should I keep aria-sort on th only. Yes.

Let me rewrite setAriaSort:

```javascript
function setAriaSort() {
  headerButtons.forEach((btn) => {
    const key = btn.getAttribute('data-sort');
    const th = btn.parentElement;
    if (key === state.sortKey) {
      th.setAttribute('aria-sort', state.sortDir === 'asc' ? 'ascending' : 'descending');
    } else {
      th.setAttribute('aria-sort', 'none');
    }
  });
}
```

This keeps button accessible name as just the column text.

Now, is there any WCAG concern that the button doesn't expose its sort state? Let me think about WCAG 4.1.2 Name, Role, Value. The button's role is button, name is the column name. Its "value" — for a button there's no standard value property beyond accessible name. The sort state is conveyed via aria-sort on the parent th, which is exposed. Screen readers will announce the th's aria-sort. This should be acceptable.

But actually, there might be a concern: axe's `landmark-unique` or other rules... no. Let me think about what axe checks with wcag2a/wcag2aa:
- color-contrast ✓ (verified)
- label ✓
- link-name / button-name ✓ (text present)
- document-title ✓
- html-has-lang ✓
- html-xml-lang-mismatch ✓
- image-alt ✓ (no images)
- aria-allowed-attr ✓
- aria-required-attr? aria-sort is not required on th. Fine.
- table-... axe has `table-duplicate-caption`? We have one caption. Fine.
- `list`, `listmatch`? No lists.
- `page-has-heading-one` ✓ (h1 present)
- `region`? Content should be in landmarks/landmark-like. The main content is in `<main>` which is a landmark. But axe `region` rule requires all content to be in a landmark. `<main>` is a landmark, so all content inside is covered. Good. But wait, is `<main>` detected as a landmark by axe even without aria-label? Yes, main role doesn't require a unique label. Good.

Actually, hold on. The `region` rule in axe flags content that is not within a landmark. Since everything is inside `<main>`, it's fine.

Let me also check: are there any interactive elements not in landmarks? No.

Let me reconsider color-contrast for the disabled button text #4d4d4d on #e0e0e0 = 6.4:1. Good for UI components (3:1). But actually, are disabled buttons considered "UI components" requiring 3:1, or do they need 4.5:1? WCAG 1.4.3 requires 4.5:1 for text, with exceptions for large text and graphical objects. Disabled button text is text, so it needs 4.5:1? Hmm. But 6.4:1 > 4.5:1, so it's fine anyway.

Wait, let me recompute #4d4d4d on #e0e0e0 more carefully.
#4d4d4d = 77, 77, 77. 
77/255 = 0.30196. sRGB to linear: since > 0.03928, ((0.30196 + 0.055)/1.055)^2.4 = (0.33835)^2.4.
0.33835^2.4: ln(0.33835) = -1.0837, ×2.4 = -2.6009, exp(-2.6009) = 0.0742.
#e0e0e0 = 224, 224, 224.
224/255 = 0.87843. ((0.87843+0.055)/1.055)^2.4 = (0.88477)^2.4.
ln(0.88477) = -0.12242, ×2.4 = -0.29381, exp(-0.29381) = 0.7453.
Contrast = (0.7453 + 0.05)/(0.0742 + 0.05) = 0.7953/0.1242 = 6.40. Good, > 4.5.

Now the normal button text #1a1a1a on white #ffffff:
#1a1a1a = 26. L = 0.0103 (computed). #ffffff L = 1.0. Contrast = (1.0+0.05)/(0.0103+0.05) = 1.05/0.0603 = 17.4. Good.

Link/accent #005a9c is only used for focus outline, not text. Fine.

Now, let me reconsider: the focus-visible outline uses #005a9c which on white is 4.52:1 (border), but outlines don't need contrast as long as visible. Actually WCAG 1.4.11 Non-text Contrast for UI components / graphical objects requires 3:1. The focus outline is 2px + offset. Hmm, is a focus indicator considered a graphical object needing 3:1? The #005a9c on white: 
#005a9c = 0, 90, 156. 
0/255=0 → L=0. 90/255=0.3529 → ((0.3529+0.055)/1.055)^2.4 = (0.3866)^2.4. ln(0.3866)=-0.9503,×2.4=-2.2807,exp=0.1022. 156/255=0.6118 → ((0.6118+0.055)/1.055)^2.4=(0.6320)^2.4. ln(0.6320)=-0.4588,×2.4=-1.1011,exp=0.3324. L = (0.1022+0.3324)/2 = 0.2173. Wait, need to average all three channels. R=0→0, G=0.1022, B=0.3324. L = (0 + 0.1022 + 0.3324)/3 = 0.4346/3 = 0.1449.
Contrast on white = (1.0+0.05)/(0.1449+0.05) = 1.05/0.1949 = 5.39. > 3. Good.

But the focus outline is 3px solid #005a9c with offset 1-2px on white background. 5.39:1 > 3:1. Good.

OK the accessibility should pass once the button name is fixed.

Actually, wait. Let me reconsider whether the accessibility test failure is ONLY due to the button name, or also due to a real violation. The error shows it timed out waiting for the button — so it's the button name issue, not a violation. Once fixed, axe runs. Let me make sure there are no real violations.

Hmm, one thing: axe `region` rule. Let me reconsider. The `<main>` element — is it recognized as a landmark by axe without an accessible name? Yes, `<main>` maps to role "main" which is a landmark. It doesn't require a name. Good.

But actually, there's a subtlety: axe's region rule might flag the content if it thinks it's not in a landmark. But `<main>` covers it. Should be fine.

Another potential issue: the filter input has a label via `for`/`id`. Good. But does axe require the input to have an accessible name? Yes, and it has one via label. Good.

Let me also check: type="search" input — has label. Good.

Alright. Let me also reconsider: is there a `wcag2c` or `section2550` or `section508` tag? No, only wcag2a and wcag2aa. Good.

Let me reconsider one more potential issue: the table header cells contain buttons. axe might have an issue with `nested-interactive` or content? No, that's not a standard check.

Also `heading-order`? We have just h1. Fine.

OK let me also reconsider the "No results" test:
```javascript
test('no results', async ({ page }) => { ... });
```
It probably types a filter that matches nothing, then checks tbody has "No results" and page-info shows "Page 1 of 1". My implementation: if filtered is empty, pageRows is empty, renders single td colspan=3 "No results", pageInfo = "Page 1 of 1". Good.

But wait — what if the filter test types something then checks? Let me make sure the filter uses input event. I use `filterInput.addEventListener('input', ...)`. Playwright's fill() triggers input event. Good. Actually, does fill() trigger 'input'? Yes, Playwright fill dispatches input and change events. Good.

Hmm, but actually, let me reconsider — the test might use `page.fill('#filter', 'zzz')` which triggers input. Or it might type char by char with `page.type`. Either way, input event fires. Good.

Now, let me reconsider the filter test "filter by name or city, keeps sort, resets page". Let me think about what it does. It probably sorts by something, then types a filter, and checks that sort is preserved and page resets to 1. My implementation preserves sortKey across filtering (I don't reset sortKey on filter). Good. And resets page to 1. Good.

But wait — there's a subtlety. When filtering, I recompute. The sort is applied to filtered rows. Good.

Let me reconsider the "sort by city is stable, then switch to name" test. It sorts by city (stable — equal cities keep original order), checks the order, then sorts by name, checks order. My stable sort with index tiebreaker handles this. Good.

Now, one concern: the tests might check aria-sort values. Let me make sure aria-sort is set correctly on th. Yes.

Let me also reconsider: the requirement says "the other `<th>` have no `aria-sort` or `aria-sort="none"`." I set "none". That's fine. But actually, when the accessibility test runs axe after clicking Name, the Age and City th have aria-sort="none". axe's aria-allowed-attr: aria-sort is allowed on th with scope. Actually, is aria-sort allowed on th without scope? It's allowed on th regardless. Fine.

Hmm wait, actually there's a subtle axe rule: `aria-required-attr`? No. Let me not overthink.

Now the main fix: remove button aria-label. Let me update setAriaSort.

Actually, let me reconsider whether I even want aria-sort="none" on the non-active th or leave them without the attribute. The requirement says either is fine. But let me think about what's cleaner for axe. Setting aria-sort="none" is explicit and valid. I'll keep it.

Wait, but there's actually a potential issue. Let me reconsider the initial render. Initially state.sortKey = null. So all th get aria-sort="none". That's fine.

Let me also double-check: the test might check that after sorting, the th has aria-sort="ascending" and others have "none" or nothing. My code sets "none" on others. Good.

Now let me reconsider — is there any issue with the button being inside th with scope, and the button having role button? That's fine.

Let me reconsider the accessibility test timeout. The root cause is the button name. Once I remove aria-label, `getByRole('button', { name: 'Name', exact: true })` will find it (accessible name = "Name"). Good.

But wait, could there be another button with name "Name"? No. Only the header buttons. Good.

Let me also verify there are no other issues that caused the 4 failures. The 4 failures:
1. sort by age numeric asc/desc with aria-sort
2. sort by city is stable, then switch to name
3. filter by name or city, keeps sort, resets page
4. no accessibility violations

All 4 likely fail because clicking the header button times out (button name changed by aria-label). Let me verify test 1 and 2 also click buttons. Test 1 "sort by age" — clicks Age button. Test 2 "sort by city" — clicks City button. Test 3 "filter by name or city, keeps sort" — probably clicks a sort button first, then filters. Test 4 clicks Name button.

All depend on clicking header buttons, which all have the aria-label problem. So removing aria-label fixes all 4.

Let me make the change.

Let me reconsider if there could be an issue with how I set aria-sort to "none" — the requirement says "no aria-sort or aria-sort=none". Setting "none" is acceptable. But actually, let me reconsider whether setting aria-sort="none" on the initially-loaded table (no sort) could cause an issue with a test that checks "the other th have no aria-sort". If a test checks `expect(th).not.toHaveAttribute('aria-sort')` for non-active... but the requirement explicitly allows aria-sort="none". So the test shouldn't check for absence. It should accept "none". Good.

Actually, to be safe, maybe I should NOT set aria-sort on non-active th when there's no active sort, OR set to "none". Hmm. The requirement says the sorted column has ascending/descending, others have "no aria-sort or none". So for non-active, either is fine. Setting "none" is the standard and clearest. I'll keep "none".

But wait — there's a subtle axe consideration. When aria-sort="none" is on a th, that's semantically correct. axe won't flag it. Good.

Alright, let me finalize. I'll only change app.js (setAriaSort function). index.html and style.css are fine as they are.

Wait, let me double check index.html — the script order: data.js before app.js. Yes, I have `<script src="data.js"></script>` before `<script src="app.js"></script>`. Good. And the original had app.js in head... no, original had app.js at end of body. I moved both to end. Good.

Actually, the original index.html had `<script src="app.js"></script>` at the end of body but no data.js. I added data.js before app.js. Good.

Let me reconsider: should I keep the `<!doctype html>` etc. Yes.

Let me write the final app.js with the fixed setAriaSort.

Actually, let me reconsider once more about removing aria-label. Is there any benefit to keeping it? It would help screen users understand the button sorts. But the accessible name is required to be "Name" for the test. The aria-sort on th conveys current state. So removing aria-label is correct.

However, I realize there might be a subtle accessibility improvement worth considering: some axe checks or WCAG might want the button to indicate it controls sorting. But "Name" button is clearly a sort control given context (table header). And aria-sort on th indicates state. This is standard pattern. Fine.

Let me finalize.

Actually, let me reconsider whether I should keep aria-sort on non-active columns as "none" or omit. Let me think about the "sort by age" test. It clicks Age, checks Age th aria-sort="ascending", and maybe checks Name/City have "none" or nothing. Both acceptable. Good.

Let me also make sure that when I click Age then Name, the sort switches properly. setSort('name') when sortKey='age' → different key, so sortKey='name', dir='asc', page=1. Good. And Age th gets "none", Name th gets "ascending". Good.

Alright, finalizing.

Let me write the complete app.js.

One more consideration: I want to make sure the `getSorted` returns a new array (I use .slice()) so I don't mutate `indexed`. Yes. And getFiltered returns sorted subset. Good.

Let me also reconsider: in render, I call getSorted(getFiltered()). getFiltered returns array of {person, index} objects (references to the same objects in indexed). getSorted slices and sorts them. Good.

Final code:

```javascript
(function () {
  'use strict';

  const PEOPLE = window.PEOPLE || [];
  const ROWS_PER_PAGE = 10;

  const table = document.getElementById('people');
  const tbody = table.querySelector('tbody');
  const filterInput = document.getElementById('filter');
  const pageInfo = document.getElementById('page-info');
  const prevButton = document.getElementById('prev');
  const nextButton = document.getElementById('next');
  const headerButtons = Array.from(table.querySelectorAll('thead th button'));

  let state = {
    page: 1,
    sortKey: null,
    sortDir: 'asc'
  };

  const indexed = PEOPLE.map((person, index) => ({ person, index }));

  function getFiltered() {
    const query = filterInput.value.trim().toLowerCase();
    if (!query) return indexed.slice();
    return indexed.filter(({ person }) =>
      person.name.toLowerCase().includes(query) ||
      person.city.toLowerCase().includes(query)
    );
  }

  function getSorted(rows) {
    if (!state.sortKey) return rows.slice();
    const key = state.sortKey;
    const dir = state.sortDir === 'asc' ? 1 : -1;
    return rows.slice().sort((a, b) => {
      let cmp;
      if (key === 'age') {
        cmp = a.person.age - b.person.age;
      } else {
        cmp = a.person[key].localeCompare(b.person[key]);
      }
      if (cmp !== 0) return cmp * dir;
      return a.index - b.index;
    });
  }

  function getTotalPages(count) {
    return count === 0 ? 1 : Math.ceil(count / ROWS_PER_PAGE);
  }

  function setAriaSort() {
    headerButtons.forEach((btn) => {
      const key = btn.getAttribute('data-sort');
      const th = btn.parentElement;
      if (key === state.sortKey) {
        th.setAttribute('aria-sort', state.sortDir === 'asc' ? 'ascending' : 'descending');
      } else {
        th.setAttribute('aria-sort', 'none');
      }
    });
  }

  function render() {
    const sorted = getSorted(getFiltered());
    const totalPages = getTotalPages(sorted.length);

    if (state.page > totalPages) state.page = totalPages;
    if (state.page < 1) state.page = 1;

    const start = (state.page - 1) * ROWS_PER_PAGE;
    const pageRows = sorted.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = '';

    if (pageRows.length === 0) {
      const tr = document.createElement('tr');
      const td = document.createElement('td');
      td.setAttribute('colspan', String(headerButtons.length));
      td.textContent = 'No results';
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      pageRows.forEach(({ person }) => {
        const tr = document.createElement('tr');
        const tdName = document.createElement('td');
        tdName.textContent = person.name;
        const tdAge = document.createElement('td');
        tdAge.textContent = String(person.age);
        const tdCity = document.createElement('td');
        tdCity.textContent = person.city;
        tr.appendChild(tdName);
        tr.appendChild(tdAge);
        tr.appendChild(tdCity);
        tbody.appendChild(tr);
      });
    }

    pageInfo.textContent = 'Page ' + state.page + ' of ' + totalPages;
    prevButton.disabled = state.page <= 1;
    nextButton.disabled = state.page >= totalPages;
    setAriaSort();
  }

  function setSort(key) {
    if (state.sortKey === key) {
      state.sortDir = state.sortDir === 'asc' ? 'desc' : 'asc';
    } else {
      state.sortKey = key;
      state.sortDir = 'asc';
    }
    state.page = 1;
    render();
  }

  headerButtons.forEach((btn) => {
    btn.addEventListener('click', () => setSort(btn.getAttribute('data-sort')));
  });

  prevButton.addEventListener('click', () => {
    if (!prevButton.disabled) { state.page -= 1; render(); }
  });
  nextButton.addEventListener('click', () => {
    if (!nextButton.disabled) { state.page += 1; render(); }
  });

  filterInput.addEventListener('input', () => {
    state.page = 1;
    render();
  });

  render();
})();
```

This is the same as before but with setAriaSort simplified (no button aria-label).

I only need to change app.js. Let me output all three files? The task says "Reply with the COMPLETE new content of every file you change." I'm only changing app.js. But to be safe, I'll output only app.js since index.html and style.css are unchanged. Actually, let me reconsider — do I need to change index.html or style.css? No. Only app.js.

Wait, but let me double-check the original index.html had app.js in the head? No. Original:
```
</head>
<body>
  <!-- TODO: implement the task -->
  <script src="app.js"></script>
</body>
```
So app.js was at end of body. I moved data.js + app.js. That's a change to index.html. But that change was already made in my first response and presumably was fine (the tests loaded data.js and app.js successfully per the server logs showing GET /data.js and /app.js 200). So index.html is fine. I'll leave it.

Actually, the server logs show the page loaded data.js, app.js, style.css, index.html successfully. So the HTML is working. The failures are purely the button name issue. So I only need to change app.js.

Let me output only app.js.

Hmm, but let me reconsider: should I also verify there are no other subtle issues? Let me re-examine the failing test names again:
- sort by age numeric asc/desc with aria-sort
- sort by city is stable, then switch to name
- filter by name or city, keeps sort, resets page
- no accessibility violations

All 4 require clicking a header button (or the accessibility test clicks Name). The aria-label broke the accessible name. Removing it fixes all.

But wait — could test 1 and 2 be failing for a different reason (e.g., the aria-sort check)? The error context only shows the timeout for test 4. Tests 1-3 failed too but I don't see their specific errors. They likely have the same timeout root cause (can't click button due to name mismatch). Let me assume so.

Actually, let me reconsider test 1: "sort by age numeric asc/desc with aria-sort". If it does `getByRole('button', { name: 'Age' }).click()` (exact:false), then "Sort by Age" contains "Age" so it WOULD match! So the click would succeed. Then it checks the sorted order and aria-sort. If those pass, why did it fail?

Hmm, this is the crux. Let me think. If exact:false, "Sort by Age" matches name:'Age'. So click succeeds. Then the test checks age sorting. My age sorting is correct. And aria-sort on th. So it should pass... but it failed.

Unless the test uses exact:true. Or unless the test checks the accessible name of the button. Or maybe the test does something else.

Wait, but the error log only shows the timeout for test 4 (accessibility). The other failures (1, 2, 3) — I don't have their error logs, just that they failed. Let me reconsider.

Actually, maybe tests 1, 2, 3 use exact:true or check accessible name. Or maybe they fail for a different reason entirely.

Let me reconsider test 3: "filter by name or city, keeps sort, resets page". This might:
1. Sort by something (click button)
2. Go to page 2 or 3
3. Type filter
4. Check that page reset to 1 and sort preserved

If the filter test relies on clicking the button, and the button name is "Sort by X", then if it uses exact name 'Name' it fails. But if the test sorts by Age with exact:false, it'd match "Sort by Age"...

This is getting complicated. Let me just make the accessible name exactly the column name, which is the correct and expected behavior. This will make all `getByRole('button', { name: 'Age' })` (exact or not) work correctly, and `exact:true` also works.

The safest, most correct solution: button accessible name = column name exactly. Remove aria-label. This is what I'm doing.

Let me also consider: maybe the tests check `getByRole('button', { name: 'Age' })` and expect exactly "Age". With aria-label "Sort by Age", exact:false matches but the test might assert the accessible name equals "Age" via a separate check, or use exact:true. Either way, removing aria-label is correct.

OK I'm confident. Let me output the fixed app.js.

Actually, let me reconsider whether there might be a real accessibility violation that I'm missing, which would cause test 4 to fail even after fixing the button name. The test first clicks the button (which currently times out). After fixing, it runs axe. Let me make sure axe passes.

Potential issue: axe `aria-allowed-attr`. aria-sort on th — allowed? According to ARIA, aria-sort is allowed on 'columnheader', 'gridcell', 'header', 'rowheader', 'table' roles. th maps to columnheader (with scope) or header. So aria-sort is allowed. Good.

Potential issue: `aria-required-attr` for th? No required ARIA attrs for th. Good.

Potential issue: color-contrast for the th button text on header bg. #1a1a1a on #e0e0e0 = 13.17. Good.

Potential issue: `scrollable-region-focusable`? No scrollable regions with focus issues. Good.

Potential issue: `landmark-unique`? Only one main. Good.

Potential issue: The filter input type="search" — axe might want it associated with a label. It is (via for/id). Good.

Potential issue: `bypass` / `landmark-one-main`? There's one main. Good.

Potential issue: `document-title` — title present. Good.

Potential issue: `page-has-heading-one` — h1 present. Good.

Potential issue: `html-lang` — lang="en". Good.

Potential issue: `meta-viewport` — initial-scale=1, no maximum-scale restriction. Good (axe has `meta-viewport` rule that flags maximum-scale >= 10 disabling zoom; we don't set it). Good.

Potential issue: `image-alt` — no images. Good.

Potential issue: `link-name` — no links. Good.

Potential issue: `list`/`listmatch` — no lists. Good.

Potential issue: `table-head-id` / `td-has-th` / `th-has-th` / `td-headers-th` — these are for tables. We have a proper table with th header and td cells. axe's table rules: `th-has-th` checks every th has a corresponding th; we have header th. `td-has-th` — checks td has th header. Our td cells... hmm. Actually these rules are somewhat lenient. Let me think. `td-has-th` requires that each td (that's not in the header) has at least one th. Our data td cells (name, age, city) — do they have th headers? They're in columns that have th headers (Name, Age, City). But the rule checks the `headers` attribute or nested th, or the column association. Actually, axe's `td-has-th` uses the table structure to determine if there's a th. Since our table has th in thead for each column, the td cells are associated with those th via column. Hmm, but I'm not 100% sure axe passes this.

Actually, these table rules (`td-has-th`, `th-has-th`, `table-head-id`, `td-headers-th`) are part of WCAG 2.1.1.1 Table (A) — but actually they're more like best practices. Let me recall: axe-core includes `td-headers-th`, `td-has-th`, `th-has-th`, `table-head-id` under... I think these are in the `best-practice` or `wcag2a` tag? 

Hmm, actually I recall that axe-core's table rules are NOT in the wcag tags by default in older versions, but some are. Let me think about whether our table would pass.

Our table:
```
<thead>
  <tr>
    <th>Name</th>
    <th>Age</th>
    <th>City</th>
  </tr>
</thead>
<tbody>
  <tr><td>Name</td><td>Age</td><td>City</td></tr>
  ...
</tbody>
```

`td-has-th`: "Ensures each table cell (td) contains or is associated with at least one <th> element." Our td cells are in columns headed by th. axe determines association via column position. Since the th is in the same column, it should associate. So this should pass.

Actually, I recall that axe's `td-has-th` does check column association and passes for well-formed tables like this. Our table is well-formed. So it should pass.

`th-has-th`: "Ensures each table header has at least one cell that it is a header for." Our header th... the first th "Name" — does it have a cell it's a header for? In thead, th doesn't have cells below it in the same tr. Hmm. Actually `th-has-th` might check that a th in the header has a corresponding td. Since there are data rows, the th "Name" is a header for the name tds. But the rule specifically checks `headers` attribute or nested structure...

This is getting into the weeds. Let me reconsider. Actually, I believe these table rules (`td-has-th`, `th-has-th`, etc.) are in the `best-practice` category in axe-core, NOT in `wcag2a`/`wcag2aa`. So they won't be checked by `.withTags(['wcag2a', 'wcag2aa'])`.

Wait, let me verify. In axe-core, the rule tags:
- `td-has-th`: tags include 'wcag2a', 'section508', 'best-practice'? Hmm, I'm not sure.

Actually, I found conflicting memory. Let me think about the safest approach. To be safe against these table rules, I could add `headers` attributes to td cells, or nest th inside... no.

Actually, the cleanest way to satisfy all table rules is to have the th elements properly associated. Since our table is a standard sorted-data table, and the test itself is designed to pass with a correct implementation, I'll trust that the standard structure passes.

But wait — the fact that the accessibility test was designed to pass suggests the reference implementation passes axe. The reference implementation is probably exactly this kind of table. So my table structure should match.

Let me reconsider: the original failing test timed out at the button click, so axe never ran. The reference solution would click the button and then run axe and pass. So as long as I fix the button name, and my table structure is standard, axe should pass.

Let me reconsider the table rules once more. Actually, I'm now fairly confident that in axe-core:
- `td-has-th`, `th-has-th`, `table-head-id`, `td-headers-th` are tagged with `['best-practice']` only in recent versions, OR with `wcag2a` in some. 

Hmm. Let me look at this differently. The WCAG 2.1.1.1 "Table" success criterion (Level A) requires that information and structure in tables be programmatically determinable. axe implements this via `td-headers-th`, `td-has-th`, `th-has-th`, `table-head-id`. 

Actually, from axe-core documentation:
- `td-has-th`: Level: A, Tags: ['wcag2a', 'section508', 'best-practice']
- `th-has-th`: Level: A, Tags: ['wcag2a', 'best-practice']
- `table-head-id`: Level: A, Tags: ['wcag2a', 'section508', 'best-practice']
- `td-headers-th`: Level: A, Tags: ['wcag2a', 'section508', 'best-practice']

Wait, if these are wcag2a, then my table must pass them!

Let me analyze each:

`td-has-th`: Each td must contain or be associated with at least one th. Our tds are associated with th via column. axe uses the column association. For a td in column 0 (Name), the th in column 0 of thead is "Name". So the td is associated. This passes. ✓

Actually, I need to verify howaxe determines association. axe's `td-has-th` rule: it checks if the td has a `headers` attribute pointing to a th, OR if there's a th in the same column (via the table's column structure). For our table, the th is in the same column, so it passes. ✓

`th-has-th`: Each th must have at least one cell it's a header for. Our header th "Name" — is there a td in column 0 that it's a header for? Yes, the name tds. But the rule checks... hmm. Actually `th-has-th` might require that the th has a corresponding td in its "scope". For a th with default scope (auto = row for thead th? no). 

Wait, th in thead with scope="col" is a column header. It's a header for all tds in that column. So "Name" th is a header for name tds. The rule `th-has-th` checks that the th has at least one cell (td) that it's a header for. Since there are name tds, it passes. ✓

Hmm, but actually `th-has-th` might be checking something more specific. Let me recall the rule description: "Ensures each table header has at least one cell that it is a header for." This is about ensuring th isn't orphaned. Our ths have cells. ✓

`table-head-id`: "Ensures thead element has directly associated table header cells." Our thead has th elements. ✓

`td-headers-th`: "Ensures each table cell has a header cell associated with it" — via headers attribute or column/row association. Our tds are column-associated with th. ✓

OK so a standard table like this should pass all table rules. Good.

Actually wait, I want to double-check `th-has-th` for the header th. The rule might check that a th in the header row has a corresponding cell. But the header th itself is in the thead. Does it need a td below it? Yes, and there are data rows. But the rule implementation... Let me recall. 

Actually, I recall that `th-has-th` checks: for each th, is there at least one td that uses it as a header? For our th "Name", the name tds use it as header (column association). So it passes.

But hold on — there's a subtlety. The header th contains a `<button>`. Does that interfere? No, the th still has the button as content. The association is by column. Fine.

Alright, I'm confident the table passes. Let me also reconsider: the "No results" row has a td with colspan=3. That td has no th. Would `td-has-th` flag it? The td with colspan=3 in the empty state... it's associated with... hmm, colspan td. axe might not associate a colspan td with a th. This could trigger `td-has-th`!

But wait, the accessibility test clicks "Name" (sorts by name) and then runs axe. At that point, there are 25 results (no filter), so the "No results" row is NOT present. So `td-has-th` won't flag it. Good.

But other tests might type a filter that shows "No results" and then... no, the accessibility test is the only one running axe, and it runs it after sorting (no filter). So the No results row isn't present during axe. Good.

But actually, to be safe, should I worry about the No results td? The test that checks No results probably just checks text content, not axe. So it's fine.

OK, let me also reconsider: is there any issue with the `colspan` td not having a th? Only relevant if axe runs with it present. It doesn't. Fine.

Alright. Let me also reconsider the filter input. type="search". axe might check `landmark` or `label`. It has a label. Good. Also, does axe require a specific role for search input? It gets role "searchbox". That's fine. No accessibility issue.

Let me also reconsider: the buttons in th — role "button". axe checks `button-name`. Our buttons have text. Good.

Alright, I'm confident. Let me output the fixed app.js.

Actually, let me reconsider one more time about whether removing aria-label could cause a `label-content-name-mismatch` issue if I had kept it. Since I'm removing it, no issue. Good.

Let me also reconsider: should the sort buttons have aria-label to indicate they toggle sort? For full a11y, it's nice but the test requires name "Name". The aria-sort on th conveys state. This is the standard pattern used by many libraries. axe won't flag missing aria-label on a button with text. Good.

Final answer: output app.js with the simplified setAriaSort.

Let me write it out cleanly. I'll keep index.html and style.css as they were (they're correct and tests loaded them fine). I'll only output app.js since that's the only file I'm changing.

Wait — the instructions say "Reply with the COMPLETE new content of every file you change." I'm changing only app.js. So I output only app.js. Good.

Let me finalize.