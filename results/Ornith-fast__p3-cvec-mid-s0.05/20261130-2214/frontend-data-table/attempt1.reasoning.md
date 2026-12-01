Let me build the complete solution.

First, let me analyze the requirements:

1. HTML structure with `<main>`, `<h1>`, filter label/input, table with caption, thead with 3 th, tbody, pagination controls.

2. Pagination: 10 rows per page. Previous/Next buttons, page-info span.

3. Sorting: click header to sort ascending, click again to toggle descending. Age numeric, Name/City localeCompare. Stable sort for equal values.

4. Filtering: name OR city contains text (case-insensitive). Empty result handling.

5. WCAG 2 AA accessibility.

Let me write the files.

Let me think about the data processing logic.

State:
- `sortKey` = 'name' | 'age' | 'city'
- `sortDir` = 'asc' | 'desc'
- `filterText` = ''
- `currentPage` = 1

Data processing:
1. Start with `window.PEOPLE` (original order).
2. Filter by name OR city containing filterText (case-insensitive).
3. Sort stably.
4. Paginate.

For stable sort, I'll use index-based tie-breaking. Since `Array.prototype.sort` is stable in modern engines (ES2019+), I can rely on that, but to be safe I'll include the original index.

Let me write the comparison:

```js
function compareRows(a, b, key, dir) {
  let result;
  if (key === 'age') {
    result = a.age - b.age;
  } else {
    result = a[key].localeCompare(b[key]);
  }
  return dir === 'asc' ? result : -result;
}
```

For stable sort, I'll attach original index and compare.

Actually, let me use a stable approach with index.

Let me write the render function.

```js
function getFiltered() {
  const q = filterText.trim().toLowerCase();
  if (!q) return PEOPLE.map((row, i) => ({ row, i }));
  return PEOPLE.map((row, i) => ({ row, i })).filter(({ row }) =>
    row.name.toLowerCase().includes(q) || row.city.toLowerCase().includes(q)
  );
}

function getSorted() {
  const items = getFiltered();
  return items.sort((a, b) => {
    let res;
    if (sortKey === 'age') res = a.row.age - b.row.age;
    else res = a.row[sortKey].localeCompare(b.row[sortKey]);
    if (res !== 0) return sortDir === 'asc' ? res : -res;
    return a.i - b.i;
  });
}
```

Pagination:
- totalRows = sorted.length
- totalPages = max(1, ceil(totalRows / 10))
- if currentPage > totalPages, currentPage = totalPages
- start = (currentPage - 1) * 10
- pageRows = sorted.slice(start, start + 10)

Rendering:
- tbody rows or "No results"
- page-info: `Page X of Y`
- prev disabled on page 1, next disabled on last page.
- aria-sort on th.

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
      <input id="filter" type="search" placeholder="Filter by name or city" autocomplete="off">
    </div>
    <table id="people">
      <caption>People: name, age, and city</caption>
      <thead>
        <tr>
          <th scope="col" aria-sort="none"><button type="button" data-sort="name">Name</button></th>
          <th scope="col" aria-sort="none"><button type="button" data-sort="age">Age</button></th>
          <th scope="col" aria-sort="none"><button type="button" data-sort="city">City</button></th>
        </tr>
      </thead>
      <tbody></tbody>
    </table>
    <nav class="pagination" aria-label="Pagination">
      <button id="prev" type="button">Previous</button>
      <span id="page-info">Page 1 of 1</span>
      <button id="next" type="button">Next</button>
    </nav>
  </main>
  <script src="data.js"></script>
  <script src="app.js"></script>
