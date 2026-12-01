Let me build this data table with all the requirements.

Let me analyze the requirements carefully:

1. HTML structure:
   - `<main>` with `<h1>`
   - `<label for="filter">Filter</label>` with `<input id="filter" type="search">`
   - `<table id="people">` with `<caption>`, `<thead>` with exactly 3 `<th scope="col">` in order Name, Age, City, each containing a `<button>` with that text, and `<tbody>`
   - Each data row has 3 `<td>`: name, age, city

2. Pagination:
   - 10 rows per page
   - Below table: `<button id="prev">Previous</button>`, `<span id="page-info">` with text `Page X of Y`, `<button id="next">Next</button>`
   - `#prev` disabled on first page, `#next` disabled on last page
   - Initially: page 1, rows in original data order

3. Sorting:
   - Click header button sorts ascending, click again toggles descending
   - Age numeric, Name/City alphabetical with localeCompare
   - Sorting keeps current filter, goes back to page 1
   - Sorted column's `<th>` has `aria-sort="ascending"` or `aria-sort="descending"`, others have no aria-sort or `aria-sort="none"`
   - Stable sort for equal values

4. Filtering:
   - While typing, show rows whose name OR city contains text (case-insensitive)
   - Go back to page 1, update page-info
   - If nothing matches, tbody contains single row with "No results", page-info shows `Page 1 of 1`

5. WCAG 2 A/AA accessibility (colour contrast)

Let me write the files.

First, let me think about the data structure and logic.

```javascript
const PEOPLE = window.PEOPLE;
const ROWS_PER_PAGE = 10;

let state = {
  filter: '',
  page: 1,
  sortColumn: null,   // 'name' | 'age' | 'city' | null
  sortDir: 'ascending' // 'ascending' | 'descending'
};
```

Let me write the filter function:

```javascript
function getFilteredData() {
  const term = state.filter.trim().toLowerCase();
  if (!term) return PEOPLE.map((p, i) => ({ ...p, _origIndex: i }));
  return PEOPLE.filter(p => 
    p.name.toLowerCase().includes(term) || p.city.toLowerCase().includes(term)
  ).map((p, i) => ({ ...p, _origIndex: i }));
}
```

Wait, but I need to keep original data order for stable sort. Let me track original index.

```javascript
function getFilteredData() {
  const term = state.filter.trim().toLowerCase();
  let rows = PEOPLE.map((p, i) => ({ ...p, _origIndex: i }));
  if (term) {
    rows = rows.filter(p => 
      p.name.toLowerCase().includes(term) || p.city.toLowerCase().includes(term)
    );
  }
  return rows;
}
```

Sort function:

```javascript
function sortedRows(rows) {
  if (!state.sortColumn) return rows;
  const dir = state.sortDir === 'ascending' ? 1 : -1;
  const col = state.sortColumn;
  return rows.slice().sort((a, b) => {
    let cmp;
    if (col === 'age') {
      cmp = a.age - b.age;
    } else {
      cmp = a[col].localeCompare(b[col]);
    }
    if (cmp !== 0) return cmp * dir;
    return a._origIndex - b._origIndex; // stable
  });
}
```

Wait, for localeCompare, I should consider the direction. localeCompare returns negative if a < b. For ascending, keep as is. For descending, negate.

Actually let me be careful. The stable sort: when cmp === 0, return a._origIndex - b._origIndex (which keeps original order regardless of direction). Good.

Now pagination:

```javascript
function getPaginatedRows(rows) {
  const total = rows.length;
  const totalPages = Math.max(1, Math.ceil(total / ROWS_PER_PAGE));
  let page = state.page;
  if (page > totalPages) page = totalPages;
  if (page < 1) page = 1;
  const start = (page - 1) * ROWS_PER_PAGE;
  const pageRows = rows.slice(start, start + ROWS_PER_PAGE);
  return { pageRows, page, totalPages, total };
}
```

Now rendering:

```javascript
function render() {
  const filtered = getFilteredData();
  const sorted = sortedRows(filtered);
  const { pageRows, page, totalPages, total } = getPaginatedRows(sorted);
  
  const tbody = document.getElementById('tbody');
  tbody.innerHTML = '';
  
  if (pageRows.length === 0) {
    const tr = document.createElement('tr');
    const td = document.createElement('td');
    td.setAttribute('colspan', 3);
    td.textContent = 'No results';
    tr.appendChild(td);
    tbody.appendChild(tr);
  } else {
    for (const row of pageRows) {
      const tr = document.createElement('tr');
      for (const key of ['name', 'age', 'city']) {
        const td = document.createElement('td');
        td.textContent = row[key];
        tr.appendChild(td);
      }
      tbody.appendChild(tr);
    }
  }
  
  // page info
  document.getElementById('page-info').textContent = `Page ${page} of ${totalPages}`;
  
  // buttons
  document.getElementById('prev').disabled = (page <= 1);
  document.getElementById('next').disabled = (page >= totalPages);
  
  // aria-sort
  updateSortIndicators();
}
```

Wait, I need to handle the "No results" case where page-info shows "Page 1 of 1". Since totalPages = Math.max(1, Math.ceil(0 / 10)) = Math.max(1, 0) = 1. Good, so page 1 of 1.

Now updateSortIndicators:

```javascript
function updateSortIndicators() {
  const headers = document.querySelectorAll('#people thead th');
  headers.forEach(th => {
    const col = th.dataset.column;
    if (col === state.sortColumn) {
      th.setAttribute('aria-sort', state.sortDir);
    } else {
      th.setAttribute('aria-sort', 'none');
    }
  });
}
```

I'll add data-column attributes to the th elements in HTML.

Now event listeners:

```javascript
// Sorting
document.querySelectorAll('#people thead th button').forEach(btn => {
  btn.addEventListener('click', () => {
    const col = btn.dataset.column;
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

// Filter
document.getElementById('filter').addEventListener('input', (e) => {
  state.filter = e.target.value;
  state.page = 1;
  render();
});

// Pagination
document.getElementById('prev').addEventListener('click', () => {
  if (state.page > 1) {
    state.page--;
    render();
  }
});

document.getElementById('next').addEventListener('click', () => {
  const filtered = getFilteredData();
  const sorted = sortedRows(filtered);
  const totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));
  if (state.page < totalPages) {
    state.page++;
    render();
  }
});
```

Let me put the initial render at the end.

Now the HTML. Let me build it.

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
      <input id="filter" type="search" placeholder="Filter by name or city" autocomplete="off">
    </div>
    <table id="people">
      <caption>A list of notable computer scientists with their age and city.</caption>
      <thead>
        <tr>
          <th scope="col" data-column="name"><button type="button">Name</button></th>
          <th scope="col" data-column="age"><button type="button">Age</button></th>
          <th scope="col" data-column="city"><button type="button">City</button></th>
        </tr>
      </thead>
      <tbody id="tbody"></tbody>
    </table>
    <div class="pagination">
      <button id="prev" type="button">Previous</button>
      <span id="page-info" role="status">Page 1 of 1</span>
      <button id="next" type="button">Next</button>
    </div>
  </main>
  <script src="data.js"></script>
  <script src="app.js"></script>
