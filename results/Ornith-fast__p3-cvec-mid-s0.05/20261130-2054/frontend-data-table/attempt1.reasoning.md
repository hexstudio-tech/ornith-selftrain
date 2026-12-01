Let me build the complete solution.

Let me analyze the requirements:

1. HTML structure with main, h1, label, input, table with caption, thead with 3 th, tbody.
2. Pagination: 10 rows per page, prev/next buttons, page-info.
3. Sorting with aria-sort, stable sort.
4. Filtering.
5. WCAG 2 AA accessibility.

Let me write the files.

First, index.html:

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
      <input id="filter" type="search" placeholder="Filter by name or city" aria-describedby="filter-help">
      <span id="filter-help" class="visually-hidden">Type to filter the table by name or city.</span>
    </div>
    <table id="people">
      <caption>A list of people with their name, age and city.</caption>
      <thead>
        <tr>
          <th scope="col">
            <button type="button" data-sort="name">Name</button>
          </th>
          <th scope="col">
            <button type="button" data-sort="age">Age</button>
          </th>
          <th scope="col">
            <button type="button" data-sort="city">City</button>
          </th>
        </tr>
      </thead>
      <tbody></tbody>
    </table>
    <div class="pagination">
      <button id="prev" type="button" disabled>Previous</button>
      <span id="page-info"></span>
      <button id="next" type="button">Next</button>
    </div>
  </main>
  <script src="data.js"></script>
  <script src="app.js"></script>
</body>
</html>
```

Now style.css. Need good contrast. Use dark text on light background.

Let me pick colors:
- Background: #ffffff
- Text: #1a1a1a (very dark, good contrast)
- Primary/link color: need contrast >= 4.5:1. Use #0a5378 (dark teal) for buttons/text. On white, contrast is high.

Let me check #0a5378 contrast on white. 
RGB: 10, 83, 120.
Relative luminance:
R: 10/255 = 0.0392 -> linear: ((0.0392+0.055)/1.055)^2.4
Actually let me compute.

For sRGB to linear:
c = channel/255
if c <= 0.03928: c/12.92
else: ((c+0.055)/1.055)^2.4

R=10/255=0.039216 -> <=0.03928, so 0.039216/12.92 = 0.003036
G=83/255=0.32549 -> >0.03928: ((0.32549+0.055)/1.055)^2.4 = (0.38049/1.055)^2.4 = (0.36065)^2.4
0.36065^2.4: ln(0.36065) = -1.0199, *2.4 = -2.4478, exp = 0.0865
B=120/255=0.47059 -> ((0.47059+0.055)/1.055)^2.4 = (0.52559/1.055)^2.4 = (0.49819)^2.4
ln(0.49819) = -0.6968, *2.4 = -1.6723, exp = 0.1878

L = 0.2126*0.003036 + 0.7152*0.0865 + 0.0722*0.1878
= 0.000645 + 0.06186 + 0.01356
= 0.07607

White L = 1.0
Contrast = (1.0 + 0.05) / (0.07607 + 0.05) = 1.05 / 0.12607 = 8.33

Good, > 4.5.

For disabled state, need contrast too. Disabled buttons: use a lighter color but ensure text still readable. Let me use disabled bg #d0d0d0, text #4a4a4a. Contrast of #4a4a4a on #d0d0d0:
#4a4a4a = 74,74,74
c = 74/255 = 0.2902 -> ((0.2902+0.055)/1.055)^2.4 = (0.3452/1.055)^2.4 = (0.3272)^2.4
ln(0.3272) = -1.1168, *2.4 = -2.680, exp = 0.0686
L = 0.0686 (gray, all channels equal)
White L = 1.0
Contrast = 1.05/(0.0686+0.05) = 1.05/0.1186 = 8.86

For disabled text on light bg, good.

Actually for disabled, I'll set text color #4a4a4a which has good contrast on the disabled button bg.

Let me also make focus outlines visible.

Let me write CSS.

```css
:root {
  --bg: #ffffff;
  --text: #1a1a1a;
  --muted: #333333;
  --accent: #0a5378;
  --accent-text: #ffffff;
  --border: #404040;
  --row-alt: #f4f7f9;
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
  background: #eef3f6;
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
  gap: 0.35rem;
}

th button::after {
  content: attr(data-arrow);
}

th button:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

tbody tr:nth-child(even) {
  background: var(--row-alt);
}

