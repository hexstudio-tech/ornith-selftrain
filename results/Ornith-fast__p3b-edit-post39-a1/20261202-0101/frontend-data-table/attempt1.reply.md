Looking at this task, I need to build a data table with sorting, filtering, and pagination while meeting accessibility requirements. Let me carefully implement each requirement.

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
    <h1>People Data Table</h1>

    <div class="controls">
      <label for="filter">Filter</label>
      <input id="filter" type="search" placeholder="Filter by name or city" autocomplete="off">
    </div>

    <table id="people">
      <caption>People: name, age and city</caption>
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
  --bg: #ffffff;
  --text: #1a1a1a;
  --muted: #4a4a4a;
  --border: #8c8c8c;
  --header-bg: #e6e6e6;
  --accent: #1d4ed8;
  --accent-dark: #153e9e;
}

* {
  box-sizing: border-box;
}

body {
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--text);
  margin: 0;
  padding: 2rem 1rem;
  line-height: 1.5;
}

main {
  max-width: 820px;
  margin: 0 auto;
}

h1 {
  margin: 0 0 1.25rem;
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

.controls input {
  padding: 0.5rem 0.625rem;
  font-size: 1rem;
  color: var(--text);
  background: var(--bg);
  border: 1px solid var(--border);
  border-radius: 4px;
  min-width: 220px;
}

.controls input:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 1px;
}

table {
  width: 100%;
  border-collapse: collapse;
  margin-bottom: 1rem;
}

caption {
  font-weight: 600;
  text-align: left;
  margin-bottom: 0.5rem;
  color: var(--muted);
}

th,
td {
  text-align: left;
  padding: 0.6rem 0.75rem;
  border-bottom: 1px solid var(--border);
  vertical-align: top;
}

thead th {
  background: var(--header-bg);
}

thead button {
  font: inherit;
  font-weight: 600;
  color: var(--text);
  background: transparent;
  border: none;
  cursor: pointer;
  padding: 0;
  display: inline-block;
}

thead button:hover {
  text-decoration: underline;
}

thead button:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

thead th[aria-sort="ascending"]::after {
  content: " ▲";
}

thead th[aria-sort="descending"]::after {
  content: " ▼";
}

tbody tr:nth-child(even) {
  background: #f5f5f5;
}

tbody tr:focus-within {
  outline: 3px solid var(--accent);
  outline-offset: -3px;
}

.empty-cell {
  text-align: center;
  color: var(--muted);
}

.pagination {
  display: flex;
  align-items: center;
  gap: 1rem;
}

.pagination button {
  font: inherit;
  font-weight: 600;
  padding: 0.5rem 1rem;
  color: #ffffff;
  background: var(--accent);
  border: 1px solid var(--accent);
  border-radius: 4px;
  cursor: pointer;
}

.pagination button:hover:not(:disabled) {
  background: var(--accent-dark);
  border-color: var(--accent-dark);
}

.pagination button:focus-visible {
  outline: 3px solid var(--text);
  outline-offset: 2px;
}