</body>
</html>
```

Wait, the requirement says "load it with `<script src="data.js"></script>` before `app.js`." So I need to add the data.js script before app.js. Good.

Let me reconsider the page-info role. Using `role="status"` makes it an aria-live region. Actually, I should add `aria-live` so screen readers announce changes. Let me use `<span id="page-info" aria-live="polite">`. Actually role="status" implies live region. Let me use aria-live="polite".

Now let me think about accessibility and contrast.

For WCAG 2 AA:
- Text contrast ratio 4.5:1 for normal text
- The filter label should be associated with input (via for/id)
- Buttons need sufficient contrast
- Table should have proper structure

Let me pick colors with good contrast.

Background: white (#ffffff)
Text: dark (#1a1a1a or #212529)
Header background: a dark color with white text

Let me use:
- Body background: #ffffff
- Text: #1b1b1b (very dark, high contrast)
- Heading: #1b1b1b
- Table border: #444
- Header (thead) background: #233042 (dark blue) with white text - good contrast
- Button background: #2b5c8a or similar with white text
- Focus outline: 3px solid

Let me check contrast for header text. Dark blue #233042 with white text. Let me compute luminance.

#233042 = rgb(35, 48, 66)
White = rgb(255, 255, 255)

Relative luminance:
For white: L = 1.0
For #233042:
R = 35/255 = 0.1373, G = 48/255 = 0.1882, B = 66/255 = 0.2588
Linearize:
R: ((0.1373+0.055)/1.055)^2.4 = (0.1923/1.055)^2.4 = (0.1823)^2.4
Let me compute: 0.1823^2.4. ln(0.1823) = -1.702, *2.4 = -4.085, exp = 0.0168
G: ((0.1882+0.055)/1.055)^2.4 = (0.2432/1.055)^2.4 = (0.2305)^2.4
ln(0.2305) = -1.467, *2.4 = -3.521, exp = 0.0296
B: ((0.2588+0.055)/1.055)^2.4 = (0.3138/1.055)^2.4 = (0.2975)^2.4
ln(0.2975) = -1.212, *2.4 = -2.908, exp = 0.0547
L = 0.2126*0.0168 + 0.7152*0.0296 + 0.0722*0.0547
= 0.00357 + 0.02117 + 0.00395 = 0.0287
Contrast with white: (1.0 + 0.05) / (0.0287 + 0.05) = 1.05 / 0.0787 = 13.35. 

That's well above 4.5:1. Good.

For buttons on white background: #2b5c8a (rgb 43, 92, 138) with white text.
R = 43/255 = 0.1686, G = 92/255 = 0.3608, B = 138/255 = 0.5412
R: ((0.1686+0.055)/1.055)^2.4 = (0.2236/1.055)^2.4 = (0.2120)^2.4
ln(0.2120) = -1.551, *2.4 = -3.722, exp = 0.0242
G: ((0.3608+0.055)/1.055)^2.4 = (0.4158/1.055)^2.4 = (0.3941)^2.4
ln(0.3941) = -0.931, *2.4 = -2.234, exp = 0.1072
B: ((0.5412+0.055)/1.055)^2.4 = (0.5962/1.055)^2.4 = (0.5651)^2.4
ln(0.5651) = -0.5707, *2.4 = -1.370, exp = 0.2541
L = 0.2126*0.0242 + 0.7152*0.1072 + 0.0722*0.2541
= 0.00514 + 0.07667 + 0.01835 = 0.1002
Contrast with white: (1.0+0.05)/(0.1002+0.05) = 1.05/0.1502 = 6.99. 

Above 4.5:1. Good.

For disabled buttons, I need to ensure the text still has contrast. Disabled buttons usually have reduced opacity. Let me set disabled button text to a dark color with sufficient contrast, or keep the button but change text color. Actually, disabled buttons with the same dark blue but faded text might fail contrast. Let me handle disabled state carefully.

For disabled: background #c7c7c7 (light gray), text #4a4a4a. Let me check contrast.
#c7c7c7 = rgb(199,199,199)
R = G = B = 199/255 = 0.7804
Linearize: ((0.7804+0.055)/1.055)^2.4 = (0.8354/1.055)^2.4 = (0.7918)^2.4
ln(0.7918) = -0.2335, *2.4 = -0.5604, exp = 0.571
L = 0.571 (since R=G=B)
Contrast with #4a4a4a:
#4a4a4a = rgb(74,74,74) = 74/255 = 0.2902
Linearize: ((0.2902+0.055)/1.055)^2.4 = (0.3452/1.055)^2.4 = (0.3272)^2.4
ln(0.3272) = -1.117, *2.4 = -2.681, exp = 0.0685
L = 0.0685
Contrast: (0.571+0.05)/(0.0685+0.05) = 0.621/0.1185 = 5.24. Good.

Actually, I'll make disabled buttons have a light gray background with dark text. That's clear.

Now let me also make sure the header button text has contrast. Header bg #233042, button bg transparent with white text. White on #233042 = 13.35. Good.

Let me also think about the filter input. It should have a clear label and focus indicator.

Let me write the CSS.

```css
:root {
  --bg: #ffffff;
  --text: #1b1b1b;
  --muted: #4a4a4a;
  --border: #333333;
  --header-bg: #233042;
  --header-text: #ffffff;
  --btn-bg: #2b5c8a;
  --btn-text: #ffffff;
  --hover-bg: #1f4567;
  --focus: #005fcc;
  --row-alt: #f4f6f8;
}

* { box-sizing: border-box; }

body {
  margin: 0;
  padding: 2rem;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
}

main {
  max-width: 720px;
  margin: 0 auto;
}

