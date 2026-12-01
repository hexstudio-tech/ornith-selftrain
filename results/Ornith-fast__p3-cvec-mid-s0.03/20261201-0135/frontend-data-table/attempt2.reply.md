The failure is caused by my CSS `::after` arrows (▲/▼). When a header is sorted, the arrow text becomes part of the button's accessible name, so `getByRole('button', { name: 'Age', exact: true })` no longer matches after the first click (name becomes "Age ▲"). I'll force the accessible name with `aria-label` on each button, which overrides the rendered arrow content.

index.html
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

    <table id="people" aria-label="Notable computer scientists with their age and city">
      <caption>A list of notable computer scientists, their age, and their city.</caption>
      <thead>
        <tr>
          <th scope="col" data-column="name"><button type="button" aria-label="Name">Name</button></th>
          <th scope="col" data-column="age"><button type="button" aria-label="Age">Age</button></th>
          <th scope="col" data-column="city"><button type="button" aria-label="City">City</button></th>
        </tr>
      </thead>
      <tbody id="tbody"></tbody>
    </table>

    <div class="pagination">
      <button id="prev" type="button">Previous</button>
      <span id="page-info" aria-live="polite">Page 1 of 1</span>
      <button id="next" type="button">Next</button>
    </div>
  </main>

  <script src="data.js"></script>
  <script src="app.js"></script>
</body>
</html>
```

style.css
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
  margin: 0 auto;
  padding: 2rem 1.25rem;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
}

main {
  max-width: 720px;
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
  padding: 0.6rem 0.25rem;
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

thead th[aria-sort="ascending"] button::after {
  content: '▲';
  margin-left: 0.35em;
}

thead th[aria-sort="descending"] button::after {
  content: '▼';
  margin-left: 0.35em;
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

app.js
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
      return a._origIndex - b._origIndex; // stable tie-breaker
    });
  }

  function computeTotalPages(rows) {
    return Math.max(1, Math.ceil(rows.length / ROWS_PER_PAGE));
  }

  function updateSortIndicators() {
    els.headers.forEach(th => {
      const col = th.dataset.column;
      th.setAttribute('aria-sort', col === state.sortColumn ? state.sortDir : 'none');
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