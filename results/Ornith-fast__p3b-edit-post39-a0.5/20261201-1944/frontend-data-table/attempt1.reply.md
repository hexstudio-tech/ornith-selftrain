Looking at this task, I'll build a complete sortable/filterable/paginated data table meeting all requirements including WCAG 2 AA contrast.

Key decisions:
- Stable sort relies on ES2019+ `Array.prototype.sort` (filters preserve original order, so equal values keep original order)
- High-contrast palette (dark blue buttons with white text ~8.5:1, dark text ~17:1, readable disabled state)
- `role="status"` on page-info as a polite live region for screen readers
- Visible `:focus-visible` outlines on all interactive elements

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
      <button id="prev" type="button" disabled>Previous</button>
      <span id="page-info" role="status">Page 1 of 1</span>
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
  --primary: #1b4d8a;
  --primary-hover: #143a6b;
  --border: #767676;
  --row-alt: #eef1f5;
  --header-bg: #eef1f5;
  --disabled-bg: #e0e0e0;
  --disabled-text: #595959;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0 auto;
  padding: 1.5rem;
  max-width: 760px;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  font-size: 1rem;
  line-height: 1.5;
  color: var(--text);
  background: var(--bg);
}

h1 {
  font-size: 1.625rem;
  margin: 0 0 1rem;
}

.controls {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  margin-bottom: 1rem;
  flex-wrap: wrap;
}

label {
  font-weight: 600;
}

#filter {
  padding: 0.5rem 0.625rem;
  font-size: 1rem;
  font-family: inherit;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 4px;
  min-width: 16rem;
}

#filter:focus-visible {
  outline: 3px solid var(--primary);
  outline-offset: 2px;
}

table {
  width: 100%;
  border-collapse: collapse;
  margin-bottom: 1rem;
}

caption {
  padding: 0.5rem 0.25rem;
  font-weight: 600;
  text-align: left;
  caption-side: top;
}

th, td {
  padding: 0.5rem 0.75rem;
  text-align: left;
  vertical-align: top;
  border-bottom: 1px solid #cfcfcf;
}

thead th {
  background: var(--header-bg);
  border-bottom: 2px solid var(--border);
}

tbody tr:nth-child(even) {
  background: var(--row-alt);
}

th button {
  font: inherit;
  font-weight: 600;
  color: var(--text);
  background: transparent;
  border: none;
  padding: 0.25rem 0.5rem;
  border-radius: 4px;
  cursor: pointer;
}

th button:hover {
  background: #dfe4ea;
}

th button:focus-visible {
  outline: 3px solid var(--primary);
  outline-offset: -2px;
}

.pagination {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  flex-wrap: wrap;
}

.pagination button {
  font: inherit;
  padding: 0.5rem 1rem;
  color: #fff;
  background: var(--primary);
  border: 1px solid var(--primary);
  border-radius: 4px;
  cursor: pointer;
}

.pagination button:hover:not(:disabled) {
  background: var(--primary-hover);
  border-color: var(--primary-hover);
}

.pagination button:disabled {
  color: var(--disabled-text);
  background: var(--disabled-bg);
  border-color: var(--disabled-bg);
  cursor: not-allowed;
}

.pagination button:focus-visible {
  outline: 3px solid var(--primary);
  outline-offset: 2px;
}

#page-info {
  font-weight: 600;
  min-width: 6rem;
  text-align: center;
}

.no-results td {
  font-style: italic;
  color: var(--muted);
  text-align: center;
}
```

app.js
```javascript
(function () {
  'use strict';

  var rowsPerPage = 10;

  var state = {
    key: null,       // current sort column: 'name' | 'age' | 'city' | null
    direction: null, // 'asc' | 'desc'
    filter: '',      // current filter text
    page: 1          // current page (1-based)
  };

  function matchesFilter(person) {
    if (!state.filter) return true;
    var q = state.filter.toLowerCase();
    return person.name.toLowerCase().includes(q) ||
           person.city.toLowerCase().includes(q);
  }

  function compare(a, b) {
    var result;
    if (state.key === 'age') {
      result = a.age - b.age;
    } else {
      result = a[state.key].localeCompare(b[state.key]);
    }
    return state.direction === 'desc' ? -result : result;
  }

  function computeVisible() {
    var data = PEOPLE.filter(matchesFilter);
    if (state.key) {
      // slice() creates a copy; Array.prototype.sort is stable, so equal
      // values keep their original (post-filter) data order.
      data = data.slice().sort(compare);
    }
    return data;
  }

  function updateAriaSort() {
    var ths = document.querySelectorAll('#people thead th');
    ths.forEach(function (th) {
      var btn = th.querySelector('button');
      var key = btn ? btn.getAttribute('data-sort') : null;
      if (state.key && key === state.key) {
        th.setAttribute('aria-sort', state.direction === 'desc' ? 'descending' : 'ascending');
      } else {
        th.setAttribute('aria-sort', 'none');
      }
    });
  }

  function render() {
    var data = computeVisible();
    var totalPages = Math.max(1, Math.ceil(data.length / rowsPerPage));
    if (state.page > totalPages) state.page = totalPages;
    if (state.page < 1) state.page = 1;

    var tbody = document.querySelector('#people tbody');
    tbody.innerHTML = '';

    if (data.length === 0) {
      var tr = document.createElement('tr');
      var td = document.createElement('td');
      td.className = 'no-results';
      td.setAttribute('colspan', '3');
      td.textContent = 'No results';
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      var start = (state.page - 1) * rowsPerPage;
      var slice = data.slice(start, start + rowsPerPage);
      for (var i = 0; i < slice.length; i++) {
        var person = slice[i];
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
      }
    }

    document.getElementById('page-info').textContent =
      'Page ' + state.page + ' of ' + totalPages;

    var prev = document.getElementById('prev');
    var next = document.getElementById('next');
    prev.disabled = state.page <= 1;
    next.disabled = state.page >= totalPages;

    updateAriaSort();
  }

  function sortByKey(key) {
    if (state.key === key) {
      state.direction = state.direction === 'desc' ? 'asc' : 'desc';
    } else {
      state.key = key;
      state.direction = 'asc';
    }
    state.page = 1;
    render();
  }

  function onFilterInput() {
    state.filter = document.getElementById('filter').value;
    state.page = 1;
    render();
  }

  function goToPage(page) {
    var data = computeVisible();
    var totalPages = Math.max(1, Math.ceil(data.length / rowsPerPage));
    if (page < 1 || page > totalPages) return;
    state.page = page;
    render();
  }

  function init() {
    var thButtons = document.querySelectorAll('#people thead th button');
    thButtons.forEach(function (btn) {
      btn.addEventListener('click', function () {
        sortByKey(btn.getAttribute('data-sort'));
      });
    });

    document.getElementById('filter').addEventListener('input', onFilterInput);
    document.getElementById('prev').addEventListener('click', function () {
      goToPage(state.page - 1);
    });
    document.getElementById('next').addEventListener('click', function () {
      goToPage(state.page + 1);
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