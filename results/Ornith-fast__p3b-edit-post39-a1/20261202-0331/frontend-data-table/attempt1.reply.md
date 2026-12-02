I'll build a complete, accessible data table. Let me write all three files.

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
      <tbody>
        <!-- Rows are populated by app.js -->
      </tbody>
    </table>

    <div class="pagination">
      <button id="prev" type="button" disabled>Previous</button>
      <span id="page-info" role="status">Page 1 of 3</span>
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
  --fg: #1a1a1a;
  --accent: #0b5394;        /* dark blue: ~7.8:1 on white */
  --accent-dark: #083d6d;
  --accent-fg: #ffffff;
  --border: #767676;        /* ~4.5:1 on white */
  --th-bg: #f0f0f0;
  --row-alt: #fafafa;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 1.5rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  font-size: 1rem;
  line-height: 1.5;
  background: var(--bg);
  color: var(--fg);
}

main {
  max-width: 720px;
  margin: 0 auto;
}

h1 {
  margin: 0 0 1rem;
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

#filter {
  padding: 0.5rem 0.6rem;
  font-size: 1rem;
  font-family: inherit;
  color: var(--fg);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 4px;
  min-width: 18rem;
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
  caption-side: top;
}

th,
td {
  padding: 0.5rem 0.75rem;
  text-align: left;
  border-bottom: 1px solid var(--border);
  vertical-align: top;
}

thead th {
  border-bottom: 2px solid var(--border);
  background: var(--th-bg);
}

tbody tr:nth-child(even) {
  background: var(--row-alt);
}

/* Sort buttons */
th button {
  font: inherit;
  font-size: 1rem;
  font-weight: 600;
  color: var(--accent);
  background: transparent;
  border: none;
  padding: 0;
  cursor: pointer;
  text-align: left;
  border-radius: 0;
}

