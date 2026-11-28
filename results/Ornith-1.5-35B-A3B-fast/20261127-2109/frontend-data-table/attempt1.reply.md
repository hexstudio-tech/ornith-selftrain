Below are the complete contents of the three editable files.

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
      <caption>A list of people with their age and city.</caption>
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
  --text: #1a1a1a;        /* ~17:1 on white */
  --border: #555555;
  --btn-bg: #2b2b2b;      /* white text ~14:1 */
  --btn-text: #ffffff;
  --btn-disabled-bg: #666666; /* white text ~5.7:1 */
  --focus: #005fcc;       /* ~6:1 against white */
}

* {
  box-sizing: border-box;
}

body {
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  margin: 0;
  padding: 1.5rem;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
}

h1 {
  margin-top: 0;
}

.controls {
  margin: 1rem 0;
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

.controls label {
  font-weight: 600;
}

#filter {
  padding: 0.5rem 0.6rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 4px;
}

#filter:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

table {
  border-collapse: collapse;
  width: 100%;
  max-width: 720px;
}

caption {
  padding: 0.5rem;
  font-weight: 600;
  text-align: left;
  caption-side: top;
}

th,
td {
  padding: 0.6rem 0.75rem;
  text-align: left;
  border-bottom: 1px solid var(--border);
  color: var(--text);
}

thead th {
  border-bottom: 2px solid var(--border);
  vertical-align: bottom;
}

tbody tr:hover {
  background: #f0f0f0;
}

tbody tr:nth-child(odd) {
  background: #fafafa;
}

tbody tr:nth-child(odd):hover {
  background: #f0f0f0;
}

th button {
  font: inherit;
  font-weight: 600;
  color: var(--text);
  background: transparent;
  border: none;
  padding: 0;
  cursor: pointer;
  text-align: left;
  display: inline-block;
}

th button:hover {
  text-decoration: underline;
}

th button:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

th[aria-sort="ascending"] button::after {
  content: " \2191";
}

th[aria-sort="descending"] button::after {
  content: " \2193";
}

.pagination {
  display: flex;
  align-items: center;
  gap: 1rem;
  margin-top: 1rem;
}

.pagination button {
  font: inherit;
  font-weight: 600;
  color: var(--btn-text);
  background: var(--btn-bg);
  border: none;
  padding: 0.5rem 1rem;
  border-radius: 4px;
  cursor: pointer;
}

.pagination button:hover:not(:disabled) {
  background: #000;
}

.pagination button:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

.pagination button:disabled {
  background: var(--btn-disabled-bg);
  color: var(--btn-text);
  cursor: default;
  opacity: 1;
}

#page-info {
  font-weight: 600;
}

tbody tr.no-results td {
  text-align: center;
  font-weight: 600;
}
```

app.js
```javascript
(function () {
  "use strict";

  var ROWS_PER_PAGE = 10;

  // Keep a stable original-order index for each person (for stable sorting).
  var people = (window.PEOPLE || []).map(function (p, i) {
    return { data: p, originalIndex: i };
  });

  var state = {
    filter: "",
    sortKey: null,          // "name" | "age" | "city" | null
    sortDir: "ascending",   // "ascending" | "descending"
    page: 1
  };

  var tbody = document.querySelector("#people tbody");
  var filterInput = document.getElementById("filter");
  var pageInfo = document.getElementById("page-info");
  var prevBtn = document.getElementById("prev");
  var nextBtn = document.getElementById("next");
  var headers = document.querySelectorAll("#people thead th");

  function compare(a, b) {
    var va = a.data[state.sortKey];
    var vb = b.data[state.sortKey];
    if (state.sortKey === "age") {
      return va - vb;
    }
    return String(va).localeCompare(String(vb));
  }

  function getFiltered() {
    var q = state.filter.trim().toLowerCase();
    if (!q) {
      return people.slice();
    }
    return people.filter(function (p) {
      return p.data.name.toLowerCase().indexOf(q) !== -1 ||
             p.data.city.toLowerCase().indexOf(q) !== -1;
    });
  }

  function getSorted(list) {
    if (!state.sortKey) {
      return list;
    }
    var sorted = list.slice();
    sorted.sort(function (a, b) {
      var c = compare(a, b);
      if (c !== 0) {
        return state.sortDir === "ascending" ? c : -c;
      }
      // Preserve original data order for equal values (stable sort).
      return a.originalIndex - b.originalIndex;
    });
    return sorted;
  }

  function applySortAttribute() {
    headers.forEach(function (th) {
      var key = th.getAttribute("data-sort");
      if (key === state.sortKey) {
        th.setAttribute("aria-sort", state.sortDir);
      } else {
        th.removeAttribute("aria-sort");
      }
    });
  }

  function render() {
    var filtered = getFiltered();
    var sorted = getSorted(filtered);

    var totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));
    if (state.page > totalPages) state.page = totalPages;
    if (state.page < 1) state.page = 1;

    var start = (state.page - 1) * ROWS_PER_PAGE;
    var pageItems = sorted.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = "";

    if (pageItems.length === 0) {
      var tr = document.createElement("tr");
      tr.className = "no-results";
      var td = document.createElement("td");
      td.setAttribute("colspan", "3");
      td.textContent = "No results";
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      pageItems.forEach(function (item) {
        var row = document.createElement("tr");

        var tdName = document.createElement("td");
        tdName.textContent = item.data.name;
        row.appendChild(tdName);

        var tdAge = document.createElement("td");
        tdAge.textContent = String(item.data.age);
        row.appendChild(tdAge);

        var tdCity = document.createElement("td");
        tdCity.textContent = item.data.city;
        row.appendChild(tdCity);

        tbody.appendChild(row);
      });
    }

    pageInfo.textContent = "Page " + state.page + " of " + totalPages;

    prevBtn.disabled = state.page <= 1;
    nextBtn.disabled = state.page >= totalPages;

    applySortAttribute();
  }

  function goToPage(n) {
    state.page = n;
    render();
  }

  headers.forEach(function (th) {
    var btn = th.querySelector("button");
    var key = th.getAttribute("data-sort");
    btn.addEventListener("click", function () {
      if (state.sortKey === key) {
        state.sortDir = state.sortDir === "ascending" ? "descending" : "ascending";
      } else {
        state.sortKey = key;
        state.sortDir = "ascending";
      }
      state.page = 1; // sorting keeps the filter but returns to page 1
      render();
    });
  });

  prevBtn.addEventListener("click", function () {
    if (state.page > 1) goToPage(state.page - 1);
  });

  nextBtn.addEventListener("click", function () {
    var filtered = getFiltered();
    var sorted = getSorted(filtered);
    var totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));
    if (state.page < totalPages) goToPage(state.page + 1);
  });

  filterInput.addEventListener("input", function () {
    state.filter = filterInput.value;
    state.page = 1; // filtering returns to page 1
    render();
  });

  render();
})();
```