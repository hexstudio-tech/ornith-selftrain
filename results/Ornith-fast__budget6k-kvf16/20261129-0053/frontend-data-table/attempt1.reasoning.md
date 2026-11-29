Let me build this sortable, filterable, paginated data table. Let me carefully go through the requirements.

The data is in `data.js` (read-only), which defines `window.PEOPLE`. I load it with `<script src="data.js"></script>` before `app.js`.

Let me plan the implementation.

### index.html

Requirements:
- A `<main>` with:
  - `<h1>`
  - a `<label for="filter">Filter</label>` with `<input id="filter" type="search">`
  - a `<table id="people">` with:
    - a `<caption>`
    - a `<thead>` with exactly 3 `<th scope="col">` in order Name, Age, City (each containing a `<button>` with that text)
    - a `<tbody>`
  - Each data row has 3 `<td>`: name, age, city.
- Pagination: below the table:
  - `<button id="prev">Previous</button>`
  - `<span id="page-info">` with text `Page X of Y`
  - `<button id="next">Next</button>`

Let me write the HTML.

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
    <div class="controls">
      <label for="filter">Filter</label>
      <input id="filter" type="search" placeholder="Filter by name or city">
    </div>
    <table id="people">
      <caption>A list of people with their age and city</caption>
      <thead>
        <tr>
          <th scope="col"><button type="button" data-column="name">Name</button></th>
          <th scope="col"><button type="button" data-column="age">Age</button></th>
          <th scope="col"><button type="button" data-column="city">City</button></th>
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

### app.js

Let me implement the logic.

```js
(function () {
  'use strict';

  const data = window.PEOPLE || [];
  const ROWS_PER_PAGE = 10;

  const table = document.getElementById('people');
  const tbody = table.querySelector('tbody');
  const filterInput = document.getElementById('filter');
  const pageInfo = document.getElementById('page-info');
  const prevButton = document.getElementById('prev');
  const nextButton = document.getElementById('next');
  const headerButtons = Array.from(table.querySelectorAll('thead th button'));

  let currentPage = 1;
  let sortColumn = null;
  let sortDirection = 'ascending'; // 'ascending' | 'descending'

  function getFilteredData() {
    const query = filterInput.value.trim().toLowerCase();
    if (!query) {
      return data.map((row, index) => ({ row, index }));
    }
    return data
      .map((row, index) => ({ row, index }))
      .filter(({ row }) =>
        row.name.toLowerCase().includes(query) ||
        row.city.toLowerCase().includes(query)
      );
  }

  function getSortedData(filtered) {
    if (!sortColumn) {
      return filtered;
    }
    const column = sortColumn;
    const direction = sortDirection === 'ascending' ? 1 : -1;
    // Stable sort: sort by value, then by original index
    return filtered.slice().sort((a, b) => {
      let cmp;
      if (column === 'age') {
        cmp = a.row.age - b.row.age;
      } else {
        cmp = a.row[column].localeCompare(b.row[column]);
      }
      if (cmp !== 0) {
        return cmp * direction;
      }
      return (a.index - b.index) * direction;
    });
  }
```

Wait, for equal values, keep the original data order. So for equal values, `a.index - b.index`. But if direction is descending, should the tie-breaker also flip? The requirement says "For equal values (e.g. same city) keep the original data order (stable sort)." So even in descending order, ties should keep original data order (ascending index order). Let me not multiply the tie-breaker by direction.

Actually, let me reconsider. "keep the original data order (stable sort)". This means for ties, we preserve the input order. Since the input to the sort is `filtered` in original data order, a stable sort would preserve that. JavaScript's Array.sort is stable (since ES2019). So I could just rely on stable sort and not add the index tie-breaker. But to be safe and explicit, I'll add the index tie-breaker without direction multiplication.

Let me use:
```js
return filtered.slice().sort((a, b) => {
  let cmp;
  if (column === 'age') {
    cmp = a.row.age - b.row.age;
  } else {
    cmp = a.row[column].localeCompare(b.row[column]);
  }
  if (cmp !== 0) {
    return cmp * direction;
  }
  return a.index - b.index;
});
```

This keeps ties in original order regardless of sort direction. Good.

Now rendering:

