I'll analyze the requirements and build a complete, accessible data table. Let me write out all three files.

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
      <caption>A list of people, showing name, age, and city.</caption>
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
  --text: #1b1b1b;
  --border: #7a7a7a;
  --header-border: #1b1b1b;
  --zebra: #f2f2f2;
  --btn-bg: #1d4ed8;
  --btn-bg-hover: #1840b0;
  --btn-text: #ffffff;
  --btn-disabled-bg: #5f6368;
  --focus: #0a53c0;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 1.5rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--text);
  font-size: 1rem;
  line-height: 1.5;
}

main {
  max-width: 640px;
  margin: 0 auto;
}

h1 {
  margin: 0 0 1rem;
  font-size: 1.6rem;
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

.controls input {
  padding: 0.45rem 0.6rem;
  font-size: 1rem;
  font-family: inherit;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 4px;
  min-width: 220px;
}

.controls input::placeholder {
  color: #555555;
}

table {
  border-collapse: collapse;
  width: 100%;
  margin-bottom: 1rem;
}

caption {
  padding: 0.5rem 0.25rem;
  font-weight: 600;
  text-align: left;
  caption-side: top;
  color: var(--text);
}

th,
td {
  padding: 0.5rem 0.75rem;
  text-align: left;
  vertical-align: top;
  border-bottom: 1px solid var(--border);
}

thead th {
  border-bottom: 2px solid var(--header-border);
  vertical-align: bottom;
}

tbody tr:nth-child(even) {
  background: var(--zebra);
}

th button,
.pagination button {
  font: inherit;
  cursor: pointer;
  padding: 0.25rem 0.55rem;
  border: 1px solid transparent;
  border-radius: 4px;
  background: var(--btn-bg);
  color: var(--btn-text);
}

th button:hover,
.pagination button:not(:disabled):hover {
  background: var(--btn-bg-hover);
}

th button:focus-visible,
.pagination button:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

th[aria-sort] button {
  font-weight: 700;
}

.pagination {
  display: flex;
  align-items: center;
  gap: 0.75rem;
}

#page-info {
  font-weight: 600;
  color: var(--text);
}