.pagination button:disabled {
  background: #d4d4d4;
  color: #4a4a4a;
  border-color: #d4d4d4;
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

  var PEOPLE = window.PEOPLE || [];
  var ROWS_PER_PAGE = 10;

  // Sort state: null means "original data order"
  var sortKey = null; // 'name' | 'age' | 'city' | null
  var sortDesc = false;
  var currentPage = 1;
  var filterText = '';

  // DOM references
  var table = document.getElementById('people');
  var tbody = table.querySelector('tbody');
  var filterInput = document.getElementById('filter');
  var prevBtn = document.getElementById('prev');
  var nextBtn = document.getElementById('next');
  var pageInfo = document.getElementById('page-info');
  var headerButtons = Array.from(table.querySelectorAll('thead button'));

  // Attach a stable original index so equal values keep their data order.
  var indexedData = PEOPLE.map(function (item, index) {
    return Object.assign({}, item, { __index: index });
  });

  function getFilteredData() {
    if (!filterText) {
      return indexedData.slice();
    }
    var q = filterText.toLowerCase();
    return indexedData.filter(function (d) {
      return d.name.toLowerCase().includes(q) || d.city.toLowerCase().includes(q);
    });
  }

  function getSortedData(data) {
    if (!sortKey) {
      return data.slice();
    }
    var sorted = data.slice();
    sorted.sort(function (a, b) {
      var cmp;
      if (sortKey === 'age') {
        cmp = a.age - b.age;
      } else {
        cmp = a[sortKey].localeCompare(b[sortKey]);
      }
      if (cmp === 0) {
        cmp = a.__index - b.__index; // keep original order for ties (stable)
      }
      return sortDesc ? -cmp : cmp;
    });
    return sorted;
  }

  function totalSorted() {
    return getSortedData(getFilteredData());
  }

  function updateSortIndicators() {
    headerButtons.forEach(function (btn) {
      var key = btn.getAttribute('data-sort');
      btn.parentElement.setAttribute('aria-sort', key === sortKey
        ? (sortDesc ? 'descending' : 'ascending')
        : 'none');
    });
  }

  function render() {
    var data = getSortedData(getFilteredData());
    var totalPages = data.length === 0 ? 1 : Math.ceil(data.length / ROWS_PER_PAGE);

    if (currentPage > totalPages) currentPage = totalPages;
    if (currentPage < 1) currentPage = 1;

    var start = (currentPage - 1) * ROWS_PER_PAGE;
    var pageData = data.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = '';

    if (pageData.length === 0) {
      var tr = document.createElement('tr');
      var td = document.createElement('td');
      td.setAttribute('colspan', '3');
      td.className = 'empty-cell';
      td.textContent = 'No results';
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      pageData.forEach(function (d) {
        var row = document.createElement('tr');

        var tdName = document.createElement('td');
        tdName.textContent = d.name;
        row.appendChild(tdName);

        var tdAge = document.createElement('td');
        tdAge.textContent = String(d.age);
        row.appendChild(tdAge);

        var tdCity = document.createElement('td');
        tdCity.textContent = d.city;
        row.appendChild(tdCity);

        tbody.appendChild(row);
      });
    }

    pageInfo.textContent = 'Page ' + currentPage + ' of ' + totalPages;
    prevBtn.disabled = currentPage <= 1;
    nextBtn.disabled = currentPage >= totalPages;

    updateSortIndicators();
  }

  function toggleSort(key) {
    if (sortKey === key) {
      sortDesc = !sortDesc;
    } else {
      sortKey = key;
      sortDesc = false;
    }
    currentPage = 1;
    render();
  }

  headerButtons.forEach(function (btn) {
    btn.addEventListener('click', function () {
      toggleSort(btn.getAttribute('data-sort'));
    });
  });

  filterInput.addEventListener('input', function () {
    filterText = filterInput.value;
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
    var data = getSortedData(getFilteredData());
    var totalPages = data.length === 0 ? 1 : Math.ceil(data.length / ROWS_PER_PAGE);
    if (currentPage < totalPages) {
      currentPage += 1;
      render();
    }
  });

  render();
})();
```

Key implementation notes:

- **Structure**: `<main>` contains the `<h1>`, the labelled search input, and `<table id="people">` with a `<caption>`, `<thead>` of exactly 3 `scope="col"` th's (each with a text button), and a dynamic `<tbody>`. Pagination controls sit below.
- **Data loading**: `data.js` is loaded before `app.js` so `window.PEOPLE` exists. I copy rows with a stable `__index` to guarantee stable sorting on ties.
- **Pagination**: 10 rows/page, `#prev` disabled on page 1, `#next` disabled on the last page, page-info updated on every change. `currentPage` is clamped whenever filtering changes the page count.
- **Sorting**: asc on first click, toggles to desc on repeat; Age compares numerically, Name/City use `localeCompare`; ties fall back to original index; always returns to page 1 and preserves the filter. The sorted `th` gets `aria-sort="ascending|descending"`, others get `"none"`.
- **Filtering**: case-insensitive match on name OR city; empty query shows all; no matches renders a single "No results" row with `colspan=3` and `Page 1 of 1`.
- **Accessibility**: high-contrast palette (dark text on light backgrounds, ~15:1 for body/header text, ~6.8:1 for buttons), visible `:focus-visible` outlines, proper label/input association, meaningful `aria-sort`, and distinct disabled-button styling.