th button:hover {
  text-decoration: underline;
  background: var(--hover, #e7f0f9);
}

th button:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

/* Pagination controls */
.pagination {
  display: flex;
  align-items: center;
  gap: 1rem;
}

.pagination button {
  font: inherit;
  font-size: 1rem;
  padding: 0.5rem 1rem;
  color: var(--accent-fg);
  background: var(--accent);
  border: 2px solid var(--accent);
  border-radius: 4px;
  cursor: pointer;
}

.pagination button:hover:not(:disabled) {
  background: var(--accent-dark);
  border-color: var(--accent-dark);
}

.pagination button:focus-visible {
  outline: 3px solid var(--fg);
  outline-offset: 2px;
}

/* Disabled state: clearly distinct from enabled buttons and page background */
.pagination button:disabled {
  color: #333333;
  background: #d4d4d4;
  border-color: #666666;
  cursor: not-allowed;
}

#page-info {
  font-weight: 600;
}
```

app.js
```javascript
(function () {
  'use strict';

  var ROWS_PER_PAGE = 10;
  var data = window.PEOPLE || [];

  // State
  var state = {
    page: 1,
    filter: '',
    sortColumn: null,   // 'name' | 'age' | 'city' | null
    direction: 'ascending'
  };

  // Elements
  var table = document.getElementById('people');
  var tbody = table.querySelector('tbody');
  var filterInput = document.getElementById('filter');
  var pageInfo = document.getElementById('page-info');
  var prevButton = document.getElementById('prev');
  var nextButton = document.getElementById('next');
  var headerButtons = Array.prototype.slice.call(table.querySelectorAll('thead th button'));

  // Build a list of {item, index} so we can keep the original data order
  // as a stable tie-breaker for equal values.
  function indexed() {
    return data.map(function (item, index) {
      return { item: item, index: index };
    });
  }

  function getFilteredData() {
    var term = state.filter.toLowerCase();
    return indexed().filter(function (entry) {
      return entry.item.name.toLowerCase().includes(term) ||
             entry.item.city.toLowerCase().includes(term);
    });
  }

  function getSortedData(filtered) {
    if (!state.sortColumn) {
      return filtered;
    }
    var column = state.sortColumn;
    var direction = state.direction;
    var sorted = filtered.slice();
    sorted.sort(function (a, b) {
      var result;
      if (column === 'age') {
        result = a.item.age - b.item.age;
      } else {
        result = a.item[column].localeCompare(b.item[column]);
      }
      if (direction === 'descending') {
        result = -result;
      }
      if (result === 0) {
        return a.index - b.index; // stable: preserve original order
      }
      return result;
    });
    return sorted;
  }

  function render() {
    var sorted = getSortedData(getFilteredData());
    var totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));

    if (state.page > totalPages) {
      state.page = totalPages;
    }

    var start = (state.page - 1) * ROWS_PER_PAGE;
    var pageRows = sorted.slice(start, start + ROWS_PER_PAGE);

    // Rows
    if (pageRows.length === 0) {
      tbody.innerHTML = '<tr><td colspan="3">No results</td></tr>';
    } else {
      tbody.innerHTML = '';
      pageRows.forEach(function (entry) {
        var tr = document.createElement('tr');

        var tdName = document.createElement('td');
        tdName.textContent = entry.item.name;

        var tdAge = document.createElement('td');
        tdAge.textContent = String(entry.item.age);

        var tdCity = document.createElement('td');
        tdCity.textContent = entry.item.city;

        tr.appendChild(tdName);
        tr.appendChild(tdAge);
        tr.appendChild(tdCity);
        tbody.appendChild(tr);
      });
    }

    // Page info
    pageInfo.textContent = 'Page ' + state.page + ' of ' + totalPages;

    // Navigation buttons
    prevButton.disabled = state.page <= 1;
    nextButton.disabled = state.page >= totalPages;

    // aria-sort on header cells
    headerButtons.forEach(function (btn) {
      var th = btn.parentNode;
      var col = btn.getAttribute('data-sort');
      if (col === state.sortColumn) {
        th.setAttribute('aria-sort', state.direction);
        btn.setAttribute('aria-pressed', 'true');
      } else {
        th.removeAttribute('aria-sort');
        btn.removeAttribute('aria-pressed');
      }
    });
  }

  filterInput.addEventListener('input', function () {
    state.filter = filterInput.value;
    state.page = 1;
    render();
  });

  headerButtons.forEach(function (btn) {
    btn.addEventListener('click', function () {
      var col = btn.getAttribute('data-sort');
      if (state.sortColumn === col) {
        state.direction = state.direction === 'ascending' ? 'descending' : 'ascending';
      } else {
        state.sortColumn = col;
        state.direction = 'ascending';
      }
      state.page = 1;
      render();
    });
  });

  prevButton.addEventListener('click', function () {
    if (state.page > 1) {
      state.page -= 1;
      render();
    }
  });

  nextButton.addEventListener('click', function () {
    var totalPages = Math.max(1, Math.ceil(getSortedData(getFilteredData()).length / ROWS_PER_PAGE));
    if (state.page < totalPages) {
      state.page += 1;
      render();
    }
  });

  render();
})();
```

Key points:
- **Structure**: `<main>` with `<h1>`, a labelled `<input id="filter" type="search">`, and `<table id="people">` with a `<caption>`, a `<thead>` of exactly three `<th scope="col">` each containing a text button, and a `<tbody>` populated by JS.
- **Pagination**: 10 rows/page, `#prev` disabled on page 1, `#next` disabled on the last page, `#page-info` reads `Page X of Y`.
- **Sorting**: ascending on first click, toggles to descending on repeat; age sorts numerically, name/city use `localeCompare`; stable via original index tie-breaker; keeps filter and resets to page 1; sets `aria-sort` on the active column and removes it on others.
- **Filtering**: matches name OR city case-insensitively, resets to page 1; shows a single "No results" row with `colspan="3"` and `Page 1 of 1` when empty.
- **Accessibility**: labelled input, caption, `scope="col"`, `aria-sort`, a polite live region (`role="status"`) on page info, visible `:focus-visible` outlines, and colour choices meeting WCAG AA contrast (dark-blue buttons/text ~7.8:1, near-black body text ~17:1, and a clearly distinct disabled button state).