```js
  function getVisibleData() {
    return getSortedData(getFilteredData());
  }

  function render() {
    const visible = getVisibleData();
    const totalPages = Math.max(1, Math.ceil(visible.length / ROWS_PER_PAGE));
    if (currentPage > totalPages) {
      currentPage = totalPages;
    }
    if (currentPage < 1) {
      currentPage = 1;
    }

    const start = (currentPage - 1) * ROWS_PER_PAGE;
    const pageRows = visible.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = '';
    if (pageRows.length === 0) {
      const tr = document.createElement('tr');
      const td = document.createElement('td');
      td.colSpan = 3;
      td.textContent = 'No results';
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      for (const { row } of pageRows) {
        const tr = document.createElement('tr');
        const tdName = document.createElement('td');
        tdName.textContent = row.name;
        const tdAge = document.createElement('td');
        tdAge.textContent = String(row.age);
        const tdCity = document.createElement('td');
        tdCity.textContent = row.city;
        tr.appendChild(tdName);
        tr.appendChild(tdAge);
        tr.appendChild(tdCity);
        tbody.appendChild(tr);
      }
    }

    pageInfo.textContent = `Page ${currentPage} of ${totalPages}`;

    prevButton.disabled = currentPage <= 1;
    nextButton.disabled = currentPage >= totalPages;

    updateSortIndicators();
  }
```

For the "No results" case, `#page-info` shows `Page 1 of 1`. Since totalPages is at least 1, and currentPage is 1, this is satisfied.

Wait, but I need to make sure the "No results" td has colSpan 3. The requirement says "the `<tbody>` contains a single row whose text is 'No results'". It doesn't explicitly say colSpan, but it's good practice. Let me include colSpan = 3.

Actually, let me reconsider. The requirement says "a single row whose text is 'No results'". A single row means one `<tr>`. The text content should be "No results". With colSpan=3 it's cleaner. But some strict tests might check that there's exactly one `<tr>` and its textContent is "No results". Let me keep colSpan=3.

Hmm, but wait — if a test checks that the tbody contains exactly one row and reads its textContent, colSpan doesn't affect textContent. So it's fine.

Now sorting:

```js
  function updateSortIndicators() {
    headerButtons.forEach((button) => {
      const column = button.getAttribute('data-column');
      if (column === sortColumn) {
        button.closest('th').setAttribute('aria-sort', sortDirection);
      } else {
        button.closest('th').setAttribute('aria-sort', 'none');
      }
    });
  }
```

The requirement: "The sorted column's `<th>` has `aria-sort="ascending"` or `aria-sort="descending"`; the other `<th>` have no `aria-sort` or `aria-sort="none"`." So setting 'none' for others is fine.

Sorting handler:

```js
  headerButtons.forEach((button) => {
    button.addEventListener('click', () => {
      const column = button.getAttribute('data-column');
      if (sortColumn === column) {
        sortDirection = sortDirection === 'ascending' ? 'descending' : 'ascending';
      } else {
        sortColumn = column;
        sortDirection = 'ascending';
      }
      currentPage = 1;
      render();
    });
  });
```

Pagination:

```js
  prevButton.addEventListener('click', () => {
    if (currentPage > 1) {
      currentPage--;
      render();
    }
  });

  nextButton.addEventListener('click', () => {
    const visible = getVisibleData();
    const totalPages = Math.max(1, Math.ceil(visible.length / ROWS_PER_PAGE));
    if (currentPage < totalPages) {
      currentPage++;
      render();
    }
  });
```

Filtering:

```js
  filterInput.addEventListener('input', () => {
    currentPage = 1;
    render();
  });
```

Initial render:
```js
  render();
```

Let me double check the initial state: page 1, rows in original data order. sortColumn is null, so no sorting, original order. Good.

Let me reconsider the accessibility requirements. WCAG 2 AA:
- Colour contrast: text and background need at least 4.5:1 ratio. I need to pick good colors.
- The filter input has a label. Good.
- The buttons in headers — they have text. Good.
- aria-sort is used. Good.

Let me pick colors with good contrast. For a table, I'll use dark text on light background. Let me use a white background with near-black text (#1a1a1a or #000). Buttons: I'll use a dark background with light text, or a link-like style. Let me ensure contrast.

Let me think about the header buttons. If I make them look like buttons with a background color, I need the text color to contrast. Let me use:
- Body background: #ffffff
- Text: #1a1a1a (very dark, high contrast)
- Header buttons: background #ffffff, text #0056d0 (a blue), with a border. Actually let me make them clearly clickable.

Actually, let me keep it simple and ensure contrast. Let me use:
- Primary text: #1a1a1a on #ffffff — contrast ratio very high.
- Links/buttons: #0056b3 (dark blue) on white — contrast ratio of #0056b3 on white is about 5.9:1, which passes AA for normal text. Actually let me verify. #0056b3... Let me compute. Actually, a common accessible blue is #0056b3 or #1a73e8. Let me use #0056b3 which is dark enough.

Hmm, let me just compute contrast for a few colors to be safe.

