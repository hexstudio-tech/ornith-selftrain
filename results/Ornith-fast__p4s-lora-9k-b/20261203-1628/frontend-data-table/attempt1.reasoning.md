Let me build this sortable, filterable, paginated data table. Let me carefully go through the requirements.

Requirements:
1. A `<main>` with an `<h1>`, a `<label for="filter">Filter</label>` with `<input id="filter" type="search">`, and a `<table id="people">` with a `<caption>`, a `<thead>` with exactly 3 `<th scope="col">` in the order Name, Age, City (each containing a `<button>` with that text), and a `<tbody>`. Each data row has 3 `<td>`: name, age, city.

2. Pagination: 10 rows per page. Below the table: `<button id="prev">Previous</button>`, `<span id="page-info">` with the text `Page X of Y`, `<button id="next">Next</button>`. `#prev` is disabled on the first page, `#next` is disabled on the last page. Initially: page 1, rows in the original data order.

3. Sorting: clicking a header button sorts by that column ascending; clicking the same one again toggles to descending. Age sorts numerically; Name and City sort alphabetically (`localeCompare`). Sorting keeps the current filter and goes back to page 1. The sorted column's `<th>` has `aria-sort="ascending"` or `aria-sort="descending"`; the other `<th>` have no `aria-sort` or `aria-sort="none"`. For equal values (e.g. same city) keep the original data order (stable sort).

4. Filtering: while typing, show only rows whose name OR city contains the text (case-insensitive), go back to page 1 and update `#page-info`. If nothing matches, the `<tbody>` contains a single row whose text is "No results", and `#page-info` shows `Page 1 of 1`.

5. No WCAG 2 A/AA accessibility violations (colour contrast included).

Let me plan the implementation.

**index.html:**
```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>People Data Table</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <main>
    <h1>People</h1>
    <label for="filter">Filter</label>
    <input id="filter" type="search" placeholder="Filter...">
    <table id="people">
      <caption>People data</caption>
      <thead>
        <tr>
          <th scope="col"><button type="button" data-sort="name">Name</button></th>
          <th scope="col"><button type="button" data-sort="age">Age</button></th>
          <th scope="col"><button type="button" data-sort="city">City</button></th>
        </tr>
      </thead>
      <tbody></tbody>
    </table>
    <div class="pagination">
      <button id="prev" type="button">Previous</button>
      <span id="page-info">Page 1 of 1</span>
      <button id="next" type="button">Next</button>
    </div>
  </main>
  <script src="data.js"></script>
  <script src="app.js"></script>
</body>
</html>
```

Wait, the requirement says load data.js before app.js. Let me put `<script src="data.js"></script>` before `<script src="app.js"></script>`.

**app.js:**

Let me write the logic.

