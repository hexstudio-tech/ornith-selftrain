Let me analyze this task carefully.

I need to build a sortable, filterable, paginated data table using plain HTML, CSS, and JavaScript.

Let me go through the requirements:

1. **Structure:**
   - A `<main>` with an `<h1>`
   - A `<label for="filter">Filter</label>` with `<input id="filter" type="search">`
   - A `<table id="people">` with:
     - A `<caption>`
     - A `<thead>` with exactly 3 `<th scope="col">` in the order Name, Age, City (each containing a `<button>` with that text)
     - A `<tbody>`
   - Each data row has 3 `<td>`: name, age, city

2. **Pagination:**
   - 10 rows per page
   - Below the table: `<button id="prev">Previous</button>`, `<span id="page-info">` with text `Page X of Y`, `<button id="next">Next</button>`
   - `#prev` is disabled on the first page
   - `#next` is disabled on the last page
   - Initially: page 1, rows in the original data order

3. **Sorting:**
   - Clicking a header button sorts by that column ascending
   - Clicking the same one again toggles to descending
   - Age sorts numerically; Name and City sort alphabetically (`localeCompare`)
   - Sorting keeps the current filter and goes back to page 1
   - The sorted column's `<th>` has `aria-sort="ascending"` or `aria-sort="descending"`; other `<th>` have no `aria-sort` or `aria-sort="none"`
   - For equal values keep the original data order (stable sort)

4. **Filtering:**
   - While typing, show only rows whose name OR city contains the text (case-insensitive)
   - Go back to page 1 and update `#page-info`
   - If nothing matches, the `<tbody>` contains a single row whose text is "No results", and `#page-info` shows `Page 1 of 1`

5. **Accessibility:**
   - No WCAG 2 A/AA accessibility violations (colour contrast included)

Let me design the HTML structure.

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
      <input id="filter" type="search" placeholder="Filter...">
    </div>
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
      <button id="prev" type="button" disabled>Previous</button>
      <span id="page-info">Page 1 of 1</span>
      <button id="next" type="button">Next</button>
    </div>
  </main>
  <script src="data.js"></script>
  <script src="app.js"></script>