Contrast ratio formula: (L1 + 0.05) / (L2 + 0.05).

For #0056b3 (RGB 0, 86, 179):
- R: 0/255 = 0 → 0
- G: 86/255 = 0.337 → linearize: ((0.337+0.055)/1.055)^2.4 = (0.392/1.055)^2.4 = (0.3716)^2.4. ln(0.3716) = -0.990, *2.4 = -2.376, e^-2.376 = 0.0929.
- B: 179/255 = 0.702 → ((0.702+0.055)/1.055)^2.4 = (0.757/1.055)^2.4 = (0.7176)^2.4. ln(0.7176) = -0.3317, *2.4 = -0.796, e^-0.796 = 0.451.
- L = 0.2126*0 + 0.7152*0.0929 + 0.0722*0.451 = 0 + 0.0664 + 0.0326 = 0.099.
- White L = 1.0.
- Contrast = (1.0 + 0.05)/(0.099 + 0.05) = 1.05/0.149 = 7.05. 

So #0056b3 on white gives ~7:1, passes AA.

For text #1a1a1a on white:
- #1a1a1a = RGB 26, 26, 26. 26/255 = 0.102 → ((0.102+0.055)/1.055)^2.4 = (0.157/1.055)^2.4 = (0.1488)^2.4. ln(0.1488) = -1.905, *2.4 = -4.57, e^-4.57 = 0.0104. L = 0.0104.
- Contrast = 1.05/(0.0104+0.05) = 1.05/0.0604 = 17.4. Great.

So I'll use #1a1a1a text and #0056b3 for interactive elements.

For disabled buttons, I need to make sure they're still perceivable but that's not an accessibility violation per se. Disabled buttons typically have reduced opacity. That's fine.

Let me also add focus styles for keyboard accessibility. `:focus-visible` with an outline.