```js
(function () {
  'use strict';

  const data = window.PEOPLE || [];
  const tbody = document.querySelector('#people tbody');
  const filterInput = document.querySelector('#filter');
  const pageInfo = document.querySelector('#page-info');
  const prevBtn = document.querySelector('#prev');
  const nextBtn = document.querySelector('#next');
  const headerButtons = Array.from(document.querySelectorAll('#thead button'));

  const ROWS_PER_PAGE = 10;

  // State
  let sortKey = null;      // 'name' | 'age' | 'city' | null
  let sortDir = 'ascending'; // 'ascending' | 'descending'

  // Keep original order index for stable sort
  const indexed = data.map((item, index) => ({ item, index }));

  function getFiltered() {
    const q = filterInput.value.trim().toLowerCase();
    if (!q) return indexed.slice();
    return indexed.filter(({ item }) =>
      item.name.toLowerCase().includes(q) || item.city.toLowerCase().includes(q)
    );
  }

  function getSorted(list) {
    if (!sortKey) return list.slice();
    const dir = sortDir === 'ascending' ? 1 : -1;
    const sorted = list.slice().sort((a, b) => {
      let cmp;
      if (sortKey === 'age') {
        cmp = a.item.age - b.item.age;
      } else {
        cmp = a.item[sortKey].localeCompare(b.item[sortKey]);
      }
      if (cmp !== 0) return cmp * dir;
      // stable: keep original order
      return a.index - b.index;
    });
    return sorted;
  }

  function render() {
    const filtered = getFiltered();
    const sorted = getSorted(filtered);
    const totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));
    if (currentPage > totalPages) currentPage = totalPages;

    // Build rows
    tbody.innerHTML = '';
    if (sorted.length === 0) {
      const tr = document.createElement('tr');
      const td = document.createElement('td');
      td.colSpan = 3;
      td.textContent = 'No results';
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      const start = (currentPage - 1) * ROWS_PER_PAGE;
      const pageItems = sorted.slice(start, start + ROWS_PER_PAGE);
      for (const { item } of pageItems) {
        const tr = document.createElement('tr');
        const tdName = document.createElement('td');
        tdName.textContent = item.name;
        const tdAge = document.createElement('td');
        tdAge.textContent = String(item.age);
        const tdCity = document.createElement('td');
        tdCity.textContent = item.city;
        tr.appendChild(tdName);
        tr.appendChild(tdAge);
        tr.appendChild(tdCity);
        tbody.appendChild(tr);
      }
    }

    // Page info
    pageInfo.textContent = `Page ${currentPage} of ${totalPages}`;

    // Button states
    prevBtn.disabled = currentPage <= 1;
    nextBtn.disabled = currentPage >= totalPages;

    // aria-sort
    headerButtons.forEach((btn) => {
      const key = btn.getAttribute('data-sort');
      if (key === sortKey) {
        btn.parentElement.setAttribute('aria-sort', sortDir);
      } else {
        btn.parentElement.removeAttribute('aria-sort');
      }
    });
  }

  let currentPage = 1;

  function goToPage(page) {
    const filtered = getFiltered();
    const sorted = getSorted(filtered);
    const totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));
    currentPage = Math.min(Math.max(1, page), totalPages);
    render();
  }

  prevBtn.addEventListener('click', () => goToPage(currentPage - 1));
  nextBtn.addEventListener('click', () => goToPage(currentPage + 1));

  filterInput.addEventListener('input', () => {
    currentPage = 1;
    render();
  });

  headerButtons.forEach((btn) => {
    btn.addEventListener('click', () => {
      const key = btn.getAttribute('data-sort');
      if (sortKey === key) {
        sortDir = sortDir === 'ascending' ? 'descending' : 'ascending';
      } else {
        sortKey = key;
        sortDir = 'ascending';
      }
      currentPage = 1;
      render();
    });
  });

  render();
})();
```

Wait, I need to be careful about the order of declarations. `currentPage` is used in `render()` but declared with `let currentPage = 1;` after `render`. Since `render` is only called at the end and on events, and `currentPage` is declared before that, it's fine due to hoisting of `let` in the same scope. Actually `let` declarations are hoisted but in the temporal dead zone until initialized. Since `render()` is called at the very end after `currentPage` is initialized, it's fine. But to be safe, let me declare `currentPage` at the top.

Let me also reconsider the aria-sort. The requirement says: "The sorted column's `<th>` has `aria-sort="ascending"` or `aria-sort="descending"`; the other `<th>` have no `aria-sort` or `aria-sort="none"`." So I remove aria-sort for non-sorted columns, which satisfies "no aria-sort". Good.

Now, the initial state: sortKey is null, so no column has aria-sort. That's fine.

**Accessibility / colour contrast:**

