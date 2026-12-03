# Analysis

I'll build a data table with sorting, filtering, and pagination. Key considerations:
- **Stable sort**: I'll track each person's original index so equal values preserve data order.
- **aria-sort**: set on the active `<th>`, removed on others (satisfies "no aria-sort or aria-sort=none").
- **Contrast**: dark text (#1a1a1a) on white, dark buttons with white text (~17:1), and a visible focus ring.

# Files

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
    <input id="filter" type="search" placeholder="Filter by name or city">

    <table id="people">
      <caption>People</caption>
      <thead>
        <tr>
          <th scope="col"><button type="button" data-sort="name">Name</button></th>
          <th scope="col"><button type="button" data-sort="age">Age</button></th>
          <th scope="col"><button type="button" data-sort="city">City</button></th>
        </tr>
      </thead>
      <tbody>
      </tbody>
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
  --text: #1a1a1a;
  --border: #4a4a4a;
  --button-bg: #1a1a1a;
  --button-bg-hover: #333333;
  --button-text: #ffffff;
  --button-disabled-bg: #cccccc;
  --button-disabled-text: #333333;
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
  max-width: 640px;
  margin: 0 auto;
}

h1 {
  font-size: 1.5rem;
  margin: 0 0 1rem;
}

label {
  display: block;
  font-weight: bold;
  margin-bottom: 0.25rem;
}

input[type="search"] {
  width: 100%;
  padding: 0.5rem;
  font-size: 1rem;
  margin-bottom: 1rem;
  border: 2px solid var(--border);
  border-radius: 4px;
  color: var(--text);
  background: var(--bg);
}

input[type="search"]:focus,
button:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

table {
  width: 100%;
  border-collapse: collapse;
  margin-bottom: 1rem;
}

caption {
  font-weight: bold;
  text-align: left;
  margin-bottom: 0.5rem;
}

th, td {
  padding: 0.5rem 0.75rem;
  text-align: left;
  border-bottom: 1px solid var(--border);
}

thead th {
  border-bottom: 2px solid var(--border);
}

button {
  background: var(--button-bg);
  color: var(--button-text);
  border: none;
  padding: 0.375rem 0.75rem;
  font-size: 1rem;
  font-family: inherit;
  cursor: pointer;
  border-radius: 4px;
}

button:hover {
  background: var(--button-bg-hover);
}

button[aria-disabled="true"],
button:disabled {
  background: var(--button-disabled-bg);
  color: var(--button-disabled-text);
  cursor: not-allowed;
}

th[aria-sort] button {
  background: var(--button-bg-hover);
}

.pagination {
  display: flex;
  align-items: center;
  gap: 1rem;
}

#page-info {
  font-weight: bold;
}
```

app.js
```javascript
(function () {
  'use strict';

  const ROWS_PER_PAGE = 10;
  const PEOPLE = window.PEOPLE || [];

  // State
  let currentPage = 1;
  let sortColumn = null;
  let sortDirection = 'ascending';

  // DOM references
  const table = document.getElementById('people');
  const tbody = table.querySelector('tbody');
  const filterInput = document.getElementById('filter');
  const pageInfo = document.getElementById('page-info');
  const prevButton = document.getElementById('prev');
  const nextButton = document.getElementById('next');
  const headerButtons = Array.from(table.querySelectorAll('thead button'));

  function getFilteredData() {
    const text = filterInput.value.toLowerCase();
    if (!text) {
      return PEOPLE.map(function (person, index) {
        return { person: person, index: index };
      });
    }
    return PEOPLE.filter(function (person) {
      const name = person.name.toLowerCase();
      const city = person.city.toLowerCase();
      return name.includes(text) || city.includes(text);
    }).map(function (person, index) {
      return { person: person, index: index };
    });
  }

  function getSortedData(filtered) {
    if (!sortColumn) {
      return filtered;
    }
    const direction = sortDirection === 'ascending' ? 1 : -1;
    return filtered.slice().sort(function (a, b) {
      let comparison;
      if (sortColumn === 'age') {
        comparison = a.person.age - b.person.age;
      } else {
        comparison = a.person[sortColumn].localeCompare(b.person[sortColumn]);
      }
      if (comparison !== 0) {
        return comparison * direction;
      }
      // Stable sort: preserve original data order for equal values.
      return a.index - b.index;
    });
  }

  function updateAriaSort() {
    headerButtons.forEach(function (button) {
      const column = button.getAttribute('data-sort');
      const th = button.parentElement;
      if (column === sortColumn) {
        th.setAttribute('aria-sort', sortDirection);
      } else {
        th.removeAttribute('aria-sort');
      }
    });
  }

  function render() {
    const filtered = getFilteredData();
    const sorted = getSortedData(filtered);
    const totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));

    // Keep the current page within valid bounds.
    if (currentPage > totalPages) {
      currentPage = totalPages;
    }
    if (currentPage < 1) {
      currentPage = 1;
    }

    const start = (currentPage - 1) * ROWS_PER_PAGE;
    const pageData = sorted.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = '';

    if (pageData.length === 0) {
      const row = document.createElement('tr');
      const cell = document.createElement('td');
      cell.setAttribute('colspan', '3');
      cell.textContent = 'No results';
      row.appendChild(cell);
      tbody.appendChild(row);
    } else {
      pageData.forEach(function (entry) {
        const person = entry.person;
        const row = document.createElement('tr');

        const nameCell = document.createElement('td');
        nameCell.textContent = person.name;

        const ageCell = document.createElement('td');
        ageCell.textContent = String(person.age);

        const cityCell = document.createElement('td');
        cityCell.textContent = person.city;

        row.appendChild(nameCell);
        row.appendChild(ageCell);
        row.appendChild(cityCell);
        tbody.appendChild(row);
      });
    }

    pageInfo.textContent = 'Page ' + currentPage + ' of ' + totalPages;

    prevButton.disabled = currentPage <= 1;
    nextButton.disabled = currentPage >= totalPages;

    updateAriaSort();
  }

  function toggleSort(column) {
    if (sortColumn === column) {
      sortDirection = sortDirection === 'ascending' ? 'descending' : 'ascending';
    } else {
      sortColumn = column;
      sortDirection = 'ascending';
    }
    currentPage = 1;
    render();
  }

  function handleFilter() {
    currentPage = 1;
    render();
  }

  function goToPage(page) {
    currentPage = page;
    render();
  }

  headerButtons.forEach(function (button) {
    button.addEventListener('click', function () {
      toggleSort(button.getAttribute('data-sort'));
    });
  });

  filterInput.addEventListener('input', handleFilter);
  prevButton.addEventListener('click', function () {
    goToPage(currentPage - 1);
  });
  nextButton.addEventListener('click', function () {
    goToPage(currentPage + 1);
  });

  render();
})();
```