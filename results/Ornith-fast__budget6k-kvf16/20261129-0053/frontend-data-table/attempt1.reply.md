## Summary of Approach

I built a plain-HTML/CSS/JS data table. Key decisions:

- **State model**: `currentPage`, `sortColumn`, `sortDirection`. A single `render()` function recomputes filter → sort → page slice → DOM, so all interactions stay in sync.
- **Stable sort**: I track each row's original `index` and use it as a tiebreaker (not multiplied by direction) so equal values always keep original data order.
- **`aria-sort`**: sorted column gets `ascending`/`descending`; others get `none` (valid per spec).
- **Contrast**: body text `#1a1a1a` on white (~17:1), interactive links/buttons `#0056b3` (~7:1). Disabled buttons use a darker `#003d82` instead of opacity so white text stays ≥4.5:1. Visible `:focus-visible` outlines on all interactive controls.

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
      <caption>A list of people with their age and city</caption>
      <thead>
        <tr>
          <th scope="col"><button type="button" data-column="name">Name</button></th>
          <th scope="col"><button type="button" data-column="age">Age</button></th>
          <th scope="col"><button type="button" data-column="city">City</button></th>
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
  --text: #1a1a1a;
  --border: #767676;
  --surface: #ffffff;
  --header-bg: #f0f0f0;
  --link: #0056b3;
  --link-hover: #003d82;
  --focus: #1a73e8;
}

* {
  box-sizing: border-box;
}

body {
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  color: var(--text);
  background: var(--surface);
  margin: 0;
  padding: 1.5rem;
  line-height: 1.5;
}

main {
  max-width: 720px;
  margin: 0 auto;
}

h1 {
  margin: 0 0 1rem;
  font-size: 1.6rem;
}

.controls {
  margin-bottom: 1rem;
  display: flex;
  align-items: center;
  gap: 0.5rem;
  flex-wrap: wrap;
}

.controls label {
  font-weight: 600;
}

#filter {
  padding: 0.5rem 0.6rem;
  font-size: 1rem;
  color: var(--text);
  background: var(--surface);
  border: 2px solid var(--border);
  border-radius: 4px;
  min-width: 220px;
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
  caption-side: top;
  text-align: left;
  font-weight: 600;
  margin-bottom: 0.5rem;
}

th,
td {
  text-align: left;
  padding: 0.5rem 0.75rem;
  border-bottom: 1px solid var(--border);
  vertical-align: top;
}

thead th {
  background: var(--header-bg);
  border-bottom: 2px solid var(--border);
}

thead th button {
  font: inherit;
  font-weight: 600;
  color: var(--link);
  background: transparent;
  border: none;
  padding: 0;
  cursor: pointer;
  text-decoration: underline;
}

thead th button:hover {
  color: var(--link-hover);
}

thead th button:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

tbody tr:hover {
  background: #f5f5f5;
}

.pagination {
  display: flex;
  align-items: center;
  gap: 1rem;
}

.pagination button {
  font: inherit;
  padding: 0.5rem 1rem;
  color: var(--surface);
  background: var(--link);
  border: 1px solid var(--link-hover);
  border-radius: 4px;
  cursor: pointer;
}

.pagination button:hover:not(:disabled) {
  background: var(--link-hover);
}

.pagination button:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

/* Disabled state keeps white text contrast >= 4.5:1 (no opacity fade). */
.pagination button:disabled {
  background: var(--link-hover);
  opacity: 1;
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

  var data = window.PEOPLE || [];
  var ROWS_PER_PAGE = 10;

  var table = document.getElementById('people');
  var tbody = table.querySelector('tbody');
  var filterInput = document.getElementById('filter');
  var pageInfo = document.getElementById('page-info');
  var prevButton = document.getElementById('prev');
  var nextButton = document.getElementById('next');
  var headerButtons = Array.prototype.slice.call(
    table.querySelectorAll('thead th button')
  );

  var currentPage = 1;
  var sortColumn = null;
  var sortDirection = 'ascending'; // 'ascending' | 'descending'

  // Keep original data order attached so we can do a stable sort.
  function indexed() {
    return data.map(function (row, index) {
      return { row: row, index: index };
    });
  }

  function getFilteredData() {
    var query = filterInput.value.trim().toLowerCase();
    if (!query) {
      return indexed();
    }
    return indexed().filter(function (entry) {
      var row = entry.row;
      return (
        row.name.toLowerCase().includes(query) ||
        row.city.toLowerCase().includes(query)
      );
    });
  }

  function getSortedData(filtered) {
    if (!sortColumn) {
      return filtered;
    }
    var column = sortColumn;
    var direction = sortDirection === 'ascending' ? 1 : -1;
    return filtered.slice().sort(function (a, b) {
      var cmp;
      if (column === 'age') {
        cmp = a.row.age - b.row.age;
      } else {
        cmp = a.row[column].localeCompare(b.row[column]);
      }
      if (cmp !== 0) {
        return cmp * direction;
      }
      // Equal values: keep original data order (stable), regardless of direction.
      return a.index - b.index;
    });
  }

  function getVisibleData() {
    return getSortedData(getFilteredData());
  }

  function updateSortIndicators() {
    headerButtons.forEach(function (button) {
      var th = button.parentNode;
      if (button.getAttribute('data-column') === sortColumn) {
        th.setAttribute('aria-sort', sortDirection);
      } else {
        th.setAttribute('aria-sort', 'none');
      }
    });
  }

  function render() {
    var visible = getVisibleData();
    var totalPages = Math.max(1, Math.ceil(visible.length / ROWS_PER_PAGE));

    if (currentPage > totalPages) currentPage = totalPages;
    if (currentPage < 1) currentPage = 1;

    var start = (currentPage - 1) * ROWS_PER_PAGE;
    var pageRows = visible.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = '';

    if (pageRows.length === 0) {
      var emptyRow = document.createElement('tr');
      var emptyCell = document.createElement('td');
      emptyCell.colSpan = 3;
      emptyCell.textContent = 'No results';
      emptyRow.appendChild(emptyCell);
      tbody.appendChild(emptyRow);
    } else {
      pageRows.forEach(function (entry) {
        var row = entry.row;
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
      });
    }

    pageInfo.textContent = 'Page ' + currentPage + ' of ' + totalPages;

    prevButton.disabled = currentPage <= 1;
    nextButton.disabled = currentPage >= totalPages;

    updateSortIndicators();
  }

  headerButtons.forEach(function (button) {
    button.addEventListener('click', function () {
      var column = button.getAttribute('data-column');
      if (sortColumn === column) {
        sortDirection =
          sortDirection === 'ascending' ? 'descending' : 'ascending';
      } else {
        sortColumn = column;
        sortDirection = 'ascending';
      }
      currentPage = 1;
      render();
    });
  });

  prevButton.addEventListener('click', function () {
    if (currentPage > 1) {
      currentPage--;
      render();
    }
  });

  nextButton.addEventListener('click', function () {
    var totalPages = Math.max(
      1,
      Math.ceil(getVisibleData().length / ROWS_PER_PAGE)
    );
    if (currentPage < totalPages) {
      currentPage++;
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