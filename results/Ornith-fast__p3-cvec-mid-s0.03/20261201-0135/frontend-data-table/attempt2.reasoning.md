Let me analyze the test failures. The key error is:

```
Call log:
  - waiting for getByRole('button', { name: 'Age', exact: true })
```

The test is:
```javascript
await page.getByRole('button', { name: 'Age', exact: true }).click();
await page.getByRole('button', { name: 'Age', exact: true }).click();
```

The issue is that the button's accessible name is not "Age" exactly. The problem is likely my CSS `::after` content that adds the arrows. Wait, but the first click should work... Actually the test is waiting for the button and it times out.

Wait, the error says "waiting for getByRole('button', { name: 'Age', exact: true })". This means Playwright cannot find a button with accessible name "Age".

The accessible name of a button is computed from its text content. My button has:
```html
<th scope="col" data-column="age"><button type="button">Age</button></th>
```

The text content is "Age". But wait, I have `::after` content that adds arrows. The `aria-sort` is set to 'none' initially. Let me check the CSS:

```css
thead th[aria-sort="ascending"] button::after {
  content: '▲';
  margin-left: 0.35em;
}

thead th[aria-sort="descending"] button::after {
  content: '▼';
  margin-left: 0.35em;
}
```

Initially all have `aria-sort="none"`, so no `::after`. So the accessible name should be "Age".

Hmm, but the test can't find it. Let me think about why.

Actually, wait. The issue might be that the button is disabled? No.

Let me reconsider. The test at line 75:
```javascript
await page.getByRole('button', { name: 'Age', exact: true }).click();
```

This is the first click. Then line 76 is the second click. The error is on line 76. But the call log only shows "waiting for getByRole('button', { name: 'Age', exact: true })".

Actually the call log shows the waiting for the locator at line 76. So the first click at line 75 succeeded, and the second click at line 76 is timing out.

Why would the second click fail? After the first click, `sortColumn` = 'age', `sortDir` = 'ascending'. The `aria-sort` on the age header becomes 'ascending', which adds `::after` content '▲'. So the button's accessible name becomes "Age ▲" or "Age▲". With `exact: true`, this won't match "Age" anymore!

That's the bug. The `::after` arrows change the accessible name of the button, so `getByRole('button', { name: 'Age', exact: true })` fails on subsequent clicks.

I need to fix this. The arrows should be visually shown but not affect the accessible name.

Options:
1. Use `aria-label` on the button to force the accessible name to just "Age". This overrides the content-based accessible name computation.

Let me add `aria-label="Name"`, `aria-label="Age"`, `aria-label="City"` to each button. This forces the accessible name regardless of the `::after` content.

Actually, the accessible name computation: if `aria-label` is present, it takes precedence over the text content. So `aria-label="Age"` will make the accessible name "Age" exactly.

Let me update the HTML:

```html
<thead>
  <tr>
    <th scope="col" data-column="name"><button type="button" aria-label="Name">Name</button></th>
    <th scope="col" data-column="age"><button type="button" aria-label="Age">Age</button></th>
    <th scope="col" data-column="city"><button type="button" aria-label="City">City</button></th>
  </tr>
</thead>
```

This should fix the accessible name issue.

Now let me think about the other failing tests:

Test 1: "sort by age numeric asc/desc with aria-sort" - failed
Test 2: "sort by city is stable, then switch to name" - failed
Test 3: "filter by name or city, keeps sort, resets page" - failed (timeout)

All three involve clicking the Age button twice (or multiple times), which triggers the `::after` arrow issue.

Wait, let me reconsider. Actually let me re-examine. The "stable sort" test:

Test 2: "sort by city is stable, then switch to name"
This sorts by city, checks stability, then switches to name. This involves clicking the City button and then the Name button. The `::after` arrows would change the accessible names.

Actually, the issue is consistent: the `::after` content changes the accessible name, breaking `getByRole` with `exact: true`.

Let me verify by adding `aria-label` to all buttons.

Actually, let me reconsider whether there are other issues. Let me look at the sort logic again.

For test 1 "sort by age numeric asc/desc with aria-sort":
- Click Age → ascending
- Click Age → descending
- Check aria-sort values
- Check rows sorted numerically

