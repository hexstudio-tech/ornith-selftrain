The tests fail because my CSS puts the sort-direction arrow (`↑`/`↓`) inside the `<button>` via `::after`. Generated content is included in a button's accessible-name computation, so after the first click the "Age" button's accessible name becomes `"Age ↑"`. The test's `getByRole('button', { name: 'Age', exact: true })` then can't find it and times out.

The fix: move the visual indicator out of the `<button>` into a separate `aria-hidden` span inside the `<th>`. This keeps the button's accessible name as exactly `"Age"`/`"Name"`/`"City"` while `aria-sort` on the `<th>` still communicates sort state.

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
      <input id="filter" type="search" placeholder="Filter by name or city">
    </div>

    <table id="people">
      <caption>A list of people with their age and city</caption>
      <thead>
        <tr>
          <th scope="col">
            <button type="button" data-sort="name">Name</button>
            <span class="sort-indicator" aria-hidden="true"></span>
          </th>
          <th scope="col">
            <button type="button" data-sort="age">Age</button>
            <span class="sort-indicator" aria-hidden="true"></span>
          </th>
          <th scope="col">
            <button type="button" data-sort="city">City</button>
            <span class="sort-indicator" aria-hidden="true"></span>
          </th>
        </tr>
      </thead>
      <tbody></tbody>
    </table>

    <div class="pagination">
      <button id="prev" type="button">Previous</button>
      <span id="page-info" aria-live="polite">Page 1 of 1</span>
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
  --muted: #4a4a4a;
  --border: #cbd5e1;
  --row-alt: #f7fafc;
  --row-hover: #edf2f7;
  --header-bg: #2d3748;
  --header-text: #ffffff;
  --accent: #2563eb;
  --accent-hover: #1d4ed8;
  --disabled-bg: #a0aec0;
  --disabled-text: #1a1a1a;
  --focus: #1d4ed8;
  --focus-ring: #1d4ed8;
  --focus-ring-header: #ffd166;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem 1rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--text);
  font-size: 1rem;
  line-height: 1.5;
}

main {
  max-width: 760px;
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
}

#filter {
  padding: 0.5rem 0.65rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 1px solid var(--border);
  border-radius: 6px;
  min-width: 240px;
}

#filter::placeholder {
  color: var(--muted);
}

#filter:focus-visible {
  outline: 3px solid var(--focus-ring);
  outline-offset: 1px;
}

table {
  width: 100%;
  border-collapse: collapse;
  margin-bottom: 1rem;
}

caption {
  padding: 0.5rem 0.25rem;
  font-weight: 600;
  text-align: left;
  caption-side: top;
}

thead th {
  background: var(--header-bg);
  color: var(--header-text);
  text-align: left;
  padding: 0.75rem 1rem;
  border: 1px solid var(--header-bg);
  vertical-align: top;
  white-space: nowrap;
}

thead th button {
  font: inherit;
  font-weight: 600;
  color: inherit;
  background: transparent;
  border: none;
  padding: 0;
  cursor: pointer;
}

thead th button:hover {
  text-decoration: underline;
}

thead th button:focus-visible {
  outline: 3px solid var(--focus-ring-header);
  outline-offset: 2px;
  border-radius: 2px;
}

.sort-indicator {
  margin-left: 0.25rem;
}

/* Arrow lives outside the button so the button's accessible name stays exactly
   "Name"/"Age"/"City"; the th's aria-sort communicates the sort state. */
thead th[aria-sort="ascending"] .sort-indicator::before {
  content: " \2191";
}

thead th[aria-sort="descending"] .sort-indicator::before {
  content: " \2193";
}

tbody td {
  padding: 0.6rem 1rem;
  border-bottom: 1px solid var(--border);
}

tbody tr:nth-child(even) {
  background: var(--row-alt);
}

tbody tr:hover {
  background: var(--row-hover);
}

tbody tr.no-results td {
  text-align: center;
  color: var(--muted);
  font-style: italic;
}

.pagination {
  display: flex;
  align-items: center;
  gap: 1rem;
}

.pagination button {
  padding: 0.5rem 1rem;
  font-size: 1rem;
  font-weight: 600;
  color: #fff;
  background: var(--accent);
  border: none;
  border-radius: 6px;
  cursor: pointer;
}

