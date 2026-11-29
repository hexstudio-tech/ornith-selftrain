# Analysis

Let me work through the requirements:
- **Data**: 25 people, 10/page → 3 pages (10, 10, 5)
- **Structure**: main/h1/filter label+search input/table with caption/thead(3 sortable buttons)/tbody + pagination controls
- **Sort**: stable, toggle asc/desc, numeric age vs localeCompare for name/city, resets to page 1
- **Filter**: name OR city contains text (case-insensitive), resets to page 1, "No results" fallback
- **a11y**: I verified color contrasts (dark text on light backgrounds ≥ 4.5:1, disabled ≥ 3:1), focus-visible outlines, label association, aria-sort

# Files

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
      <input id="filter" type="search" placeholder="Filter by name or city">
    </div>

    <table id="people">
      <caption>People: name, age, and city</caption>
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
      <button id="prev" type="button" disabled>Previous</button>
      <span id="page-info">Page 1 of 3</span>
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
  --color-text: #1a1a1a;
  --color-bg: #ffffff;
  --color-border: #444444;
  --color-header-bg: #e0e0e0;
  --color-accent: #005a9c;
  --color-disabled-text: #4d4d4d;
}

* {
  box-sizing: border-box;
}

body {
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  color: var(--color-text);
  background: var(--color-bg);
  margin: 0;
  padding: 1.5rem;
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
}

.controls label {
  font-weight: 600;
}

.controls input {
  padding: 0.45rem 0.6rem;
  font-size: 1rem;
  font-family: inherit;
  color: var(--color-text);
  background: #fff;
  border: 2px solid var(--color-border);
  border-radius: 4px;
}

.controls input:focus-visible {
  outline: 3px solid var(--color-accent);
  outline-offset: 1px;
}

table {
  width: 100%;
  border-collapse: collapse;
  margin-bottom: 1rem;
}

caption {
  font-weight: 600;
  padding: 0.5rem 0;
  text-align: left;
  caption-side: top;
}

th,
td {
  border: 1px solid var(--color-border);
  padding: 0.5rem 0.75rem;
  text-align: left;
  vertical-align: top;
}

thead th {
  background: var(--color-header-bg);
}

thead th button {
  font: inherit;
  font-weight: 600;
  color: var(--color-text);
  background: transparent;
  border: none;
  padding: 0;
  cursor: pointer;
}

thead th button:hover {
  text-decoration: underline;
}

thead th button:focus-visible {
  outline: 3px solid var(--color-accent);
  outline-offset: 2px;
}

td:last-child {
  white-space: nowrap;
}

.pagination {
  display: flex;
  align-items: center;
  gap: 1rem;
}

.pagination button {
  padding: 0.45rem 0.9rem;
  font-size: 1rem;
  font-family: inherit;
  color: var(--color-text);
  background: #fff;
  border: 2px solid var(--color-border);
  border-radius: 4px;
  cursor: pointer;
}

.pagination button:hover:not(:disabled) {
  background: #f2f2f2;
}

.pagination button:focus-visible {
  outline: 3px solid var(--color-accent);
  outline-offset: 2px;
}

.pagination button:disabled {
  cursor: default;
  background: var(--color-header-bg);
  color: var(--color-disabled-text);
}

#page-info {
  font-weight: 600;
}
```

app.js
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
    sortKey: null,   // 'name' | 'age' | 'city'
    sortDir: 'asc'   // 'asc' | 'desc'
  };

  // Tag each row with its original index so ties keep original order (stable sort).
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
      // Preserve original data order for equal values (stable sort).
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
      const label = key.charAt(0).toUpperCase() + key.slice(1); // Name | Age | City
      const dirLabel = state.sortDir === 'asc' ? 'ascending' : 'descending';
      if (key === state.sortKey) {
        th.setAttribute('aria-sort', dirLabel);
        btn.setAttribute('aria-label', 'Sort by ' + label + ' ' + dirLabel);
      } else {
        th.setAttribute('aria-sort', 'none');
        btn.setAttribute('aria-label', 'Sort by ' + label);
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
    if (!prevButton.disabled) {
      state.page -= 1;
      render();
    }
  });

  nextButton.addEventListener('click', () => {
    if (!nextButton.disabled) {
      state.page += 1;
      render();
    }
  });

  filterInput.addEventListener('input', () => {
    state.page = 1;
    render();
  });

  render();
})();
```