h1 {
  margin: 0 0 1.25rem;
  font-size: 1.75rem;
}

.controls {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  margin-bottom: 1rem;
  flex-wrap: wrap;
}

label {
  font-weight: 600;
}

#filter {
  flex: 1 1 220px;
  max-width: 320px;
  padding: 0.55rem 0.65rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 6px;
}

#filter:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

table {
  width: 100%;
  border-collapse: collapse;
  margin-bottom: 1rem;
  font-size: 1rem;
}

caption {
  padding: 0.6rem 0;
  font-weight: 600;
  text-align: left;
  caption-side: top;
}

thead th {
  background: var(--header-bg);
  color: var(--header-text);
  text-align: left;
  padding: 0.7rem 0.75rem;
  border: 1px solid var(--border);
  vertical-align: top;
}

thead th button {
  background: transparent;
  border: none;
  color: var(--header-text);
  font: inherit;
  font-weight: 600;
  cursor: pointer;
  padding: 0;
  text-align: left;
}

thead th button:hover {
  text-decoration: underline;
}

tbody td {
  padding: 0.6rem 0.75rem;
  border: 1px solid var(--border);
}

tbody tr:nth-child(odd) {
  background: var(--row-alt);
}

tbody tr:focus-within td {
  outline: 3px solid var(--focus);
  outline-offset: -3px;
}

.no-results td {
  text-align: center;
  font-style: italic;
}

.pagination {
  display: flex;
  align-items: center;
  gap: 0.75rem;
}

.pagination button {
  background: var(--btn-bg);
  color: var(--btn-text);
  border: 1px solid #1a3a58;
  padding: 0.5rem 1rem;
  font-size: 1rem;
  font-weight: 600;
  border-radius: 6px;
  cursor: pointer;
}

.pagination button:hover:not(:disabled) {
  background: var(--hover-bg);
}

.pagination button:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

.pagination button:disabled {
  background: #c7c7c7;
  color: #4a4a4a;
  border-color: #b0b0b0;
  cursor: not-allowed;
}

