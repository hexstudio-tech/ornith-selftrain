Looking at this task, I'll build a complete sortable, filterable, paginated data table with proper accessibility.

Let me verify my color contrast choices:
- Body text `#1a1a1a` on white ≈ 17:1 ✓
- Buttons `#ffffff` on `#1a1a1a` ≈ 17:1 ✓
- Disabled text `#595959` on white ≈ 7:1 ✓
- Focus ring `#0b5394` with offset ✓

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

    <label for="filter">Filter</label>
    <input id="filter" type="search" placeholder="Filter by name or city" autocomplete="off">

    <table id="people">
      <caption>People</caption>
      <thead>
        <tr>
          <th scope="col"><button type="button" data-col="name">Name</button></th>
          <th scope="col"><button type="button" data-col="age">Age</button></th>
          <th scope="col"><button type="button" data-col="city">City</button></th>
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
  --muted: #595959;
  --border: #1a1a1a;
  --header-bg: #f0f0f0;
  --focus: #0b5394;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--text);
  font-size: 1rem;
  line-height: 1.5;
}

main {
  max-width: 720px;
  margin: 0 auto;
}

h1 {
  margin: 0 0 1rem;
}

label {
  display: block;
  font-weight: 600;
  margin-bottom: 0.35rem;
}

#filter {
  display: block;
  width: 100%;
  max-width: 320px;
  padding: 0.55rem 0.65rem;
  font-size: 1rem;
  font-family: inherit;
  color: var(--text);
  background: #ffffff;
  border: 2px solid var(--border);
  border-radius: 4px;
}

#filter::placeholder {
  color: var(--muted);
}

#filter:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

table {
  width: 100%;
  border-collapse: collapse;
  margin-top: 1.25rem;
}

caption {
  padding: 0.5rem;
  font-weight: 600;
  text-align: left;
  caption-side: top;
}

thead th {
  background: var(--header-bg);
  border: 1px solid var(--border);
  padding: 0.5rem;
  text-align: left;
  vertical-align: top;
  position: relative;
}

tbody td {
  border: 1px solid var(--border);
  padding: 0.5rem 0.6rem;
}

tbody tr:nth-child(even) {
  background: #fafafa;
}

button {
  font: inherit;
  font-size: 0.95rem;
  color: #ffffff;
  background: var(--border);
  border: 2px solid var(--border);
  border-radius: 4px;
  padding: 0.35rem 0.7rem;
  cursor: pointer;
}

button:hover {
  background: #000000;
}

button:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

thead th button {
  text-align: left;
  width: 100%;
  margin: 0;
}

button[disabled] {
  color: var(--muted);
  background: #ffffff;
  border-color: var(--muted);
  cursor: not-allowed;
  opacity: 1;
}

.pagination {
  display: flex;
  align-items: center;
  gap: 1rem;
  margin-top: 1rem;
}

#page-info {
  font-weight: 600;
  min-width: 6rem;
  text-align: center;
}

/* Sort direction indicators */
th[aria-sort="ascending"]::after {
  content: " \25B2";
}

th[aria-sort="descending"]::after {
  content: " \25BC";
}

th[aria-sort="none"]::after {
  content: "";
}

tbody tr > td.no-results {
  text-align: center;
  font-style: italic;
}
```

app.js
```javascript
(function () {
  'use strict';

  var PEOPLE = window.PEOPLE || [];
  var ROWS_PER_PAGE = 10;

  var tbody = document.querySelector('#people tbody');
  var filterInput = document.getElementById('filter');
  var pageInfo = document.getElementById('page-info');
  var prevBtn = document.getElementById('prev');
  var nextBtn = document.getElementById('next');

  var ths = Array.prototype.slice.call(document.querySelectorAll('#people thead th'));
  var buttons = Array.prototype.slice.call(
    document.querySelectorAll('#people thead th button')
  );

  // Keep original order index for stable sorting.
  var indexed = PEOPLE.map(function (item, i) {
    return { item: item, index: i };
  });

  var state = {
    page: 1,
    sortKey: null, // 'name' | 'age' | 'city' | null
    sortDir: 'asc', // 'asc' | 'desc'
    filter: ''
  };

  function matchesFilter(entry) {
    var q = state.filter.toLowerCase();
    if (!q) return true;
    return (
      entry.item.name.toLowerCase().includes(q) ||
      entry.item.city.toLowerCase().includes(q)
    );
  }

  function compareEntries(a, b) {
    var c;
    if (state.sortKey === 'age') {
      c = a.item.age - b.item.age;
    } else {
      c = a.item[state.sortKey].toLowerCase().localeCompare(
        b.item[state.sortKey].toLowerCase()
      );
    }
    // Stable tie-break keeps original data order for equal values.
    return c === 0 ? a.index - b.index : c;
  }

  function getFilteredSorted() {
    var data = indexed.filter(matchesFilter);
    if (state.sortKey) {
      var dir = state.sortDir === 'desc' ? -1 : 1;
      data = data.slice().sort(function (a, b) {
        var c = compareEntries(a, b) * dir;
        return c === 0 ? a.index - b.index : c;
      });
    }
    return data;
  }

  function render() {
    var data = getFilteredSorted();
    var totalPages = Math.max(1, Math.ceil(data.length / ROWS_PER_PAGE));

    if (state.page > totalPages) state.page = totalPages;
    if (state.page < 1) state.page = 1;

    var start = (state.page - 1) * ROWS_PER_PAGE;
    var pageData = data.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = '';

    if (pageData.length === 0) {
      var tr = document.createElement('tr');
      var td = document.createElement('td');
      td.className = 'no-results';
      td.colSpan = 3;
      td.textContent = 'No results';
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      pageData.forEach(function (entry) {
        var row = document.createElement('tr');
        var nameCell = document.createElement('td');
        nameCell.textContent = entry.item.name;
        var ageCell = document.createElement('td');
        ageCell.textContent = String(entry.item.age);
        var cityCell = document.createElement('td');
        cityCell.textContent = entry.item.city;
        row.appendChild(nameCell);
        row.appendChild(ageCell);
        row.appendChild(cityCell);
        tbody.appendChild(row);
      });
    }

    pageInfo.textContent = 'Page ' + state.page + ' of ' + totalPages;

    prevBtn.disabled = state.page <= 1;
    nextBtn.disabled = state.page >= totalPages;

    ths.forEach(function (th, i) {
      var col = buttons[i].getAttribute('data-col');
      if (col === state.sortKey) {
        th.setAttribute(
          'aria-sort',
          state.sortDir === 'asc' ? 'ascending' : 'descending'
        );
      } else {
        th.setAttribute('aria-sort', 'none');
      }
    });
  }

  buttons.forEach(function (btn) {
    btn.addEventListener('click', function () {
      var col = btn.getAttribute('data-col');
      if (state.sortKey === col) {
        state.sortDir = state.sortDir === 'asc' ? 'desc' : 'asc';
      } else {
        state.sortKey = col;
        state.sortDir = 'asc';
      }
      state.page = 1;
      render();
    });
  });

  prevBtn.addEventListener('click', function () {
    if (state.page > 1) {
      state.page -= 1;
      render();
    }
  });

  nextBtn.addEventListener('click', function () {
    var totalPages = Math.max(1, Math.ceil(getFilteredSorted().length / ROWS_PER_PAGE));
    if (state.page < totalPages) {
      state.page += 1;
      render();
    }
  });

  filterInput.addEventListener('input', function () {
    state.filter = filterInput.value;
    state.page = 1;
    render();
  });

  render();
})();
```