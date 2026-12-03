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

    <label for="filter">Filter</label>
    <input id="filter" type="search" placeholder="Filter by name or city">

    <table id="people">
      <caption>People record</caption>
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
  --border: #666666;
  --header-bg: #f0f0f0;
  --btn-bg: #004680;
  --btn-bg-hover: #003a66;
  --btn-text: #ffffff;
  --disabled-bg: #555555;
  --focus: #005a9c;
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
  max-width: 720px;
  margin: 0 auto;
}

h1 {
  margin: 0 0 1rem;
}

label {
  display: block;
  font-weight: 600;
  margin-bottom: 0.25rem;
}

#filter {
  width: 100%;
  max-width: 320px;
  padding: 0.5rem 0.6rem;
  font-size: 1rem;
  color: var(--text);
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
  margin-top: 1rem;
}

caption {
  font-weight: 600;
  padding: 0.5rem;
  text-align: left;
  caption-side: top;
}

th,
td {
  padding: 0.5rem 0.75rem;
  text-align: left;
  border-bottom: 1px solid var(--border);
}

thead th {
  background: var(--header-bg);
  vertical-align: bottom;
}

button {
  font: inherit;
  cursor: pointer;
  color: var(--btn-text);
  background: var(--btn-bg);
  border: none;
  border-radius: 4px;
  padding: 0.35rem 0.6rem;
}

button:hover {
  background: var(--btn-bg-hover);
}

button:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

button:disabled {
  background: var(--disabled-bg);
  color: #ffffff;
  cursor: not-allowed;
}

.pagination {
  display: flex;
  align-items: center;
  gap: 1rem;
  margin-top: 1rem;
}

#page-info {
  font-weight: 600;
}
```

app.js
```js
(() => {
  'use strict';

  const data = window.PEOPLE || [];
  const ROWS_PER_PAGE = 10;

  const tbody = document.querySelector('#people tbody');
  const filterInput = document.querySelector('#filter');
  const pageInfo = document.querySelector('#page-info');
  const prevBtn = document.querySelector('#prev');
  const nextBtn = document.querySelector('#next');
  const headerButtons = Array.from(document.querySelectorAll('#people thead button'));

  let currentPage = 1;
  let sortKey = null;
  let sortDir = 'ascending';

  // Preserve original order for stable sorting.
  const indexed = data.map((item, index) => ({ item, index }));

  function getFiltered() {
    const query = filterInput.value.trim().toLowerCase();
    if (!query) return indexed.slice();
    return indexed.filter(({ item }) =>
      item.name.toLowerCase().includes(query) ||
      item.city.toLowerCase().includes(query)
    );
  }

  function getSorted(list) {
    if (!sortKey) return list.slice();
    const direction = sortDir === 'ascending' ? 1 : -1;
    return list
      .slice()
      .sort((a, b) => {
        let cmp;
        if (sortKey === 'age') {
          cmp = a.item.age - b.item.age;
        } else {
          cmp = a.item[sortKey].localeCompare(b.item[sortKey]);
        }
        // Stable: keep original order for equal values.
        return cmp !== 0 ? cmp * direction : a.index - b.index;
      });
  }

  function applyAriaSort() {
    headerButtons.forEach((button) => {
      const th = button.parentElement;
      if (button.getAttribute('data-sort') === sortKey) {
        th.setAttribute('aria-sort', sortDir);
      } else {
        th.removeAttribute('aria-sort');
      }
    });
  }

  function render() {
    const sorted = getSorted(getFiltered());
    const totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));
    if (currentPage > totalPages) currentPage = totalPages;

    tbody.innerHTML = '';

    if (sorted.length === 0) {
      const row = document.createElement('tr');
      const cell = document.createElement('td');
      cell.colSpan = 3;
      cell.textContent = 'No results';
      row.appendChild(cell);
      tbody.appendChild(row);
    } else {
      const start = (currentPage - 1) * ROWS_PER_PAGE;
      const pageItems = sorted.slice(start, start + ROWS_PER_PAGE);
      for (const { item } of pageItems) {
        const row = document.createElement('tr');

        const nameCell = document.createElement('td');
        nameCell.textContent = item.name;
        row.appendChild(nameCell);

        const ageCell = document.createElement('td');
        ageCell.textContent = String(item.age);
        row.appendChild(ageCell);

        const cityCell = document.createElement('td');
        cityCell.textContent = item.city;
        row.appendChild(cityCell);

        tbody.appendChild(row);
      }
    }

    pageInfo.textContent = `Page ${currentPage} of ${totalPages}`;
    prevBtn.disabled = currentPage <= 1;
    nextBtn.disabled = currentPage >= totalPages;

    applyAriaSort();
  }

  function goToPage(page) {
    const sorted = getSorted(getFiltered());
    const totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));
    currentPage = Math.min(Math.max(1, page), totalPages);
    render();
  }

  prevBtn.addEventListener('click', () => goToPage(currentPage - 1));
  nextBtn.addEventListener('click', () => goToPage(currentPage + 1));

  filterInput.addEventListener('input', () => {
    currentPage = 1;
    render();
  });

  headerButtons.forEach((button) => {
    button.addEventListener('click', () => {
      const key = button.getAttribute('data-sort');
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

  render();
})();
```