</body>
</html>
```

Wait, the requirement says the filter label should be `<label for="filter">Filter</label>` with `<input id="filter" type="search">`. Good.

Table needs `<caption>`, `<thead>` with 3 `<th scope="col">` in order Name, Age, City, each containing a `<button>`. tbody.

Now the CSS. I need good color contrast (WCAG AA). Let me use dark text on light background.

Let me pick colors:
- Background: #ffffff
- Text: #1a1a1a (very dark, contrast > 7:1)
- Table border: #333
- Header bg: #f0f0f0 with text #1a1a1a (dark enough)
- Buttons: bg #1a1a1a? Buttons need good contrast. Let me use dark button with light text, or a blue. Let me use a color with sufficient contrast.

For buttons, I'll use background #12305a (dark blue) with white text — contrast check. Actually let me use a dark navy #0b3d5e or similar. Let me just use #12305a.

Actually, let me verify contrast for a couple:
- #1a1a1a on #ffffff: contrast ratio ~18:1. Good.
- White #ffffff on #12305a: need ratio. #12305a = rgb(18, 48, 90). Luminance... Let me approximate. It's dark, so white on it should be high contrast (~10:1). Good.

For disabled buttons: bg #d9d9d9, text #555555. Need contrast on disabled. #555 on #d9d9d9: contrast ~ 4.5:1? Let me check. #555 = rgb(85,85,85). #d9d9d9 = rgb(217,217,217). 

Luminance: 
For #555: each channel 85. Relative luminance: 
c = 85/255 = 0.333. 
c <= 0.03928? No. 
((c+0.055)/1.055)^2.4 = ((0.388)/1.055)^2.4 = (0.3678)^2.4.
ln(0.3678) = -0.999. *2.4 = -2.398. exp = 0.0909.
L = 0.2126*0.0909*... wait, all channels equal so L = 0.0909.

For #d9d9d9: 217/255 = 0.851. 
((0.851+0.055)/1.055)^2.4 = (0.859)^2.4.
ln(0.859) = -0.152. *2.4 = -0.365. exp = 0.694.
L = 0.694.

Contrast = (0.694+0.055)/(0.0909+0.055) = 0.749/0.146 = 5.13. Good, above 4.5.

For focus visible outline.

Let me also add hover states.

Let me write CSS.

```css
:root {
  --bg: #ffffff;
  --text: #1a1a1a;
  --muted: #4a4a4a;
  --border: #2b2b2b;
  --header-bg: #f2f2f2;
  --btn-bg: #12305a;
  --btn-text: #ffffff;
  --btn-hover: #0b2340;
  --disabled-bg: #d9d9d9;
  --disabled-text: #555555;
  --focus: #0056d6;
}

* { box-sizing: border-box; }

body {
  margin: 0;
  padding: 2rem;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  line-height: 1.5;
}

main {
  max-width: 760px;
  margin: 0 auto;
}

h1 {
  margin: 0 0 1.25rem;
}

.controls {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  margin-bottom: 1.25rem;
}

.controls label {
  font-weight: 600;
}

#filter {
  padding: 0.5rem 0.6rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 6px;
  min-width: 240px;
}

#filter:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

table {
  width: 100%;
  border-collapse: collapse;
  margin-bottom: 1.25rem;
}

caption {
  font-weight: 600;
  text-align: left;
  margin-bottom: 0.6rem;
  caption-side: top;
}

th, td {
  text-align: left;
  padding: 0.6rem 0.8rem;
  border-bottom: 1px solid var(--border);
  vertical-align: top;
}

thead th {
  background: var(--header-bg);
  font-weight: 600;
}

thead th button {
  font: inherit;
  font-weight: inherit;
  text-align: inherit;
  padding: 0;
  border: none;
  background: none;
  color: var(--text);
  cursor: pointer;
}

thead th button:hover {
  text-decoration: underline;
}

thead th[aria-sort="ascending"] button,
thead th[aria-sort="descending"] button {
  font-weight: 700;
}

tbody tr:hover td {
  background: #f6f6f6;
}

td.no-results {
  text-align: center;
  font-weight: 600;
}

.pagination {
  display: flex;
  align-items: center;
  gap: 1rem;
}

.pagination button {
  font: inherit;
  font-size: 1rem;
  padding: 0.5rem 1rem;
  color: var(--btn-text);
  background: var(--btn-bg);
  border: 2px solid var(--btn-bg);
  border-radius: 6px;
  cursor: pointer;
}

.pagination button:hover:not(:disabled) {
  background: var(--btn-hover);
}

.pagination button:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

.pagination button:disabled {
  background: var(--disabled-bg);
  color: var(--disabled-text);
  border-color: var(--disabled-bg);
  cursor: not-allowed;
}

