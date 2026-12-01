The main failure is that the header buttons' accessible name included the `▲▼` arrow from the `::after` pseudo-element, so `getByRole('button', { name: 'Name', exact: true })` couldn't match (accessible name became `"Name▲▼"`). I'll move the arrows into an `aria-hidden` span so the accessible name is exactly the column text, and also render the filter synchronously.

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
      <input id="filter" type="search" placeholder="Filter by name or city"
             aria-describedby="filter-help">
      <span id="filter-help" class="visually-hidden">
        Type to show only rows whose name or city matches your text.
      </span>
    </div>

    <table id="people">
      <caption>A list of people with their name, age and city.</caption>
      <thead>
        <tr>
          <th scope="col">
            <button type="button" data-sort="name">Name<span class="arrow" aria-hidden="true">▲▼</span></button>
          </th>
          <th scope="col">
            <button type="button" data-sort="age">Age<span class="arrow" aria-hidden="true">▲▼</span></button>
          </th>
          <th scope="col">
            <button type="button" data-sort="city">City<span class="arrow" aria-hidden="true">▲▼</span></button>
          </th>
        </tr>
      </thead>
      <tbody></tbody>
    </table>

    <div class="pagination">
      <button id="prev" type="button" disabled>Previous</button>
      <span id="page-info" aria-live="polite"></span>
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
  --accent: #0a5378;
  --accent-dark: #08415e;
  --border: #404040;
  --row-alt: #eef3f6;
  --row-hover: #e0ebf1;
  --header-bg: #eef3f6;
  --disabled-bg: #d4d4d4;
  --disabled-text: #404040;
}

* { box-sizing: border-box; }

body {
  margin: 0;
  padding: 2rem;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  line-height: 1.5;
}

h1 {
  margin: 0 0 1.5rem;
}

.controls {
  margin-bottom: 1.25rem;
  max-width: 720px;
}

label {
  display: block;
  font-weight: 600;
  margin-bottom: 0.35rem;
}

input[type="search"] {
  width: 100%;
  max-width: 360px;
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 6px;
}

input:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

table {
  border-collapse: collapse;
  width: 100%;
  max-width: 720px;
  margin-bottom: 1.5rem;
}

caption {
  padding: 0.75rem;
  font-weight: 600;
  text-align: left;
  caption-side: top;
}

th, td {
  text-align: left;
  padding: 0.65rem 0.9rem;
  border-bottom: 1px solid var(--border);
  vertical-align: top;
}

thead th {
  border-bottom: 2px solid var(--border);
  background: var(--header-bg);
}

th button {
  font: inherit;
  font-weight: 600;
  color: var(--accent);
  background: transparent;
  border: none;
  padding: 0;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
}

th button .arrow {
  font-size: 0.85em;
  margin-left: 0.35rem;
}

th button:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

tbody tr:nth-child(even) {
  background: var(--row-alt);
}

tbody tr:hover {
  background: var(--row-hover);
}

.pagination {
  display: flex;
  align-items: center;
  gap: 1rem;
  max-width: 720px;
}

.pagination button {
  font: inherit;
  font-weight: 600;
  padding: 0.55rem 1.1rem;
  color: #fff;
  background: var(--accent);
  border: 2px solid var(--accent);
  border-radius: 6px;
  cursor: pointer;
}

.pagination button:hover:not(:disabled) {
  background: var(--accent-dark);
  border-color: var(--accent-dark);
}

.pagination button:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

.pagination button:disabled {
  color: var(--disabled-text);
  background: var(--disabled-bg);
  border-color: var(--disabled-bg);
  cursor: not-allowed;
}

#page-info {
  font-weight: 600;
}