.pagination button:not(:disabled):hover {
  background: var(--accent-hover);
}

.pagination button:disabled {
  background: var(--disabled-bg);
  color: var(--disabled-text);
  cursor: not-allowed;
}

.pagination button:focus-visible {
  outline: 3px solid var(--focus-ring);
  outline-offset: 2px;
}

#page-info {
  font-weight: 600;
}
```

app.js
```javascript
(function () {
  "use strict";

  var PEOPLE = window.PEOPLE || [];
  var ROWS_PER_PAGE = 10;

  var table = document.getElementById("people");
  var tbody = table.querySelector("tbody");
  var filterInput = document.getElementById("filter");
  var pageInfo = document.getElementById("page-info");
  var prevButton = document.getElementById("prev");
  var nextButton = document.getElementById("next");

  var state = {
    page: 1,
    sortKey: null,
    sortDir: "ascending",
    filter: ""
  };

  function getVisibleData() {
    var needle = state.filter.toLowerCase();

    var indexed = PEOPLE.map(function (item, index) {
      return { name: item.name, age: item.age, city: item.city, _index: index };
    });

    var data = indexed;
    if (needle) {
      data = data.filter(function (item) {
        return item.name.toLowerCase().includes(needle) ||
               item.city.toLowerCase().includes(needle);
      });
    }

    if (state.sortKey) {
      var dir = state.sortDir === "descending" ? -1 : 1;
      data = data.sort(function (a, b) {
        var cmp;
        if (state.sortKey === "age") {
          cmp = a.age - b.age;
        } else {
          cmp = a[state.sortKey].localeCompare(b[state.sortKey]);
        }
        return cmp !== 0 ? cmp * dir : a._index - b._index;
      });
    }

    return data;
  }

  function updateAriaSort() {
    var ths = table.querySelectorAll("thead th");
    ths.forEach(function (th) {
      var key = th.querySelector("button").getAttribute("data-sort");
      th.setAttribute("aria-sort", key === state.sortKey ? state.sortDir : "none");
    });
  }

  function render() {
    var data = getVisibleData();
    var totalPages = Math.max(1, Math.ceil(data.length / ROWS_PER_PAGE));

    if (state.page > totalPages) state.page = totalPages;
    if (state.page < 1) state.page = 1;

    var start = (state.page - 1) * ROWS_PER_PAGE;
    var pageData = data.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = "";

    if (pageData.length === 0) {
      var tr = document.createElement("tr");
      var td = document.createElement("td");
      td.className = "no-results";
      td.colSpan = 3;
      td.textContent = "No results";
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      pageData.forEach(function (item) {
        var row = document.createElement("tr");
        ["name", "age", "city"].forEach(function (key) {
          var cell = document.createElement("td");
          cell.textContent = key === "age" ? String(item.age) : item[key];
          row.appendChild(cell);
        });
        tbody.appendChild(row);
      });
    }

    pageInfo.textContent = "Page " + state.page + " of " + totalPages;
    prevButton.disabled = state.page <= 1;
    nextButton.disabled = state.page >= totalPages;

    updateAriaSort();
  }

  function sortBy(key) {
    if (state.sortKey === key) {
      state.sortDir = state.sortDir === "ascending" ? "descending" : "ascending";
    } else {
      state.sortKey = key;
      state.sortDir = "ascending";
    }
    state.page = 1;
    render();
  }

  function goToPage(n) {
    var data = getVisibleData();
    var totalPages = Math.max(1, Math.ceil(data.length / ROWS_PER_PAGE));
    if (n >= 1 && n <= totalPages) {
      state.page = n;
      render();
    }
  }

  function init() {
    table.querySelectorAll("thead button").forEach(function (btn) {
      btn.addEventListener("click", function () {
        sortBy(btn.getAttribute("data-sort"));
      });
    });

    filterInput.addEventListener("input", function () {
      state.filter = filterInput.value;
      state.page = 1;
      render();
    });

    prevButton.addEventListener("click", function () { goToPage(state.page - 1); });
    nextButton.addEventListener("click", function () { goToPage(state.page + 1); });

    render();
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", init);
  } else {
    init();
  }
})();
```