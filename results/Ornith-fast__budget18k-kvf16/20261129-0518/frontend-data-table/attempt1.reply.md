## Analysis

I'll build the table with:
- **HTML**: proper landmark structure, labeled search input, captioned table with 3 sortable header buttons, and pagination controls.
- **CSS**: high-contrast palette (near-black text ~16:1 on white), visible 3px focus rings, and accessible disabled button states.
- **JS**: immutable original data with stable sort via an original-index tiebreaker, filter → sort → paginate pipeline, and correct `aria-sort` management.

Key design decisions:
- **Stable sort**: I attach each filtered row's original array index and use it as the final tiebreaker, guaranteeing original order is preserved for equal values regardless of engine sort stability.
- **`aria-sort`**: sorted column gets `ascending`/`descending`, others get `none` (semantically valid per ARIA).
- **Contrast**: white text on `#0b5394` buttons ≈ 7.9:1; focus rings use light color on blue buttons and dark color on light header buttons so they read in both contexts.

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
      <caption>People: name, age, and city</caption>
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
  --bg: #ffffff;
  --fg: #1a1a1a;
  --muted: #444444;
  --border: #767676;
  --accent: #0b5394;
  --accent-dark: #094073;
  --accent-fg: #ffffff;
  --header-bg: #f0f0f0;
  --disabled-bg: #555555;
}

* {
  box-sizing: border-box;
}

body {
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  margin: 0;
  padding: 1.5rem;
  background: var(--bg);
  color: var(--fg);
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
  color: var(--fg);
}

#filter {
  padding: 0.5rem 0.65rem;
  font-size: 1rem;
  color: var(--fg);
  background: var(--bg);
  border: 2px solid var(--border);
  border-radius: 4px;
  min-width: 240px;
}

#filter:focus {
  outline: 3px solid var(--accent);
  outline-offset: 1px;
}

#filter::placeholder {
  color: #555555;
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
  color: var(--fg);
}

th,
td {
  padding: 0.6rem 0.75rem;
  text-align: left;
  border-bottom: 1px solid var(--border);
  color: var(--fg);
  background: var(--bg);
}

thead th {
  background: var(--header-bg);
  border-bottom: 2px solid var(--border);
}

thead th button {
  display: block;
  width: 100%;
  text-align: left;
  font: inherit;
  font-weight: 600;
  color: inherit;
  background: none;
  border: none;
  padding: 0.25rem 0.1rem;
  cursor: pointer;
  border-radius: 3px;
}

thead th button:hover {
  background: #e2e2e2;
}

thead th button:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

tbody tr:hover {
  background: #eceff3;
}

.no-results td {
  text-align: center;
  font-style: italic;
  color: var(--muted);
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
  color: var(--accent-fg);
  background: var(--accent);
  border: 1px solid var(--accent);
  border-radius: 4px;
  cursor: pointer;
}

.pagination button:hover:not(:disabled) {
  background: var(--accent-dark);
}

.pagination button:focus {
  outline: 3px solid #ffffff;
  outline-offset: 2px;
}

.pagination button:disabled {
  color: var(--accent-fg);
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
  "use strict";

  var ROWS_PER_PAGE = 10;

  var state = {
    filter: "",
    sortColumn: null,            // 'name' | 'age' | 'city' | null
    sortDirection: "ascending",  // 'ascending' | 'descending'
    currentPage: 1
  };

  var table = document.getElementById("people");
  var tbody = table.querySelector("tbody");
  var filterInput = document.getElementById("filter");
  var pageInfo = document.getElementById("page-info");
  var prevButton = document.getElementById("prev");
  var nextButton = document.getElementById("next");
  var headerButtons = Array.from(table.querySelectorAll("thead th button"));

  // Returns [{ person, index }] where index is the original PEOPLE order.
  function getFiltered() {
    var q = state.filter.toLowerCase();
    if (q === "") {
      return PEOPLE.map(function (person, index) {
        return { person: person, index: index };
      });
    }
    return PEOPLE.filter(function (person) {
      return person.name.toLowerCase().includes(q) ||
             person.city.toLowerCase().includes(q);
    }).map(function (person, index) {
      return { person: person, index: index };
    });
  }

  function compareValues(a, b, column) {
    if (column === "age") {
      return a - b;
    }
    return a.localeCompare(b);
  }

  // Stable sort: ties are broken by original data order (ascending index).
  function getSorted(filtered) {
    if (!state.sortColumn) {
      return filtered.slice();
    }
    var column = state.sortColumn;
    var direction = state.sortDirection === "ascending" ? 1 : -1;
    return filtered.slice().sort(function (x, y) {
      var cmp = compareValues(x.person[column], y.person[column], column);
      if (cmp !== 0) {
        return cmp * direction;
      }
      return x.index - y.index;
    });
  }

  function getTotalPages(count) {
    if (count === 0) {
      return 1;
    }
    return Math.ceil(count / ROWS_PER_PAGE);
  }

  function render() {
    var filtered = getSorted(getFiltered());
    var totalPages = getTotalPages(filtered.length);

    if (state.currentPage < 1) state.currentPage = 1;
    if (state.currentPage > totalPages) state.currentPage = totalPages;

    headerButtons.forEach(function (btn) {
      var col = btn.dataset.column;
      btn.setAttribute("aria-sort", col === state.sortColumn
        ? state.sortDirection
        : "none");
    });

    tbody.innerHTML = "";

    if (filtered.length === 0) {
      var tr = document.createElement("tr");
      var td = document.createElement("td");
      td.colSpan = 3;
      td.className = "no-results";
      td.textContent = "No results";
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      var start = (state.currentPage - 1) * ROWS_PER_PAGE;
      var pageItems = filtered.slice(start, start + ROWS_PER_PAGE);
      pageItems.forEach(function (item) {
        var row = document.createElement("tr");

        var nameCell = document.createElement("td");
        nameCell.textContent = item.person.name;
        row.appendChild(nameCell);

        var ageCell = document.createElement("td");
        ageCell.textContent = String(item.person.age);
        row.appendChild(ageCell);

        var cityCell = document.createElement("td");
        cityCell.textContent = item.person.city;
        row.appendChild(cityCell);

        tbody.appendChild(row);
      });
    }

    pageInfo.textContent = "Page " + state.currentPage + " of " + totalPages;
    prevButton.disabled = state.currentPage <= 1;
    nextButton.disabled = state.currentPage >= totalPages;
  }

  function onHeaderClick(event) {
    var column = event.currentTarget.dataset.column;
    if (state.sortColumn === column) {
      state.sortDirection = state.sortDirection === "ascending"
        ? "descending" : "ascending";
    } else {
      state.sortColumn = column;
      state.sortDirection = "ascending";
    }
    state.currentPage = 1;
    render();
  }

  function onPrevClick() {
    if (state.currentPage > 1) {
      state.currentPage -= 1;
      render();
    }
  }

  function onNextClick() {
    var totalPages = getTotalPages(getSorted(getFiltered()).length);
    if (state.currentPage < totalPages) {
      state.currentPage += 1;
      render();
    }
  }

  function onFilterInput() {
    state.filter = filterInput.value;
    state.currentPage = 1;
    render();
  }

  headerButtons.forEach(function (btn) {
    btn.addEventListener("click", onHeaderClick);
  });
  prevButton.addEventListener("click", onPrevClick);
  nextButton.addEventListener("click", onNextClick);
  filterInput.addEventListener("input", onFilterInput);

  render();
})();
```