Let me also consider: the header buttons should have `type="button"` to avoid form submission issues (though there's no form). Good.

Let me also think about whether the h1 and caption need specific text. The requirement just says `<h1>` and a `<caption>`. I'll give them meaningful text.

Now let me reconsider the "No results" — should the page-info be "Page 1 of 1"? Yes. With my render, when filtered returns empty, totalPages = max(1, ceil(0/10)) = max(1, 0) = 1. currentPage stays 1. pageInfo = "Page 1 of 1". Good. And tbody gets the "No results" row. Good.

Let me also handle the case where after filtering/sorting, current page exceeds total pages. E.g., you're on page 2, then you filter to fewer results. My render() clamps currentPage. Good.

Now, let me reconsider the sort stability more carefully. The requirement: "For equal values (e.g. same city) keep the original data order (stable sort)." My implementation uses `a.index - b.index` for ties, which preserves original data order. Good. And Array.sort is stable in modern engines anyway.

Let me reconsider: should I multiply tie-breaker by direction? No — "keep the original data order" regardless of direction. So no. Good.

Let me now also think about the aria-sort attribute values. The spec says aria-sort can be "ascending", "descending", "none", "equal", "initial". The requirement says use "ascending" or "descending" for sorted column, and "none" for others (or omit). I'll set "none" for others. Actually, let me reconsider — should I set aria-sort="none" or omit it? The requirement says "the other `<th>` have no `aria-sort` or `aria-sort="none"`." Either is fine. Setting "none" explicitly is clearer and consistent. I'll set "none".

Hmm, actually, let me reconsider. Setting aria-sort="none" on the non-sorted columns is the standard way. But actually, when there's no sort at all (initial state), what should aria-sort be? The requirement says the sorted column has ascending/descending, others have none or nothing. In the initial state, no column is sorted. I think setting all to "none" is fine, or omitting. Let me set all to "none" initially, and update when sorting. Actually my updateSortIndicators sets the sorted column and all others to "none". Initially sortColumn is null, so all get "none". That's acceptable.

Wait, but is "none" semantically correct when nothing is sorted? aria-sort="none" means "not sortable" or "no sort applied". It's acceptable. Fine.

Let me now write the CSS.

```css
:root {
  --text: #1a1a1a;
  --muted: #4a4a4a;
  --link: #0056b3;
  --link-hover: #003d82;
  --border: #767676;
  --surface: #ffffff;
  --header-bg: #f0f0f0;
}

* {
  box-sizing: border-box;
}

body {
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  color: var(--text);
  background: var(--surface);
  margin: 0;
  padding: 1.5rem;
  line-height: 1.5;
}

main {
  max-width: 720px;
  margin: 0 auto;
}

h1 {
  margin: 0 0 1rem;
  font-size: 1.6rem;
}

.controls {
  margin-bottom: 1rem;
  display: flex;
  align-items: center;
  gap: 0.5rem;
  flex-wrap: wrap;
}

.controls label {
  font-weight: 600;
}

#filter {
  padding: 0.5rem 0.6rem;
  font-size: 1rem;
  color: var(--text);
  background: var(--surface);
  border: 2px solid var(--border);
  border-radius: 4px;
  min-width: 220px;
}

#filter:focus {
  outline: 3px solid #1a73e8;
  outline-offset: 1px;
}

table {
  width: 100%;
  border-collapse: collapse;
  margin-bottom: 1rem;
}

caption {
  caption-side: top;
  text-align: left;
  font-weight: 600;
  margin-bottom: 0.5rem;
}

th, td {
  text-align: left;
  padding: 0.5rem 0.75rem;
  border-bottom: 1px solid var(--border);
  vertical-align: top;
}

thead th {
  background: var(--header-bg);
  border-bottom: 2px solid var(--border);
}

thead th button {
  font: inherit;
  font-weight: 600;
  color: var(--link);
  background: transparent;
  border: none;
  padding: 0;
  cursor: pointer;
  text-decoration: underline;
}

thead th button:hover {
  color: var(--link-hover);
}

thead th button:focus {
  outline: 3px solid #1a73e8;
  outline-offset: 2px;
}

tbody tr:hover {
  background: #f5f5f5;
}

.pagination {
  display: flex;
  align-items: center;
  gap: 1rem;
}

.pagination button {
  font: inherit;
  padding: 0.5rem 1rem;
  color: var(--surface);
  background: var(--link);
  border: 1px solid var(--link-hover);
  border-radius: 4px;
  cursor: pointer;
}

.pagination button:hover:not(:disabled) {
  background: var(--link-hover);
}

.pagination button:focus {
  outline: 3px solid #1a73e8;
  outline-offset: 2px;
}

#page-info {
  font-weight: 600;
}
```

Wait, let me check the disabled button contrast. Disabled buttons: I set background var(--link) = #0056b3 and text white. But disabled state — should I reduce opacity? If I reduce opacity over white background, the contrast might drop below 4.5:1. Let me not reduce opacity for disabled, or make disabled buttons use a darker shade. Actually, the requirement is about colour contrast of visible text. A disabled button with #0056b3 background and white text still has ~7:1 contrast. But visually disabled buttons often look faded. To keep contrast, I could just keep the same colors but maybe add a different indicator. Actually, WCAG doesn't require disabled buttons to look disabled via reduced contrast, but it's good UX. Let me add `opacity: 0.5` — but that would reduce contrast. Hmm.

Let me think. If I apply opacity 0.5 to a button over a white background, the effective color blends. With white behind: #0056b3 blended 50% with white = (0+255)/2 for R=127, (86+255)/2=170, (179+255)/2=217 → #7faad9. Contrast of #7faad9 on white:
- R: 127/255 = 0.498 → ((0.498+0.055)/1.055)^2.4 = (0.524)^2.4. ln(0.524)=-0.646, *2.4=-1.55, e^-1.55=0.212.
- G: 170/255=0.667 → ((0.667+0.055)/1.055)^2.4=(0.684)^2.4. ln(0.684)=-0.380,*2.4=-0.912,e^-0.912=0.402.
- B: 217/255=0.851 → ((0.851+0.055)/1.055)^2.4=(0.859)^2.4. ln(0.859)=-0.152,*2.4=-0.365,e^-0.365=0.694.
- L = 0.2126*0.212 + 0.7152*0.402 + 0.0722*0.694 = 0.0451 + 0.2875 + 0.0501 = 0.383.
- Contrast = 1.05/(0.383+0.05) = 1.05/0.433 = 2.42. Below 4.5!

So opacity 0.5 on disabled would fail contrast for the white text. So I should either not use opacity, or change the disabled button to have darker background + lighter text.

Option: For disabled, use a darker background like #003d82 and white text. #003d82 on white:
- RGB 0, 61, 130.
- R: 0.
- G: 61/255=0.239 → ((0.239+0.055)/1.055)^2.4=(0.279)^2.4. ln(0.279)=-1.277,*2.4=-3.065,e^-3.065=0.0466.
- B: 130/255=0.510 → ((0.510+0.055)/1.055)^2.4=(0.535)^2.4. ln(0.535)=-0.625,*2.4=-1.501,e^-1.501=0.223.
- L = 0.7152*0.0466 + 0.0722*0.223 = 0.0333 + 0.0161 = 0.0494.
- Contrast = 1.05/(

Time is up. Stop thinking and write the final answer now.