#page-info {
  font-weight: 600;
}
```

Now the app.js.

```js
(function () {
  'use strict';

  const ROWS_PER_PAGE = 10;

  const filterInput = document.getElementById('filter');
  const tbody = document.querySelector('#people tbody');
  const ths = Array.from(document.querySelectorAll('#people thead th'));
  const prevBtn = document.getElementById('prev');
  const nextBtn = document.getElementById('next');
  const pageInfo = document.getElementById('page-info');

  const state = {
    sortKey: 'name',
    sortDir: 'asc',
    filter: '',
    page: 1
  };

  function getFiltered() {
    const q = state.filter.trim().toLowerCase();
    return window.PEOPLE.map((row, i) => ({ row, i })).filter(({ row }) =>
      row.name.toLowerCase().includes(q) || row.city.toLowerCase().includes(q)
    );
  }

  function getSorted() {
    const items = getFiltered();
    return items.sort((a, b) => {
      let res;
      if (state.sortKey === 'age') {
        res = a.row.age - b.row.age;
      } else {
        res = a.row[state.sortKey].localeCompare(b.row[state.sortKey]);
      }
      if (res !== 0) {
        return state.sortDir === 'asc' ? res : -res;
      }
      return a.i - b.i;
    });
  }

  function render() {
    const sorted = getSorted();
    const total = sorted.length;
    const totalPages = total > 0 ? Math.ceil(total / ROWS_PER_PAGE) : 1;

    if (state.page > totalPages) state.page = totalPages;
    if (state.page < 1) state.page = 1;

    const start = (state.page - 1) * ROWS_PER_PAGE;
    const pageRows = sorted.slice(start, start + ROWS_PER_PAGE);

    // tbody
    tbody.innerHTML = '';
    if (pageRows.length === 0) {
      const tr = document.createElement('tr');
      const td = document.createElement('td');
      td.colSpan = 3;
      td.className = 'no-results';
      td.textContent = 'No results';
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      for (const { row } of pageRows) {
        const tr = document.createElement('tr');
        const name = document.createElement('td');
        name.textContent = row.name;
        const age = document.createElement('td');
        age.textContent = String(row.age);
        const city = document.createElement('td');
        city.textContent = row.city;
        tr.append(name, age, city);
        tbody.appendChild(tr);
      }
    }

    // page info
    pageInfo.textContent = `Page ${state.page} of ${totalPages}`;

    // pagination buttons
    prevBtn.disabled = state.page <= 1;
    nextBtn.disabled = state.page >= totalPages;

    // sort headers
    ths.forEach((th) => {
      const key = th.querySelector('button').dataset.sort;
      if (key === state.sortKey) {
        th.setAttribute('aria-sort', state.sortDir === 'asc' ? 'ascending' : 'descending');
      } else {
        th.setAttribute('aria-sort', 'none');
      }
    });
  }

  function onSort(key) {
    if (state.sortKey === key) {
      state.sortDir = state.sortDir === 'asc' ? 'desc' : 'asc';
    } else {
      state.sortKey = key;
      state.sortDir = 'asc';
    }
    state.page = 1;
    render();
  }

  ths.forEach((th) => {
    th.querySelector('button').addEventListener('click', () => {
      onSort(th.querySelector('button').dataset.sort);
    });
  });

  filterInput.addEventListener('input', () => {
    state.filter = filterInput.value;
    state.page = 1;
    render();
  });

  prevBtn.addEventListener('click', () => {
    if (state.page > 1) {
      state.page -= 1;
      render();
    }
  });

  nextBtn.addEventListener('click', () => {
    const sorted = getSorted();
    const totalPages = sorted.length > 0 ? Math.ceil(sorted.length / ROWS_PER_PAGE) : 1;
    if (state.page < totalPages) {
      state.page += 1;
      render();
    }
  });

  render();
})();
```

Let me double-check the initial state. Page 1, sorted by name ascending (default). Rows in original data order for ties.

Wait, the requirement says "Initially: page 1, rows in the original data order." Hmm. It says rows in the original data order initially. But also sorting default is ascending. There's a slight tension. Let me re-read.

"3. Sorting: clicking a header button sorts by that column ascending; clicking the same one again toggles to descending."

"Initially: page 1, rows in the original data order."

So initially, before any sorting, rows should be in original order. But the default sort state... The requirement says the sorted column's th has aria-sort. If nothing is sorted yet, all th have aria-sort="none".

Hmm, but it says "clicking a header button sorts by that column ascending". This implies that initially nothing is sorted (aria-sort="none" on all), and rows in original order.

Let me reconsider. The default state should be: no sort active, original order. Clicking Name sorts ascending by name, etc.

Let me set default state:
- sortKey = null (no sort active)
- sortDir = 'asc'

When sortKey is null, getSorted just returns filtered in original order (stable). The th all get aria-sort="none".

On first click of a column, that column becomes ascending. aria-sort="ascending" on it, "none" on others.

On second click, toggle to descending.

Let me update.

```js
const state = {
  sortKey: null,
  sortDir: 'asc',
  filter: '',
  page: 1
};