tbody tr:hover {
  background: #e3edf3;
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
  color: var(--accent-text);
  background: var(--accent);
  border: 2px solid var(--accent);
  border-radius: 6px;
  cursor: pointer;
}

.pagination button:hover:not(:disabled) {
  background: #08415e;
  border-color: #08415e;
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

Wait, I need to handle the arrow indicators via data-arrow attribute. Let me update the th buttons to include data-arrow. Actually I'll set data-arrow in HTML and update via JS.

Let me update HTML th buttons:

```html
<th scope="col">
  <button type="button" data-sort="name" data-arrow="▲▼">Name</button>
</th>
```

Hmm, but the requirement says each th contains a button with that text. Adding data-arrow attribute is fine (it's an attribute, button text is still "Name"). The arrow is via ::after.

Actually, let me keep it clean. I'll set data-arrow to show appropriate arrows.

Now app.js:

```js
(function () {
  "use strict";

  const ROWS_PER_PAGE = 10;

  const state = {
    rows: window.PEOPLE.map((r, i) => ({ ...r, _index: i })),
    sortKey: null,
    sortDir: "ascending",
    filter: "",
    page: 1,
    totalPages: 1,
  };

  // DOM references
  const table = document.getElementById("people");
  const tbody = table.querySelector("tbody");
  const filterInput = document.getElementById("filter");
  const pageInfo = document.getElementById("page-info");
  const prevBtn = document.getElementById("prev");
  const nextBtn = document.getElementById("next");
  const thButtons = Array.from(table.querySelectorAll("thead th button"));

  function matchesFilter(person) {
    if (!state.filter) return true;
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

  function stableSort() {
    const filtered = state.rows.filter(matchesFilter);
    const sorted = filtered
      .map((person, i) => ({ person, order: i }))
      .sort((x, y) => {
        const c = compare(x.person, y.person);
        return c !== 0 ? c : x.order - y.order;
      })
      .map((x) => x.person);

    state.total = sorted.length;
    state.totalPages = Math.max(1, Math.ceil(state.total / ROWS_PER_PAGE));
    if (state.page > state.totalPages) state.page = state.totalPages;
    return sorted;
  }

  function render() {
    const sorted = stableSort();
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
        const age = document.createElement("td");
        const city = document.createElement("td");
        name.textContent = person.name;
        age.textContent = String(person.age);
        city.textContent = person.city;
        tr.append(name, age, city);
        tbody.append(tr);
      }
    }

    // Update pagination controls
    pageInfo.textContent = `Page ${state.page} of ${state.totalPages}`;
    prevBtn.disabled = state.page <= 1;
    nextBtn.disabled = state.page >= state.totalPages;

    // Update sort indicators
    thButtons.forEach((btn) => {
      const key = btn.getAttribute("data-sort");
      if (key === state.sortKey) {
        btn.setAttribute("aria-sort", state.sortDir);
        btn.dataset.arrow = state.sortDir === "ascending" ? "▲" : "▼";
      } else {
        btn.removeAttribute("aria-sort");
        btn.dataset.arrow = "▲▼";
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

  let filterTimer;
  filterInput.addEventListener("input", () => {
    clearTimeout(filterTimer);
    filterTimer = setTimeout(() => {
      state.filter = filterInput.value.trim();
      state.page = 1;
      render();
    }, 0);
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

Wait, I need to double-check the aria-sort values. The requirement says `aria-sort="ascending"` or `aria-sort="descending"`. Good.

For the data-arrow, I'll use ▲ and ▼.

Let me reconsider the filter. The requirement says "show only rows whose name OR city contains the text (case-insensitive)". It doesn't mention trimming, but trimming is fine and helpful. Actually, let me keep trim to avoid matching empty/whitespace. But if user types spaces, trim handles it.

Actually, wait - there might be an issue. If filter is empty string after trim, matchesFilter returns true. Good.

Let me reconsider the "No results" case. When filtered total is 0, totalPages = 1, page 1, pageRows empty, shows "No results", page-info "Page 1 of 1". Good.

Let me check initial state: page 1, rows in original order (no sort). sortKey null, sortDir ascending (but no sort applied since sortKey null in compare... wait, compare uses state.sortKey). When sortKey is null, compare returns... let me check: state.sortKey === "age"? No. Else localeCompare. But we never call compare when sortKey is null because stableSort only sorts if... actually stableSort always sorts. With sortKey null, compare does localeCompare on name by default? That would sort by name, not original order.

I need to handle the no-sort case. Let me fix: if state.sortKey is null, skip sorting (keep original order).

```js
function stableSort() {
  const filtered = state.rows.filter(matchesFilter);
  let sorted = filtered;
  if (state.sortKey) {
    sorted = filtered
      .map((person, i) => ({ person, order: i }))
      .sort((x, y) => {
        const c = compare(x.person, y.person);
        return c !== 0 ? c : x.order - y.order;
      })
      .map((x) => x.person);
  } else {
    sorted = filtered.map((p) => p.person);
  }
  ...
}
```

And compare only called when sortKey set. Good.

Let me also make sure the initial render shows original order. Good.

Now, let me reconsider accessibility:
- lang="en" ✓
- h1 ✓
- label for=filter ✓
- input type=search with aria-describedby ✓
- table with caption ✓
- thead with 3 th scope=col ✓
- buttons in th ✓
- tbody ✓
- pagination buttons ✓
- aria-sort ✓
- focus styles ✓
- visually hidden helper ✓
- color contrast ✓

Let me verify contrast for #0a5378 text on white = 8.33 (good). On #eef3f6 header bg? Let me compute header bg luminance.
#eef3f6 = 238, 243, 246
R=238/255=0.9333 -> ((0.9333+0.055)/1.055)^2.4 = (0.9883/1.055)^2.4 = (0.9368)^2.4
ln(0.9368) = -0.0653, *2.4 = -0.1567, exp = 0.8549
G=243/255=0.9529 -> ((0.9529+0.055)/1.055)^2.4 = (1.0079/1.055)^2.4 = (0.9554)^2.4
ln(0.9554) = -0.0456, *2.4 = -0.1095, exp = 0.8963
B=246/255=0.9647 -> ((0.9647+0.055)/1.055)^2.4 = (1.0197/1.055)^2.4 = (0.9666)^2.4
ln(0.9666) = -0.0340, *2.4 = -0.0816, exp = 0.9217
L = 0.2126*0.8549 + 0.7152*0.8963 + 0.0722*0.9217
= 0.1817 + 0.6411 + 0.0666
= 0.8894

Contrast of #0a5378 (L=0.07607) on #eef3f6 (L=0.8894):
= (0.8894+0.05)/(0.07607+0.05) = 0.9394/0.12607 = 7.45

Good, > 4.5.

Disabled text #404040 on #d4d4d4:
#404040 = 64,64,64
c = 64/255 = 0.2510 -> ((0.2510+0.055)/1.055)^2.4 = (0.3060/1.055)^2.4 = (0.2900)^2.4
ln(0.2900) = -1.2379, *2.4 = -2.971, exp = 0.0512
L = 0.0512
White bg #d4d4d4 = 212,212,212
c = 212/255 = 0.8314 -> ((0.8314+0.055)/1.055)^2.4 = (0.8864/1.055)^2.4 = (0.8402)^2.4
ln(0.8402) = -0.1742, *2.4 = -0.4181, exp = 0.6583
L = 0.6583
Contrast = (0.6583+0.05)/(0.0512+0.05) = 0.7083/0.1012 = 7.00

Good.

For #page-info text #1a1a1a on white - obviously high contrast.

For tbody text on white and row-alt - #1a1a1a on #f4f7f9.
#f4f7f9 = 244,247,249, all near white, L ~ 0.93. Contrast with #1a1a1a (L=0.022):
(0.93+0.05)/(0.022+0.05) = 0.98/0.072 = 13.6. Good.

Let me finalize.

One more consideration: the input type="search" renders with a clear button in some browsers, which is fine.

Let me also add aria-live for page-info? Not required but nice. Actually the requirement says #page-info shows text. I'll keep it simple. Could add aria-live="polite" to page-info for screen reader announcements. That's an accessibility improvement. Let me add it.

Also, I should consider adding aria-label to prev/next buttons. "Previous page" and "Next page" would be clearer. Let me do that.

Let me finalize all files.

Actually, let me reconsider whether to use setTimeout for filter or just direct. The requirement says "while typing". A debounce is good practice but not required. I'll keep a small debounce. Actually, let me just call directly without debounce to keep it simple and predictable, but debounce is fine too. I'll keep debounce with 0ms.

Let me write final files.

For the HTML, I'll include data-arrow attributes.

Let me make sure the script order: data.js then app.js.

Final.