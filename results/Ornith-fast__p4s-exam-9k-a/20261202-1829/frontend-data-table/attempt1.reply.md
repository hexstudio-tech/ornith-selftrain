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
      <input id="filter" type="search" placeholder="Filter by name or city" autocomplete="off">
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
      <span id="page-info"></span>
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
  --border: #595959;
  --header-bg: #f0f0f0;
  --accent: #005a9c;
  --accent-hover: #004272;
  --disabled-bg: #e0e0e0;
  --focus: #ffb703;
}

* {
  box-sizing: border-box;
}

body {
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--fg);
  line-height: 1.5;
  margin: 0;
  padding: 1.5rem;
}

main {
  max-width: 720px;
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

label {
  font-weight: 600;
}

#filter {
  padding: 0.5rem 0.6rem;
  font-size: 1rem;
  color: var(--fg);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 4px;
  min-width: 220px;
}

table {
  width: 100%;
  border-collapse: collapse;
  margin-bottom: 1rem;
}

caption {
  font-weight: 600;
  text-align: left;
  caption-side: top;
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

th button {
  font: inherit;
  color: var(--fg);
  background: transparent;
  border: none;
  padding: 0;
  cursor: pointer;
  text-align: left;
}

th button:hover {
  text-decoration: underline;
  color: var(--accent-hover);
}

.pagination {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  flex-wrap: wrap;
}

.pagination button {
  font: inherit;
  padding: 0.5rem 0.9rem;
  color: #fff;
  background: var(--accent);
  border: 1px solid var(--accent-hover);
  border-radius: 4px;
  cursor: pointer;
}

.pagination button:hover:not(:disabled) {
  background: var(--accent-hover);
}

.pagination button:disabled {
  background: var(--disabled-bg);
  color: var(--fg);
  border-color: var(--disabled-bg);
  cursor: default;
}

#page-info {
  font-weight: 600;
}

:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}
```

app.js
```js
(function () {
  'use strict';

  var data = (window.PEOPLE || []).map(function (item, index) {
    return { item: item, order: index };
  });

  var ROWS_PER_PAGE = 10;

  var state = {
    filter: '',
    sortKey: null,
    sortDir: 'ascending',
    page: 1
  };

  var table = document.getElementById('people');
  var tbody = table.querySelector('tbody');
  var filterInput = document.getElementById('filter');
  var pageInfo = document.getElementById('page-info');
  var prevBtn = document.getElementById('prev');
  var nextBtn = document.getElementById('next');
  var headerButtons = Array.prototype.slice.call(table.querySelectorAll('thead th button'));

  function getFiltered() {
    var q = (state.filter || '').trim().toLowerCase();
    if (!q) {
      return data.slice();
    }
    return data.filter(function (entry) {
      var name = entry.item.name.toLowerCase();
      var city = entry.item.city.toLowerCase();
      return name.indexOf(q) !== -1 || city.indexOf(q) !== -1;
    });
  }

  function getSorted(list) {
    if (!state.sortKey) {
      return list;
    }
    var key = state.sortKey;
    var dir = state.sortDir === 'ascending' ? 1 : -1;
    var arr = list.slice();
    arr.sort(function (a, b) {
      var cmp;
      if (key === 'age') {
        cmp = a.item.age - b.item.age;
      } else {
        cmp = a.item[key].localeCompare(b.item[key]);
      }
      if (cmp !== 0) {
        return cmp * dir;
      }
      // Stable: equal values keep original data order regardless of direction.
      return a.order - b.order;
    });
    return arr;
  }

  function updateAriaSort() {
    headerButtons.forEach(function (btn) {
      var key = btn.getAttribute('data-sort');
      btn.parentElement.setAttribute('aria-sort', key === state.sortKey ? state.sortDir : 'none');
    });
  }

  function render() {
    var sorted = getSorted(getFiltered());
    var totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));

    if (state.page > totalPages) {
      state.page = totalPages;
    }
    if (state.page < 1) {
      state.page = 1;
    }

    var start = (state.page - 1) * ROWS_PER_PAGE;
    var pageItems = sorted.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = '';
    if (pageItems.length === 0) {
      var tr = document.createElement('tr');
      var td = document.createElement('td');
      td.colSpan = 3;
      td.textContent = 'No results';
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      pageItems.forEach(function (entry) {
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

    updateAriaSort();
  }

  headerButtons.forEach(function (btn) {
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
      state.page -= 1;
      render();
    }
  });

  nextBtn.addEventListener('click', function () {
    var totalPages = Math.max(1, Math.ceil(getSorted(getFiltered()).length / ROWS_PER_PAGE));
    if (state.page < totalPages) {
      state.page += 1;
      render();
    }
  });

  render();
})();
```