## Plan

I'll build:
- **index.html**: the full accessible markup (`<main>`, heading, labelled search input, table with caption + 3 sortable header buttons + tbody, pagination controls), loading `data.js` before `app.js`.
- **style.css**: a clean high-contrast theme (dark text on white, dark-blue buttons with white text ≥ 4.5:1, visible focus rings, styled disabled buttons).
- **app.js**: state (page, sort key/direction, filter), stable sort (index tiebreaker), filtering by name OR city, pagination (10/page), `aria-sort` + `aria-pressed` updates, and "No results" handling.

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

    <div class="pagination" role="navigation" aria-label="Pagination">
      <button type="button" id="prev">Previous</button>
      <span id="page-info">Page 1 of 1</span>
      <button type="button" id="next">Next</button>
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
  --fg: #1a1a1a;
  --muted: #404040;
  --border: #1a1a1a;
  --btn-bg: #0051a3;
  --btn-fg: #ffffff;
  --btn-active-bg: #003d7d;
  --disabled-bg: #d4d4d4;
  --disabled-fg: #333333;
  --focus: #0b5cad;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 1.5rem;
  background: var(--bg);
  color: var(--fg);
  font: 16px/1.5 system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
}

main {
  max-width: 640px;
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
  color: var(--fg);
}

#filter {
  min-width: 220px;
  padding: 0.5rem 0.6rem;
  font-size: 1rem;
  color: var(--fg);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 4px;
}

#filter:focus {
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
  color: var(--fg);
}

thead th {
  border-bottom: 2px solid var(--border);
  text-align: left;
  padding: 0;
}

thead th button {
  display: block;
  width: 100%;
  padding: 0.6rem 0.75rem;
  font: inherit;
  font-weight: 600;
  color: var(--btn-fg);
  background: var(--btn-bg);
  border: 0;
  cursor: pointer;
  text-align: left;
}

thead th button:hover {
  background: var(--btn-active-bg);
}

thead th[aria-sort] button {
  background: var(--btn-active-bg);
}

td {
  padding: 0.5rem 0.75rem;
  border-bottom: 1px solid #b3b3b3;
  color: var(--fg);
}

tbody tr:nth-child(even) {
  background: #f5f5f5;
}

tbody tr.no-results td {
  font-style: italic;
  color: var(--muted);
  text-align: center;
}

.pagination {
  display: flex;
  align-items: center;
  gap: 0.75rem;
}

.pagination button {
  padding: 0.5rem 0.9rem;
  font: inherit;
  font-weight: 600;
  color: var(--btn-fg);
  background: var(--btn-bg);
  border: 0;
  border-radius: 4px;
  cursor: pointer;
}

.pagination button:hover:not(:disabled) {
  background: var(--btn-active-bg);
}

.pagination button:disabled {
  color: var(--disabled-fg);
  background: var(--disabled-bg);
  cursor: not-allowed;
}

#page-info {
  font-variant-numeric: tabular-nums;
  color: var(--fg);
}

/* Visible focus for keyboard users on interactive elements */
button:focus,
input:focus {
  outline: 3px solid var(--focus);
  outline-offset: 1px;
}