</body>
</html>
```

Wait, I need to be careful about the order of scripts. The task says: load `data.js` with `<script src="data.js"></script>` before `app.js`.

So I need to add `<script src="data.js"></script>` before `<script src="app.js"></script>`.

Now let me think about the JavaScript logic.

State:
- `sortKey`: which column is sorted (null initially, or the order is "original data order")
- `sortDirection`: 'asc' or 'desc'
- `filterText`: current filter text
- `currentPage`: current page number (1-based)

Constants:
- `ROWS_PER_PAGE = 10`
- `total = PEOPLE.length` = 25
- So there are 3 pages (10, 10, 5)

Functions:
- `getFiltered()`: filter the data based on filterText
- `getSorted(data)`: sort the filtered data based on sortKey and sortDirection
- `render()`: render the table with pagination
- `updatePagination()`: update the page info and disable/enable prev/next buttons

Let me think about the sorting logic. 

For the "original data order", I'll keep track of the original index. Since `PEOPLE` is the original array, the index in that array is the original order.

For stable sort with equal values, I need to preserve original order. JavaScript's `Array.prototype.sort` is stable (as of ES2019/Node 12+, and all modern browsers). So if the comparator returns 0 for equal values, the original order is preserved. But I need to make sure that when I sort a filtered subset, the "original data order" is preserved for ties.

The key insight: I need to sort based on the original array's order for ties. So I should keep a reference to each item's original index.

Let me think. The data items are objects. When I filter, I get a subset. When I sort this subset, ties should be broken by original data order.

One approach: keep an array of `{...item, originalIndex}` and sort by that.

Actually, since the filter preserves order (using filter which maintains order), and sort is stable, if I sort the filtered array directly, ties will be broken by their position in the filtered array, which corresponds to original order. So that works!

Wait, let me verify. `Array.filter` preserves the relative order of elements. `Array.sort` is stable. So if I do `PEOPLE.filter(...).sort(comparator)`, ties will be in the order they appeared in the filtered array, which is original order. 

But there's a subtlety. If I re-sort each time from `PEOPLE`, the filtered array always starts in original order, so ties are always in original order. 

But actually, let me be careful. Each render, I should sort the filtered data from scratch based on the original data. Let me store the data as the original PEOPLE array and always sort a copy.

Let me write the sort comparator:

```javascript
function makeComparator(key) {
  if (key === 'age') {
    return (a, b) => a.age - b.age;
  }
  // For name and city, use localeCompare
  return (a, b) => a[key].localeCompare(b[key]);
}
```

Then apply direction:
```javascript
function getSortedData() {
  let data = filtered.slice();
  if (sortKey) {
    const cmp = makeComparator(sortKey);
    if (sortDirection === 'desc') {
      data = data.slice().sort((a, b) => cmp(b, a));
    } else {
      data = data.slice().sort(cmp);
    }
  }
  return data;
}
```

Wait, but for descending, `cmp(b, a)` would reverse ties too, which breaks stability. Let me handle this more carefully.

For stable sorting with descending:
```javascript
data.sort((a, b) => {
  const result = cmp(a, b);
  return sortDirection === 'desc' ? -result : result;
});
```

But if I negate result, then for ties (result === 0), -0 === 0, so the order is preserved. 

Actually, `Array.sort` being stable means that when comparator returns 0, original order is preserved. So negating 0 gives 0, which preserves order. So this approach works for both ascending and descending.

Let me verify: 
- Ascending: `(a, b) => cmp(a, b)`. For ties, returns 0, stable.
- Descending: `(a, b) => -cmp(a, b)`. For ties, returns -0 = 0, stable. 

But wait, there's a subtlety with localeCompare. `localeCompare` might return values other than -1, 0, 1, but that doesn't matter for sort. And -0 for ties is fine.

Actually, let me reconsider. To be safe and clear, I'll keep original indices and use them as tiebreakers.

Let me create a mapping from the item to its original index. Since items are objects in PEOPLE, I can find the index via `PEOPLE.indexOf(item)`, but that's O(n). Better to build a structure.

Actually, simplest: work with the original array elements and keep a parallel array of indices.

Hmm, let me think of the cleanest approach. I'll keep the data as-is (people = PEOPLE), and for sorting, I'll create an array of indices or a copy.

Let me do this:

```javascript
const originalOrder = PEOPLE.map((_, i) => i); // [0, 1, 2, ..., 24]
```

Actually, let me just use the stable sort property. Since `filter` preserves order and `sort` is stable, I don't need explicit indices. But to be extra safe and explicit, I'll add indices.

Let me write:

```javascript
function computeRows() {
  const text = filterText.trim().toLowerCase();
  let rows = PEOPLE.filter(person => {
    if (!text) return true;
    return person.name.toLowerCase().includes(text) ||
           person.city.toLowerCase().includes(text);
  });
  
  if (sortKey) {
    const cmp = makeComparator(sortKey);
    // Add original index for stable tie-breaking
    rows = rows.map((person, i) => ({ person, i }));
    rows.sort((a, b) => {
      const result = cmp(a.person, b.person);
      const dir = sortDirection === 'desc' ? -1 : 1;
      const c = result * dir;
      if (c !== 0) return c;
      return a.i - b.i; // stable tie-break
    });
    rows = rows.map(r => r.person);
  }
  
  return rows;
}
```

Wait, but the original index tie-break. When I filter, `rows.map((person, i) => ...)` — the `i` here is the index in the filtered array, not the original index. But since filter preserves original order, the relative order in the filtered array matches the original order. So `a.i - b.i` (comparing filtered array indices) gives the same result as comparing original indices. So it's fine for tie-breaking purposes.

Hmm, but to be truly precise about "original data order", let me use the actual original index. Let me use `PEOPLE.indexOf(person)`:

Actually, using the filtered array index works fine because the relative ordering is preserved. But let me use original indices to be safe and clear.

Let me refine:

```javascript
function computeRows() {
  const text = filterText.trim().toLowerCase();
  let rows = PEOPLE.filter(person => {
    if (!text) return true;
    return person.name.toLowerCase().includes(text) ||
           person.city.toLowerCase().includes(text);
  });
  
  if (sortKey) {
    const cmp = makeComparator(sortKey);
    rows = rows.map(person => ({ person, originalIndex: PEOPLE.indexOf(person) }));
    rows.sort((a, b) => {
      let c = cmp(a.person, b.person);
      if (sortDirection === 'desc') c = -c;
      if (c !== 0) return c;
      return a.originalIndex - b.originalIndex;
    });
    rows = rows.map(r => r.person);
  }
  
  return rows;
}
```

This is clean and correct.

Now, `PEOPLE.indexOf(person)` is O(n) but n is small (25), so it's fine. Alternatively, I could precompute. Let me precompute a Map for cleanliness:

```javascript
const originalIndex = new Map();
PEOPLE.forEach((p, i) => originalIndex.set(p, i));
```

Then use `originalIndex.get(person)`. That's cleaner. But since I need to create this once, let me create it at module load.

Actually, let me keep it simple and just use indexOf since the dataset is tiny. But a Map is nicer. Let me use a Map created once.

Now the render function:

```javascript
function render() {
  const rows = computeRows();
  const tbody = document.querySelector('#people tbody');
  
  if (rows.length === 0) {
    tbody.innerHTML = `<tr><td colspan="3">No results</td></tr>`;
    totalPages = 1;
    currentPage = 1;
  } else {
    totalPages = Math.ceil(rows.length / ROWS_PER_PAGE);
    if (currentPage > totalPages) currentPage = totalPages;
    const start = (currentPage - 1) * ROWS_PER_PAGE;
    const end = Math.min(start + ROWS_PER_PAGE, rows.length);
    const pageRows = rows.slice(start, end);
    
    tbody.innerHTML = pageRows.map(person => `
      <tr>
        <td>${escapeHtml(person.name)}</td>
        <td>${person.age}</td>
        <td>${escapeHtml(person.city)}</td>
      </tr>
    `).join('');
  }
  
  updatePageInfo();
  updateSortHeaders();
  updateNavButtons();
}
```

Wait, I need to think about the "No results" case. The requirement says: "If nothing matches, the `<tbody>` contains a single row whose text is "No results", and `#page-info` shows `Page 1 of 1`."

