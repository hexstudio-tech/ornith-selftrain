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
      <input id="filter" type="search" placeholder="Filter by name or city…">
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
  --fg: #1a1a1a;
  --border: #767676;
  --header-bg: #f0f0f0;
  --zebra: #f7f7f7;
  --accent: #0b5394;
  --accent-hover: #094378;
  --focus: #1a5276;
  --disabled-bg: #cccccc;
  --disabled-fg: #404040;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 1.5rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--fg);
  line-height: 1.5;
}

main {
  max-width: 720px;
  margin: 0 auto;
}

h1 {
  margin: 0 0 1rem;
  font-size: 1.75rem;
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
  padding: 0.5rem 0.6rem;
  font-size: 1rem;
  color: var(--fg);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 4px;
  min-width: 16rem;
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
  caption-side: top;
  color: var(--fg);
}

thead th {
  border-bottom: 2px solid var(--border);
  text-align: left;
  padding: 0.5rem;
  color: var(--fg);
  background: var(--header-bg);
}

tbody td {
  border-bottom: 1px solid var(--border);
  padding: 0.5rem;
  color: var(--fg);
}

tbody tr:nth-child(even) {
  background: var(--zebra);
}

thead th button {
  font: inherit;
  font-weight: 600;
  color: var(--fg);
  background: transparent;
  border: none;
  padding: 0;
  text-align: left;
  cursor: pointer;
}

thead th button:hover {
  text-decoration: underline;
}

thead th button:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

.pagination {
  display: flex;
  align-items: center;
  gap: 1rem;
}

.pagination button {
  font: inherit;
  font-weight: 600;
  color: #fff;
  background: var(--accent);
  border: 2px solid var(--accent);
  border-radius: 4px;
  padding: 0.45rem 0.9rem;
  cursor: pointer;
}

.pagination button:hover:not(:disabled) {
  background: var(--accent-hover);
  border-color: var(--accent-hover);
}

.pagination button:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

.pagination button:disabled {
  color: var(--disabled-fg);
  background: var(--disabled-bg);
  border-color: var(--disabled-bg);
  cursor: not-allowed;
}

#page-info {
  font-weight: 600;
  color: var(--fg);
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

  var sortKey = null;          // 'name' | 'age' | 'city' | null
  var sortDir = 'ascending';   // 'ascending' | 'descending'
  var currentPage = 1;

  // Stable sort: keep original data order for equal values.
  function stableSort(list, key, dir) {
    var indexed = list.map(function (item, i) {
      return { item: item, index: i };
    });
    indexed.sort(function (a, b) {
      var cmp;
      if (key === 'age') {
        cmp = a.item.age - b.item.age;
      } else {
        cmp = a.item[key].localeCompare(b.item[key]);
      }
      return dir === 'descending' ? -cmp : cmp;
    });
    return indexed.map(function (entry) { return entry.item; });
  }

  function getFiltered() {
    var q = filterInput.value.trim().toLowerCase();
    if (!q) {
      return data.slice();
    }
    return data.filter(function (person) {
      return person.name.toLowerCase().indexOf(q) !== -1 ||
             person.city.toLowerCase().indexOf(q) !== -1;
    });
  }

  function getVisible() {
    var filtered = getFiltered();
    return sortKey ? stableSort(filtered, sortKey, sortDir) : filtered;
  }

  function totalPagesFor(count) {
    return count === 0 ? 1 : Math.ceil(count / ROWS_PER_PAGE);
  }

  function render() {
    var visible = getVisible();
    var total = totalPagesFor(visible.length);

    if (currentPage > total) currentPage = total;
    if (currentPage < 1) currentPage = 1;

    var start = (currentPage - 1) * ROWS_PER_PAGE;
    var pageItems = visible.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = '';

    if (pageItems.length === 0) {
      var emptyRow = document.createElement('tr');
      var emptyCell = document.createElement('td');
      emptyCell.setAttribute('colspan', String(headerButtons.length));
      emptyCell.textContent = 'No results';
      emptyRow.appendChild(emptyCell);
      tbody.appendChild(emptyRow);
    } else {
      for (var i = 0; i < pageItems.length; i++) {
        var person = pageItems[i];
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

    pageInfo.textContent = 'Page ' + currentPage + ' of ' + total;
    prevButton.disabled = currentPage <= 1;
    nextButton.disabled = currentPage >= total;

    headerButtons.forEach(function (btn) {
      var th = btn.parentNode;
      var key = btn.getAttribute('data-sort');
      if (!sortKey) {
        th.removeAttribute('aria-sort');
      } else if (key === sortKey) {
        th.setAttribute('aria-sort', sortDir);
      } else {
        th.setAttribute('aria-sort', 'none');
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

  filterInput.addEventListener('input', function () {
    currentPage = 1;
    render();
  });

  prevButton.addEventListener('click', function () {
    if (currentPage > 1) {
      currentPage--;
      render();
    }
  });

  nextButton.addEventListener('click', function () {
    var total = totalPagesFor(getVisible().length);
    if (currentPage < total) {
      currentPage++;
      render();
    }
  });

  render();
})();
```