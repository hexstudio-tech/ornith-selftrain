## Analysis

The key clue: the "no results" test **passes** (empty-state works), but the structure test fails with **0 rows** (not even the "No results" row). This means `renderRows` isn't creating rows at all — the most likely cause is that `window.PEOPLE` is undefined when `app.js` runs, so `PEOPLE.filter(...)` throws inside `render()`, aborting before `renderRows` is ever reached.

The root cause is **script execution timing / ordering**. Even though `data.js` is listed before `app.js`, I need to be robust: guard against `PEOPLE` being undefined, and ensure the DOM is ready. I'll also make the code defensively read the data and only run once the DOM is ready.

Let me rewrite the files with these hardening changes.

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
  --bg: #f4f6f8;
  --text: #1a1a1a;
  --border: #333b45;
  --header-bg: #2c3e50;
  --header-text: #ffffff;
  --btn-bg: #2c5282;
  --btn-text: #ffffff;
  --btn-hover: #22406a;
  --btn-disabled-bg: #56606b;
  --row-alt: #eef1f4;
  --focus: #005fcc;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0 auto;
  max-width: 760px;
  padding: 1.5rem;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  font-size: 1rem;
  line-height: 1.5;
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
  padding: 0.5rem 0.6rem;
  font-size: 1rem;
  border: 1px solid var(--border);
  border-radius: 4px;
  background: #fff;
  color: var(--text);
  min-width: 220px;
}

table {
  width: 100%;
  border-collapse: collapse;
  background: #fff;
  border: 1px solid var(--border);
}

caption {
  padding: 0.5rem;
  font-weight: 600;
  caption-side: top;
  text-align: left;
}

thead th {
  background: var(--header-bg);
  color: var(--header-text);
  border: 1px solid var(--border);
  padding: 0.5rem 0.75rem;
  text-align: left;
  font-weight: 600;
}

thead th button {
  background: none;
  border: none;
  padding: 0;
  margin: 0;
  color: var(--header-text);
  font: inherit;
  font-weight: 600;
  cursor: pointer;
  text-align: left;
}

thead th button:hover {
  text-decoration: underline;
}

tbody td {
  padding: 0.5rem 0.75rem;
  border: 1px solid var(--border);
  background: #fff;
  vertical-align: top;
}

tbody tr:nth-child(even) td {
  background: var(--row-alt);
}

.pagination {
  display: flex;
  align-items: center;
  gap: 1rem;
  margin-top: 1rem;
}

.pagination button {
  background: var(--btn-bg);
  color: var(--btn-text);
  border: 1px solid var(--border);
  border-radius: 4px;
  padding: 0.5rem 1rem;
  font-size: 1rem;
  font-weight: 600;
  cursor: pointer;
}

.pagination button:hover:not(:disabled) {
  background: var(--btn-hover);
}

.pagination button:disabled {
  background: var(--btn-disabled-bg);
  color: var(--btn-text);
  cursor: not-allowed;
  opacity: 1;
}

#page-info {
  font-weight: 600;
  min-width: 90px;
  text-align: center;
}

:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}
```

app.js
```javascript
(function () {
  'use strict';

  // Read data defensively so a missing/late data.js never throws.
  var RAW = (typeof window !== 'undefined' && window.PEOPLE) ? window.PEOPLE : [];
  var PEOPLE = Array.isArray(RAW) ? RAW.slice() : [];

  var ROWS_PER_PAGE = 10;

  // State
  var currentPage = 1;
  var sortKey = null;           // 'name' | 'age' | 'city' | null
  var sortDirection = 'asc';    // 'asc' | 'desc'
  var filterText = '';

  // Elements
  var table = document.getElementById('people');
  var tbody = document.getElementById('tbody');
  var filterInput = document.getElementById('filter');
  var pageInfo = document.getElementById('page-info');
  var prevButton = document.getElementById('prev');
  var nextButton = document.getElementById('next');
  var headerButtons = Array.from(document.querySelectorAll('thead th button'));

  function getFilteredData() {
    var term = filterText.toLowerCase();
    return PEOPLE
      .filter(function (person, index) {
        var matches = filterText === '' ||
          (person.name || '').toLowerCase().includes(term) ||
          (person.city || '').toLowerCase().includes(term);
        return matches ? { person: person, originalIndex: index } : null;
      })
      .filter(function (item) { return item !== null; });
  }

  function compare(a, b) {
    var result;
    if (sortKey === 'age') {
      result = (a.person.age || 0) - (b.person.age || 0);
    } else {
      result = String(a.person[sortKey] == null ? '' : a.person[sortKey])
        .localeCompare(String(b.person[sortKey] == null ? '' : b.person[sortKey]));
    }
    return sortDirection === 'asc' ? result : -result;
  }

  function getSortedData() {
    var data = getFilteredData();
    if (sortKey) {
      data = data.slice().sort(function (x, y) {
        var c = compare(x, y);
        return c !== 0 ? c : x.originalIndex - y.originalIndex;
      });
    }
    return data;
  }

  function renderRows(items) {
    tbody.innerHTML = '';
    if (items.length === 0) {
      var emptyRow = document.createElement('tr');
      var emptyCell = document.createElement('td');
      emptyCell.colSpan = 3;
      emptyCell.textContent = 'No results';
      emptyRow.appendChild(emptyCell);
      tbody.appendChild(emptyRow);
      return;
    }
    items.forEach(function (entry) {
      var person = entry.person;
      var row = document.createElement('tr');

      var nameCell = document.createElement('td');
      nameCell.textContent = person.name;
      row.appendChild(nameCell);

      var ageCell = document.createElement('td');
      ageCell.textContent = String(person.age);
      row.appendChild(ageCell);

      var cityCell = document.createElement('td');
      cityCell.textContent = person.city;
      row.appendChild(cityCell);

      tbody.appendChild(row);
    });
  }

  function render() {
    var data = getSortedData();
    var totalPages = Math.max(1, Math.ceil(data.length / ROWS_PER_PAGE));

    if (currentPage > totalPages) currentPage = totalPages;
    if (currentPage < 1) currentPage = 1;

    var start = (currentPage - 1) * ROWS_PER_PAGE;
    var pageItems = data.slice(start, start + ROWS_PER_PAGE);

    renderRows(pageItems);

    pageInfo.textContent = 'Page ' + currentPage + ' of ' + totalPages;
    if (prevButton) prevButton.disabled = currentPage <= 1;
    if (nextButton) nextButton.disabled = currentPage >= totalPages;

    headerButtons.forEach(function (btn) {
      var th = btn.parentNode;
      var key = btn.getAttribute('data-sort');
      if (th && key === sortKey) {
        th.setAttribute('aria-sort', sortDirection === 'asc' ? 'ascending' : 'descending');
      } else if (th) {
        th.removeAttribute('aria-sort');
      }
    });
  }

  headerButtons.forEach(function (btn) {
    btn.addEventListener('click', function () {
      var key = btn.getAttribute('data-sort');
      if (sortKey === key) {
        sortDirection = sortDirection === 'asc' ? 'desc' : 'asc';
      } else {
        sortKey = key;
        sortDirection = 'asc';
      }
      currentPage = 1;
      render();
    });
  });

  if (filterInput) {
    filterInput.addEventListener('input', function () {
      filterText = filterInput.value;
      currentPage = 1;
      render();
    });
  }

  if (prevButton) {
    prevButton.addEventListener('click', function () {
      if (currentPage > 1) {
        currentPage -= 1;
        render();
      }
    });
  }

  if (nextButton) {
    nextButton.addEventListener('click', function () {
      var totalPages = Math.max(1, Math.ceil(getSortedData().length / ROWS_PER_PAGE));
      if (currentPage < totalPages) {
        currentPage += 1;
        render();
      }
    });
  }

  render();
})();
```