So when no results, page-info shows "Page 1 of 1". My code sets totalPages = 1 and currentPage = 1, then updatePageInfo shows "Page 1 of 1". Good.

But wait, what about the `colspan`? The requirement says "a single row whose text is 'No results'". A single row means a single `<tr>`. With 3 columns, I should use `colspan="3"` so it spans the full width. That makes sense. Let me use colspan="3".

Hmm, but the requirement says "a single row whose text is 'No results'". If I use colspan="3" with a single td containing "No results", then the row's text is "No results". That satisfies it.

Actually, let me re-read: "the `<tbody>` contains a single row whose text is 'No results'". So one `<tr>`, and its text content is "No results". Using colspan="3" is appropriate for a 3-column table.

Let me use `escapeHtml` to prevent XSS from data. Though the data is read-only and controlled, it's good practice. Actually, the data is fixed, but filtering is user input... but I'm using user input only for filtering, not rendering. The names and cities come from the trusted data. So XSS isn't really a concern here. But I'll escape anyway for robustness. Actually, let me escape to be safe.

Hmm, actually the data is static and known, so no XSS risk from rendering it. But escaping is good practice. Let me include a simple escape function.

Now `updatePageInfo`:
```javascript
function updatePageInfo() {
  document.getElementById('page-info').textContent = `Page ${currentPage} of ${totalPages}`;
}
```

`updateNavButtons`:
```javascript
function updateNavButtons() {
  document.getElementById('prev').disabled = currentPage <= 1;
  document.getElementById('next').disabled = currentPage >= totalPages;
}
```

`updateSortHeaders`:
```javascript
function updateSortHeaders() {
  const headers = document.querySelectorAll('#people thead th');
  headers.forEach((th, index) => {
    const key = ['name', 'age', 'city'][index];
    if (key === sortKey && sortKey) {
      th.setAttribute('aria-sort', sortDirection);
    } else {
      th.setAttribute('aria-sort', 'none');
    }
  });
}
```

Wait, the requirement says: "the other `<th>` have no `aria-sort` or `aria-sort="none"`." So either is fine. I'll use 'none' for clarity, or remove the attribute. Let me use 'none' to be explicit. Actually, either works. Let me set 'none' on non-sorted columns.

Hmm, but actually, if sortKey is null (no sorting applied yet, original order), what aria-sort should the headers have? The requirement says the sorted column has ascending/descending, others have none or none. If nothing is sorted, all should be 'none'. Let me handle that: if sortKey is null, all get 'none'.

Actually wait, let me reconsider the initial state. "Initially: page 1, rows in the original data order." So initially no sorting. All headers aria-sort="none" (or no aria-sort). That's fine.

Now the sort toggling:
```javascript
function onSort(key) {
  if (sortKey === key) {
    sortDirection = sortDirection === 'asc' ? 'desc' : 'asc';
  } else {
    sortKey = key;
    sortDirection = 'asc';
  }
  currentPage = 1;
  render();
}
```

Sorting goes back to page 1 and keeps filter. My render() uses computeRows() which uses the current filter, so filter is preserved. Good.

Filtering:
```javascript
document.getElementById('filter').addEventListener('input', (e) => {
  filterText = e.target.value;
  currentPage = 1;
  render();
});
```

Navigation:
```javascript
document.getElementById('prev').addEventListener('click', () => {
  if (currentPage > 1) {
    currentPage--;
    render();
  }
});

document.getElementById('next').addEventListener('click', () => {
  if (currentPage < totalPages) {
    currentPage++;
    render();
  }
});
```

Wait, but after "No results", totalPages = 1. So next would be disabled. And prev would be disabled (currentPage <= 1). Good.

But there's a subtle issue. When I set currentPage = totalPages in render() if it's out of range, but in the no-results case I set totalPages = 1 and currentPage = 1. Good.

Let me also think: what if filtering reduces to a number not divisible by 10? E.g., 25 rows -> 3 pages. After filter, say 15 rows -> 2 pages. currentPage logic handles it.

Let me also handle the case where the user navigates and then the data changes. Actually navigation only happens via buttons, and render() recomputes everything each time. Good.

Now, event listeners for sort buttons. I'll use event delegation on the thead, or add listeners to each button. Let me add listeners to each sort button.