button:focus:not(:focus-visible) {
  outline: 3px solid var(--focus);
}
```

app.js
```javascript
(function () {
  'use strict';

  var ROWS_PER_PAGE = 10;

  // Preserve original order via an index for stable sorting.
  var people = Array.prototype.map.call(window.PEOPLE, function (p, i) {
    return { name: p.name, age: p.age, city: p.city, _index: i };
  });

  var sortMeta = {
    name: 'string',
    age: 'number',
    city: 'string'
  };

  // DOM references
  var table = document.getElementById('people');
  var tbody = table.querySelector('tbody');
  var filterInput = document.getElementById('filter');
  var pageInfo = document.getElementById('page-info');
  var prevBtn = document.getElementById('prev');
  var nextBtn = document.getElementById('next');
  var headerButtons = Array.prototype.slice.call(
    table.querySelectorAll('thead th button')
  );

  // State
  var currentPage = 1;
  var sortKey = null; // null => original data order
  var sortDir = 'ascending';

  function getFilteredData() {
    var q = (filterInput.value || '').trim().toLowerCase();
    if (!q) {
      return people.slice();
    }
    return people.filter(function (p) {
      return p.name.toLowerCase().includes(q) ||
             p.city.toLowerCase().includes(q);
    });
  }

  function getSortedData(data) {
    var items = data.slice();
    if (!sortKey) {
      return items.sort(function (a, b) { return a._index - b._index; });
    }
    var type = sortMeta[sortKey];
    var dir = sortDir === 'descending' ? -1 : 1;
    return items.sort(function (a, b) {
      var cmp;
      if (type === 'number') {
        cmp = a.age - b.age;
      } else {
        cmp = a[sortKey].localeCompare(b[sortKey]);
      }
      if (cmp !== 0) {
        return cmp * dir;
      }
      // Stable: preserve original data order for equal values.
      return a._index - b._index;
    });
  }

  function totalPages(data) {
    if (data.length === 0) {
      return 1;
    }
    return Math.ceil(data.length / ROWS_PER_PAGE);
  }

  function render() {
    var sorted = getSortedData(getFilteredData());
    var total = totalPages(sorted);

    if (currentPage > total) currentPage = total;
    if (currentPage < 1) currentPage = 1;

    var start = (currentPage - 1) * ROWS_PER_PAGE;
    var pageItems = sorted.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = '';

    if (pageItems.length === 0) {
      var trNo = document.createElement('tr');
      trNo.className = 'no-results';
      var tdNo = document.createElement('td');
      tdNo.colSpan = 3;
      tdNo.textContent = 'No results';
      trNo.appendChild(tdNo);
      tbody.appendChild(trNo);
    } else {
      for (var i = 0; i < pageItems.length; i++) {
        var row = pageItems[i];
        var tr = document.createElement('tr');

        var tdName = document.createElement('td');
        tdName.textContent = row.name;
        tr.appendChild(tdName);

        var tdAge = document.createElement('td');
        tdAge.textContent = String(row.age);
        tr.appendChild(tdAge);

        var tdCity = document.createElement('td');
        tdCity.textContent = row.city;
        tr.appendChild(tdCity);

        tbody.appendChild(tr);
      }
    }

    pageInfo.textContent = 'Page ' + currentPage + ' of ' + total;
    prevBtn.disabled = currentPage <= 1;
    nextBtn.disabled = currentPage >= total;

    // Update aria-sort + aria-pressed on header buttons.
    headerButtons.forEach(function (btn) {
      var key = btn.getAttribute('data-sort');
      var th = btn.parentNode;
      if (sortKey === key) {
        th.setAttribute('aria-sort', sortDir);
        btn.setAttribute('aria-pressed', 'true');
        btn.setAttribute('aria-label', key + ' column, sorted ' + sortDir);
      } else {
        th.removeAttribute('aria-sort');
        btn.removeAttribute('aria-pressed');
        btn.setAttribute('aria-label', key + ' column, not sorted. Click to sort ascending.');
      }
    });
  }

  headerButtons.forEach(function (btn) {
    btn.addEventListener('click', function () {
      var key = btn.getAttribute('data-sort');
      if (sortKey === key) {
        sortDir = sortDir === 'ascending' ? 'descending' : 'ascending';
      } else {
        sortKey = key;
        sortDir = 'ascending';
      }
      currentPage = 1;
      render();
    });
  });

  prevBtn.addEventListener('click', function () {
    if (currentPage > 1) {
      currentPage -= 1;
      render();
    }
  });

  nextBtn.addEventListener('click', function () {
    var total = totalPages(getSortedData(getFilteredData()));
    if (currentPage < total) {
      currentPage += 1;
      render();
    }
  });

  filterInput.addEventListener('input', function () {
    currentPage = 1;
    render();
  });

  render();
})();
```