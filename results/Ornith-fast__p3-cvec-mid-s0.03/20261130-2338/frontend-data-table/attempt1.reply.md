Here are the complete files.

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
      <caption>A list of people with their name, age, and city.</caption>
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
      <span id="page-info" aria-live="polite"></span>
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
  --page-bg: #f4f4f4;
  --text: #1a1a1a;
  --border: #767676;
  --row-alt: #fafafa;
  --row-hover: #ededed;
  --header-bg: #eaeaea;
  --btn-bg: #1a1a1a;
  --btn-hover: #3a3a3a;
  --btn-disabled: #6e6e6e;
  --btn-text: #ffffff;
  --focus: #005fcc;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem 1rem;
  background: var(--page-bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
}

main {
  max-width: 720px;
  margin: 0 auto;
  background: var(--bg);
  padding: 1.5rem;
  border: 1px solid var(--border);
}

h1 {
  margin: 0 0 1rem;
  font-size: 1.75rem;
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
  padding: 0.5rem 0.6rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 4px;
  min-width: 240px;
}

table {
  width: 100%;
  border-collapse: collapse;
  margin-bottom: 1rem;
}

caption {
  padding: 0.75rem 0.25rem;
  font-weight: 600;
  text-align: left;
  color: var(--text);
}

thead th {
  border-bottom: 2px solid var(--border);
  background: var(--header-bg);
  text-align: left;
  padding: 0;
  vertical-align: top;
}

thead th button {
  display: block;
  width: 100%;
  padding: 0.6rem 0.75rem;
  font: inherit;
  font-weight: 600;
  color: var(--text);
  background: transparent;
  border: 0;
  cursor: pointer;
  text-align: left;
}

thead th button:hover {
  background: #dddddd;
}

tbody td {
  padding: 0.55rem 0.75rem;
  border-bottom: 1px solid #d8d8d8;
  color: var(--text);
}

tbody tr:nth-child(even) {
  background: var(--row-alt);
}

tbody tr:hover {
  background: var(--row-hover);
}

.pagination {
  display: flex;
  align-items: center;
  gap: 1rem;
}

.pagination button {
  padding: 0.5rem 1rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--btn-text);
  background: var(--btn-bg);
  border: 0;
  border-radius: 4px;
  cursor: pointer;
}

.pagination button:hover:not(:disabled) {
  background: var(--btn-hover);
}

.pagination button:disabled {
  color: var(--btn-text);
  background: var(--btn-disabled);
  cursor: not-allowed;
}

#page-info {
  font-weight: 600;
  color: var(--text);
}

:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}
```

app.js
```js
(function () {
  'use strict';

  const ROWS_PER_PAGE = 10;

  const table = document.getElementById('people');
  const tbody = table.querySelector('tbody');
  const filterInput = document.getElementById('filter');
  const pageInfo = document.getElementById('page-info');
  const prevBtn = document.getElementById('prev');
  const nextBtn = document.getElementById('next');
  const headerButtons = Array.from(table.querySelectorAll('thead th button'));
  const headerCells = Array.from(table.querySelectorAll('thead th'));

  // Preserve original order for stable sorting.
  const data = window.PEOPLE.map(function (person, index) {
    return Object.assign({}, person, { __index: index });
  });

  let sortKey = null;      // 'name' | 'age' | 'city' | null
  let sortDir = 'asc';     // 'asc' | 'desc'
  let currentPage = 1;
  let filtered = data.slice();

  function sortData() {
    if (!sortKey) {
      filtered = data.slice();
      return;
    }
    const key = sortKey;
    filtered = data
      .map(function (person, index) {
        return Object.assign({}, person, { __index: index });
      })
      .sort(function (a, b) {
        let cmp;
        if (key === 'age') {
          cmp = a.age - b.age;
        } else {
          cmp = a[key].localeCompare(b[key]);
        }
        if (cmp !== 0) {
          return sortDir === 'asc' ? cmp : -cmp;
        }
        // Equal values: keep original data order (stable sort).
        return a.__index - b.__index;
      });
  }

  function updateSortIndicators() {
    headerCells.forEach(function (th, i) {
      const key = headerButtons[i].getAttribute('data-sort');
      if (key === sortKey) {
        th.setAttribute('aria-sort', sortDir === 'asc' ? 'ascending' : 'descending');
      } else {
        th.setAttribute('aria-sort', 'none');
      }
    });
  }

  function render() {
    sortData();

    const q = filterInput.value.trim().toLowerCase();
    filtered = sortKey
      ? filtered.filter(function (p) {
          return (
            p.name.toLowerCase().includes(q) ||
            p.city.toLowerCase().includes(q)
          );
        })
      : data.slice();

    const totalPages = Math.max(1, Math.ceil(filtered.length / ROWS_PER_PAGE));
    if (currentPage > totalPages) currentPage = totalPages;
    if (currentPage < 1) currentPage = 1;

    const start = (currentPage - 1) * ROWS_PER_PAGE;
    const pageRows = filtered.slice(start, start + ROWS_PER_PAGE);

    tbody.textContent = '';

    if (pageRows.length === 0) {
      const tr = document.createElement('tr');
      const td = document.createElement('td');
      td.colspan = 3;
      td.textContent = 'No results';
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      pageRows.forEach(function (person) {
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

    pageInfo.textContent = 'Page ' + currentPage + ' of ' + totalPages;
    prevBtn.disabled = currentPage <= 1;
    nextBtn.disabled = currentPage >= totalPages;
  }

  headerButtons.forEach(function (btn) {
    btn.addEventListener('click', function () {
      const key = btn.getAttribute('data-sort');
      if (sortKey === key) {
        sortDir = sortDir === 'asc' ? 'desc' : 'asc';
      } else {
        sortKey = key;
        sortDir = 'asc';
      }
      currentPage = 1;
      updateSortIndicators();
      render();
    });
  });

  filterInput.addEventListener('input', function () {
    currentPage = 1;
    render();
  });

  prevBtn.addEventListener('click', function () {
    if (currentPage > 1) {
      currentPage -= 1;
      render();
    }
  });

  nextBtn.addEventListener('click', function () {
    const totalPages = Math.max(1, Math.ceil(filtered.length / ROWS_PER_PAGE));
    if (currentPage < totalPages) {
      currentPage += 1;
      render();
    }
  });

  updateSortIndicators();
  render();
})();
```