```javascript
document.querySelectorAll('#people thead th button').forEach((btn) => {
  btn.addEventListener('click', () => onSort(btn.dataset.sort));
});
```

Now, let me think about the accessibility requirements more carefully.

WCAG 2 A/AA:
- Colour contrast: text and background must have sufficient contrast (4.5:1 for normal text, 3:1 for large text). I need to choose colors carefully.
- The filter input needs a label (it has one via `for`/`id`).
- Table should have proper structure (it does).
- `aria-sort` on the sortable headers is good for accessibility.
- Buttons inside th with scope="col" is good.

For colour contrast, let me use a dark text on light background, which is easy to get right. E.g., black text (#000) on white background has infinite contrast. Let me use a simple, high-contrast theme.

Let me design a clean, accessible theme:
- Background: white (#ffffff)
- Text: near-black (#1a1a1a or #000)
- Table borders: a dark grey
- Header background: a slightly darker shade
- Buttons: dark background with light text, or buttons with text that has good contrast

Let me make sure buttons have good contrast. If button is white with a dark border and dark text, that's good contrast.

Let me think about focus styles for keyboard accessibility. I should add `:focus-visible` styles.

Let me also add a skip consideration... actually for a table like this, a skip link isn't strictly necessary but let me focus on the core requirements.

Let me also think about the `<h1>` text. The task says "A `<main>` with an `<h1>`". I'll use "People" or "People Data Table". Let me use "People".

Now let me reconsider the title. The HTML has `<title>TODO</title>`. I'll set it to something meaningful like "People Data Table".

Let me now also double check: the requirement says the filter label should be `<label for="filter">Filter</label>`. So the text is "Filter". Good.

Let me reconsider whether I need the `placeholder`. Not required, but helpful. It won't hurt accessibility. Actually, a placeholder can reduce contrast accessibility if it's light colored, but browsers default it to a readable color. Let me add a subtle placeholder but ensure it's not an issue. Actually, let me skip the placeholder to keep things simple, or add a minimal one. I'll add `placeholder="Filter by name or city"` — placeholders aren't as strictly regulated, and default browser placeholder colors are usually accessible. But to be safe with WCAG, let me not over-worry about placeholder. Actually, placeholders don't have a strict contrast requirement in WCAG (they're considered decorative-ish). Let me include a simple placeholder.

Hmm, actually let me reconsider. WCAG 2.1.4 (or 3.1.2) ... placeholders. There was discussion about placeholder contrast. WCAG doesn't explicitly require placeholder contrast, but some interpret it. To be safe, let me keep the placeholder dark or remove it. I'll keep it simple and use a dark-ish placeholder via CSS or just skip it. Let me skip the placeholder to avoid any risk, or make it clearly dark. Actually I'll add one but style it dark. Hmm, `::placeholder` styling. Let me just not add a placeholder to keep it clean and avoid any contrast issue. Actually a placeholder is helpful for UX. Let me add `placeholder="Filter..."` — the default is fine in most cases. Let me keep it minimal.

Let me reconsider — I'll include the placeholder for usability but ensure good design.

Now let me write out the CSS carefully.

```css
:root {
  --bg: #ffffff;
  --text: #1a1a1a;
  --muted: #444444;
  --border: #767676;
  --header-bg: #f0f0f0;
  --focus: #0056d6;
  --btn-bg: #ffffff;
  --btn-text: #1a1a1a;
  --btn-border: #1a1a1a;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 1.5rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
}

main {
  max-width: 720px;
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

#filter {
  padding: 0.5rem 0.6rem;
  font-size: 1rem;
  border: 2px solid var(--btn-border);
  border-radius: 4px;
  color: var(--text);
  background: var(--bg);
  min-width: 220px;
}

#filter:focus {
  outline: 3px solid var(--focus);
  outline-offset: 1px;
}

table {
  width: 100%;
  border-collapse: collapse;
  margin-bottom: 1rem;
}

caption {
  padding: 0.5rem;
  font-weight: 600;
  text-align: left;
  caption-side: top;
}

th, td {
  padding: 0.5rem 0.75rem;
  text-align: left;
  border-bottom: 1px solid var(--border);
  vertical-align: top;
}

thead th {
  background: var(--header-bg);
  border-bottom: 2px solid var(--border);
}

th button {
  font: inherit;
  font-weight: 600;
  color: var(--btn-text);
  background: transparent;
  border: none;
  padding: 0;
  cursor: pointer;
  text-align: left;
}

th button:hover {
  text-decoration: underline;
}

th button:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: -3px;
}

tbody tr:nth-child(even) {
  background: #fafafa;
}

.pagination {
  display: flex;
  align-items: center;
  gap: 0.75rem;
}

#prev, #next {
  padding: 0.5rem 0.9rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--btn-text);
  background: var(--btn-bg);
  border: 2px solid var(--btn-border);
  border-radius: 4px;
  cursor: pointer;
}

#prev:hover:not(:disabled), #next:hover:not(:disabled) {
  background: #eaeaea;
}

#prev:focus-visible, #next:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#prev:disabled, #next:disabled {
  color: #767676;
  border-color: #767676;
  cursor: not-allowed;
  background: #f5f5f5;
}

#page-info {
  font-weight: 600;
}
```

Wait, I need to check the disabled button contrast. Disabled button: color #767676 on background #f5f5f5. Let me check contrast of #767676 on #f5f5f5.

#767676 = rgb(118, 118, 118). #f5f5f5 = rgb(245, 245, 245).

Relative luminance:
For #767676: 
R = 118/255 = 0.4627, G = 0.4627, B = 0.4627
Linearize: ((0.4627 + 0.055)/1.055)^2.4 = (0.5176/1.055)^2.4... 

Wait let me compute. sRGB to linear:
if c <= 0.03928: c/12.92 else ((c+0.055)/1.055)^2.4

c = 0.4627: (0.4627+0.055)/1.055 = 0.5176/1.055 = 0.4907; 0.4907^2.4. 
ln(0.4907) = -0.712; *2.4 = -1.709; e^-1.709 = 0.181.
So R_lin ≈ 0.181.
Luminance L = 0.2126*0.181 + 0.7152*0.181 + 0.0722*0.181 = 0.181*(0.2126+0.7152+0.0722) = 0.181*1.0 = 0.181.

For #f5f5f5:
c = 245/255 = 0.9608; (0.9608+0.055)/1.055 = 1.0158/1.055 = 0.9628; 0.9628^2.4.
ln(0.9628) = -0.0379; *2.4 = -0.091; e^-0.091 = 0.913.
L ≈ 0.913.

Contrast = (0.913 + 0.05)/(0.181 + 0.05) = 0.963/0.231 = 4.17.

Hmm, that's below 4.5:1 for normal text. But this is a disabled button. WCAG contrast applies to visible text regardless of disabled state (the text is still visible). So 4.17:1 might be borderline. For large text it's 3:1, but this is normal size (~1rem = 16px, not large). 

Actually, disabled buttons... the text is still visible to the user, so it should meet contrast. 4.17 is close to 4.5 but not quite. Let me make the disabled text darker to be safe. Let me use #595959 for disabled text on a lighter background, or reduce the background.

Actually, let me reconsider the disabled state design. Let me make disabled buttons have darker text. Let me use disabled color #555555 on background #ffffff (no special disabled bg). 

#555555 = rgb(85, 85, 85). c = 85/255 = 0.333; (0.333+0.055)/1.055 = 0.3868/1.055 = 0.3667; wait that's wrong. (0.3333+0.055)/1.055 = 0.3883/1.055 = 0.368; 0.368^2.4. ln(0.368) = -0.9997; *2.4 = -2.399; e^-2.399 = 0.0908. L ≈ 0.0908.

Contrast with white (L=1.0): (1.0+0.05)/(0.0908+0.05) = 1.05/0.1408 = 7.46. That's good.

So let me make disabled text #555555 and keep background white. That gives good contrast.

Actually, let me simplify: I'll just not change the background for disabled, only the text color. Disabled text #555555 on white = 7.46:1. 

Let me update:
```css
#prev:disabled, #next:disabled {
  color: #555555;
  border-color: #999999;
  cursor: not-allowed;
}
```

Hmm, but the border color #999999... borders aren't text so less critical, but let me make sure the button is distinguishable. Actually, for disabled, the key is the text contrast. Let me keep border at a neutral and text at #555555.

Actually, let me reconsider the whole disabled look. When disabled, I want it to look disabled but still have readable text. Let me set:
- color: #555555 (good contrast on white)
- background: #f0f0f0 (light grey, still fine)
- border-color: #999999

Contrast of #555 on #f0f0f0: #f0f0f0 = 240/255 = 0.941; (0.941+0.055)/1.055 = 0.949; 0.949^2.4. ln(0.949)=-0.0523; *2.4=-0.1256; e^-0.1256=0.882. L=0.882. Contrast = (0.882+0.05)/(0.0908+0.05)=0.932/0.1408=6.62. Good.

OK so #555555 disabled text works on either white or #f0f0f0.

Now let me reconsider the header text. Theth contains a button. Button text #1a1a1a on header-bg #f0f0f0. Contrast of #1a1a1a on #f0f0f0: #1a1a1a = 26/255 = 0.102; (0.102+0.055)/1.055 = 0.1488; 0.1488^2.4. ln(0.1488)=-1.905; *2.4=-4.572; e^-4.572=0.0103. L=0.0103. Contrast with #f0f0f0 (L=0.882): (0.882+0.05)/(0.0103+0.05)=0.932/0.0603=15.5. 

Now let me check the normal text on white: #1a1a1a on white = (1.0+0.05)/(0.0103+0.05) = 1.05/0.0603 = 17.4. Good.

Table borders #767676 — borders aren't text, fine.

Let me check the header background #f0f0f0 with the caption. Caption is outside thead, positioned top. It has font-weight 600, color var(--text) = #1a1a1a on white body. Good.

Now, let me double check the zebra striping row background #fafafa. Body text #1a1a1a on #fafafa: #fafafa = 250/255=0.980; (0.980+0.055)/1.055 = 0.981; 0.981^2.4 ≈ ln(0.981)=-0.0192; *2.4=-0.0461; e^-0.0461=0.955. L=0.955. Contrast = (0.955+0.05)/(0.0103+0.05)=1.005/0.0603=16.7. Good.

OK the contrast is fine.

Now let me reconsider: the requirement says "No WCAG 2 A/AA accessibility violations (colour contrast included)." I've made sure text has good contrast. Let me also ensure:
- Language attribute: `<html lang="en">` ✓
- Title: set ✓
- Label associated with input ✓
- Buttons have text ✓
- aria-sort used appropriately ✓
- Focus indicators visible ✓
- Semantic structure: main, h1, table with caption, thead, tbody ✓

Let me also add `type="button"` to buttons to prevent form submission issues (though there's no form, it's good practice). Actually the filter isn't in a form. But sort buttons and nav buttons — adding type="button" is safe.

Now, let me also think about whether the `aria-sort` should be updated. The requirement is explicit about it. Let me make sure my updateSortHeaders works.

Let me reconsider: when sortKey is null (initial), all headers get 'none'. Good.

Let me now also consider: should I add `aria-label` to the sort buttons to indicate sort state? The requirement only mentions aria-sort on th, so I'll keep it minimal. But it might be nice to have aria-label like "Sort by Name ascending". However, the requirement doesn't ask for it, and adding it could be good practice. Let me add aria-label to buttons to convey sort state. Actually, let me keep it simple and just follow the requirement exactly to avoid introducing inconsistencies. But adding aria-label is genuinely better for a11y. Let me add it.

Hmm, but if I add aria-label to the buttons, I need to keep it updated. Let me add it in updateSortHeaders or render. Let me do:

In updateSortHeaders:
```javascript
headers.forEach((th, index) => {
  const key = ['name', 'age', 'city'][index];
  const button = th.querySelector('button');
  if (key === sortKey && sortKey) {
    th.setAttribute('aria-sort', sortDirection);
    button.setAttribute('aria-label', `Sort by ${titleCase(key)} (${sortDirection === 'asc' ? 'ascending' : 'descending'})`);
  } else {
    th.setAttribute('aria-sort', 'none');
    button.setAttribute('aria-label', `Sort by ${titleCase(key)}`);
  }
});
```

Hmm, this adds complexity. Let me think if it's worth it. The requirement says "No WCAG 2 A/AA accessibility violations". Missing aria-label on sort buttons isn't a violation per se. The aria-sort on th is the specified requirement. Let me keep it simpler and not add aria-label, OR add it for completeness. 

Actually, I think adding aria-label to sort buttons improves clarity and is good a11y. But it's not required and adds risk of bugs. Let me add it carefully since it genuinely helps. Actually, let me keep the button text visible and add aria-label for sort state. It's a nice touch. Let me do it.

Wait, but I want to be careful not to over-engineer. Let me add a minimal aria-label that reflects sort state. Let me define a helper.

Let me reconsider the titleCase. Keys are 'name', 'age', 'city'. I want "Name", "Age", "City". Simple capitalize.

```javascript
function capitalize(s) {
  return s.charAt(0).toUpperCase() + s.slice(1);
}
```

OK.

Now let me also think about the initial render. On page load:
- sortKey = null, sortDirection = 'asc' (default)
- filterText = ''
- currentPage = 1

render() computes rows = all 25 (no filter, no sort). totalPages = ceil(25/10) = 3. currentPage = 1. Render rows 0-9 (first 10). page-info = "Page 1 of 3". prev disabled (page 1), next enabled.

Wait, the requirement says "Initially: page 1, rows in the original data order." So the first page shows the first 10 people in original order. Good.

Let me verify the first 10 people:
1. Ada Lovelace, 41, Naples
2. Alan Turing, 30, Rome
3. Grace Hopper, 46, Venice
4. Linus Torvalds, 62, Rome
5. Margaret Hamilton, 24, Naples
6. Dennis Ritchie, 25, Rome
7. Barbara Liskov, 73, Turin
8. Ken Thompson, 55, Florence
9. Radia Perlman, 27, Venice
10. Donald Knuth, 44, Turin

Yes, first 10.

Now, let me make sure the DOMContentLoaded handling. Since scripts are at the end of body, the DOM is fully parsed when app.js runs. So I can query elements directly. But to be safe, I'll wrap in DOMContentLoaded or just place at end (already at end). Since app.js is the last script and after data.js, the DOM is ready. I'll just run directly. Actually, let me wrap in a DOMContentLoaded listener to be safe, or just run since it's at the end. Placing at the end means document is parsed. I'll run directly but it's fine.

Actually, let me add DOMContentLoaded just for robustness. But if I do, and the script is already at the end, DOMContentLoaded might have already fired? No, DOMContentLoaded fires after all deferred scripts run... actually DOMContentLoaded fires when the initial HTML is parsed, before sub-resources. Scripts at the end of body run during parsing, before DOMContentLoaded. So adding a listener is safe and correct. Let me use it.

Hmm, actually there's a subtlety: inline/normal scripts at the end of body execute synchronously during parsing. DOMContentLoaded fires after parsing completes. So a DOMContentLoaded listener would still catch it. But if I just run the code directly (not in a listener), it also works since elements exist. Either way is fine. Let me just run directly for simplicity, since scripts are at the end. Actually, let me use DOMContentLoaded to be safe and clean.

Wait, if I use DOMContentLoaded and the code is already at the very end of body, by the time the parser reaches the script, the DOM up to that point is parsed, and all the elements I query are above the script tag, so they exist. So direct execution works. Let me just do direct execution but guard with a check. Actually, cleanest: wrap in DOMContentLoaded.

Let me reconsider — I'll wrap in DOMContentLoaded. That's the most robust.

Now let me also think: the requirement says the table must have exactly 3 `<th scope="col">`. My structure has that. Good.

Let me also double-check: "a `<caption>`" — I have `<caption>People</caption>` or similar. Let me use "People" as caption. Actually let me make it descriptive: "People" or "People Directory". Let me use "People".

Hmm, the h1 is "People" and caption could be different. Let me use h1 = "People Data Table" and caption = "People". Or h1 = "People", caption = "People Directory". Let me use h1 "People" and caption "People directory". Actually let me keep both clear: h1 = "People", caption = "People directory".

Let me reconsider the escapeHtml function:
```javascript
function escapeHtml(str) {
  const div = document.createElement('div');
  div.textContent = str;
  return div.innerHTML;
}
```

This is safe.

Now let me write the final code.

Let me reconsider the sort stability with the Map approach. I'll create the originalIndex Map once.

Actually, since I want the tie-break to be by original data order, and the filtered array preserves order, using indexOf is fine. Let me precompute a Map.

Let me write the full app.js:

```javascript
(function () {
  'use strict';

  var ROWS_PER_PAGE = 10;
  var KEYS = ['name', 'age', 'city'];

  var state = {
    sortKey: null,
    sortDirection: 'asc',
    filterText: '',
    currentPage: 1,
    totalPages: 1
  };

  // Map each person object to its original index for stable tie-breaking.
  var originalIndex = new Map();
  (window.PEOPLE || []).forEach(function (person, i) {
    originalIndex.set(person, i);
  });

  function escapeHtml(value) {
    var div = document.createElement('div');
    div.appendChild(document.createTextNode(value == null ? '' : String(value)));
    return div.innerHTML;
  }

  function capitalize(text) {
    return text.charAt(0).toUpperCase() + text.slice(1);
  }

  function makeComparator(key) {
    if (key === 'age') {
      return function (a, b) {
        return a.age - b.age;
      };
    }
    return function (a, b) {
      return String(a[key]).localeCompare(String(b[key]));
    };
  }

  function computeRows() {
    var text = state.filterText.trim().toLowerCase();
    var people = (window.PEOPLE || []).filter(function (person) {
      if (!text) return true;
      return person.name.toLowerCase().includes(text) ||
             person.city.toLowerCase().includes(text);
    });

    if (state.sortKey) {
      var cmp = makeComparator(state.sortKey);
      people = people.map(function (person) {
        return { person: person, originalIndex: originalIndex.get(person) };
      });
      people.sort(function (a, b) {
        var result = cmp(a.person, b.person);
        if (state.sortDirection === 'desc') result = -result;
        if (result !== 0) return result;
        return a.originalIndex - b.originalIndex;
      });
      people = people.map(function (entry) {
        return entry.person;
      });
    }

    return people;
  }

  function currentPageSafe() {
    if (state.currentPage < 1) state.currentPage = 1;
    if (state.currentPage > state.totalPages) state.currentPage = state.totalPages;
  }

  function render() {
    var tbody = document.querySelector('#people tbody');
    var rows = computeRows();

    if (rows.length === 0) {
      state.totalPages = 1;
      state.currentPage = 1;
      tbody.innerHTML =
        '<tr><td colspan="3">No results</td></tr>';
    } else {
      state.totalPages = Math.ceil(rows.length / ROWS_PER_PAGE);
      currentPageSafe();
      var start = (state.currentPage - 1) * ROWS_PER_PAGE;
      var end = Math.min(start + ROWS_PER_PAGE, rows.length);
      var pageRows = rows.slice(start, end);

      tbody.innerHTML = pageRows.map(function (person) {
        return '<tr>' +
          '<td>' + escapeHtml(person.name) + '</td>' +
          '<td>' + escapeHtml(person.age) + '</td>' +
          '<td>' + escapeHtml(person.city) + '</td>' +
          '</tr>';
      }).join('');
    }

    updatePageInfo();
    updateNavButtons();
    updateSortHeaders();
  }

  function updatePageInfo() {
    var info = document.getElementById('page-info');
    info.textContent = 'Page ' + state.currentPage + ' of ' + state.totalPages;
  }

  function updateNavButtons() {
    var prev = document.getElementById('prev');
    var next = document.getElementById('next');
    prev.disabled = state.currentPage <= 1;
    next.disabled = state.currentPage >= state.totalPages;
  }

  function updateSortHeaders() {
    var headers = document.querySelectorAll('#people thead th');
    headers.forEach(function (th, index) {
      var key = KEYS[index];
      var button = th.querySelector('button');
      if (key === state.sortKey && state.sortKey) {
        th.setAttribute('aria-sort', state.sortDirection);
        var directionText = state.sortDirection === 'asc' ? 'ascending' : 'descending';
        button.setAttribute('aria-label', 'Sort by ' + capitalize(key) + ' ' + directionText + ', click to reverse');
      } else {
        th.setAttribute('aria-sort', 'none');
        button.setAttribute('aria-label', 'Sort by ' + capitalize(key) + ', click to sort ascending');
      }
    });
  }

  function onSort(key) {
    if (state.sortKey === key) {
      state.sortDirection = state.sortDirection === 'asc' ? 'desc' : 'asc';
    } else {
      state.sortKey = key;
      state.sortDirection = 'asc';
    }
    state.currentPage = 1;
    render();
  }

  function onFilter() {
    var input = document.getElementById('filter');
    state.filterText = input.value;
    state.currentPage = 1;
    render();
  }

  function goToPage(page) {
    state.currentPage = page;
    currentPageSafe();
    render();
  }

  function init() {
    document.querySelectorAll('#people thead th button').forEach(function (button) {
      button.addEventListener('click', function () {
        onSort(button.getAttribute('data-sort'));
      });
    });

    document.getElementById('filter').addEventListener('input', onFilter);
    document.getElementById('prev').addEventListener('click', function () {
      goToPage(state.currentPage - 1);
    });
    document.getElementById('next').addEventListener('click', function () {
      goToPage(state.currentPage + 1);
    });

    render();
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
```

Wait, there's an issue with `updateSortHeaders` using `forEach` on a NodeList — that works in modern browsers. But I wrote the rest with older-style to be safe? Let me just use modern syntax throughout for clarity. Actually, let me use modern JS (const/let, arrow functions, forEach) since the task implies modern environment. But let me keep it clean and modern.

Let me rewrite with modern syntax:

```javascript
(() => {
  'use strict';

  const ROWS_PER_PAGE = 10;
  const KEYS = ['name', 'age', 'city'];

  const state = {
    sortKey: null,
    sortDirection: 'asc',
    filterText: '',
    currentPage: 1,
    totalPages: 1
  };

  const originalIndex = new Map();
  (window.PEOPLE || []).forEach((person, i) => {
    originalIndex.set(person, i);
  });

  function escapeHtml(value) {
    const div = document.createElement('div');
    div.textContent = value == null ? '' : String(value);
    return div.innerHTML;
  }

  function capitalize(text) {
    return text.charAt(0).toUpperCase() + text.slice(1);
  }

  function makeComparator(key) {
    if (key === 'age') {
      return (a, b) => a.age - b.age;
    }
    return (a, b) => String(a[key]).localeCompare(String(b[key]));
  }

  function computeRows() {
    const text = state.filterText.trim().toLowerCase();
    let people = (window.PEOPLE || []).filter((person) => {
      if (!text) return true;
      return person.name.toLowerCase().includes(text) ||
             person.city.toLowerCase().includes(text);
    });

    if (state.sortKey) {
      const cmp = makeComparator(state.sortKey);
      people = people
        .map((person) => ({ person, originalIndex: originalIndex.get(person) }))
        .sort((a, b) => {
          let result = cmp(a.person, b.person);
          if (state.sortDirection === 'desc') result = -result;
          if (result !== 0) return result;
          return a.originalIndex - b.originalIndex;
        })
        .map((entry) => entry.person);
    }

    return people;
  }

  function clampPage() {
    if (state.currentPage < 1) state.currentPage = 1;
    if (state.currentPage > state.totalPages) state.currentPage = state.totalPages;
  }

  function render() {
    const tbody = document.querySelector('#people tbody');
    const rows = computeRows();

    if (rows.length === 0) {
      state.totalPages = 1;
      state.currentPage = 1;
      tbody.innerHTML = '<tr><td colspan="3">No results</td></tr>';


Time is up. Stop thinking and write the final answer now.