I'll analyze the requirements and build a complete, accessible data table. Let me create all three editable files.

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
  --text: #1a1a1a;
  --muted: #555555;
  --border: #444444;
  --header-bg: #333333;
  --header-text: #ffffff;
  --sorted-bg: #222222;
  --button-bg: #2b2b2b;
  --button-text: #ffffff;
  --disabled-bg: #d4d4d4;
  --disabled-text: #333333;
  --focus: #005fcc;
}

* {
  box-sizing: border-box;
}

body {
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  margin: 0;
  padding: 1.5rem;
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

.controls input {
  padding: 0.45rem 0.6rem;
  font-size: 1rem;
  font-family: inherit;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 4px;
}

caption {
  caption-side: top;
  font-weight: 600;
  padding: 0.5rem 0;
  text-align: left;
}

table {
  width: 100%;
  border-collapse: collapse;
  margin-bottom: 1rem;
}

th,
td {
  padding: 0.55rem 0.75rem;
  border: 1px solid var(--border);
  text-align: left;
  font-size: 1rem;
}

thead th {
  background: var(--header-bg);
  color: var(--header-text);
  vertical-align: top;
}

thead th.is-sorted {
  background: var(--sorted-bg);
}

thead th button {
  background: transparent;
  border: none;
  color: var(--header-text);
  font: inherit;
  font-size: inherit;
  font-weight: 600;
  cursor: pointer;
  padding: 0;
  margin: 0;
  width: 100%;
  text-align: left;
}

thead th.is-sorted button {
  font-weight: 700;
}

thead th button:hover {
  text-decoration: underline;
}

.pagination {
  display: flex;
  align-items: center;
  gap: 1rem;
  flex-wrap: wrap;
}

.pagination button {
  padding: 0.45rem 0.85rem;
  font-size: 1rem;
  font-family: inherit;
  font-weight: 600;
  color: var(--button-text);
  background: var(--button-bg);
  border: 2px solid #999999;
  border-radius: 4px;
  cursor: pointer;
}

.pagination button:disabled {
  background: var(--disabled-bg);
  color: var(--disabled-text);
  border-color: #999999;
  cursor: not-allowed;
}

.pagination #page-info {
  font-weight: 600;
  white-space: nowrap;
}

