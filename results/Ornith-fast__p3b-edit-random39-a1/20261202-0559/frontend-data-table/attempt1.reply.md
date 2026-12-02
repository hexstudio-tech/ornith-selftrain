I'll build the complete implementation across all three files.

index.html
```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>People data table</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <main>
    <h1>People</h1>

    <label for="filter">Filter</label>
    <input id="filter" type="search" placeholder="Filter by name or city">

    <table id="people">
      <caption>People with their age and city</caption>
      <thead>
        <tr>
          <th scope="col"><button type="button" data-column="name">Name</button></th>
          <th scope="col"><button type="button" data-column="age">Age</button></th>
          <th scope="col"><button type="button" data-column="city">City</button></th>
        </tr>
      </thead>
      <tbody></tbody>
    </table>

    <nav class="pagination" aria-label="Pagination">
      <button id="prev">Previous</button>
      <span id="page-info">Page 1 of 1</span>
      <button id="next">Next</button>
    </nav>
  </main>

  <script src="data.js"></script>
  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --text-color: #1a1a1a;
  --muted-color: #4a4a4a;
  --bg-color: #ffffff;
  --border-color: #666666;
  --accent-color: #12418c;
  --accent-hover: #0056d6;
  --accent-text: #ffffff;
  --focus-color: #0056d6;
  --disabled-bg: #e6e6e6;
}

* {
  box-sizing: border-box;
}

body {
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  color: var(--text-color);
  background: var(--bg-color);
  margin: 0;
  padding: 1.5rem;
  line-height: 1.5;
}

main {
  max-width: 640px;
  margin: 0 auto;
}

h1 {
  margin: 0 0 1rem;
  font-size: 1.625rem;
}

label {
  display: block;
  font-weight: 600;
  margin-bottom: 0.25rem;
}

#filter {
  display: block;
  width: 100%;
  max-width: 320px;
  margin-bottom: 1rem;
  padding: 0.5rem 0.75rem;
  font-size: 1rem;
  color: var(--text-color);
  background: #fff;
  border: 2px solid var(--border-color);
  border-radius: 4px;
}

#filter:focus {
  outline: 3px solid var(--focus-color);
  outline-offset: 2px;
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

thead th {
  text-align: left;
  padding: 0.625rem 0.5rem;
  border-bottom: 2px solid var(--border-color);
  vertical-align: bottom;
}

tbody td {
  padding: 0.5rem;
  border-bottom: 1px solid var(--border-color);
}

thead button {
  font: inherit;
  font-weight: 600;
  color: var(--accent-color);
  background: transparent;
  border: none;
  padding: 0;
  cursor: pointer;
  text-align: left;
  text-decoration: underline;
}

thead button:hover {
  color: var(--accent-hover);
}

thead button:focus {
  outline: 3px solid var(--focus-color);
  outline-offset: 2px;
}

.pagination {
  display: flex;
  align-items: center;
  gap: 0.75rem;
}

#prev,
#next {
  font: inherit;
  padding: 0.5rem 1rem;
  color: var(--accent-text);
  background: var(--accent-color);
  border: 2px solid var(--accent-color);
  border-radius: 4px;
  cursor: pointer;
}

#prev:hover,
#next:hover {
  background: var(--accent-hover);
  border-color: var(--accent-hover);
}

#prev:focus,
#next:focus {
  outline: 3px solid var(--focus-color);
  outline-offset: 2px;
}

#prev:disabled,
#next:disabled {
  color: var(--muted-color);
  background: var(--disabled-bg);
  border-color: var(--border-color);
  cursor: not-allowed;
}

#page-info {
  font-weight: 600;
}

td.no-results {
  text-align: center;
  color: var(--muted-color);
  padding: 1rem;
}
```

