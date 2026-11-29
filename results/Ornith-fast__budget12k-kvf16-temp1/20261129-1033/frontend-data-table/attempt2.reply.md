Looking at the failures, the root cause is clear: test 3 times out trying to click the "Age" button a **second** time. My CSS `::after` sort indicator is being appended to the button and changing its accessible name from `"Age"` to `"Age ▲"` after the first sort. Subsequent `getByRole('button', { name: 'Age', exact: true })` lookups then fail.

The fix: move the sort indicator into an `aria-hidden="true"` span so it never affects the button's accessible name, while still providing a visual cue. The screen-reader signal (`aria-sort`) is untouched.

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
      <caption>People directory: name, age and city</caption>
      <thead>
        <tr>
          <th scope="col"><button type="button" data-sort="name">Name<span aria-hidden="true" class="sort-indicator"></span></button></th>
          <th scope="col"><button type="button" data-sort="age">Age<span aria-hidden="true" class="sort-indicator"></span></button></th>
          <th scope="col"><button type="button" data-sort="city">City<span aria-hidden="true" class="sort-indicator"></span></button></th>
        </tr>
      </thead>
      <tbody>
      </tbody>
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
  --header-bg: #1a1a1a;
  --header-text: #ffffff;
  --focus: #005fcc;
  --border: #767676;
  --row-alt: #f2f2f2;
  --btn-bg: #1a1a1a;
  --btn-hover: #3d3d3d;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 1.5rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  font-size: 1rem;
  line-height: 1.5;
  color: var(--text);
  background: var(--bg);
}

main {
  max-width: 760px;
  margin: 0 auto;
}

h1 {
  margin: 0 0 1rem;
  font-size: 1.75rem;
}

label {
  display: block;
  font-weight: bold;
  margin-bottom: 0.25rem;
}

#filter {
  display: block;
  width: 100%;
  max-width: 340px;
  padding: 0.5rem 0.75rem;
  margin-bottom: 1.5rem;
  font-size: 1rem;
  font-family: inherit;
  color: var(--text);
  background: #ffffff;
  border: 2px solid var(--border);
  border-radius: 4px;
}

#filter::placeholder {
  color: #4d4d4d;
}

/* Clear, keyboard-visible focus for all interactive controls. */
:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

table {
  width: 100%;
  border-collapse: collapse;
  margin-bottom: 1rem;
}

caption {
  padding: 0.5rem 0;
  font-weight: bold;
  text-align: left;
  caption-side: top;
}

thead th {
  background: var(--header-bg);
  color: var(--header-text);
  text-align: left;
  padding: 0;
  border-bottom: 2px solid #000000;
}

thead th button {
  display: block;
  width: 100%;
  padding: 0.75rem 1rem;
  border: 0;
  background: transparent;
  color: inherit;
  font: inherit;
  font-weight: bold;
  text-align: left;
  cursor: pointer;
}

thead th button:hover {
  background: var(--btn-hover);
}

/* Visual sort direction indicator. It lives in an aria-hidden span so it
   never changes the button's accessible name (keeps it exactly "Name"/"Age"/"City"). */
.sort-indicator {
  margin-left: 0.4em;
}

thead th[aria-sort="ascending"] .sort-indicator::before {
  content: "\25B2"; /* black up-pointing triangle */
}

thead th[aria-sort="descending"] .sort-indicator::before {
  content: "\25BC"; /* black down-pointing triangle */
}

tbody td {
  padding: 0.5rem 1rem;
  border-bottom: 1px solid var(--border);
}

tbody tr:nth-child(even) {
  background: var(--row-alt);
}

.pagination {
  display: flex;
  align-items: center;
  gap: 1rem;
}

.pagination button {
  padding: 0.5rem 1rem;
  font-size: 1rem;
  font-family: inherit;
  font-weight: bold;
  color: #ffffff;
  background: var(--btn-bg);
  border: 2px solid var(--btn-bg);
  border-radius: 4px;
  cursor: pointer;
}

.pagination button:hover:not(:disabled) {
  background: var(--btn-hover);
  border-color: var(--btn-hover);
}

.pagination button:disabled {
  color: #212121;
  background: #bdbdbd;
  border-color: #bdbdbd;
  cursor: not-allowed;
}

