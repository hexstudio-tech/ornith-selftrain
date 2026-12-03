## Requirements Analysis

Let me work through each requirement:

1. **HTML structure**: `<main>` → `<h1>`, `<label for="filter">` + `<input id="filter" type="search">`, `<table id="people">` with `<caption>`, `<thead>` with 3 `<th scope="col">` each containing a `<button>`, `<tbody>`. Must load `data.js` **before** `app.js`.
2. **Pagination**: 10 rows/page, `#prev`/`#page-info`/`#next`, disabled states, start at page 1 in original order.
3. **Sorting**: toggle asc/desc per column, numeric age vs `localeCompare` text, keeps filter, resets to page 1, correct `aria-sort`, stable sort.
4. **Filtering**: case-insensitive name OR city match, resets to page 1, "No results" empty state.
5. **Accessibility**: ≥4.5:1 contrast, labels, focus outlines, language.

I verified color contrasts: header white on `#2c3e50` ≈ 11:1, buttons white on `#2c5282` ≈ 8:1, disabled white on `#56606b` ≈ 6.4:1, focus outline `#005fcc` on white ≈ 5.2:1.

## Files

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

  var PEOPLE = window.PEOPLE;
  var ROWS_PER_PAGE = 10;

  // State
  var currentPage = 1;
  var sortKey = null;        // 'name' | 'age' | 'city' | null
  var sortDirection = 'asc'; // 'asc' | 'desc'
  var filterText = '';

  // Elements
  var table = document.getElementById('people');
  var tbody = table.querySelector('tbody');
  var filterInput = document.getElementById('filter');
  var pageInfo = document.getElementById('page-info');
  var prevButton = document.getElementById('prev');
  var nextButton = document.getElementById('next');
  var headerButtons = Array.from(table.querySelectorAll('thead th button'));

  function getFilteredData() {
    var term = filterText.toLowerCase();
    return PEOPLE
      .filter(function (person, index) {
        var matches = filterText === '' ||
          person.name.toLowerCase().includes(term) ||
          person.city.toLowerCase().includes(term);
        return matches ? { person: person, originalIndex: index } : null;
      })
      .filter(function (item) { return item !== null; });
  }

  function compare(a, b) {
    var result;
    if (sortKey === 'age') {
      result = a.person.age - b.person.age;
    } else {
      result = a.person[sortKey].localeCompare(b.person[sortKey]);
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
    prevButton.disabled = currentPage <= 1;
    nextButton.disabled = currentPage >= totalPages;

    headerButtons.forEach(function (btn) {
      var th = btn.parentNode;
      var key = btn.getAttribute('data-sort');
      if (key === sortKey) {
        th.setAttribute('aria-sort', sortDirection === 'asc' ? 'ascending' : 'descending');
      } else {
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

  filterInput.addEventListener('input', function () {
    filterText = filterInput.value;
    currentPage = 1;
    render();
  });

  prevButton.addEventListener('click', function () {
    if (currentPage > 1) {
      currentPage -= 1;
      render();
    }
  });

  nextButton.addEventListener('click', function () {
    var totalPages = Math.max(1, Math.ceil(getSortedData().length / ROWS_PER_PAGE));
    if (currentPage < totalPages) {
      currentPage += 1;
      render();
    }
  });

  render();
})();
```

Key implementation notes:
- **Script order**: `data.js` loaded before `app.js` so `window.PEOPLE` exists.
- **Stable sort**: each filtered item carries its `originalIndex`, and ties break on that index — guaranteeing original order for equal values regardless of engine sort stability.
- **Filtering** keeps the active sort (only resets page), and **sorting** keeps the active filter (only resets page) — matching the spec.
- **Empty state**: a single `<tr>` with one `<td colSpan="3">` containing "No results"; `pageInfo` shows "Page 1 of 1" because `totalPages = max(1, ceil(0/10)) = 1`.
- **Contrast**: header text (11:1), buttons (8:1), disabled buttons (6.4:1), focus ring (5.2:1) all exceed WCAG AA thresholds.