function getSorted() {
  const items = getFiltered();
  if (state.sortKey === null) return items;
  return items.sort((a, b) => {
    let res;
    if (state.sortKey === 'age') {
      res = a.row.age - b.row.age;
    } else {
      res = a.row[state.sortKey].localeCompare(b.row[state.sortKey]);
    }
    if (res !== 0) {
      return state.sortDir === 'asc' ? res : -res;
    }
    return a.i - b.i;
  });
}
```

onSort:
```js
function onSort(key) {
  if (state.sortKey === key) {
    state.sortDir = state.sortDir === 'asc' ? 'desc' : 'asc';
  } else {
    state.sortKey = key;
    state.sortDir = 'asc';
  }
  state.page = 1;
  render();
}
```

render aria-sort:
```js
ths.forEach((th) => {
  const key = th.querySelector('button').dataset.sort;
  if (state.sortKey === key) {
    th.setAttribute('aria-sort', state.sortDir === 'asc' ? 'ascending' : 'descending');
  } else {
    th.setAttribute('aria-sort', 'none');
  }
});
```

This satisfies: initially all aria-sort="none", original order.

Now let me verify the "No results" case. If filter matches nothing, pageRows empty, tbody single row "No results", page-info "Page 1 of 1". totalPages = 1 (total 0). Good.

Let me verify pagination logic with the data. 25 rows. Default sort by name asc.

Names sorted:
- Ada Lovelace (Naples)
- Alan Turing (Rome)
- Anita Borg (Rome)
- Adele Goldberg (Bologna)
- Barbara Liskov (Turin)
- Bjarne Stroustrup (Naples)
- Brian Kernighan (Genoa)
- Dennis Ritchie (Rome)
- Donald Knuth (Turin)
- Edsger Dijkstra (Bologna)
- Frances Allen (Milan)
- Grace Hopper (Venice)
- Guido van Rossum (Milan)
- Hedy Lamarr (Turin)
- John McCarthy (Milan)
- Johnson... Katherine Johnson (Naples)
- Ken Thompson (Florence)
- Linus Torvalds (Rome)
- Margaret Hamilton (Naples)
- Niklaus Wirth (Venice)
- Radia Perlman (Venice)
- Shafi Goldwasser (Genoa)
- Sophie Wilson (Milan)
- Tim Berners-Lee (Florence)

That's 25. Page 1 has 10.

Now let me make sure the aria-sort attribute values are valid: ascending, descending, none, ascending,descend. I use ascending, descending, none. Good.

Let me also ensure the input is type="search" and label has for="filter". Good.

One concern: the `<label>` must wrap or be associated. I'll use `<label for="filter">Filter</label>` and `<input id="filter">`. Associated via for/id. Good.

Let me also add aria-live to page info? It's updated via textContent. Could add aria-live="polite" for screen readers. Let me add `aria-live="polite"`.

Let me finalize.

Actually, let me reconsider the CSS for readability and ensure contrast.

The header bg #f2f2f2 with text #1a1a1a: contrast (0.2126*1 + ...). #f2f2f2 = 242/255 = 0.949. 
((0.949+0.055)/1.055)^2.4 = (0.9517)^2.4.
ln(0.9517) = -0.0495. *2.4 = -0.1188. exp = 0.888.
L = 0.888.
Text #1a1a1a = 26/255 = 0.102.
c <= 0.03928? No. ((0.102+0.055)/1.055)^2.4 = (0.1488)^2.4.
ln(0.1488) = -1.905. *2.4 = -4.572. exp = 0.01036.
L = 0.01036.
Contrast = (0.888+0.055)/(0.01036+0.055) = 0.943/0.0654 = 14.4. 

Now let me write everything out.

Let me also make sure I include `<script src="data.js"></script>` before app.js in index.html.

Final files below.