My code:
```javascript
els.headers.forEach(th => {
  const col = th.dataset.column;
  th.addEventListener('click', () => {
    if (state.sortColumn === col) {
      state.sortDir = state.sortDir === 'ascending' ? 'descending' : 'ascending';
    } else {
      state.sortColumn = col;
      state.sortDir = 'ascending';
    }
    state.page = 1;
    render();
  });
});
```

This looks correct.

For the aria-sort:
```javascript
function updateSortIndicators() {
  els.headers.forEach(th => {
    const col = th.dataset.column;
    th.setAttribute('aria-sort', col === state.sortColumn ? state.sortDir : 'none');
  });
}
```

This sets aria-sort to ascending/descending for the active column, none for others. Good.

Now, the main fix is adding aria-label. Let me also double check the accessible name issue won't affect other tests.

Actually, let me reconsider the filter test. After clicking Age twice, the sort is descending by age. Then fill filter 'an'. The filter keeps sort and resets page. The test then checks rows.

The bug is purely the accessible name. Let me add aria-label.

Let me also reconsider: the test uses `getByRole('button', { name: 'Age', exact: true })`. With `aria-label="Age"`, the accessible name is "Age". Good.

But wait, will `aria-label` override the `::after`? Yes, `aria-label` takes precedence over text content in accessible name computation. The `::after` pseudo-element content is not part of the accessible name when `aria-label` is set.

Let me update the files.

Actually, let me also verify there are no other issues. Let me re-read the requirements.

Requirement 3: "The sorted column's `<th>` has `aria-sort="ascending"` or `aria-sort="descending"`; the other `<th>` have no `aria-sort` or `aria-sort="none"`."

I use 'none' for others. Good.

Requirement 4: Filtering. "If nothing matches, the `<tbody>` contains a single row whose text is 'No results', and `#page-info` shows `Page 1 of 1`."

My code handles this.

Let me also verify the "No results" test. It filters with something that matches nothing.

Let me check my filter:
```javascript
function getFilteredData() {
  const term = state.filter.trim().toLowerCase();
  const rows = PEOPLE.map((p, i) => ({ ...p, _origIndex: i }));
  if (!term) return rows;
  return rows.filter(p =>
    p.name.toLowerCase().includes(term) || p.city.toLowerCase().includes(term)
  );
}
```

This looks good.

Now let me finalize. The main change is adding aria-label to the buttons.

Let me update index.html.

Actually, I'll keep everything else the same and just add the aria-label attributes.

Let me write out the complete files.

Let me reconsider the CSS for arrows. Since aria-label overrides the accessible name, the arrows won't affect the accessible name. Good.

One more consideration: the `aria-sort` on the th. The test "sort by city is stable, then switch to name" will check aria-sort on headers. Let me make sure the aria-sort is properly set.

Initial state: sortColumn = null, so all headers get 'none'. Good.

After sorting by city: city header gets 'ascending', others 'none'. Good.

After switching to name: name header gets 'ascending', others 'none'. Good.

Alright, let me write the final files.

Actually, let me double-check one thing about the stable sort test. It sorts by city, which has ties (multiple people in same city). The stability should preserve original order.

My sort uses `_origIndex` as tie-breaker. Good.

Let me verify the data for city sorting. Cities:
- Naples: Ada (0), Margaret (4), Katherine (14), Bjarne (19)
- Rome: Alan (1), Linus (3), Dennis (5), Anita (18)
- Venice: Grace (2), Radia (8), Niklaus (21)
- Turin: Barbara (6), Donald (9), Hedy (12)
- Florence: Ken (7), Tim (11)
- Milan: Frances (10), John (13), Sophie (16), Guido (17)
- Bologna: Edsger (15), Adele (22)
- Genoa: Shafi (20), Brian (23), Jean (24)

Sorted by city alphabetically:
- Bologna: Edsger (15), Adele (22)
- Florence: Ken (7), Tim (11)
- Genoa: Shafi (20), Brian (23), Jean (24)
- Milan: Frances (10), John (13), Sophie (16), Guido (17)
- Naples: Ada (0), Margaret (4), Katherine (14), Bjarne (19)
- Rome: Alan (1), Linus (3), Dennis (5), Anita (18)
- Turin: Barbara (6), Donald (9), Hedy (12)
- Venice: Grace (2), Radia (8), Niklaus (21)

Total: 2+2+3+4+4+4+3+3 = 25. Good.

The stable sort preserves original order within each city. Good.

Now let me write the final files.

Let me update index.html with aria-label attributes.