Let me analyze this task carefully.

I need to build a sortable, filterable, paginated data table using plain HTML, CSS, and JavaScript.

Let me review the requirements:

1. **HTML structure:**
   - A `<main>` with:
     - An `<h1>`
     - A `<label for="filter">Filter</label>` with `<input id="filter" type="search">`
     - A `<table id="people">` with:
       - A `<caption>`
       - A `<thead>` with exactly 3 `<th scope="col">` in order Name, Age, City (each containing a `<button>` with that text)
       - A `<tbody>`
       - Each data row has 3 `<td>`: name, age, city

2. **Pagination:**
   - 10 rows per page
   - Below the table: `<button id="prev">Previous</button>`, `<span id="page-info">` with text `Page X of Y`, `<button id="next">Next</button>`
   - `#prev` disabled on first page, `#next` disabled on last page
   - Initially: page 1, rows in original data order

3. **Sorting:**
   - Clicking a header button sorts by that column ascending
   - Clicking the same one again toggles to descending
   - Age sorts numerically; Name and City sort alphabetically (`localeCompare`)
   - Sorting keeps the current filter and goes back to page 1
   - The sorted column's `<th>` has `aria-sort="ascending"` or `aria-sort="descending"`; the others have no `aria-sort` or `aria-sort="none"`
   - For equal values, keep original data order (stable sort)

4. **Filtering:**
   - While typing, show only rows whose name OR city contains the text (case-insensitive)
   - Go back to page 1 and update `#page-info`
   - If nothing matches, `<tbody>` contains a single row whose text is "No results"
   - `#page-info` shows `Page 1 of 1`

5. **Accessibility:**
   - No WCAG 2 A/AA accessibility violations (colour contrast included)

Let me write the code.

First, let me think about the HTML structure.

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
    <input id="filter" type="search" placeholder="Filter people...">
    <table id="people">
      <caption>People list</caption>
      <thead>
        <tr>
          <th scope="col"><button type="button" data-sort="name">Name</button></th>
          <th scope="col"><button type="button" data-sort="age">Age</button></th>
          <th scope="col"><button type="button" data-sort="city">City</button></th>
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

Wait, I need to add `data.js` before `app.js`. The original has `app.js` but I need to add `data.js` before it.

Now let me write the CSS. I need good color contrast for WCAG 2 AA. 

WCAG 2 AA requires:
- Text (and UI components) have a contrast ratio of at least 4.5:1
- Large text (18pt or 14pt bold) at least 3:1

Let me use a dark text on light background to ensure good contrast.

