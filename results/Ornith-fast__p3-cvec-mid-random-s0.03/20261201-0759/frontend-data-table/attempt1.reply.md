# Plan

I'll build a plain HTML/CSS/JS sortable, filterable, paginated table. Key design decisions:

- **HTML**: full `<main>` structure with `<h1>`, labelled search input, a `<table>` with `<caption>`, `<thead>` of 3 `<th scope="col">` each holding a sort `<button>`, and a `<tbody>` populated by JS. Pagination controls sit in a flex row below.
- **JS**: central `render()` computes filtered → sorted (stable, with original index as tiebreaker) → paginated output. State tracks `sortKey`, `sortDirection`, `currentPage`. Sorting/filtering reset to page 1. `aria-sort` is set on the active `<th>` only.
- **CSS**: high-contrast palette (dark text on light backgrounds, dark-blue buttons), visible focus outlines, accessible disabled-button styling, and a sort-direction arrow.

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
const PEOPLE = window.PEOPLE || [];
const ROWS_PER_PAGE = 10;

const tbody = document.querySelector('#people tbody');
const filterInput = document.getElementById('filter');
const pageInfo = document.getElementById('page-info');
const prevButton = document.getElementById('prev');
const nextButton = document.getElementById('next');
const headerButtons = Array.prototype.slice.call(
  document.querySelectorAll('#people thead button')
);

const state = {
  sortKey: null,
  sortDirection: 'ascending',
  currentPage: 1
};

function getFiltered() {
  const text = filterInput.value.toLowerCase();
  if (!text) return PEOPLE.slice();
  return PEOPLE.filter(function (person) {
    return person.name.toLowerCase().includes(text) ||
           person.city.toLowerCase().includes(text);
  });
}

function getSorted(list) {
  const { sortKey, sortDirection } = state;
  const dir = sortDirection === 'descending' ? -1 : 1;

  // Keep the original order for equal values (stable sort) by using the
  // original index as a tiebreaker that never reverses with the direction.
  const indexed = list.map(function (person, index) {
    return { person: person, index: index };
  });

  indexed.sort(function (a, b) {
    let cmp;
    if (sortKey === 'age') {
      cmp = a.person.age - b.person.age;
    } else {
      cmp = a.person[sortKey].localeCompare(b.person[sortKey]);
    }
    return cmp !== 0 ? cmp * dir : a.index - b.index;
  });

  return indexed.map(function (entry) {
    return entry.person;
  });
}

function updateSortIndicators() {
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

function render() {
  const sorted = getSorted(getFiltered());
  const totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));

  if (state.currentPage > totalPages) state.currentPage = totalPages;
  if (state.currentPage < 1) state.currentPage = 1;

  pageInfo.textContent = 'Page ' + state.currentPage + ' of ' + totalPages;
  prevButton.disabled = state.currentPage <= 1;
  nextButton.disabled = state.currentPage >= totalPages;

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

  updateSortIndicators();
}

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

prevButton.addEventListener('click', function () {
  if (state.currentPage > 1) {
    state.currentPage -= 1;
    render();
  }
});

nextButton.addEventListener('click', function () {
  const sorted = getSorted(getFiltered());
  const totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));
  if (state.currentPage < totalPages) {
    state.currentPage += 1;
    render();
  }
});

filterInput.addEventListener('input', function () {
  state.currentPage = 1;
  render();
});

render();
```