#page-info {
  font-weight: 600;
  white-space: nowrap;
}
```

Let me double check the disabled button contrast again. Background #c7c7c7, text #4a4a4a. I computed 5.24:1. Good.

Now let me reconsider the sort direction logic and aria-sort.

When clicking Name first time: sortColumn='name', dir='ascending'. aria-sort="ascending" on Name th, others "none".
Clicking Name again: dir='descending'. aria-sort="descending".
Clicking Age: sortColumn='age', dir='ascending'. aria-sort="ascending" on Age, others "none".

Good.

Now, there's a subtle issue: when I set aria-sort for non-sorted columns, I set "none". The requirement says "the other `<th>` have no `aria-sort` or `aria-sort="none"`." So "none" is acceptable.

Let me also make sure the "No results" row uses colspan=3.

Let me also verify pagination logic once more. With 25 people, 10 per page = 3 pages (10, 10, 5).

Initially page 1, sorted by original order (no sort column). page-info "Page 1 of 3". prev disabled, next enabled.

Filtering: type "Rome" → matches: Alan Turing (Rome), Linus Torvalds (Rome), Dennis Ritchie (Rome), Anita Borg (Rome). That's 4 rows. page-info "Page 1 of 1". 

Wait let me check the data for Rome:
- Alan Turing, 30, Rome ✓
- Linus Torvalds, 62, Rome ✓
- Dennis Ritchie, 25, Rome ✓
- Anita Borg, 74, Rome ✓

Yes, 4 results.

Type "Milan": Frances Allen, John McCarthy, Sophie Wilson, Guido van Rossum. 4 results.

Type "Xyz": no results → "No results", "Page 1 of 1".

Now let me finalize all files.

Actually, let me reconsider whether I should use `role="status"` or `aria-live`. I'll use `aria-live="polite"` on the page-info span. That's good for announcing page changes.

Let me also add `aria-label` to the table for clarity, though caption provides it. I'll add aria-label too.

Let me reconsider the sort stability. Array.prototype.sort is stable in modern engines (ES2019+). But I'm also adding a tiebreaker by _origIndex, so it's guaranteed stable regardless.

One concern: I use `rows.slice()` before sorting to avoid mutating the filtered array. Good.

Let me also make sure the filter input type="search" has a clear button consideration. Not necessary.

Let me also think: should the name column sort be by full name including first name? localeCompare on "Ada Lovelace" vs "Alan Turing". 'Ada Lovelace'.localeCompare('Alan Turing') → 'Ada' vs 'Ala' → 'd' vs 'l', d < l, so Ada first. Good.

Now let me write everything out.

Actually, let me reconsider the structure of the tbody. I give it id="tbody". Good.

Let me also double check: the requirement says the `<thead>` with exactly 3 `<th scope="col">`. I have 3 th with scope="col". Good.

Each containing a `<button>` with that text. Good.

Let me finalize.

For the page-info, initial content "Page 1 of 1" will be overwritten by render(). Actually render() runs on load and sets it. Good.

Let me write the final app.js.

```javascript
(function () {
  'use strict';

  const PEOPLE = window.PEOPLE || [];
  const ROWS_PER_PAGE = 10;

  const state = {
    filter: '',
    page: 1,
    sortColumn: null,       // 'name' | 'age' | 'city' | null
    sortDir: 'ascending'    // 'ascending' | 'descending'
  };

  const columns = ['name', 'age', 'city'];

  const els = {
    filter: document.getElementById('filter'),
    tbody: document.getElementById('tbody'),
    prev: document.getElementById('prev'),
    next: document.getElementById('next'),
    pageInfo: document.getElementById('page-info'),
    headers: Array.from(document.querySelectorAll('#people thead th'))
  };

  function getFilteredData() {
    const term = state.filter.trim().toLowerCase();
    const rows = PEOPLE.map((p, i) => ({ ...p, _origIndex: i }));
    if (!term) return rows;
    return rows.filter(p =>
      p.name.toLowerCase().includes(term) || p.city.toLowerCase().includes(term)
    );
  }

  function sortedRows(rows) {
    if (!state.sortColumn) return rows;
    const dir = state.sortDir === 'descending' ? -1 : 1;
    const col = state.sortColumn;
    return rows.slice().sort((a, b) => {
      let cmp;
      if (col === 'age') {
        cmp = a.age - b.age;
      } else {
        cmp = String(a[col]).localeCompare(b[col]);
      }
      if (cmp !== 0) return cmp * dir;
      return a._origIndex - b._origIndex;
    });
  }

  function computeTotalPages(rows) {
    return Math.max(1, Math.ceil(rows.length / ROWS_PER_PAGE));
  }

  function updateSortIndicators() {
    els.headers.forEach(th => {
      const col = th.dataset.column;
      if (col === state.sortColumn) {
        th.setAttribute('aria-sort', state.sortDir);
      } else {
        th.setAttribute('aria-sort', 'none');
      }
    });
  }

  function render() {
    const sorted = sortedRows(getFilteredData());
    const totalPages = computeTotalPages(sorted);

    if (state.page > totalPages) state.page = totalPages;
    if (state.page < 1) state.page = 1;

    const start = (state.page - 1) * ROWS_PER_PAGE;
    const pageRows = sorted.slice(start, start + ROWS_PER_PAGE);

    els.tbody.innerHTML = '';

    if (pageRows.length === 0) {
      const tr = document.createElement('tr');
      tr.classList.add('no-results');
      const td = document.createElement('td');
      td.setAttribute('colspan', '3');
      td.textContent = 'No results';
      tr.appendChild(td);
      els.tbody.appendChild(tr);
    } else {
      for (const row of pageRows) {
        const tr = document.createElement('tr');
        for (const key of columns) {
          const td = document.createElement('td');
          td.textContent = row[key];
          tr.appendChild(td);
        }
        els.tbody.appendChild(tr);
      }
    }

    els.pageInfo.textContent = `Page ${state.page} of ${totalPages}`;
    els.prev.disabled = state.page <= 1;
    els.next.disabled = state.page >= totalPages;

    updateSortIndicators();
  }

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

  els.filter.addEventListener('input', (e) => {
    state.filter = e.target.value;
    state.page = 1;
    render();
  });

  els.prev.addEventListener('click', () => {
    if (state.page > 1) {
      state.page -= 1;
      render();
    }
  });

  els.next.addEventListener('click', () => {
    const totalPages = computeTotalPages(sortedRows(getFilteredData()));
    if (state.page < totalPages) {
      state.page += 1;
      render();
    }
  });

  render();
})();
```

This looks complete. Let me review once more for correctness.

One thing: the requirement says "clicking a header button sorts by that column ascending; clicking the same one again toggles to descending." My logic does this. Good.

"Sorting keeps the current filter and goes back to page 1." Yes, state.filter unchanged, state.page=1. Good.

Let me verify the aria-sort values are valid: "ascending", "descending", "none". These are the valid values per HTML spec. Good.

Now let me also double-check the contrast for the header button hover underline - text stays white on dark bg, fine.

Let me verify the focus outlines are visible. Focus color #005fcc on white bg: 
#005fcc = rgb(0, 95, 204)
R=0, G=95/255=0.3725, B=204/255=0.8
R: (0.055/1.055)^2.4 = (0.05214)^2.4 → ln(0.05214)=-2.954, *2.4=-7.09, exp=0.00083
G: ((0.3725+0.055)/1.055)^2.4 = (0.4275/1.055)^2.4 = (0.4052)^2.4 → ln(0.4052)=-0.9033,*2.4=-2.168,exp=0.1145
B: ((0.8+0.055)/1.055)^2.4 = (0.855/1.055)^2.4 = (0.8104)^2.4 → ln(0.8104)=-0.2102,*2.4=-0.5045,exp=0.6039
L=0.2126*0.00083+0.7152*0.1145+0.0722*0.6039=0.000176+0.08189+0.0436=0.1257
Contrast with white: (1.05)/(0.1257+0.05)=1.05/0.1757=5.98. Good, visible focus.

The focus outline is 3px solid, offset 2px. Good.

Let me also make sure the table has a visible border for structure. I have borders on th and td.

I think this is complete. Let me also reconsider whether I need `role="grid"` or similar. The requirement doesn't require it, and a standard table with th scope="col" is accessible. Adding grid roles could interfere with the native table semantics, so I'll keep it as a native table.

Actually, for a data table with native `<table>`, `<th scope>`, we don't need ARIA grid roles. Native table semantics are sufficient and accessible.

Let me finalize.

Let me reconsider the caption side. Default caption-side is top, but I set it explicitly. Good.

Let me write out the final files.

Actually, I realize I should double check: the requirement says `<label for="filter">Filter</label>`. My label text is "Filter". Good.

Also `<span id="page-info">` with text `Page X of Y`. Good.

Let me also verify the buttons: `<button id="prev">Previous</button>`, `<button id="next">Next</button>`. Good.

Everything looks good. Let me write the final answer.

Let me reconsider the CSS for the header th - I want the button to look clickable and have good contrast. The th has bg #233042, button transparent with white text. Good.

I'll also add a small note that the sort indicator could use an arrow, but the requirement only needs aria-sort. I'll keep it simple but maybe add a subtle indicator. Actually, let me not overcomplicate. The aria-sort is the requirement.

Hmm, but for good UX, maybe I should show an arrow. But the requirement focuses on aria-sort. I'll add a small text indicator for the sorted column to improve UX without breaking requirements. Actually, let me keep it minimal and just rely on aria-sort plus maybe a subtle marker. I'll add an arrow via ::after for the active column.

Actually, to be safe and clean, let me add an arrow indicator in the active header. I'll do it with CSS based on aria-sort.

```css
thead th[aria-sort] button::after {
  content: '';
}
```

Hmm, but I only want the arrow on the sorted column. Let me use:

```css
thead th[aria-sort="ascending"] button::before {
  content: ' ▲ ';
}
thead th[aria-sort="descending"] button::after {
  content: ' ▼ ';
}
```

Wait, but this would also apply when aria-sort="none". Let me be careful. Actually, I want the arrow only on the active sort column. Let me target:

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

This only applies to active columns (ascending/descending), not "none". Good. The arrow color should be white (inherited from button). Good.

This improves accessibility/UX. Let me include it.

Now let me write final files.

Let me reconsider one more time the "No results" - the requirement says "the `<tbody>` contains a single row whose text is 'No results'". I create a single `<tr>` with one `<td colspan="3">` containing "No results". The text content is "No results". Good. And page-info shows "Page 1 of 1" since totalPages=1. Good.

Final answer below.

Let me make sure the HTML script order: data.js before app.js. Yes.

I'm confident. Let me write it out.