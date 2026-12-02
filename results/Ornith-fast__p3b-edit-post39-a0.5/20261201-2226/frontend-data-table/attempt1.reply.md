Here are the complete contents of the three editable files.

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
      <input id="filter" type="search" placeholder="Search by name or city" autocomplete="off">
    </div>

    <table id="people">
      <caption>A list of people with their age and city.</caption>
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
      <span id="page-info" role="status" aria-live="polite">Page 1 of 1</span>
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
  --border: #555555;
  --accent: #0b5394;
  --accent-hover: #083d6d;
  --focus: #083d6d;
  --header-bg: #eef2f5;
  --row-alt: #f4f6f8;
  --disabled-bg: #dddddd;
  --disabled-text: #333333;
}

* { box-sizing: border-box; }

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
  font-size: 1.6rem;
  margin: 0 0 1rem;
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
  font-family: inherit;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 4px;
  min-width: 220px;
}

caption {
  font-weight: 600;
  text-align: left;
  caption-side: top;
  margin-bottom: 0.5rem;
}

table {
  width: 100%;
  border-collapse: collapse;
  margin-bottom: 1rem;
}

th, td {
  padding: 0.6rem 0.75rem;
  text-align: left;
  border-bottom: 1px solid var(--border);
  vertical-align: top;
}

thead th {
  background: var(--header-bg);
  border-bottom: 2px solid var(--border);
  vertical-align: bottom;
}

tbody tr:nth-child(even) {
  background: var(--row-alt);
}

/* Sort buttons inside headers */
th button {
  font: inherit;
  font-weight: 600;
  color: var(--text);
  background: transparent;
  border: 1px solid transparent;
  padding: 0.3rem 0.45rem;
  border-radius: 4px;
  cursor: pointer;
  width: 100%;
  text-align: left;
}

th button:hover {
  background: #e0e6ea;
}

th button[aria-sort="ascending"],
th button[aria-sort="descending"] {
  color: #ffffff;
  background: var(--accent);
  border-color: var(--accent);
}

th button[aria-sort="ascending"]:hover,
th button[aria-sort="descending"]:hover {
  background: var(--accent-hover);
  border-color: var(--accent-hover);
}

/* Pagination */
.pagination {
  display: flex;
  align-items: center;
  gap: 1rem;
  flex-wrap: wrap;
}

.pagination button {
  font: inherit;
  font-weight: 600;
  padding: 0.5rem 1rem;
  color: #ffffff;
  background: var(--accent);
  border: 2px solid var(--accent);
  border-radius: 4px;
  cursor: pointer;
}

.pagination button:hover:not(:disabled) {
  background: var(--accent-hover);
  border-color: var(--accent-hover);
}

.pagination #prev:disabled,
.pagination #next:disabled {
  background: var(--disabled-bg);
  border-color: var(--disabled-bg);
  color: var(--disabled-text);
  cursor: not-allowed;
}

#page-info {
  font-weight: 600;
  white-space: nowrap;
}

/* Visible focus indicator for keyboard users */
:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}
```

app.js
```javascript
(function () {
  'use strict';

  var ROWS_PER_PAGE = 10;
  var people = window.PEOPLE || [];

  var state = {
    page: 1,
    sortKey: null,        // 'name' | 'age' | 'city'
    sortDir: 'ascending', // 'ascending' | 'descending'
    filter: ''
  };

  var tbody = document.querySelector('#people tbody');
  var filterInput = document.getElementById('filter');
  var pageInfo = document.getElementById('page-info');
  var prevBtn = document.getElementById('prev');
  var nextBtn = document.getElementById('next');
  var thButtons = document.querySelectorAll('#people thead th button');

  function escapeHtml(str) {
    return String(str)
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;')
      .replace(/'/g, '&#39;');
  }

  function matchesFilter(person) {
    if (!state.filter) return true;
    var q = state.filter.toLowerCase();
    return person.name.toLowerCase().indexOf(q) !== -1 ||
           person.city.toLowerCase().indexOf(q) !== -1;
  }

  function getVisibleRows() {
    var filtered = people.filter(matchesFilter);

    if (!state.sortKey) {
      return filtered;
    }

    var dir = state.sortDir === 'descending' ? -1 : 1;
    var key = state.sortKey;

    // Attach original index for a stable sort on equal values.
    var indexed = filtered.map(function (p, i) { return { row: p, index: i }; });

    indexed.sort(function (a, b) {
      var va = a.row[key];
      var vb = b.row[key];
      var cmp;
      if (key === 'age') {
        cmp = va - vb;
      } else {
        cmp = String(va).localeCompare(String(vb));
      }
      return cmp !== 0 ? cmp * dir : a.index - b.index;
    });

    return indexed.map(function (entry) { return entry.row; });
  }

  function render() {
    var visible = getVisibleRows();
    var total = visible.length;
    var totalPages = Math.max(1, Math.ceil(total / ROWS_PER_PAGE));

    if (state.page > totalPages) state.page = totalPages;
    if (state.page < 1) state.page = 1;

    if (total === 0) {
      tbody.innerHTML = '<tr><td colspan="3">No results</td></tr>';
    } else {
      var start = (state.page - 1) * ROWS_PER_PAGE;
      var end = Math.min(start + ROWS_PER_PAGE, total);
      var parts = [];
      for (var i = start; i < end; i++) {
        var p = visible[i];
        parts.push('<tr>');
        parts.push('<td>' + escapeHtml(p.name) + '</td>');
        parts.push('<td>' + escapeHtml(p.age) + '</td>');
        parts.push('<td>' + escapeHtml(p.city) + '</td>');
        parts.push('</tr>');
      }
      tbody.innerHTML = parts.join('');
    }

    pageInfo.textContent = 'Page ' + state.page + ' of ' + totalPages;

    prevBtn.disabled = state.page <= 1;
    nextBtn.disabled = state.page >= totalPages;

    thButtons.forEach(function (btn) {
      var th = btn.parentNode;
      if (btn.getAttribute('data-sort') === state.sortKey) {
        th.setAttribute('aria-sort', state.sortDir);
      } else {
        th.setAttribute('aria-sort', 'none');
      }
    });
  }

  thButtons.forEach(function (btn) {
    btn.addEventListener('click', function () {
      var key = btn.getAttribute('data-sort');
      if (state.sortKey === key) {
        state.sortDir = state.sortDir === 'ascending' ? 'descending' : 'ascending';
      } else {
        state.sortKey = key;
        state.sortDir = 'ascending';
      }
      state.page = 1;
      render();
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
    var totalPages = Math.max(1, Math.ceil(getVisibleRows().length / ROWS_PER_PAGE));
    if (state.page < totalPages) {
      state.page++;
      render();
    }
  });

  render();
})();
```