/* Visible focus indicator for keyboard users (WCAG 2.4.7) */
button:focus-visible,
input:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}
```

app.js
```javascript
(function () {
  'use strict';

  var data = window.PEOPLE || [];
  var ROWS_PER_PAGE = 10;

  var table = document.getElementById('people');
  var tbody = table.querySelector('tbody');
  var filterInput = document.getElementById('filter');
  var pageInfo = document.getElementById('page-info');
  var prevBtn = document.getElementById('prev');
  var nextBtn = document.getElementById('next');
  var headerButtons = Array.prototype.slice.call(
    table.querySelectorAll('thead th button')
  );

  var state = {
    filter: '',
    sortKey: null,
    sortDir: null, // 'ascending' | 'descending'
    page: 1
  };

  function getFiltered() {
    var q = state.filter.trim().toLowerCase();
    var out = [];
    for (var i = 0; i < data.length; i++) {
      var row = data[i];
      var entry = { name: row.name, age: row.age, city: row.city, _origIndex: i };
      if (!q ||
          entry.name.toLowerCase().indexOf(q) !== -1 ||
          entry.city.toLowerCase().indexOf(q) !== -1) {
        out.push(entry);
      }
    }
    return out;
  }

  function getSorted(rows) {
    if (!state.sortKey) {
      return rows;
    }
    var key = state.sortKey;
    var dir = state.sortDir === 'descending' ? -1 : 1;
    var sorted = rows.slice();
    sorted.sort(function (a, b) {
      var cmp;
      if (key === 'age') {
        cmp = a.age - b.age;
      } else {
        cmp = a[key].localeCompare(b[key]);
      }
      if (cmp !== 0) {
        return cmp * dir;
      }
      // Stable: preserve original data order for equal values.
      return a._origIndex - b._origIndex;
    });
    return sorted;
  }

  function render() {
    var sorted = getSorted(getFiltered());
    var totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));
    if (state.page > totalPages) state.page = totalPages;
    if (state.page < 1) state.page = 1;

    var start = (state.page - 1) * ROWS_PER_PAGE;
    var pageRows = sorted.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = '';

    if (pageRows.length === 0) {
      var emptyRow = document.createElement('tr');
      var emptyCell = document.createElement('td');
      emptyCell.textContent = 'No results';
      emptyCell.setAttribute('colspan', String(headerButtons.length));
      emptyRow.appendChild(emptyCell);
      tbody.appendChild(emptyRow);
    } else {
      for (var i = 0; i < pageRows.length; i++) {
        var r = pageRows[i];
        var tr = document.createElement('tr');

        var tdName = document.createElement('td');
        tdName.textContent = r.name;

        var tdAge = document.createElement('td');
        tdAge.textContent = String(r.age);

        var tdCity = document.createElement('td');
        tdCity.textContent = r.city;

        tr.appendChild(tdName);
        tr.appendChild(tdAge);
        tr.appendChild(tdCity);
        tbody.appendChild(tr);
      }
    }

    pageInfo.textContent = 'Page ' + state.page + ' of ' + totalPages;

    prevBtn.disabled = state.page <= 1;
    nextBtn.disabled = state.page >= totalPages;

    headerButtons.forEach(function (btn) {
      var th = btn.parentNode;
      var key = btn.getAttribute('data-sort');
      if (key === state.sortKey && state.sortDir) {
        th.setAttribute('aria-sort', state.sortDir);
        th.classList.add('is-sorted');
      } else {
        th.removeAttribute('aria-sort');
        th.classList.remove('is-sorted');
      }
    });
  }

  function applySort(key) {
    if (state.sortKey === key) {
      state.sortDir = state.sortDir === 'ascending' ? 'descending' : 'ascending';
    } else {
      state.sortKey = key;
      state.sortDir = 'ascending';
    }
    state.page = 1;
    render();
  }

  headerButtons.forEach(function (btn) {
    btn.addEventListener('click', function () {
      applySort(btn.getAttribute('data-sort'));
    });
  });

  filterInput.addEventListener('input', function () {
    state.filter = filterInput.value;
    state.page = 1;
    render();
  });

  prevBtn.addEventListener('click', function () {
    if (state.page > 1) {
      state.page--;
      render();
    }
  });

  nextBtn.addEventListener('click', function () {
    var totalPages = Math.max(1, Math.ceil(
      getSorted(getFiltered()).length / ROWS_PER_PAGE
    ));
    if (state.page < totalPages) {
      state.page++;
      render();
    }
  });

  render();
})();
```

Key implementation notes:

- **Structure**: `<main>` contains the `<h1>`, a labeled search input (`<label for="filter">` ↔ `<input id="filter">`), the `<table id="people">` with a `<caption>`, a `<thead>` of exactly three `<th scope="col">` each holding a text `<button>`, and a JS-populated `<tbody>`. Pagination controls sit below the table.
- **Pagination**: 10 rows/page; `#prev` disabled on page 1, `#next` disabled on the last page; initial state is page 1 in original data order.
- **Sorting**: two-state toggle (ascending → descending) on the same column; switching columns resets to ascending; age sorts numerically, Name/City via `localeCompare`; ties are broken by original index for a stable sort; filter is preserved and it resets to page 1. `aria-sort` is set on the sorted `<th>` (others have no `aria-sort`).
- **Filtering**: case-insensitive match on name OR city; resets to page 1; empty results render a single "No results" row and `Page 1 of 1`.
- **Accessibility**: strong color contrast (e.g., white on `#333` ≈ 12.6:1, dark text on white ≈ 18:1, disabled text on disabled bg ≈ 8.5:1), visible `:focus-visible` outlines, proper label association, `scope="col"` headers, and `aria-sort` state.