button:disabled {
  cursor: default;
  background: var(--btn-disabled-bg);
  color: var(--btn-text);
  opacity: 1;
}
```

app.js
```javascript
(function () {
  "use strict";

  var ROWS_PER_PAGE = 10;
  var people = window.PEOPLE || [];

  var state = {
    filter: "",
    sortKey: null, // "name" | "age" | "city" | null
    sortDir: "ascending", // "ascending" | "descending"
    page: 1
  };

  var table = document.getElementById("people");
  var tbody = table.querySelector("tbody");
  var filterInput = document.getElementById("filter");
  var pageInfo = document.getElementById("page-info");
  var prevBtn = document.getElementById("prev");
  var nextBtn = document.getElementById("next");
  var headerButtons = Array.prototype.slice.call(
    table.querySelectorAll("thead th button")
  );

  var columns = {
    name: {
      value: function (row) { return row.name; },
      compare: function (a, b) { return String(a).localeCompare(String(b)); }
    },
    age: {
      value: function (row) { return row.age; },
      compare: function (a, b) { return a - b; }
    },
    city: {
      value: function (row) { return row.city; },
      compare: function (a, b) { return String(a).localeCompare(String(b)); }
    }
  };

  function matchesFilter(row) {
    if (!state.filter) return true;
    var q = state.filter.toLowerCase();
    var name = (row.name || "").toLowerCase();
    var city = (row.city || "").toLowerCase();
    return name.indexOf(q) !== -1 || city.indexOf(q) !== -1;
  }

  function getFilteredSorted() {
    var filtered = people.filter(matchesFilter);

    if (!state.sortKey) return filtered;

    var col = columns[state.sortKey];
    var dir = state.sortDir === "descending" ? -1 : 1;

    // Stable sort: tie-break by original (filtered) order.
    var indexed = filtered.map(function (row, i) {
      return { row: row, index: i };
    });
    indexed.sort(function (a, b) {
      var c = col.compare(col.value(a.row), col.value(b.row));
      return c !== 0 ? c * dir : a.index - b.index;
    });
    return indexed.map(function (item) { return item.row; });
  }

  function applySortAria() {
    headerButtons.forEach(function (btn) {
      var key = btn.getAttribute("data-sort");
      btn.parentElement.setAttribute(
        "aria-sort",
        key === state.sortKey ? state.sortDir : "none"
      );
    });
  }

  function render() {
    var data = getFilteredSorted();
    var totalPages = Math.max(1, Math.ceil(data.length / ROWS_PER_PAGE));

    if (state.page > totalPages) state.page = totalPages;
    if (state.page < 1) state.page = 1;

    var start = (state.page - 1) * ROWS_PER_PAGE;
    var pageItems = data.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = "";

    if (pageItems.length === 0) {
      var tr = document.createElement("tr");
      var td = document.createElement("td");
      td.setAttribute("colspan", "3");
      td.textContent = "No results";
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      pageItems.forEach(function (row) {
        var tr = document.createElement("tr");

        var tdName = document.createElement("td");
        tdName.textContent = row.name;
        tr.appendChild(tdName);

        var tdAge = document.createElement("td");
        tdAge.textContent = String(row.age);
        tr.appendChild(tdAge);

        var tdCity = document.createElement("td");
        tdCity.textContent = row.city;
        tr.appendChild(tdCity);

        tbody.appendChild(tr);
      });
    }

    pageInfo.textContent = "Page " + state.page + " of " + totalPages;

    prevBtn.disabled = state.page <= 1;
    nextBtn.disabled = state.page >= totalPages;

    applySortAria();
  }

  headerButtons.forEach(function (btn) {
    btn.addEventListener("click", function () {
      var key = btn.getAttribute("data-sort");
      if (state.sortKey === key) {
        state.sortDir = state.sortDir === "ascending" ? "descending" : "ascending";
      } else {
        state.sortKey = key;
        state.sortDir = "ascending";
      }
      state.page = 1;
      render();
    });
  });

  filterInput.addEventListener("input", function () {
    state.filter = filterInput.value;
    state.page = 1;
    render();
  });

  prevBtn.addEventListener("click", function () {
    if (state.page > 1) {
      state.page -= 1;
      render();
    }
  });

  nextBtn.addEventListener("click", function () {
    var totalPages = Math.max(1, Math.ceil(getFilteredSorted().length / ROWS_PER_PAGE));
    if (state.page < totalPages) {
      state.page += 1;
      render();
    }
  });

  render();
})();
```

Key implementation notes:

- **Structure**: `<main>` contains the `<h1>`, a labeled search input (`<label for="filter">`), and a `<table id="people">` with a `<caption>`, a `<thead>` of exactly three `<th scope="col">` each holding a `<button>` (Name, Age, City), and a `<tbody>`. `data.js` loads before `app.js`.
- **Pagination**: 10 rows/page, `#prev`/`#next` disabled at the ends, `#page-info` shows `Page X of Y`, starting on page 1 in original order.
- **Sorting**: ascending on first click, toggles on repeat, resets to ascending when switching columns, keeps the filter, returns to page 1, uses `localeCompare` for Name/City and numeric for Age, and is **stable** (tie-break by original filtered order). Sorted column gets `aria-sort="ascending|descending"`; others get `"none"`.
- **Filtering**: case-insensitive match on name **or** city, resets to page 1; empty results show one "No results" row and `Page 1 of 1`.
- **Accessibility**: high-contrast palette (body text ≈17:1, active buttons ≈6.7:1, disabled ≈6:1, placeholder ≈7.5:1), `:focus-visible` outlines, proper label association, `aria-sort`, and `aria-live` on the page info.