Let me use:
- Background: white (#ffffff)
- Text: dark (#1a1a1a or #212121)
- Buttons: dark background with light text
- Focus indicators

Let me think about the color choices carefully:
- Body background: #ffffff (white)
- Text color: #1a1a1a (very dark gray) - contrast ratio with white is very high, about 17:1
- Buttons: background #1a1a1a, text #ffffff - good contrast
- Header text on buttons: white text on #1a1a1a - good contrast

Let me also add a focus-visible style for keyboard navigation.

Now the JavaScript:

```javascript
(function () {
  "use strict";

  const PEOPLE = window.PEOPLE;
  const ROWS_PER_PAGE = 10;

  const tbody = document.querySelector("#people tbody");
  const filterInput = document.getElementById("filter");
  const pageInfo = document.getElementById("page-info");
  const prevBtn = document.getElementById("prev");
  const nextBtn = document.getElementById("next");
  const sortButtons = document.querySelectorAll("#people thead button");

  // State
  let sortKey = null;       // "name" | "age" | "city" | null
  let sortDirection = "ascending"; // "ascending" | "descending"
  let currentPage = 1;
  const totalPages = 1; // placeholder, will be computed

  // Helper: filter the data
  function getFilteredData() {
    const query = filterInput.value.trim().toLowerCase();
    if (!query) {
      return PEOPLE.map((p, i) => ({ ...p, __index: i }));
    }
    return PEOPLE.filter((p) => {
      const name = p.name.toLowerCase();
      const city = p.city.toLowerCase();
      return name.includes(query) || city.includes(query);
    }).map((p, i) => ({ ...p, __index: i }));
  }
  ...
})();
```

Hmm, actually I need to be careful about stable sorting. Let me store the original index to maintain stable sort.

Actually, JavaScript's `Array.prototype.sort` is stable as of ES2019 (all modern browsers). So I don't strictly need the index for stability. But to be safe and explicit, I'll add an original index.

Wait, actually since we want to keep original data order for equal values, and the sort is stable, I could rely on native stability. But adding an index makes it robust. Let me keep the index.

Let me think about the sorting function.

```javascript
function compare(a, b) {
  let result;
  if (sortKey === "age") {
    result = a.age - b.age;
  } else {
    result = a[sortKey].localeCompare(b[sortKey]);
  }
  return sortDirection === "ascending" ? result : -result;
}
```

For localeCompare, I should use a consistent locale maybe. Let me use `localeCompare(b)` which defaults to the environment locale. That's fine.

Now the render function:

```javascript
function computeTotalPages(count) {
  if (count === 0) return 1;
  return Math.ceil(count / ROWS_PER_PAGE);
}

function render() {
  const data = getFilteredData();
  const total = data.length;
  const pages = computeTotalPages(total);

  // Ensure current page is valid
  if (currentPage > pages) currentPage = pages;
  if (currentPage < 1) currentPage = 1;

  // Update page info
  pageInfo.textContent = `Page ${currentPage} of ${pages}`;

  // Update buttons
  prevBtn.disabled = currentPage <= 1;
  nextBtn.disabled = currentPage >= pages;

  // Render rows
  tbody.innerHTML = "";
  if (total === 0) {
    const tr = document.createElement("tr");
    const td = document.createElement("td");
    td.colspan = 3;
    td.textContent = "No results";
    tr.appendChild(td);
    tbody.appendChild(tr);
    return;
  }

  const start = (currentPage - 1) * ROWS_PER_PAGE;
  const end = Math.min(start + ROWS_PER_PAGE, total);
  const pageData = data.slice(start, end);

  pageData.forEach((p) => {
    const tr = document.createElement("tr");

    const tdName = document.createElement("td");
    tdName.textContent = p.name;
    tr.appendChild(tdName);

    const tdAge = document.createElement("td");
    tdAge.textContent = String(p.age);
    tr.appendChild(tdAge);

    const tdCity = document.createElement("td");
    tdCity.textContent = p.city;
    tr.appendChild(tdCity);

    tbody.appendChild(tr);
  });

  // Update aria-sort on headers
  sortButtons.forEach((btn) => {
    if (btn.getAttribute("data-sort") === sortKey) {
      btn.closest("th").setAttribute("aria-sort", sortDirection);
    } else {
      btn.closest("th").removeAttribute("aria-sort");
    }
  });
}
```

Wait, the requirement says: "the sorted column's `<th>` has `aria-sort="ascending"` or `aria-sort="descending"`; the other `<th>` have no `aria-sort` or `aria-sort="none"`."

So for non-sorted columns, I can either remove the attribute or set to "none". Let me set to "none" to be safe? Actually "no aria-sort" is also fine. Let me set to "none" for clarity. Actually, either is acceptable per the requirement. Let me remove it to be clean, or set to none. I'll set to none.

Hmm, actually let me reconsider. Setting `aria-sort="none"` on the non-sorted columns is the standard way. Let me do that.

Actually, let me just set it explicitly to "none" for non-active columns. That way it's clear.

Now the event handlers:

```javascript
sortButtons.forEach((btn) => {
  btn.addEventListener("click", () => {
    const key = btn.getAttribute("data-sort");
    if (sortKey === key) {
      sortDirection = sortDirection === "ascending" ? "descending" : "ascending";
    } else {
      sortKey = key;
      sortDirection = "ascending";
    }
    currentPage = 1;
    render();
  });
});

prevBtn.addEventListener("click", () => {
  if (currentPage > 1) {
    currentPage--;
    render();
  }
});

nextBtn.addEventListener("click", () => {
  const data = getFilteredData();
  const pages = computeTotalPages(data.length);
  if (currentPage < pages) {
    currentPage++;
    render();
  }
});

filterInput.addEventListener("input", () => {
  currentPage = 1;
  render();
});
```

Wait, for the sort toggling - "clicking a header button sorts by that column ascending; clicking the same one again toggles to descending." So first click = ascending, second click = descending, third click = ascending again. My logic handles that.

But there's a subtle point. What if the current sort is ascending and I click a different column? Then that column starts ascending. Good.

What if I'm sorting by name ascending, then click age? Age starts ascending. Good. Then click age again → descending. Then click name → name ascending. Good.

Let me also think: when sorting is active and I change the filter, the sort should persist (it does since render uses the sorted data).

Now, one concern: the `getFilteredData` should apply filtering, then sorting. Let me restructure:

```javascript
function getSortedFilteredData() {
  const query = filterInput.value.trim().toLowerCase();
  let data = [];
  if (!query) {
    data = PEOPLE.map((p) => ({ ...p, __index: PEOPLE.indexOf(p) }));
  } else {
    data = PEOPLE.filter((p) => {
      const name = p.name.toLowerCase();
      const city = p.city.toLowerCase();
      return name.includes(query) || city.includes(query);
    }).map((p) => ({ ...p, __index: PEOPLE.indexOf(p) }));
  }
  
  if (sortKey) {
    data = data.slice().sort((a, b) => {
      let result;
      if (sortKey === "age") {
        result = a.age - b.age;
      } else {
        result = a[sortKey].localeCompare(b[sortKey]);
      }
      if (result !== 0) {
        return sortDirection === "ascending" ? result : -result;
      }
      return a.__index - b.__index; // stable sort
    });
  }
  return data;
}
```

Hmm, `PEOPLE.indexOf(p)` is fine since people objects are unique. But it's cleaner to just track index differently. Since I map over PEOPLE with `.map((p, i) => ...)`, I can use `i`.

Let me use the index from map:

```javascript
function buildDataArray() {
  const query = filterInput.value.trim().toLowerCase();
  if (!query) {
    return PEOPLE.map((p, i) => ({ ...p, __index: i }));
  }
  return PEOPLE
    .filter((p) => {
      const name = p.name.toLowerCase();
      const city = p.city.toLowerCase();
      return name.includes(query) || city.includes(query);
    })
    .map((p, i) => ({ ...p, __index: i }));
}
```

Wait, but the `__index` for stable sorting should be the ORIGINAL index in PEOPLE, not the filtered index. Let me think...

Actually for stable sort, we want to preserve the original order of the data as it appears before sorting. Since we filter first, the "original order" after filtering is the order in which they appeared in PEOPLE. Using the map index `i` on the filtered array gives us the order in the filtered array, which preserves the original relative order. That's what we want for stability - equal values keep their relative order from the filtered data, which is the original PEOPLE order.

But wait, there's a subtlety. If I sort by city and there are ties, I want to preserve the order they appeared in the filtered array. The map index `i` gives positions 0, 1, 2, ... in the filtered array order, which is the original PEOPLE order. So `a.__index - b.__index` with these indices correctly preserves original order. 

Actually, since the filtered array is built in PEOPLE order, the map index already reflects original order. So using `i` is fine.

But to be extra safe, let me use the actual original index. Let me just build with the filtered array's natural order and use the index within that array. Since it's the same thing, either works. Let me keep it simple and use `i` from the filter/map.

Hmm, actually there's a concern about using `.slice().sort()`. The sort is stable in modern JS, so even without the `__index` tiebreaker, it would work. But adding the explicit tiebreaker makes it bulletproof. However, I need to make sure the tiebreaker uses the ORIGINAL order, not the sorted order. Since sort is stable and I'm starting from the filtered (original order) array, the stable sort alone would preserve it. But to be safe I'll keep the index.

Let me reconsider whether I even need the spread `{...p}`. Since I'm not mutating the objects, I could just push the objects directly. But the `__index` needs to be added. If I add `__index` to the actual object, it would mutate the source. Better to create a new object or not add `__index` to the object but handle differently.

Actually, let me keep it clean. Let me just sort the objects directly (since sort is stable) and not worry about `__index`. But the requirement explicitly mentions stable sort, so I'll add the index to be safe and explicit.

Let me use a cleaner approach - create copies with index:

```javascript
function getWorkingData() {
  const query = filterInput.value.trim().toLowerCase();
  const base = query
    ? PEOPLE.filter((p) => p.name.toLowerCase().includes(query) || p.city.toLowerCase().includes(query))
    : PEOPLE.slice();
  return base.map((p, i) => ({ ...p, _orig: i }));
}
```

Wait, `_orig` should be the original index for stability. Using `i` from `base.map` gives the index in `base`, which is the filtered order = original order. That's correct for stability. 

Actually, let me reconsider. For the stable sort tiebreaker, I want to compare against the position in the array BEFORE sorting. That position is `i` in `base`. So `base.map((p, i) => ({...p, _orig: i}))` gives `_orig` = position in base array. When I sort this array, equal keys are ordered by `_orig`. Correct.

OK let me finalize.

Now for accessibility:
- The `<label for="filter">` needs the input to have `id="filter"`. ✓
- The table caption describes the table. ✓
- The `th` elements have `scope="col"`. ✓
- `aria-sort` on the sort column. ✓
- Buttons for sorting. ✓
- Focus visible styles. ✓

Let me also make sure the page-info is clear. It's a `<span>` which is fine.

Let me think about color contrast more carefully.

For WCAG AA:
- Normal text needs 4.5:1 contrast
- Large text (18pt+ or 14pt bold = 18.66px+) needs 3:1

Let me pick:
- Body background: #ffffff
- Body text: #1a1a1a (contrast with white ≈ 17.5:1) ✓
- Headings: #1a1a1a ✓
- Table header background: #1a1a1a with white text (contrast ≈ 17.5:1) ✓
- Table header text (button): #ffffff ✓
- Table row text: #1a1a1a on white ✓
- Buttons (#prev, #next): Let me use a colored button. Let me use background #1a1a1a with white text, or a blue. Blue buttons can have contrast issues. Let me use dark.

Actually, for the sort buttons in the header, if the header has a dark background, the button text should be light. Let me make header background dark (#1a1a1a) and button text white. That gives good contrast.

Let me also style the `:focus-visible` for keyboard users.

Let me think about the "No results" row. It should just be text in a `<td>`. Fine.

Now let me also think about whether the buttons in the header need `type="button"`. Since they're inside a table (not a form), they won't submit. But adding `type="button"` is good practice. Actually, buttons inside tables aren't form buttons by default, so it's fine either way. Let me add `type="button"` for safety.

Wait, but there's a subtlety. Buttons inside `<button>` in `<th>` — are they automatically `type="button"`? Yes, default button type is "button". Good.

Let me also handle the case where `data.js` might not define `window.PEOPLE` gracefully, but the task says it will. Let me still guard against it being undefined.

Let me write the final code.

Let me reconsider the aria-set for non-sorted. The requirement: "the other `<th>` have no `aria-sort` or `aria-sort="none"`." So I'll set `aria-sort="none"` for the non-active, which is explicit and clear. Actually, let me set it to "none".

Hmm, but when there's no sort active initially (sortKey = null), all three should be "none". That's fine.

Let me also double check: the requirement says sorting "goes back to page 1". And filtering "goes back to page 1". And pagination doesn't reset sort or filter. Good.

Let me now also think about initial render. On page load, currentPage = 1, no sort, no filter. So all 25 people, page 1 shows first 10, page info "Page 1 of 3". prev disabled (page 1), next enabled (page 1 of 3). Good.

Let me verify: 25 people / 10 per page = 3 pages (10, 10, 5). ✓

Now let me write everything out.

Let me reconsider the CSS for good UX and accessibility:

```css
:root {
  --bg: #ffffff;
  --text: #1a1a1a;
  --muted: #555555;
  --header-bg: #1a1a1a;
  --header-text: #ffffff;
  --btn-bg: #1a1a1a;
  --btn-text: #ffffff;
  --focus: #005fcc;
  --border: #767676;
  --hover: #333333;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 1.5rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  font-size: 1rem;
  line-height: 1.5;
  color: var(--text);
  background: var(--bg);
}

main {
  max-width: 720px;
  margin: 0 auto;
}

h1 {
  margin: 0 0 1rem;
}

label {
  display: block;
  font-weight: bold;
  margin-bottom: 0.25rem;
}

#filter {
  display: block;
  width: 100%;
  max-width: 320px;
  padding: 0.5rem 0.75rem;
  margin-bottom: 1.5rem;
  font-size: 1rem;
  color: var(--text);
  background: #ffffff;
  border: 2px solid var(--border);
  border-radius: 4px;
}

/* Focus visibility */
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
  padding: 0.5rem;
  font-weight: bold;
  text-align: left;
  caption-side: top;
}

thead th {
  background: var(--header-bg);
  color: var(--header-text);
  text-align: left;
  padding: 0;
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
  background: var(--hover);
}

tbody td {
  padding: 0.5rem 1rem;
  border-bottom: 1px solid var(--border);
}

tbody tr:nth-child(even) {
  background: #f5f5f5;
}

.pagination {
  display: flex;
  align-items: center;
  gap: 1rem;
}

.pagination button {
  padding: 0.5rem 1rem;
  font-size: 1rem;
  color: var(--btn-text);
  background: var(--btn-bg);
  border: 2px solid var(--btn-bg);
  border-radius: 4px;
  cursor: pointer;
}

.pagination button:hover:not(:disabled) {
  background: var(--hover);
  border-color: var(--hover);
}

.pagination button:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

#page-info {
  font-weight: bold;
}
```

Wait, let me check the contrast of `#f5f5f5` (very light gray) with text `#1a1a1a`. Contrast of #1a1a1a on #f5f5f5:

#1a1a1a = rgb(26, 26, 26). #f5f5f5 = rgb(245, 245, 245).

Relative luminance:
For #1a1a1a: each channel = 26/255 = 0.102. Linearize: ((0.102 + 0.055)/1.055)^2.4 = (0.157/1.055)^2.4 = (0.1488)^2.4. 
ln(0.1488) = -1.905, × 2.4 = -4.572, exp = 0.01034.
L1 = 0.01034.

For #f5f5f5: each = 245/255 = 0.9608. Linearize: ((0.9608 + 0.055)/1.055)^2.4 = (1.0158/1.055)^2.4 = (0.9629)^2.4.
ln(0.9629) = -0.0378, × 2.4 = -0.0907, exp = 0.9133.
L2 = 0.9133.

Contrast = (0.9133 + 0.05) / (0.01034 + 0.05) = 0.9633 / 0.06034 = 15.97:1. ✓ Great.

Now the `--border: #767676` is used for borders, not text, so contrast requirement for text doesn't apply directly. But it's fine.

Let me check `:hover` on header buttons: background #333333 with white text. Contrast of white on #333333:
#333333 = 51/255 = 0.2. Linearize: ((0.2+0.055)/1.055)^2.4 = (0.255/1.055)^2.4 = (0.2417)^2.4.
ln(0.2417) = -1.420, ×2.4 = -3.408, exp = 0.0331.
L = 0.0331.
Contrast = (0.9133+0.05)/(0.0331+0.05)... wait, for white text I need white's luminance.
White = 1.0. L_white = 1.0.
Contrast = (1.0 + 0.05)/(0.0331 + 0.05) = 1.05/0.0831 = 12.6:1. ✓

Good.

Now, the pagination buttons with `#1a1a1a` background and white text — contrast 12.6:1 ✓.

Let me double-check the disabled button opacity: opacity 0.5 on white background with dark text... wait, the disabled pagination buttons have white text at opacity 0.5. White at 0.5 opacity on white bg would be invisible. But these are dark buttons. Let me think: disabled button has background #1a1a1a at 50% opacity over white page bg. So effective background ≈ mix of #1a1a1a and white ≈ #888888ish. Text is white at 50% opacity. This might have low contrast.

Hmm, let me reconsider. Actually, `opacity: 0.5` on the whole button element makes both background and text 50% transparent, composited over the page. The text white at 50% over a ~#888 bg (50% dark over white) would be: white 50% over gray... that's just gray, low contrast.

Let me handle disabled differently. Instead of opacity on the whole button, I'll make the disabled button use a different approach. Actually, the simplest robust approach: don't rely on the button being "dark". Let me make the disabled state clearer.

Option: For disabled buttons, set a light background with dark text, or keep dark but with dark text.

Actually, WCAG doesn't strictly require disabled buttons to meet text contrast, but for accessibility it's good to show they're disabled. The `disabled` attribute is the main signal. Let me make it clearly visible.

Let me use a different approach: the disabled pagination button gets a light/white background and dark text, or just a gray. Let me make disabled buttons have `#e0e0e0` background with `#767676` text (muted dark). Wait #767676 on #e0e0e0:

#767676 = 118/255 = 0.463. Linearize: ((0.463+0.055)/1.055)^2.4 = (0.518/1.055)^2.4 = (0.491)^2.4.
ln(0.491) = -0.711, ×2.4 = -1.706, exp = 0.1815.
L = 0.1815.

#e0e0e0 = 224/255 = 0.878. Linearize: ((0.878+0.055)/1.055)^2.4 = (0.933/1.055)^2.4 = (0.8844)^2.4.
ln(0.8844) = -0.1229, ×2.4 = -0.295, exp = 0.7445.
L = 0.7445.

Contrast = (0.7445+0.05)/(0.1815+0.05) = 0.7945/0.2315 = 3.43:1. Hmm, that's above 3:1 (large text) but below 4.5:1 (normal text). Since the button text might be considered normal size... Let me make it darker.

Actually, this is getting complicated. Let me simplify: make disabled buttons clearly disabled with a medium gray background and dark gray text with higher contrast.

Let me use disabled: background #bdbdbd, text #212121.
#212121 = 33/255 = 0.129. Linearize: ((0.129+0.055)/1.055)^2.4 = (0.184/1.055)^2.4 = (0.1744)^2.4.
ln(0.1744) = -1.746, ×2.4 = -4.19, exp = 0.0151.
L = 0.0151.
#bdbdbd = 189/255 = 0.741. Linearize: ((0.741+0.055)/1.055)^2.4 = (0.796/1.055)^2.4 = (0.7545)^2.4.
ln(0.7545) = -0.2816, ×2.4 = -0.676, exp = 0.5086.
L = 0.5086.
Contrast = (0.5086+0.05)/(0.0151+0.05) = 0.5586/0.0651 = 8.58:1. ✓ Good.

OK so for disabled: `#bdbdbd` bg, `#212121` text. That's clearly visible.

Actually, you know what, let me reconsider the whole design to keep it simpler and avoid the opacity issue. I'll just define distinct states.

Let me redefine:

```css
.pagination button {
  padding: 0.5rem 1rem;
  font-size: 1rem;
  font-weight: bold;
  color: #ffffff;
  background: #1a1a1a;
  border: 2px solid #1a1a1a;
  border-radius: 4px;
  cursor: pointer;
}

.pagination button:hover:not(:disabled) {
  background: #3d3d3d;
  border-color: #3d3d3d;
}

.pagination button:disabled {
  color: #212121;
  background: #bdbdbd;
  border-color: #bdbdbd;
  cursor: not-allowed;
}
```

This avoids the opacity problem.

Now let me also reconsider: the sort buttons in the header. When clicked/active, should they look different? I use aria-sort for accessibility. For visual indication, I could bold them or add an arrow. The requirement doesn't strictly require visual, but it's good UX. Since the header background is dark and text is white, bold already distinguishes. Let me add a subtle indicator maybe. Actually, let me keep it clean but add a marker for the active sort direction. Hmm, but that might complicate. Let me at least keep the active column's button visually distinct. Since all header text is white and bold, they all look similar. Let me add an indicator char for the sorted column.

Actually, let me add an arrow indicator to the active sort button via CSS ::after or by inserting text. Using CSS `::after` based on aria-sort is clean:

```css
thead th[aria-sort] button::after {
  content: attr(aria-sort) === "ascending" ? " ▲" : " ▼";
}
```

Hmm, that's not valid CSS. I can't use JS ternary in CSS content. Let me use two selectors:

```css
thead th[aria-sort="ascending"] button::after { content: " ▲"; }
thead th[aria-sort="descending"] button::after { content: " ▼"; }
```

The arrows ▲ and ▼ are black (or inherit color). On dark header, black arrows wouldn't show. Let me make the arrows a light color. Since text color is inherited (white), the ::after would be white too. So white arrows on dark bg. Good. Let me set color explicitly to be safe.

Actually, let me use simpler indicators or just rely on aria-sort + bold. Adding arrows is a nice touch. Let me add them with explicit color.

```css
thead th[aria-sort="ascending"] button::after { content: "▲"; color: #ffffff; }
thead th[aria-sort="descending"] button::after { content: "▼"; color: #ffffff; }
```

Actually the arrow might look small. Let me add a space and make it clear. This is cosmetic.

Hmm, but I want to keep it robust and not overcomplicate. Let me include the arrows since they help sighted users, and the aria-sort helps screen reader users.

Let me also reconsider: should the header have the dark background, or should the buttons be the dark part? Currently the whole `<th>` is dark and the button is transparent with white text. When hovering the button, the th background changes. That's fine.

Wait, one issue: if the whole `<th>` is dark with white text, and the button text is white, that's good. But the button also needs a hover state. Since the button is transparent, hovering it changes th background. That works.

Alternatively, I could make the th a light/neutral background and the buttons dark. But then the non-active sort buttons would all look the same dark. Let me think about which looks better.

Actually, let me reconsider the whole table header design. Common pattern: header row has a light or neutral background, and the sort buttons are plain text-like buttons. The active one is highlighted.

But to ensure good contrast and clear states, let me do:
- Table header (`thead th`): light background (#f0f0f0) — wait need to check contrast of header text.

Let me do header background white or very light, header text dark. Then the sort button is a control. Hmm.

Let me just go with the dark header approach as planned — it's clean and has great contrast. Let me finalize.

Actually, let me reconsider. A dark header with the column names as buttons. The buttons span the full th width. When you hover, darker shade. Active column gets an arrow. This is clean and accessible. Let me go with it.

Let me also make sure the table has proper borders for readability.

Let me reconsider row striping: `nth-child(even)` with #f5f5f5 — already checked contrast is fine.

Now, let me also add a focus style for the pagination buttons and the filter input and sort buttons. The `:focus-visible` rule covers all. But let me make sure the header buttons (which have no border) still show focus. `:focus-visible` with outline-offset should work.

Let me write the final files now.

Actually, let me reconsider the title. The task says edit the title TODO. Let me set it to something meaningful like "People Data Table".

Let me also reconsider: the task says "load it with `<script src="data.js"></script>` before `app.js`." So I need to add data.js before app.js in the body.

Let me write the final HTML:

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
      <caption>Directory of people</caption>
      <thead>
        <tr>
          <th scope="col"><button type="button" data-sort="name">Name</button></th>
          <th scope="col"><button type="button" data-sort="age">Age</button></th>
          <th scope="col"><button type="button" data-sort="city">City</button></th>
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

Now the app.js:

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
    key: null,          // "name" | "age" | "city" | null
    direction: "ascending",
    page: 1,
    total: 1
  };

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
      return a._order - b._order; // stable: preserve original order
    });
  }

  function totalPagesFor(count) {
    if (count <= 0) {
      return 1;
    }
    return Math.ceil(count / ROWS_PER_PAGE);
  }

  function setAriaSort() {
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

    // Keep page within bounds
    if (state.page > state.total) {
      state.page = state.total;
    }
    if (state.page < 1) {
      state.page = 1;
    }

    pageInfo.textContent = "Page " + state.page + " of " + state.total;

    prevBtn.disabled = state.page <= 1;
    nextBtn.disabled = state.page >= state.total;

    setAriaSort();

    tbody.innerHTML = "";

    if (data.length === 0) {
      var emptyRow = document.createElement("tr");
      var emptyCell = document.createElement("td");
      emptyCell.setAttribute("colspan", "3");
      emptyCell.textContent = "No results";
      emptyRow.appendChild(emptyCell);
      tbody.appendChild(emptyRow);
      return;
    }

    var start = (state.page - 1) * ROWS_PER_PAGE;
    var end = Math.min(start + ROWS_PER_PAGE, data.length);
    var pageData = data.slice(start, end);

    pageData.forEach(function (p) {
      var tr = document.createElement("tr");

      var tdName = document.createElement("td");
      tdName.textContent = p.name;
      tr.appendChild(tdName);

      var tdAge = document.createElement("td");
      tdAge.textContent = String(p.age);
      tr.appendChild(tdAge);

      var tdCity = document.createElement("td");
      tdCity.textContent = p.city;
      tr.appendChild(tdCity);

      tbody.appendChild(tr);
    });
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

Wait, there's a subtle bug with the "No results" and page info. When there are no results, data.length = 0, totalPagesFor(0) = 1, so page info shows "Page 1 of 1". ✓ And prev disabled, next disabled. ✓ And tbody shows "No results". ✓

Let me double check the requirement: "If nothing matches, the `<tbody>` contains a single row whose text is "No results", and `#page-info` shows `Page 1 of 1`." ✓

Now, one concern: the "No results" text — should it be in a single td? The requirement says "a single row whose text is 'No results'". A single row with a td containing "No results". I set colspan=3 so it spans all columns. That's the standard way. Good.

Now, let me reconsider the aria-sort on non-active. I set "none". The requirement allows "no aria-sort or aria-sort='none'". Setting "none" is fine.

Let me reconsider initial state: key = null, so all th get aria-sort="none". That's fine.

Let me reconsider the sort toggle logic once more. Requirement: "clicking a header button sorts by that column ascending; clicking the same one again toggles to descending." 

My logic:
- First click on "name": key was null, so set key="name", dir="ascending". ✓ (sorts ascending)
- Second click on "name": key==="name", toggle dir to "descending". ✓
- Third click on "name": toggle to "ascending". ✓
- Click on "age" while sorting name asc: key !== age, so key="age", dir="ascending". ✓

Good.

Now let me also reconsider: after sorting by name and being on page 2, clicking a sort button resets to page 1. ✓ (state.page = 1)

Let me reconsider the filter reset. When filter changes, page resets to 1. ✓ Sort persists. ✓

Now let me reconsider potential issues with `:focus-visible`. If someone uses a mouse to click, no focus ring appears (good). If keyboard Tab, focus ring appears. Good.

Let me reconsider the accessibility of the search input. It has a label. Good. Type "search" is appropriate. Placeholder "Filter by name or city" gives additional hint. Good.

Now, let me reconsider whether `aria-sort` values should be "ascending"/"descending"/"none". Yes, those are the valid values. ✓

Let me reconsider the caption. "Directory of people" — descriptive. Good. Actually, let me make it more descriptive: "People: name, age, and city". Hmm, a caption should describe the table's purpose. "List of people with their age and city" is good. Let me use "People directory".

Let me also double check: the `<main>` element contains everything. Good for landmark. The h1 is the page title. Good.

Now, let me reconsider WCAG contrast for the placeholder text. Placeholder text contrast is recommended to be 4.5:1 by WCAG 3.1.1... actually placeholder contrast is covered under 1.4.3 for normal text if it's considered the primary text. Browsers render placeholder as gray (#767676 default). On white bg, contrast of #767676 on white:

#767676 = 118/255 = 0.4627. L ≈ 0.182 (computed earlier ≈ 0.1815).
White L = 1.0.
Contrast = (1.0+0.05)/(0.1815+0.05) = 1.05/0.2315 = 4.53:1. 

Hmm, that's right at the boundary (~4.5). But placeholders can vary by browser. To be safe, let me set a placeholder color that's clearly darker. Actually, the requirement says "No WCAG 2 A/AA accessibility violations (colour contrast included)." Placeholder text is technically not covered by WCAG strictly (it's not part of the accessible name), but some auditors flag it. Let me set a darker placeholder to be safe.

Actually, WCAG doesn't have a specific requirement for placeholder text contrast in 2.x (it was discussed but not finalized). But to be safe, let me make the placeholder darker. I can style it:

```css
#filter::placeholder {
  color: #4d4d4d;
}
```

#4d4d4d on white: 77/255 = 0.302. Linearize: ((0.302+0.055)/1.055)^2.4 = (0.357/1.055)^2.4 = (0.3384)^2.4.
ln(0.3384) = -1.0836, ×2.4 = -2.601, exp = 0.0742.
L = 0.0742.
Contrast = (1.0+0.05)/(0.0742+0.05) = 1.05/0.1242 = 8.45:1. ✓

Good, let me set placeholder to #4d4d4d.

Actually, wait — some might argue placeholders shouldn't be used as the only label, but I have a real label too. Good.

Let me also make sure I'm not missing anything about the "No results" — it says "a single row whose text is 'No results'". My td has colspan=3 and text "No results". The row's text content would be "No results". Good.

Hmm, but wait — should "No results" maybe just be plain text without colspan? The requirement says "a single row". A single `<tr>` with a single `<td>` containing "No results". colspan=3 makes it visually span the table width which is nice. I'll keep colspan=3. This is standard and acceptable.

Now let me finalize the CSS and make sure everything is consistent.

Let me reconsider: do I need `lang="en"`? Yes, already there.

Let me reconsider the focus-visible outline color — I use #005fcc which is a strong blue. On white bg, that's fine for outline. Good.

Let me also double check the header button hover doesn't reduce contrast below 3:1. Hover bg #3d3d3d, white text:
#3d3d3d = 61/255 = 0.239. Linearize: ((0.239+0.055)/1.055)^2.4 = (0.294/1.055)^2.4 = (0.2787)^2.4.
ln(0.2787) = -1.2777, ×2.4 = -3.066, exp = 0.0466.
L = 0.0466.
Contrast = (1.0+0.05)/(0.0466+0.05) = 1.05/0.0966 = 10.87:1. ✓

Good.

Now let me write out the final CSS. Let me clean it up.

Actually, I realize I should double-check: the requirement says the sort buttons' click "goes back to page 1". And for filtering. And initial state. Let me also make sure that when I sort, the `buildFiltered` uses the current filter value (yes, it reads filterInput.value). Good.

One more: after sorting changes total pages, the prev/next buttons update. And if the current page exceeds new total, it clamps. Good.

Let me also think: should clicking "next" when there are 0 results do anything? state.total = 1, page

Time is up. Stop thinking and write the final answer now.