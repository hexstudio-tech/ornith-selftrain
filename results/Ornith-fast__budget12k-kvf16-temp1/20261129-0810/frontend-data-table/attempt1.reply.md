Looking at this task, I need to build a complete sortable/filterable/paginated table. Let me design all three files carefully, paying attention to the exact structural requirements, stable sorting, WCAG contrast, and accessibility.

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
      <caption>People directory</caption>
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

style.css
```css
:root {
  --bg: #ffffff;
  --text: #111111;
  --muted: #333333;
  --border: #595959;
  --header-bg: #eaeaea;
  --zebra: #f6f6f6;
  --focus: #0b57d0;
  --btn-bg: #ffffff;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 1.5rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
}

main {
  max-width: 760px;
  margin: 0 auto;
}

h1 {
  margin: 0 0 1rem;
  font-size: 1.6rem;
}

.controls {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  margin-bottom: 1rem;
  flex-wrap: wrap;
}

.controls label {
  font-weight: 600;
}

#filter {
  padding: 0.5rem 0.65rem;
  font-size: 1rem;
  color: var(--text);
  background: var(--bg);
  border: 2px solid var(--border);
  border-radius: 4px;
  min-width: 240px;
}

#filter::placeholder {
  color: var(--muted);
}

#filter:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 1px;
}

table {
  width: 100%;
  border-collapse: collapse;
  margin-bottom: 1rem;
}

caption {
  padding: 0.5rem;
  font-weight: 600;
  text-align: left;
  caption-side: top;
}

th,
td {
  padding: 0.55rem 0.75rem;
  text-align: left;
  vertical-align: top;
  border-bottom: 1px solid var(--border);
}

thead th {
  background: var(--header-bg);
  border-bottom: 2px solid var(--border);
}

tbody tr:nth-child(even) {
  background: var(--zebra);
}

th button {
  font: inherit;
  font-weight: 600;
  color: var(--text);
  background: transparent;
  border: none;
  padding: 0;
  cursor: pointer;
  text-align: left;
}

th button:hover {
  text-decoration: underline;
}

th button:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: -3px;
}

.pagination {
  display: flex;
  align-items: center;
  gap: 0.75rem;
}

#prev,
#next {
  padding: 0.5rem 0.9rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--text);
  background: var(--btn-bg);
  border: 2px solid var(--border);
  border-radius: 4px;
  cursor: pointer;
}

#prev:hover:not(:disabled),
#next:hover:not(:disabled) {
  background: #e2e2e2;
}

#prev:focus-visible,
#next:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#prev:disabled,
#next:disabled {
  color: #4a4a4a;
  border-color: #8a8a8a;
  background: #f0f0f0;
  cursor: not-allowed;
}

#page-info {
  font-weight: 600;
}
```

app.js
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

  // Preserve each person's original position so equal keys sort stably.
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
      const button = th.querySelector('button');
      if (key === state.sortKey && state.sortKey) {
        th.setAttribute('aria-sort', state.sortDirection);
        const dirText = state.sortDirection === 'asc' ? 'ascending' : 'descending';
        button.setAttribute(
          'aria-label',
          'Sort by ' + capitalize(key) + ' (' + dirText + '), click to reverse order'
        );
      } else {
        th.setAttribute('aria-sort', 'none');
        button.setAttribute(
          'aria-label',
          'Sort by ' + capitalize(key) + ', click to sort ascending'
        );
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