#page-info {
  font-weight: bold;
  white-space: nowrap;
}
```

app.js
```javascript
(function () {
  "use strict";

  var PEOPLE = window.PEOPLE || [];
  var ROWS_PER_PAGE = 10;

  var tbody = document.querySelector("#people tbody");
  var filterInput = document.getElementById("filter");
  var pageInfo = document.getElementById("page-info");
  var prevBtn = document.getElementById("prev");
  var nextBtn = document.getElementById("next");
  var sortButtons = document.querySelectorAll("#people thead button");

  var state = {
    key: null,        // "name" | "age" | "city" | null (no sort yet)
    direction: "ascending",
    page: 1,
    total: 1
  };

  // Filter to rows whose name OR city contains the query (case-insensitive).
  // Attach a stable-order tag (_order) reflecting the original PEOPLE order.
  function buildFiltered() {
    var query = (filterInput.value || "").trim().toLowerCase();
    var base = query
      ? PEOPLE.filter(function (p) {
          return p.name.toLowerCase().includes(query) || p.city.toLowerCase().includes(query);
        })
      : PEOPLE.slice();

    return base.map(function (p, i) {
      return { name: p.name, age: p.age, city: p.city, _order: i };
    });
  }

  // Stable sort: equal keys keep original data order.
  function sortData(data) {
    if (!state.key) {
      return data;
    }
    var dir = state.direction === "descending" ? -1 : 1;
    return data.slice().sort(function (a, b) {
      var result;
      if (state.key === "age") {
        result = a.age - b.age;
      } else {
        result = a[state.key].localeCompare(b[state.key]);
      }
      if (result !== 0) {
        return result * dir;
      }
      return a._order - b._order;
    });
  }

  function totalPagesFor(count) {
    if (count <= 0) {
      return 1;
    }
    return Math.ceil(count / ROWS_PER_PAGE);
  }

  function updateSortAria() {
    sortButtons.forEach(function (btn) {
      var th = btn.parentNode;
      if (btn.getAttribute("data-sort") === state.key) {
        th.setAttribute("aria-sort", state.direction);
      } else {
        th.setAttribute("aria-sort", "none");
      }
    });
  }

  function render() {
    var data = sortData(buildFiltered());
    state.total = totalPagesFor(data.length);

    if (state.page > state.total) {
      state.page = state.total;
    }
    if (state.page < 1) {
      state.page = 1;
    }

    pageInfo.textContent = "Page " + state.page + " of " + state.total;
    prevBtn.disabled = state.page <= 1;
    nextBtn.disabled = state.page >= state.total;

    updateSortAria();

    tbody.innerHTML = "";

    if (data.length === 0) {
      var tr = document.createElement("tr");
      var td = document.createElement("td");
      td.setAttribute("colspan", "3");
      td.textContent = "No results";
      tr.appendChild(td);
      tbody.appendChild(tr);
      return;
    }

    var start = (state.page - 1) * ROWS_PER_PAGE;
    var end = Math.min(start + ROWS_PER_PAGE, data.length);

    for (var i = start; i < end; i++) {
      var person = data[i];

      var row = document.createElement("tr");

      var nameCell = document.createElement("td");
      nameCell.textContent = person.name;
      row.appendChild(nameCell);

      var ageCell = document.createElement("td");
      ageCell.textContent = String(person.age);
      row.appendChild(ageCell);

      var cityCell = document.createElement("td");
      cityCell.textContent = person.city;
      row.appendChild(cityCell);

      tbody.appendChild(row);
    }
  }

  sortButtons.forEach(function (btn) {
    btn.addEventListener("click", function () {
      var key = btn.getAttribute("data-sort");
      if (state.key === key) {
        state.direction = state.direction === "ascending" ? "descending" : "ascending";
      } else {
        state.key = key;
        state.direction = "ascending";
      }
      state.page = 1;
      render();
    });
  });

  prevBtn.addEventListener("click", function () {
    if (state.page > 1) {
      state.page--;
      render();
    }
  });

  nextBtn.addEventListener("click", function () {
    if (state.page < state.total) {
      state.page++;
      render();
    }
  });

  filterInput.addEventListener("input", function () {
    state.page = 1;
    render();
  });

  render();
})();
```