.visually-hidden {
  position: absolute !important;
  width: 1px;
  height: 1px;
  padding: 0;
  margin: -1px;
  overflow: hidden;
  clip: rect(0 0 0 0);
  white-space: nowrap;
  border: 0;
}
```

app.js
```js
(function () {
  "use strict";

  const ROWS_PER_PAGE = 10;

  const state = {
    rows: window.PEOPLE.map((person, index) => ({ ...person, _index: index })),
    sortKey: null,
    sortDir: "ascending",
    filter: "",
    page: 1,
    total: 0,
    totalPages: 1,
  };

  const table = document.getElementById("people");
  const tbody = table.querySelector("tbody");
  const filterInput = document.getElementById("filter");
  const pageInfo = document.getElementById("page-info");
  const prevBtn = document.getElementById("prev");
  const nextBtn = document.getElementById("next");
  const thButtons = Array.from(table.querySelectorAll("thead th button"));

  function matchesFilter(person) {
    const q = state.filter.toLowerCase();
    return (
      person.name.toLowerCase().includes(q) ||
      person.city.toLowerCase().includes(q)
    );
  }

  function compare(a, b) {
    let result;
    if (state.sortKey === "age") {
      result = a.age - b.age;
    } else {
      result = a[state.sortKey].localeCompare(b[state.sortKey]);
    }
    return state.sortDir === "ascending" ? result : -result;
  }

  function computeSorted() {
    const filtered = state.rows.filter(matchesFilter);

    let sorted;
    if (state.sortKey) {
      sorted = filtered
        .map((person, order) => ({ person, order }))
        .sort((x, y) => {
          const c = compare(x.person, y.person);
          return c !== 0 ? c : x.order - y.order;
        })
        .map((x) => x.person);
    } else {
      sorted = filtered.map((p) => p.person);
    }

    state.total = sorted.length;
    state.totalPages = Math.max(1, Math.ceil(state.total / ROWS_PER_PAGE));
    if (state.page > state.totalPages) state.page = state.totalPages;
    return sorted;
  }

  function render() {
    const sorted = computeSorted();
    const start = (state.page - 1) * ROWS_PER_PAGE;
    const pageRows = sorted.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = "";

    if (pageRows.length === 0) {
      const tr = document.createElement("tr");
      const td = document.createElement("td");
      td.colSpan = 3;
      td.textContent = "No results";
      tr.append(td);
      tbody.append(tr);
    } else {
      for (const person of pageRows) {
        const tr = document.createElement("tr");

        const name = document.createElement("td");
        name.textContent = person.name;

        const age = document.createElement("td");
        age.textContent = String(person.age);

        const city = document.createElement("td");
        city.textContent = person.city;

        tr.append(name, age, city);
        tbody.append(tr);
      }
    }

    pageInfo.textContent = `Page ${state.page} of ${state.totalPages}`;
    prevBtn.disabled = state.page <= 1;
    nextBtn.disabled = state.page >= state.totalPages;

    thButtons.forEach((btn) => {
      const key = btn.getAttribute("data-sort");
      const arrow = btn.querySelector(".arrow");
      if (key === state.sortKey) {
        btn.setAttribute("aria-sort", state.sortDir);
        arrow.textContent = state.sortDir === "ascending" ? "▲" : "▼";
      } else {
        btn.removeAttribute("aria-sort");
        arrow.textContent = "▲▼";
      }
    });
  }

  function sort(key) {
    if (state.sortKey === key) {
      state.sortDir = state.sortDir === "ascending" ? "descending" : "ascending";
    } else {
      state.sortKey = key;
      state.sortDir = "ascending";
    }
    state.page = 1;
    render();
  }

  thButtons.forEach((btn) => {
    btn.addEventListener("click", () => sort(btn.getAttribute("data-sort")));
  });

  filterInput.addEventListener("input", () => {
    state.filter = filterInput.value.trim();
    state.page = 1;
    render();
  });

  prevBtn.addEventListener("click", () => {
    if (state.page > 1) {
      state.page -= 1;
      render();
    }
  });

  nextBtn.addEventListener("click", () => {
    if (state.page < state.totalPages) {
      state.page += 1;
      render();
    }
  });

  render();
})();
```