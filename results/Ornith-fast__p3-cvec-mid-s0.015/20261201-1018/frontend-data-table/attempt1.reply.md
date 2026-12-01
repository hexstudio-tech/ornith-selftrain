I'll build the complete data table. Let me write all three files.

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
      <input id="filter" type="search" placeholder="Filter by name or city…" autocomplete="off">
    </div>

    <table id="people">
      <caption>A list of people with their name, age, and city</caption>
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
  --text: #1a1a1a;
  --border: #333333;
  --header-bg: #e8e8e8;
  --accent: #0b4a8c;
  --accent-hover: #093f77;
  --disabled-bg: #4a525b;
  --focus: #0b4a8c;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 1.5rem;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
}

main {
  max-width: 760px;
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
  padding: 0.5rem 0.65rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 4px;
  min-width: 240px;
}

table {
  width: 100%;
  border-collapse: collapse;
  margin-bottom: 1rem;
}

caption {
  padding: 0.5rem 0;
  font-weight: 600;
  text-align: left;
  caption-side: top;
}

th,
td {
  padding: 0.6rem 0.75rem;
  text-align: left;
  border-bottom: 1px solid var(--border);
  vertical-align: top;
  color: var(--text);
}

thead th {
  background: var(--header-bg);
  font-weight: 600;
}

tbody tr:last-child td {
  border-bottom: 2px solid var(--border);
}

th button {
  font: inherit;
  font-weight: inherit;
  color: inherit;
  background: transparent;
  border: none;
  padding: 0;
  margin: 0;
  cursor: pointer;
  text-align: left;
  display: inline-block;
}

th button:hover {
  text-decoration: underline;
}

/* Sort-direction arrows */
th[aria-sort="ascending"] button::after {
  content: "\25B2"; /* ▲ */
  margin-left: 0.35rem;
}

th[aria-sort="descending"] button::after {
  content: "\25BC"; /* ▼ */
  margin-left: 0.35rem;
}

/* Pagination */
.pagination {
  display: flex;
  align-items: center;
  gap: 1rem;
}

#prev,
#next {
  padding: 0.5rem 1rem;
  font-size: 1rem;
  color: #fff;
  background: var(--accent);
  border: 2px solid var(--accent);
  border-radius: 4px;
  cursor: pointer;
}

#prev:hover,
#next:hover {
  background: var(--accent-hover);
  border-color: var(--accent-hover);
}

#prev:disabled,
#next:disabled {
  color: #fff;
  background: var(--disabled-bg);
  border-color: var(--disabled-bg);
  cursor: not-allowed;
}

#page-info {
  font-weight: 600;
  white-space: nowrap;
}

/* Visible focus for keyboard users */
:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}
```

app.js
```javascript
(function () {
  "use strict";

  var ROWS_PER_PAGE = 10;

  var data = window.PEOPLE || [];

  var state = {
    filter: "",
    sortKey: null,   // "name" | "age" | "city" | null
    sortDir: 1,      // 1 ascending, -1 descending
    page: 1
  };

  var table = document.getElementById("people");
  var tbody = table.querySelector("tbody");
  var thead = table.querySelector("thead");
  var filterInput = document.getElementById("filter");
  var pageInfo = document.getElementById("page-info");
  var prevBtn = document.getElementById("prev");
  var nextBtn = document.getElementById("next");

  function matchesFilter(person) {
    var q = state.filter.trim().toLowerCase();
    if (!q) return true;
    var name = (person.name || "").toLowerCase();
    var city = (person.city || "").toLowerCase();
    return name.indexOf(q) !== -1 || city.indexOf(q) !== -1;
  }

  function compare(a, b) {
    var result;
    if (state.sortKey === "age") {
      result = a.age - b.age;
    } else {
      result = a[state.sortKey].localeCompare(b[state.sortKey]);
    }
    return result * state.sortDir;
  }

  function currentRows() {
    var filtered = data.filter(matchesFilter); // preserves original order
    if (state.sortKey) {
      // Array.prototype.sort is stable, so equal values keep original order.
      filtered.sort(compare);
    }
    return filtered;
  }

  function render() {
    var rows = currentRows();
    var total = rows.length;
    var totalPages = Math.max(1, Math.ceil(total / ROWS_PER_PAGE));

    if (state.page > totalPages) state.page = totalPages;
    if (state.page < 1) state.page = 1;

    var start = (state.page - 1) * ROWS_PER_PAGE;
    var pageRows = rows.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = "";

    if (pageRows.length === 0) {
      var tr = document.createElement("tr");
      var td = document.createElement("td");
      td.setAttribute("colspan", "3");
      td.textContent = "No results";
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      pageRows.forEach(function (person) {
        var row = document.createElement("tr");

        var tdName = document.createElement("td");
        tdName.textContent = person.name;

        var tdAge = document.createElement("td");
        tdAge.textContent = String(person.age);

        var tdCity = document.createElement("td");
        tdCity.textContent = person.city;

        row.appendChild(tdName);
        row.appendChild(tdAge);
        row.appendChild(tdCity);
        tbody.appendChild(row);
      });
    }

    pageInfo.textContent = "Page " + state.page + " of " + totalPages;

    prevBtn.disabled = state.page <= 1;
    nextBtn.disabled = state.page >= totalPages;

    var headers = thead.querySelectorAll("th");
    headers.forEach(function (th) {
      var btn = th.querySelector("button");
      var key = btn.getAttribute("data-sort");
      if (state.sortKey === key) {
        th.setAttribute("aria-sort", state.sortDir === 1 ? "ascending" : "descending");
      } else {
        th.removeAttribute("aria-sort");
      }
    });
  }

  thead.querySelectorAll("button").forEach(function (btn) {
    btn.addEventListener("click", function () {
      var key = btn.getAttribute("data-sort");
      if (state.sortKey === key) {
        state.sortDir = state.sortDir === 1 ? -1 : 1;
      } else {
        state.sortKey = key;
        state.sortDir = 1;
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
      state.page--;
      render();
    }
  });

  nextBtn.addEventListener("click", function () {
    var totalPages = Math.max(1, Math.ceil(currentRows().length / ROWS_PER_PAGE));
    if (state.page < totalPages) {
      state.page++;
      render();
    }
  });

  render();
})();
```

Notes on the implementation:

- **Structure**: `<main>` holds the `<h1>`, a labelled search input, and the `<table id="people">` with a `<caption>`, a `<thead>` of exactly three `scope="col"` `<th>` cells (each with a text button), and a `<tbody>` built dynamically.
- **Pagination**: 10 rows/page, `#prev` disabled on page 1, `#next` disabled on the last page, `#page-info` shows `Page X of Y`.
- **Sorting**: toggles asc/desc on the same column, ages numerically, names/cities via `localeCompare`, keeps the current filter, resets to page 1, and sets `aria-sort` on the active header only. `Array.prototype.sort` is stable, so ties keep original order.
- **Filtering**: case-insensitive substring match on name **or** city, resets to page 1; empty result shows a single "No results" row and `Page 1 of 1`.
- **Accessibility**: dark text (`#1a1a1a`) on light backgrounds gives >14:1 contrast; buttons use white on `#0b4a8c` (~8.9:1) and disabled white on `#4a525b` (~7.9:1); a visible `:focus-visible` outline is provided; the label is wired to the input and the table has a caption.