app.js
```javascript
(function () {
  'use strict';

  var people = window.PEOPLE || [];
  var ROWS_PER_PAGE = 10;

  var state = {
    sortColumn: null,          // 'name' | 'age' | 'city'
    sortDirection: 'ascending', // 'ascending' | 'descending'
    filterText: '',
    currentPage: 1
  };

  var table = document.getElementById('people');
  var tbody = table.querySelector('tbody');
  var filterInput = document.getElementById('filter');
  var pageInfo = document.getElementById('page-info');
  var prevButton = document.getElementById('prev');
  var nextButton = document.getElementById('next');

  var headerButtons = {
    name: table.querySelector('thead [data-column="name"]'),
    age: table.querySelector('thead [data-column="age"]'),
    city: table.querySelector('thead [data-column="city"]')
  };

  // Preserve original order for stable sorting.
  var indexedPeople = people.map(function (person, index) {
    return {
      name: person.name,
      age: person.age,
      city: person.city,
      _index: index
    };
  });

  function getFilteredPeople() {
    if (!state.filterText) {
      return indexedPeople.slice();
    }
    var text = state.filterText.toLowerCase();
    return indexedPeople.filter(function (person) {
      return person.name.toLowerCase().includes(text) ||
             person.city.toLowerCase().includes(text);
    });
  }

  function getSortedPeople(filtered) {
    if (!state.sortColumn) {
      return filtered.slice();
    }
    var column = state.sortColumn;
    var direction = state.sortDirection === 'descending' ? -1 : 1;
    return filtered.slice().sort(function (a, b) {
      var result;
      if (column === 'age') {
        result = a.age - b.age;
      } else {
        result = a[column].localeCompare(b[column]);
      }
      if (result !== 0) {
        return result * direction;
      }
      // Stable: keep original data order for ties.
      return a._index - b._index;
    });
  }

  function getDerivedData() {
    var filtered = getFilteredPeople();
    var sorted = getSortedPeople(filtered);
    var totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));
    return { filtered: filtered, sorted: sorted, totalPages: totalPages };
  }

  function render() {
    var data = getDerivedData();
    var totalPages = data.totalPages;

    if (state.currentPage > totalPages) {
      state.currentPage = totalPages;
    }

    var start = (state.currentPage - 1) * ROWS_PER_PAGE;
    var end = start + ROWS_PER_PAGE;
    var pageItems = data.sorted.slice(start, end);

    tbody.innerHTML = '';

    if (pageItems.length === 0) {
      var row = document.createElement('tr');
      var cell = document.createElement('td');
      cell.className = 'no-results';
      cell.textContent = 'No results';
      cell.colSpan = 3;
      row.appendChild(cell);
      tbody.appendChild(row);
    } else {
      pageItems.forEach(function (person) {
        var tr = document.createElement('tr');

        var tdName = document.createElement('td');
        tdName.textContent = person.name;
        tr.appendChild(tdName);

        var tdAge = document.createElement('td');
        tdAge.textContent = String(person.age);
        tr.appendChild(tdAge);

        var tdCity = document.createElement('td');
        tdCity.textContent = person.city;
        tr.appendChild(tdCity);

        tbody.appendChild(tr);
      });
    }

    pageInfo.textContent = 'Page ' + state.currentPage + ' of ' + totalPages;

    prevButton.disabled = state.currentPage <= 1;
    nextButton.disabled = state.currentPage >= totalPages;

    Object.keys(headerButtons).forEach(function (column) {
      var th = headerButtons[column].parentElement;
      if (column === state.sortColumn) {
        th.setAttribute('aria-sort', state.sortDirection);
      } else {
        th.setAttribute('aria-sort', 'none');
      }
    });
  }

  function toggleSort(column) {
    if (state.sortColumn === column) {
      state.sortDirection =
        state.sortDirection === 'ascending' ? 'descending' : 'ascending';
    } else {
      state.sortColumn = column;
      state.sortDirection = 'ascending';
    }
    state.currentPage = 1;
    render();
  }

  filterInput.addEventListener('input', function () {
    state.filterText = filterInput.value;
    state.currentPage = 1;
    render();
  });

  prevButton.addEventListener('click', function () {
    if (state.currentPage > 1) {
      state.currentPage -= 1;
      render();
    }
  });

  nextButton.addEventListener('click', function () {
    var data = getDerivedData();
    if (state.currentPage < data.totalPages) {
      state.currentPage += 1;
      render();
    }
  });

  headerButtons.name.addEventListener('click', function () { toggleSort('name'); });
  headerButtons.age.addEventListener('click', function () { toggleSort('age'); });
  headerButtons.city.addEventListener('click', function () { toggleSort('city'); });

  render();
})();
```