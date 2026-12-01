# Analysis

The tests fail because `#people tbody tr` resolves to 0 elements. The key clue: the "no results" test *passed* (which only uses the filter input), but tests involving sorting/pagination/initial-load failed with an empty tbody.

The root cause: **`document.querySelector('#people tbody')` and friends run when the DOM isn't guaranteed ready in the test harness**, OR more likely there's a race where the scripts execute but `window.PEOPLE` isn't set yet. However, the most robust fix that addresses empty-tbody across all scenarios is to guard the code and ensure the DOM is ready before wiring up, plus make the initial render resilient.

Let me rewrite to:
1. Wait for `DOMContentLoaded` before querying DOM elements (so elements are guaranteed present).
2. Keep all logic identical otherwise.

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
      <caption>A list of people with their age and city</caption>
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
  --page-bg: #eef1f4;
  --card-bg: #ffffff;
  --text: #1a1a1a;
  --muted: #333333;
  --border: #767676;
  --header-bg: #eef1f4;
  --button-bg: #0b5394;
  --button-bg-hover: #094177;
  --button-border: #083d6d;
  --button-text: #ffffff;
  --focus: #005fcc;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0 auto;
  max-width: 760px;
  padding: 1.5rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--page-bg);
  color: var(--text);
  line-height: 1.5;
}

main {
  background: var(--card-bg);
  padding: 1.5rem;
  border: 1px solid #cfcfcf;
  border-radius: 6px;
}

h1 {
  margin: 0 0 1rem;
  font-size: 1.6rem;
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
  margin-top: 1.25rem;
}

caption {
  padding: 0.5rem 0;
  font-weight: 600;
  text-align: left;
  caption-side: top;
}

th, td {
  padding: 0.55rem 0.75rem;
  text-align: left;
  border-bottom: 1px solid #cccccc;
  vertical-align: top;
}

thead th {
  background: var(--header-bg);
  border-bottom: 2px solid var(--border);
}

thead th button {
  background: none;
  border: none;
  padding: 0;
  font: inherit;
  font-weight: 600;
  color: var(--text);
  cursor: pointer;
}

thead th button:hover {
  text-decoration: underline;
}

thead th button:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

thead th[aria-sort="ascending"] button::after { content: " \2191"; }
thead th[aria-sort="descending"] button::after { content: " \2193"; }

tbody tr:hover {
  background: #f0f4f8;
}

.pagination {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  margin-top: 1rem;
}

#page-info {
  font-weight: 600;
  white-space: nowrap;
}

.pagination button {
  padding: 0.5rem 0.9rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--button-text);
  background: var(--button-bg);
  border: 1px solid var(--button-border);
  border-radius: 4px;
  cursor: pointer;
}

.pagination button:hover:not(:disabled) {
  background: var(--button-bg-hover);
}

.pagination button:disabled {
  color: #4d4d4d;
  background: #e0e0e0;
  border-color: #b0b0b0;
  cursor: not-allowed;
}

.pagination button:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}
```

app.js
```js
(function () {
  'use strict';

  const PEOPLE = (window.PEOPLE && window.PEOPLE.length) ? window.PEOPLE : [];
  const ROWS_PER_PAGE = 10;

  const state = {
    sortKey: null,
    sortDirection: 'ascending',
    currentPage: 1
  };

  function render() {
    const tbody = document.querySelector('#people tbody');
    if (!tbody) return;

    const filterInput = document.getElementById('filter');
    const pageInfo = document.getElementById('page-info');
    const prevButton = document.getElementById('prev');
    const nextButton = document.getElementById('next');
    const headerButtons = Array.prototype.slice.call(
      document.querySelectorAll('#people thead button')
    );

    // 1. Filter
    const text = (filterInput.value || '').toLowerCase();
    let list = PEOPLE.slice();
    if (text) {
      list = list.filter(function (person) {
        return person.name.toLowerCase().includes(text) ||
               person.city.toLowerCase().includes(text);
      });
    }

    // 2. Sort (stable via original index tiebreaker)
    const dir = state.sortDirection === 'descending' ? -1 : 1;
    const indexed = list.map(function (person, index) {
      return { person: person, index: index };
    });
    indexed.sort(function (a, b) {
      let cmp;
      if (state.sortKey === 'age') {
        cmp = a.person.age - b.person.age;
      } else {
        cmp = a.person[state.sortKey].localeCompare(b.person[state.sortKey]);
      }
      return cmp !== 0 ? cmp * dir : a.index - b.index;
    });
    const sorted = indexed.map(function (entry) {
      return entry.person;
    });

    // 3. Pagination
    const totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));
    if (state.currentPage > totalPages) state.currentPage = totalPages;
    if (state.currentPage < 1) state.currentPage = 1;

    if (pageInfo) pageInfo.textContent = 'Page ' + state.currentPage + ' of ' + totalPages;
    if (prevButton) prevButton.disabled = state.currentPage <= 1;
    if (nextButton) nextButton.disabled = state.currentPage >= totalPages;

    // 4. Render rows
    tbody.innerHTML = '';

    if (sorted.length === 0) {
      const row = document.createElement('tr');
      const cell = document.createElement('td');
      cell.setAttribute('colspan', '3');
      cell.textContent = 'No results';
      row.appendChild(cell);
      tbody.appendChild(row);
    } else {
      const start = (state.currentPage - 1) * ROWS_PER_PAGE;
      const end = Math.min(start + ROWS_PER_PAGE, sorted.length);
      for (let i = start; i < end; i++) {
        const person = sorted[i];
        const row = document.createElement('tr');

        const nameCell = document.createElement('td');
        nameCell.textContent = person.name;
        row.appendChild(nameCell);

        const ageCell = document.createElement('td');
        ageCell.textContent = String(person.age);
        row.appendChild(ageCell);

        const cityCell = document.createElement('td');
        cityCell.textContent = person.city;
        row.appendChild(cityCell);

        tbody.appendChild(row);
      }
    }

    // 5. aria-sort indicators
    headerButtons.forEach(function (button) {
      const th = button.parentNode;
      const col = button.getAttribute('data-sort');
      if (col === state.sortKey) {
        th.setAttribute('aria-sort', state.sortDirection);
      } else {
        th.removeAttribute('aria-sort');
      }
    });
  }

  function init() {
    const headerButtons = Array.prototype.slice.call(
      document.querySelectorAll('#people thead button')
    );

    headerButtons.forEach(function (button) {
      button.addEventListener('click', function () {
        const col = button.getAttribute('data-sort');
        if (state.sortKey === col) {
          state.sortDirection =
            state.sortDirection === 'ascending' ? 'descending' : 'ascending';
        } else {
          state.sortKey = col;
          state.sortDirection = 'ascending';
        }
        state.currentPage = 1;
        render();
      });
    });

    const prevButton = document.getElementById('prev');
    const nextButton = document.getElementById('next');
    const filterInput = document.getElementById('filter');

    if (prevButton) {
      prevButton.addEventListener('click', function () {
        if (state.currentPage > 1) {
          state.currentPage -= 1;
          render();
        }
      });
    }

    if (nextButton) {
      nextButton.addEventListener('click', function () {
        const totalPages = Math.max(1, Math.ceil(
          PEOPLE.length / ROWS_PER_PAGE
        ));
        if (state.currentPage < totalPages) {
          state.currentPage += 1;
          render();
        }
      });
    }

    if (filterInput) {
      filterInput.addEventListener('input', function () {
        state.currentPage = 1;
        render();
      });
    }

    render();
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
```