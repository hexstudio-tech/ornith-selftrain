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

    <nav class="pagination" aria-label="Table pagination">
      <button id="prev" type="button">Previous</button>
      <span id="page-info" aria-live="polite">Page 1 of 1</span>
      <button id="next" type="button">Next</button>
    </nav>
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

* {
  box-sizing: border-box;
}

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

th,
td {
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

app.js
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
    sortKey: null, // null => original order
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
    if (state.sortKey === null) {
      return items;
    }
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
      return a.i - b.i; // stable: keep original order for ties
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

    // Body
    tbody.innerHTML = '';
    if (pageRows.length === 0) {
      const tr = document.createElement('tr');
      const td = document.createElement('td');
      td.className = 'no-results';
      td.colSpan = 3;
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

    // Page info
    pageInfo.textContent = `Page ${state.page} of ${totalPages}`;

    // Pagination buttons
    prevBtn.disabled = state.page <= 1;
    nextBtn.disabled = state.page >= totalPages;

    // Sort headers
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
    const btn = th.querySelector('button');
    btn.addEventListener('click', () => onSort(btn.dataset.sort));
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
    const totalPages = getSorted().length > 0
      ? Math.ceil(getSorted().length / ROWS_PER_PAGE)
      : 1;
    if (state.page < totalPages) {
      state.page += 1;
      render();
    }
  });

  render();
})();
```