I need to ensure good colour contrast. Let me use a dark text on light background. Standard black text (#000) on white background has contrast ratio ~21:1, which is great. For buttons, I'll use a dark background with white text.

Let me think about the button contrast. If I use a button with `background: #005a9c` (a blue) and white text, the contrast is good. Let me pick colors carefully.

Let me design a clean, accessible theme:
- Background: #ffffff (white)
- Text: #1a1a1a (near black) — contrast with white is very high.
- Table border: #555
- Header background: #f0f0f0 or a darker shade
- Buttons: background #0b5cad (blue), text white. Let me check contrast of #0b5cad with white. #0b5cad is rgb(11, 92, 173). Relative luminance... let me estimate. Actually, let me use a darker blue to be safe: #004080 or #005a9c.

Let me compute contrast for #005a9c (rgb(0, 90, 156)) on white:
- R: 0/255 = 0 → linear: 0
- G: 90/255 = 0.353 → (0.353+0.055)/1.055 = 0.401^2.2... let me just estimate. Actually let me use a simpler approach and pick colors known to pass.

A common accessible blue for buttons is #0056b3 or #1a73e8. #1a73e8 might not pass on white for the text. Let me use white text on #0056b3.

Actually, let me just use a very dark color for buttons to guarantee contrast. Let me use background #1d1d1d (dark gray/near black) with white text. That definitely passes.

But that might look dull. Let me use a deep blue #004680 with white text. Let me compute:
#004680 = rgb(0, 70, 128)
Luminance calculation:
For each channel, divide by 255, if <= 0.03928 divide by 12.92 else ((x+0.055)/1.055)^2.4

R: 0 → 0
G: 70/255 = 0.2745 → (0.2745+0.055)/1.055 = 0.3123^2.4. ln(0.3123) = -1.164, *2.4 = -2.793, e^-2.793 = 0.0613
B: 128/255 = 0.502 → (0.502+0.055)/1.055 = 0.528^2.4. ln(0.528) = -0.638, *2.4 = -1.532, e^-1.532 = 0.216

L = 0.2126*0 + 0.7152*0.0613 + 0.0722*0.216 = 0 + 0.0438 + 0.0156 = 0.0594

White L = 1.0
Contrast = (1.0 + 0.05) / (0.0594 + 0.05) = 1.05 / 0.1094 = 9.6

That's well above 4.5. Good. So #004680 with white text passes AA.

Let me use that for buttons.

For hover states, I should darken slightly: #003a66.

For the table header, let me use a light background #f5f5f5 with dark text #1a1a1a. Contrast of #1a1a1a on #f5f5f5: #1a1a1a is rgb(26,26,26). L ≈ (26/255)^2.4-ish... 26/255 = 0.102, (0.102+0.055)/1.055 = 0.1488^2.4. ln(0.1488) = -1.905, *2.4 = -4.57, e^-4.57 = 0.0104. L ≈ 0.0104. White-ish #f5f5f5: 245/255 = 0.961, (0.961+0.055)/1.055 = 0.963^2.4 ≈ e^(2.4*ln(0.963)) = e^(2.4*(-0.0377)) = e^-0.0905 = 0.913. Contrast = (0.913+0.05)/(0.0104+0.05) = 0.963/0.0604 = 15.9. Good.

Actually, let me keep it simple and clean. Let me write good CSS.

Let me also make sure the filter input has good contrast — default input is fine.

Let me also consider focus styles for accessibility (keyboard navigation). I'll add a focus outline.

Let me also think: the requirement says "No WCAG 2 A/AA accessibility violations (colour contrast included)." So I need to make sure:
- Text contrast ≥ 4.5:1
- Buttons have accessible names (they have text, so yes)
- Input has associated label (yes, `<label for="filter">`)
- Table has caption and scope attributes (yes)
- aria-sort used properly
- Focus visible

Let me also add `type="button"` to buttons to avoid form submission issues (though there's no form).

Let me refine the HTML. The requirement says the `<th>` contains a `<button>` with that text. So `<th scope="col"><button type="button">Name</button></th>`. Good.

Now let me reconsider: the requirement says "a `<label for="filter">Filter</label>` with `<input id="filter" type="search">`". Good.

Let me also add a placeholder maybe, but not required.

Let me write the final files.

One more consideration: the `#page-info` should show "Page X of Y". Initially page 1. With 25 rows and 10 per page, that's 3 pages (10, 10, 5). So initially "Page 1 of 3".

Let me double check the sort stability. I use `a.index - b.index` as tiebreaker, which preserves original order. Good.

Now, one thing about the sort: when I click a header button, it should sort ascending first. Then clicking again toggles to descending. My logic handles that.

Let me also make sure that when sorting, the filter is kept. Yes, getFiltered is called before getSorted.

Let me also handle the case where currentPage exceeds totalPages after filtering/sorting. In render(), I clamp currentPage. Actually I have that logic in render: `if (currentPage > totalPages) currentPage = totalPages;`. Good. But I also have goToPage which clamps. Let me keep it in render for safety.

Wait, there's a subtle issue. In render(), I compute totalPages and clamp currentPage. But then in the sort handler I set currentPage = 1 before render. That's fine.

Let me also think about whether `currentPage` needs to be declared before `render`. Since render references currentPage, and render is defined as a function declaration (hoisted), but currentPage is a `let`. At the time render is *called*, currentPage must be initialized. I'll declare currentPage at the top with the other state variables to be safe.

Let me finalize.

Actually, let me reconsider the structure. Let me declare everything at top:

```js
(function () {
  'use strict';

  const data = window.PEOPLE || [];
  const ROWS_PER_PAGE = 10;

  const tbody = document.querySelector('#people tbody');
  const filterInput = document.querySelector('#filter');
  const pageInfo = document.querySelector('#page-info');
  const prevBtn = document.querySelector('#prev');
  const nextBtn = document.querySelector('#next');
  const headerButtons = Array.from(document.querySelectorAll('thead button'));

  let currentPage = 1;
  let sortKey = null;
  let sortDir = 'ascending';

  const indexed = data.map((item, index) => ({ item, index }));

  function getFiltered() { ... }
  function getSorted(list) { ... }
  function render() { ... }
  function goToPage(page) { ... }

  // event listeners
  ...

  render();
})();
```

This is clean.

Let me write the CSS now.

```css
:root {
  --bg: #ffffff;
  --text: #1a1a1a;
  --muted: #4a4a4a;
  --border: #666666;
  --header-bg: #f0f0f0;
  --btn-bg: #004680;
  --btn-bg-hover: #003a66;
  --btn-text: #ffffff;
  --focus: #005a9c;
}

* {
  box-sizing: border-box;
}

body {
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  margin: 0;
  padding: 1.5rem;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
}

main {
  max-width: 720px;
  margin: 0 auto;
}

h1 {
  margin: 0 0 1rem;
}

label {
  display: block;
  font-weight: 600;
  margin-bottom: 0.25rem;
}

#filter {
  width: 100%;
  max-width: 320px;
  padding: 0.5rem 0.6rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 4px;
}

#filter:focus {
  outline: 3px solid var(--focus);
  outline-offset: 1px;
}

table {
  width: 100%;
  border-collapse: collapse;
  margin-top: 1rem;
}

caption {
  font-weight: 600;
  padding: 0.5rem;
  text-align: left;
  caption-side: top;
}

th, td {
  padding: 0.5rem 0.75rem;
  text-align: left;
  border-bottom: 1px solid var(--border);
}

thead th {
  background: var(--header-bg);
  vertical-align: bottom;
}

button {
  font: inherit;
  cursor: pointer;
  color: var(--btn-text);
  background: var(--btn-bg);
  border: none;
  border-radius: 4px;
  padding: 0.35rem 0.6rem;
}

button:hover {
  background: var(--btn-bg-hover);
}

button:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

button:disabled {
  background: #999999;
  color: #ffffff;
  cursor: not-allowed;
}

.pagination {
  display: flex;
  align-items: center;
  gap: 1rem;
  margin-top: 1rem;
}

#page-info {
  font-weight: 600;
}
```

Wait, for the disabled button, I use background #999999 with white text. Contrast of white on #999999: L of #999 = rgb(153,153,153). 153/255 = 0.6, (0.6+0.055)/1.055 = 0.619^2.4 ≈ e^(2.4*ln(0.619)) = e^(2.4*(-0.4797)) = e^-1.151 = 0.316. White L = 1. Contrast = (1+0.05)/(0.316+0.05) = 1.05/0.366 = 2.87. That's below 4.5! So white text on #999 fails AA.

Hmm, but disabled buttons — is contrast required for disabled state? WCAG contrast applies to text and parts of UI that convey information. A disabled button still has text. To be safe, let me use a darker gray for disabled. Let me use #666666 background with white text. Contrast of white on #666: rgb(102,102,102). 102/255 = 0.4, (0.4+0.055)/1.055 = 0.431^2.4 ≈ e^(2.4*ln(0.431)) = e^(2.4*(-0.842)) = e^-2.02 = 0.133. Contrast = 1.05/(0.133+0.05) = 1.05/0.183 = 5.74. That passes.

Actually, let me reconsider. For disabled buttons, maybe better to keep the same blue but reduce opacity, or just use a darker gray. Let me use #595959 or #666. Let me use #666666.

Actually, to be really safe and clear, let me make disabled buttons use a dark gray #555555 background with white text. Contrast of white on #555: rgb(85,85,85). 85/255 = 0.333, (0.333+0.055)/1.055 = 0.368^2.4 ≈ e^(2.4*ln(0.368)) = e^(2.4*(-0.999)) = e^-2.398 = 0.0909. Contrast = 1.05/(0.0909+0.05) = 1.05/0.1409 = 7.45. Good.

Let me use #555555 for disabled.

Hmm, but actually the contrast requirement for disabled state is a bit debatable. Some automated checkers (like axe) do check disabled buttons' contrast. Let me just make it safe with #555.

Actually, let me reconsider — axe-core's color-contrast rule does skip elements that are invisible/disabled in some cases? Let me recall. Actually, axe color-contrast does check disabled buttons if they have visible text. To be safe, I'll use a dark enough background.

Let me use #555555 for disabled button background.

Now, let me also reconsider the header button. The header buttons are inside `<th>`. They use the same `button` styling (blue bg, white text). That's fine. But when a column is sorted, maybe I should indicate it visually. The aria-sort handles accessibility. I could add a visual indicator but it's not required. Let me keep it simple. Actually, let me add a subtle style for the sorted column's button to make it clear, but ensure contrast. I'll just rely on aria-sort. Actually, let me leave the buttons uniform.

Hmm, wait. There might be an issue: the header buttons are blue with white text on a light gray header. That's fine for contrast.

Let me also double-check: the filter input border is #666 (dark), text is #1a1a1a on white bg. Fine.

Now let me reconsider requirement 1 more carefully: "a `<table id="people">` with a `<caption>`, a `<thead>` with exactly 3 `<th scope="col">`". Good.

Let me also make sure the table has an id="people". Yes.

Let me finalize the files.

Actually, I realize I should double check: does the requirement want the `<button>` inside `<th>` to have specific attributes? It just says "each containing a `<button>` with that text". So `<button type="button">Name</button>`. I add data-sort for JS. That's fine.

Let me also reconsider: should the header button text match exactly "Name", "Age", "City"? Yes.

Now let me write everything out.

Let me reconsider the "No results" row. Requirement: "If nothing matches, the `<tbody>` contains a single row whose text is 'No results'". A single row with a single td spanning? Or a row with 3 td each containing... no. "a single row whose text is 'No results'". I'll make one td with colSpan=3 and text "No results". The row's text content would be "No results". Good. Actually if I use colSpan=3, the row has one td. The row's text is "No results". Good.

Alternatively, some might put "No results" in each of 3 td. But "a single row whose text is 'No results'" suggests the row text is just "No results". colSpan approach gives that. Let me use colSpan=3.

Hmm, but actually colSpan on a td in a table — is that accessible? Yes, it's fine. The row will have one cell. Screen readers will announce it. Good.

Let me finalize.

Let me reconsider the page info update on filter. Requirement 4: "while typing, show only rows whose name OR city contains the text (case-insensitive), go back to page 1 and update #page-info." My input listener sets currentPage = 1 and renders. Good.

Also "If nothing matches, ... #page-info shows Page 1 of 1." When sorted.length is 0, totalPages = max(1, ceil(0/10)) = max(1, 0) = 1. So "Page 1 of 1". Good. And prev disabled (currentPage <= 1), next disabled (currentPage >= totalPages = 1). Good.

Let me also verify initial render: currentPage = 1, sortKey = null. filtered = all 25. sorted = all 25 (stable, no sort). totalPages = ceil(25/10) = 3. Page 1 shows rows 0-9. pageInfo "Page 1 of 3". prev disabled (1<=1), next enabled (1 < 3). Good.

Now let me write the final answer.

Let me reconsider one thing about aria-sort and the initial state. Initially sortKey is null, so no th has aria-sort. The requirement says other th have "no aria-sort or aria-sort='none'". No aria-sort is acceptable. Good.

Let me also think about whether I should set aria-sort="none" initially. The requirement allows either. I'll leave it removed (no aria-sort) which is cleaner and matches "no aria-sort".

Actually, wait — let me reconsider. Some accessibility guidelines say header cells that aren't sorted should have aria-sort="none". But the requirement explicitly says "no aria-sort or aria-sort='none'" is acceptable. So removing is fine.

Let me write the code.

Let me also add `role` — not needed, table is semantic.

One more: the `<main>` element. Good, semantic.

Let me also make sure I include the h1. Good.

Let me write final files.

Actually, let me reconsider the focus outline color contrast. The focus outline is #005a9c on whatever background. For inputs on white bg, #005a9c outline has good contrast. For buttons on white bg too. Fine. Actually the outline is drawn around the element, so it's against the page background (white) mostly. #005a9c on white: rgb(0,90,156). L: R=0, G=90/255=0.353→(0.353+0.055)/1.055=0.3867^2.4≈e^(2.4*ln(0.3867))=e^(2.4*(-0.950))=e^-2.28=0.102, B=156/255=0.612→(0.612+0.055)/1.055=0.632^2.4≈e^(2.4*ln(0.632))=e^(2.4*(-0.4587))=e^-1.101=0.332. L=0.7152*0.102+0.0722*0.332=0.073+0.024=0.097. Contrast with white = 1.05/(0.097+0.05)=1.05/0.147=7.14. Good, visible.

Now let me finalize.

Let me reconsider whether to use `querySelectorAll('thead button')` — since there's only one thead, fine. But to be precise, `#people thead button`. Let me use that.

Let me write it all out now.

For app.js, let me make sure I handle the edge case where data is empty (window.PEOPLE undefined). `data = window.PEOPLE || []`. Then indexed = []. filtered = []. sorted = []. totalPages = 1. Shows "No results". Fine.

Let me write the final version.

Actually, I want to reconsider the sort comparator for localeCompare with direction. For ascending, cmp * 1. For descending, cmp * -1. That reverses correctly. And for ties, a.index - b.index (always ascending original order). Good — stable sort preserves original order for ties regardless of direction. That matches "For equal values keep the original data order (stable sort)."

Let me finalize.

Let me write clean, well-organized code.

Final app.js:

```js
(function () {
  'use strict';

  var data = window.PEOPLE || [];
  var ROWS_PER_PAGE = 10;

  var tbody = document.querySelector('#people tbody');
  var filterInput = document.querySelector('#filter');
  var pageInfo = document.querySelector('#page-info');
  var prevBtn = document.querySelector('#prev');
  var nextBtn = document.querySelector('#next');
  var headerButtons = Array.prototype.call.slice.call(
    document.querySelectorAll('#people thead button')
  );
  ...
```

Hmm, let me just use const/let and Array.from. Modern browsers support it. The task says no frameworks but modern JS is fine.

Let me use modern syntax.

```js
(() => {
  'use strict';

  const data = window.PEOPLE || [];
  const ROWS_PER_PAGE = 10;

  const tbody = document.querySelector('#people tbody');
  const filterInput = document.querySelector('#filter');
  const pageInfo = document.querySelector('#page-info');
  const prevBtn = document.querySelector('#prev');
  const nextBtn = document.querySelector('#next');
  const headerButtons = Array.from(document.querySelectorAll('#people thead button'));

  let currentPage = 1;
  let sortKey = null;
  let sortDir = 'ascending';

  // Preserve original order for stable sorting.
  const indexed = data.map((item, index) => ({ item, index }));

  function getFiltered() {
    const query = filterInput.value.trim().toLowerCase();
    if (!query) return indexed.slice();
    return indexed.filter(({ item }) =>
      item.name.toLowerCase().includes(query) ||
      item.city.toLowerCase().includes(query)
    );
  }

  function getSorted(list) {
    if (!sortKey) return list.slice();
    const direction = sortDir === 'ascending' ? 1 : -1;
    return list
      .slice()
      .sort((a, b) => {
        let cmp;
        if (sortKey === 'age') {
          cmp = a.item.age - b.item.age;
        } else {
          cmp = a.item[sortKey].localeCompare(b.item[sortKey]);
        }
        return cmp !== 0 ? cmp * direction : a.index - b.index;
      });
  }

  function applyAriaSort() {
    headerButtons.forEach((button) => {
      const th = button.parentElement;
      if (button.getAttribute('data-sort') === sortKey) {
        th.setAttribute('aria-sort', sortDir);
      } else {
        th.removeAttribute('aria-sort');
      }
    });
  }

  function render() {
    const sorted = getSorted(getFiltered());
    const totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));
    if (currentPage > totalPages) currentPage = totalPages;

    tbody.innerHTML = '';

    if (sorted.length === 0) {
      const row = document.createElement('tr');
      const cell = document.createElement('td');
      cell.colSpan = 3;
      cell.textContent = 'No results';
      row.appendChild(cell);
      tbody.appendChild(row);
    } else {
      const start = (currentPage - 1) * ROWS_PER_PAGE;
      const pageItems = sorted.slice(start, start + ROWS_PER_PAGE);
      for (const { item } of pageItems) {
        const row = document.createElement('tr');

        const nameCell = document.createElement('td');
        nameCell.textContent = item.name;
        row.appendChild(nameCell);

        const ageCell = document.createElement('td');
        ageCell.textContent = String(item.age);
        row.appendChild(ageCell);

        const cityCell = document.createElement('td');
        cityCell.textContent = item.city;
        row.appendChild(cityCell);

        tbody.appendChild(row);
      }
    }

    pageInfo.textContent = `Page ${currentPage} of ${totalPages}`;
    prevBtn.disabled = currentPage <= 1;
    nextBtn.disabled = currentPage >= totalPages;

    applyAriaSort();
  }

  function goToPage(page) {
    const sorted = getSorted(getFiltered());
    const totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));
    currentPage = Math.min(Math.max(1, page), totalPages);
    render();
  }

  prevBtn.addEventListener('click', () => goToPage(currentPage - 1));
  nextBtn.addEventListener('click', () => goToPage(currentPage + 1));

  filterInput.addEventListener('input', () => {
    currentPage = 1;
    render();
  });

  headerButtons.forEach((button) => {
    button.addEventListener('click', () => {
      const key = button.getAttribute('data-sort');
      if (sortKey === key) {
        sortDir = sortDir === 'ascending' ? 'descending' : 'ascending';
      } else {
        sortKey = key;
        sortDir = 'ascending';
      }
      currentPage = 1;
      render();
    });
  });

  render();
})();
```

This looks good.

Now index.html:

```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>People Data Table</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <main>
    <h1>People</h1>

    <label for="filter">Filter</label>
    <input id="filter" type="search" placeholder="Filter by name or city">

    <table id="people">
      <caption>People record</caption>
      <thead>
        <tr>
          <th scope="col"><button type="button" data-sort="name">Name</button></th>
          <th scope="col"><button type="button" data-sort="age">Age</button></th>
          <th scope="col"><button type="button" data-sort="city">City</button></th>
        </tr>
      </thead>
      <tbody></tbody>
    </table>

    <div class="pagination">
      <button id="prev" type="button">Previous</button>
      <span id="page-info">Page 1 of 1</span>
      <button id="next" type="button">Next</button>
    </div>
  </main>

  <script src="data.js"></script>
  <script src="app.js"></script>
</body>
</html>
```

The initial page-info text is "Page 1 of 1" but will be overwritten by render(). That's fine. Actually, let me set it to something reasonable; render() will update it immediately on load. Good.

Now style.css as above. Let me refine.

Let me finalize the CSS with the disabled button fix (#555).

Let me write it all out.

I think this is complete. Let me review the accessibility once more:
- lang="en" ✓
- h1 ✓
- label associated with input via for/id ✓
- table caption ✓
- th with scope="col" ✓
- buttons have text labels ✓
- aria-sort on sorted column ✓
- focus visible outlines ✓
- contrast: text #1a1a1a on white ~20:1 ✓; button white on #004680 ~9.6:1 ✓;

Time is up. Stop thinking and write the final answer now.