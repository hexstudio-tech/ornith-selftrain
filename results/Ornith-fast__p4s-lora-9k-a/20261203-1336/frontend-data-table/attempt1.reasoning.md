Let me build this step by step.

I need to create three files:
1. `index.html` - the HTML structure
2. `style.css` - the styling
3. `app.js` - the JavaScript logic

Let me think about the requirements carefully.

**Requirement 1: HTML structure**
- A `<main>` with:
  - An `<h1>`
  - A `<label for="filter">Filter</label>` with `<input id="filter" type="search">`
  - A `<table id="people">` with:
    - A `<caption>`
    - A `<thead>` with exactly 3 `<th scope="col">` in order Name, Age, City (each containing a `<button>` with that text)
    - A `<tbody>`
  - Each data row has 3 `<td>`: name, age, city

**Requirement 2: Pagination**
- 10 rows per page
- Below the table: `<button id="prev">Previous</button>`, `<span id="page-info">` with text `Page X of Y`, `<button id="next">Next</button>`
- `#prev` disabled on first page, `#next` disabled on last page
- Initially: page 1, rows in original data order

**Requirement 3: Sorting**
- Clicking a header button sorts by that column ascending
- Clicking the same one again toggles to descending
- Age sorts numerically; Name and City sort alphabetically (`localeCompare`)
- Sorting keeps current filter and goes back to page 1
- The sorted column's `<th>` has `aria-sort="ascending"` or `aria-sort="descending"`; other `<th>` have no `aria-sort` or `aria-sort="none"`
- For equal values, keep original data order (stable sort)

**Requirement 4: Filtering**
- While typing, show only rows whose name OR city contains the text (case-insensitive)
- Go back to page 1 and update `#page-info`
- If nothing matches, `<tbody>` contains a single row whose text is "No results", and `#page-info` shows `Page 1 of 1`

**Requirement 5: Accessibility**
- No WCAG 2 A/AA accessibility violations (colour contrast included)

Let me start with the HTML.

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
    <input id="filter" type="search" placeholder="Filter...">
    <table id="people">
      <caption>People list</caption>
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

Now let me think about the JavaScript logic.

State:
- `currentPage`: current page number (1-indexed)
- `sortColumn`: which column is sorted ('name', 'age', 'city', or null)
- `sortDirection`: 'ascending' or 'descending'
- `filterText`: current filter text

Data:
- `window.PEOPLE`: the array of people

Functions:
- `getFilteredData()`: filter the data based on filterText
- `getSortedData(filtered)`: sort the filtered data
- `render()`: render the table with pagination
- `updatePageInfo()`: update the page info text
- `toggleSort(column)`: handle sorting toggle
- `handleFilter()`: handle filter input

Let me write the JavaScript.

```javascript
(function () {
  'use strict';

  const ROWS_PER_PAGE = 10;
  const PEOPLE = window.PEOPLE || [];

  // State
  let currentPage = 1;
  let sortColumn = null;
  let sortDirection = 'ascending';

  // DOM references
  const table = document.getElementById('people');
  const tbody = table.querySelector('tbody');
  const filterInput = document.getElementById('filter');
  const pageInfo = document.getElementById('page-info');
  const prevButton = document.getElementById('prev');
  const nextButton = document.getElementById('next');
  const headerButtons = Array.from(table.querySelectorAll('thead button'));

  // Keep track of original order for stable sort
  const originalOrder = PEOPLE.map((_, index) => index);

  function getFilteredData() {
    const text = filterInput.value.trim().toLowerCase();
    if (!text) {
      return PEOPLE.map((person, index) => ({ person, index }));
    }
    return PEOPLE.filter((person) => {
      const name = person.name.toLowerCase();
      const city = person.city.toLowerCase();
      return name.includes(text) || city.includes(text);
    }).map((person, index) => ({ person, index }));
  }

  function getSortedData(filtered) {
    if (!sortColumn) {
      return filtered;
    }
    const direction = sortDirection === 'ascending' ? 1 : -1;
    const sorted = filtered.slice().sort((a, b) => {
      let comparison;
      if (sortColumn === 'age') {
        comparison = a.person.age - b.person.age;
      } else {
        comparison = a.person[sortColumn].localeCompare(b.person[sortColumn]);
      }
      if (comparison !== 0) {
        return comparison * direction;
      }
      // Stable sort: keep original order
      return a.index - b.index;
    });
    return sorted;
  }

  function render() {
    const filtered = getFilteredData();
    const sorted = getSortedData(filtered);
    const totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));

    // Ensure current page is valid
    if (currentPage > totalPages) {
      currentPage = totalPages;
    }
    if (currentPage < 1) {
      currentPage = 1;
    }

    const start = (currentPage - 1) * ROWS_PER_PAGE;
    const pageData = sorted.slice(start, start + ROWS_PER_PAGE);

    // Render rows
    tbody.innerHTML = '';
    if (pageData.length === 0) {
      const row = document.createElement('tr');
      const cell = document.createElement('td');
      cell.setAttribute('colspan', '3');
      cell.textContent = 'No results';
      row.appendChild(cell);
      tbody.appendChild(row);
    } else {
      for (const { person } of pageData) {
        const row = document.createElement('tr');
        const nameCell = document.createElement('td');
        nameCell.textContent = person.name;
        const ageCell = document.createElement('td');
        ageCell.textContent = String(person.age);
        const cityCell = document.createElement('td');
        cityCell.textContent = person.city;
        row.appendChild(nameCell);
        row.appendChild(ageCell);
        row.appendChild(cityCell);
        tbody.appendChild(row);
      }
    }

    // Update page info
    pageInfo.textContent = `Page ${currentPage} of ${totalPages}`;

    // Update button states
    prevButton.disabled = currentPage <= 1;
    nextButton.disabled = currentPage >= totalPages;

    // Update aria-sort
    updateAriaSort();
  }

  function updateAriaSort() {
    headerButtons.forEach((button) => {
      const column = button.getAttribute('data-sort');
      if (column === sortColumn) {
        button.parentElement.setAttribute('aria-sort', sortDirection);
      } else {
        button.parentElement.removeAttribute('aria-sort');
      }
    });
  }

  function toggleSort(column) {
    if (sortColumn === column) {
      sortDirection = sortDirection === 'ascending' ? 'descending' : 'ascending';
    } else {
      sortColumn = column;
      sortDirection = 'ascending';
    }
    currentPage = 1;
    render();
  }

  function handleFilter() {
    currentPage = 1;
    render();
  }

  function goToPage(page) {
    currentPage = page;
    render();
  }

  // Event listeners
  headerButtons.forEach((button) => {
    button.addEventListener('click', () => {
      toggleSort(button.getAttribute('data-sort'));
    });
  });

  filterInput.addEventListener('input', handleFilter);
  prevButton.addEventListener('click', () => goToPage(currentPage - 1));
  nextButton.addEventListener('click', () => goToPage(currentPage + 1));

  // Initial render
  render();
})();
```

Wait, let me reconsider the stable sort. The requirement says "For equal values (e.g. same city) keep the original data order (stable sort)."

My approach uses `a.index - b.index` for equal values, where `index` is the original index in `PEOPLE`. This ensures stable sorting. Good.

But wait, there's a subtle issue. When I filter, I map to `{ person, index }` where index is the original index in PEOPLE. This is correct for maintaining original order.

Actually, let me reconsider. The `getFilteredData` returns an array of `{ person, index }`. The index is the original index in PEOPLE. When I sort, I use `a.index - b.index` for ties. This maintains the original data order for equal values. Good.

Now, let me think about the initial state. Initially, `sortColumn` is null, so no sorting is applied, and rows are in original data order. Good.

Let me also think about the `aria-sort` attribute. The requirement says:
- The sorted column's `<th>` has `aria-sort="ascending"` or `aria-sort="descending"`
- The other `<th>` have no `aria-sort` or `aria-sort="none"`

My `updateAriaSort` removes the attribute for non-sorted columns, which satisfies "no `aria-sort`". Good.

Now let me think about accessibility and colour contrast.

For WCAG 2 AA, I need:
- Colour contrast ratio of at least 4.5:1 for normal text and 3:1 for large text
- Buttons should be clearly distinguishable
- Focus states should be visible

Let me pick a colour scheme that meets contrast requirements.

A safe choice:
- Text: dark color like #1a1a1a or #000 on white background
- Background: white #ffffff
- Buttons: dark background with light text, or light background with dark text and border

Let me use:
- Body background: #ffffff (white)
- Text: #1a1a1a (very dark gray, contrast with white is high)
- Buttons: background #1a1a1a, text #ffffff — contrast is high
- Focus outline: a visible outline

Actually, let me think about button contrast. If button background is #1a1a1a and text is #ffffff, contrast is high. Good.

For disabled buttons, they should still be distinguishable. Let me make disabled buttons have reduced opacity or a different style but still meet contrast. Actually, disabled buttons are a bit tricky for contrast. Let me make them have a border and reduced background but ensure the text is still readable.

Hmm, actually for disabled buttons, WCAG doesn't strictly require contrast on the disabled state since it's not interactive, but it's good practice. Let me make disabled buttons have a light gray background with dark text.

Let me think about the design more carefully.

Let me use a clean, accessible design:

```css
:root {
  --bg: #ffffff;
  --text: #1a1a1a;
  --border: #4a4a4a;
  --button-bg: #1a1a1a;
  --button-text: #ffffff;
  --focus: #005fcc;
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

main {
  max-width: 640px;
  margin: 0 auto;
}

h1 {
  font-size: 1.5rem;
  margin-bottom: 1rem;
}

label {
  display: block;
  font-weight: bold;
  margin-bottom: 0.25rem;
}

input[type="search"] {
  width: 100%;
  padding: 0.5rem;
  font-size: 1rem;
  margin-bottom: 1rem;
  border: 2px solid var(--border);
  border-radius: 4px;
}

table {
  width: 100%;
  border-collapse: collapse;
  margin-bottom: 1rem;
}

caption {
  font-weight: bold;
  margin-bottom: 0.5rem;
  text-align: left;
}

th, td {
  padding: 0.5rem;
  text-align: left;
  border-bottom: 1px solid var(--border);
}

thead th {
  border-bottom: 2px solid var(--border);
}

button {
  background: var(--button-bg);
  color: var(--button-text);
  border: none;
  padding: 0.375rem 0.75rem;
  font-size: 1rem;
  cursor: pointer;
  border-radius: 4px;
}

button:hover {
  background: #333333;
}

button:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

button:disabled {
  background: #cccccc;
  color: #333333;
  cursor: not-allowed;
}

.pagination {
  display: flex;
  align-items: center;
  gap: 1rem;
}

#page-info {
  font-weight: bold;
}
```

Wait, I need to check the contrast of the disabled button. #cccccc background with #333333 text. Let me compute the contrast ratio.

#cccccc = rgb(204, 204, 204)
#333333 = rgb(51, 51, 51)

Relative luminance:
For each channel, divide by 255, then apply gamma correction.

R: 204/255 = 0.8
0.8 > 0.03928, so (0.8 + 0.055)/1.055 = 0.809...
0.809^2.4 = ?

Let me compute. Actually, let me use the standard formula.

For sRGB, to get linear value:
if c <= 0.03928: c/12.92
else: ((c + 0.055)/1.055)^2.4

For #cccccc (204/255 = 0.8):
((0.8 + 0.055)/1.055)^2.4 = (0.855/1.055)^2.4 = (0.8104)^2.4
ln(0.8104) = -0.2102
-0.2102 * 2.4 = -0.5045
e^-0.5045 = 0.6037
So L_r = L_g = L_b = 0.6037

Luminance = 0.2126*0.6037 + 0.7152*0.6037 + 0.0722*0.6037 = 0.6037 * (0.2126 + 0.7152 + 0.0722) = 0.6037 * 1.0 = 0.6037

For #333333 (51/255 = 0.2):
0.2 > 0.03928, so ((0.2 + 0.055)/1.055)^2.4 = (0.255/1.055)^2.4 = (0.2417)^2.4
ln(0.2417) = -1.420
-1.420 * 2.4 = -3.408
e^-3.408 = 0.0331
So L = 0.0331

Contrast ratio = (0.6037 + 0.05) / (0.0331 + 0.05) = 0.6537 / 0.0831 = 7.87

That's good, well above 4.5:1.

Now the normal button: #1a1a1a background with #ffffff text.
#1a1a1a = rgb(26, 26, 26) = 26/255 = 0.102
((0.102 + 0.055)/1.055)^2.4 = (0.157/1.055)^2.4 = (0.1488)^2.4
ln(0.1488) = -1.905
-1.905 * 2.4 = -4.572
e^-4.572 = 0.01035
L = 0.01035

#ffffff = 1.0 luminance = 1.0

Contrast = (1.0 + 0.05)/(0.01035 + 0.05) = 1.05/0.06035 = 17.4

Great, that's excellent contrast.

Now the text on white: #1a1a1a on #ffffff.
Contrast = (1.0 + 0.05)/(0.01035 + 0.05) = 17.4. 

The border color #4a4a4a — this is used for borders, which don't strictly need contrast, but let me make sure it's fine. Actually borders are graphic objects and need 3:1 contrast against adjacent colors. #4a4a4a = rgb(74, 74, 74) = 74/255 = 0.29
((0.29 + 0.055)/1.055)^2.4 = (0.345/1.055)^2.4 = (0.327)^2.4
ln(0.327) = -1.118
-1.118 * 2.4 = -2.683
e^-2.683 = 0.0684
L = 0.0684
Contrast with white = (1.0 + 0.05)/(0.0684 + 0.05) = 1.05/0.1184 = 8.87. Good.

Now, let me reconsider the focus outline. I use #005fcc which is a blue. On white background, that's fine for focus visibility. The outline is 3px solid with 2px offset. Good.

Let me also think about whether the search input needs a visible focus outline. Yes, I should add focus styles to the input too.

Let me add:
```css
input[type="search"]:focus,
button:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}
```

Now, let me reconsider the overall structure and make sure everything is correct.

Let me re-read requirement 1:
"A `<main>` with an `<h1>`, a `<label for="filter">Filter</label>` with `<input id="filter" type="search">`, and a `<table id="people">` with a `<caption>`, a `<thead>` with exactly 3 `<th scope="col">` in the order Name, Age, City (each containing a `<button>` with that text), and a `<tbody>`. Each data row has 3 `<td>`: name, age, city."

OK so my HTML structure is correct.

Let me reconsider requirement 2:
"Pagination: 10 rows per page. Below the table: `<button id="prev">Previous</button>`, `<span id="page-info">` with the text `Page X of Y`, `<button id="next">Next</button>`."

So the page-info text should be "Page X of Y". My render does `Page ${currentPage} of ${totalPages}`. Good.

Now let me think about edge cases.

What if PEOPLE is empty? Then totalPages = Math.max(1, Math.ceil(0/10)) = Math.max(1, 0) = 1. And pageData is empty, so "No results" is shown. page-info = "Page 1 of 1". Good.

Let me double check the filter behavior. The requirement says "show only rows whose name OR city contains the text (case-insensitive)". My filter does `name.includes(text) || city.includes(text)` where both are lowercased. Good.

Now, one thing to consider: should the filter be trimmed? The requirement says "contains the text". If someone types a space, should it match? Let me not trim, actually. Hmm, but if they type " a", it would look for " a" in the name. Let me think... Actually, let me not trim to be safe with the "contains the text" requirement. But actually, trimming is more user-friendly. Let me reconsider.

Actually, the requirement says "show only rows whose name OR city contains the text (case-insensitive)". If I trim, then typing "  " (spaces) would filter to show everything, which might be unexpected. But if I don't trim, typing " " would filter to show nothing (since no name contains a space... wait, names have spaces like "Ada Lovelace"). Hmm.

Let me not trim, to strictly follow "contains the text". Actually, let me reconsider. The most common interpretation is to just use the raw value. Let me use `filterInput.value.toLowerCase()` without trimming. That's the most literal interpretation.

Actually, wait. Let me reconsider. If I don't trim and the user types nothing (empty string), then `text` is empty string, and `name.includes("")` is always true, so all rows show. Good. That's the initial state.

Let me keep it simple and not trim. Actually, let me reconsider once more. Many implementations trim. But the requirement is clear: "contains the text". I'll go with not trimming to be literal. Hmm, but actually let me think about whether trimming could cause a test to fail.

If a test types "rome" and expects to see only Rome people, trimming doesn't matter. If a test types " " (space)... unlikely. Let me not trim to be safe and literal.

Actually, I realize there might be an issue. Let me reconsider. Let me just use the raw value without trimming. That's the safest literal interpretation.

Let me reconsider the sorting toggle logic. The requirement says:
"clicking a header button sorts by that column ascending; clicking the same one again toggles to descending."

So:
- First click on Name: sort ascending
- Second click on Name: sort descending
- Third click on Name: sort ascending
- Click on Age (while sorting Name): sort Age ascending

My `toggleSort` handles this correctly.

Now, let me reconsider the aria-sort. When sorting is active, the sorted column gets aria-sort. When I click a new column, the old one loses aria-sort. My `updateAriaSort` handles this.

Let me also make sure the buttons have proper type attribute to avoid form submission issues. I added `type="button"`. Good.

Now let me reconsider the initial page-info. Initially, page 1 of 3 (25 people / 10 = 3 pages). Let me verify: 25 people, 10 per page = 3 pages (10, 10, 5). So "Page 1 of 3". Good.

Let me now write the final files.

Actually, let me reconsider the CSS for the caption. The caption should be associated with the table. By default, caption appears at the top of the table. Good.

Let me also think about whether I need a `lang` attribute — yes, it's already there.

Let me reconsider the title. I set it to "People Data Table". Good.

Now, let me reconsider accessibility more carefully.

WCAG 2 AA requirements:
1. Colour contrast (1.4.3): text contrast ≥ 4.5:1, large text ≥ 3:1. ✓ (I've verified)
2. Label in name (1.3.1): The label is associated with the input via `for`/`id`. ✓
3. Name, role, value (4.1.2): Buttons have accessible names from their text. ✓
4. Sortable tables (table semantics): Using `th scope="col"` and `aria-sort`. ✓
5. Focus visible (2.4.7): I have focus outlines. ✓
6. Language of page (3.1.1): `lang="en"`. ✓

Let me double-check the aria-sort usage. The `aria-sort` attribute goes on the `th` element, not the button. My code sets it on `button.parentElement` which is the `th`. Good.

Wait, let me re-read: "The sorted column's `<th>` has `aria-sort="ascending"` or `aria-sort="descending"`". Yes, on the th. Good.

Let me also reconsider: should the button text be exactly "Name", "Age", "City"? Yes. My buttons have that text. Good.

Now, let me think about one more accessibility thing. The `aria-sort` values must be one of: ascending, descending, none, or absent. My code uses "ascending" and "descending" for the sorted column and removes the attribute for others. That's valid.

Let me also add `aria-label` or ensure the filter input has a clear label. The label is "Filter" associated via for/id. Good.

Let me also consider: the search input type="search". Some browsers render it with a clear button. That's fine.

Now let me finalize. Let me also think about whether I should handle the case where `window.PEOPLE` is undefined. I added `const PEOPLE = window.PEOPLE || [];`. Good.

Let me reconsider the render function's handling of the page number when data changes. When filtering reduces the number of pages, if currentPage exceeds totalPages, I reset it. Good.

Let me also reconsider: when sorting, I go back to page 1. My `toggleSort` sets `currentPage = 1`. Good.

When filtering, I go back to page 1. My `handleFilter` sets `currentPage = 1`. Good.

Let me now also think about the "No results" row. The requirement says "the `<tbody>` contains a single row whose text is 'No results'". My code creates a row with a single td spanning 3 columns with text "No results". The text content of the row is "No results". Good. I set colspan to 3 for visual correctness.

Let me reconsider whether the page-info should update to "Page 1 of 1" when no results. My render computes totalPages = Math.max(1, Math.ceil(0/10)) = 1, so page-info = "Page 1 of 1". Good.

Now let me write out the final files.

Actually, let me reconsider the CSS a bit more for polish and ensure contrast.

Let me reconsider the hover state of buttons. #333333 on... wait, the button background changes to #333333 and text stays #ffffff. Contrast of #ffffff on #333333:
#333333 luminance = 0.0331 (computed earlier)
Contrast = (1.0 + 0.05)/(0.0331 + 0.05) = 1.05/0.0831 = 12.6. Good.

Let me also make sure the disabled button text is readable. #333333 on #cccccc = 7.87 (computed earlier). Good.

Now, let me reconsider whether I want the header buttons to have a distinct appearance. They're fine as is.

Let me also add a subtle style for the sorted column header to indicate it's sorted, but that's optional. The aria-sort handles accessibility. Let me add a small visual indicator maybe. Actually, let me keep it clean and rely on aria-sort. But a visual cue is nice. Let me add a subtle style when aria-sort is set. Actually, I'll keep it simple.

Hmm, let me reconsider. Let me add a visual indicator for the sorted column for better UX, but ensure it doesn't break contrast. I could change the button background when sorted. Let me add:

```css
th[aria-sort] button {
  background: #333333;
}
```

That's a subtle difference from the default #1a1a1a. Contrast is still fine.

Actually, let me keep it minimal to avoid overcomplicating. The aria-sort is the key accessibility feature. Let me add the visual cue anyway for good UX.

Let me finalize the files now.

Let me reconsider one thing about the filter. Should I use `input` event or `search` event? The `input` event fires on every keystroke, which matches "while typing". Good.

Let me also reconsider: the requirement says filtering goes back to page 1 and updates page-info. My handleFilter does that. Good.

Let me write the final code.

Actually, I realize I should double check: the requirement says "Each data row has 3 `<td>`: name, age, city." In the "No results" case, I have a single td with colspan=3. That's a special case for empty results, which is explicitly allowed by requirement 4. Good.

Let me also make sure the age is rendered as a number. `String(person.age)` gives "41" etc. Good. Actually, I could just use `person.age` directly since textContent converts to string. But String() is explicit. Let me use `person.age` directly actually, or String(). Either works. Let me use `person.age`.

Hmm, textContent with a number works fine (it stringifies). Let me just assign the number.

Let me finalize.

One more consideration: I should make sure the script tags are in the right order. data.js must load before app.js. In my HTML:
```html
<script src="data.js"></script>
<script src="app.js"></script>
```
Good.

Let me also reconsider whether to wrap app.js in a DOMContentLoaded handler. Since the script is at the end of the body, the DOM is already parsed when it runs. So I don't need DOMContentLoaded. But to be safe, I could add it. Actually, since it's at the end of body, the elements exist. Let me keep it as is (no DOMContentLoaded needed). Actually, let me add it for robustness... no, if I add DOMContentLoaded and the script is at the end, it still works. But it's redundant. Let me just run immediately since the script is at the end of body. The elements will exist.

Actually, let me reconsider. If the script is at the end of the body, all preceding elements (main, table, etc.) are parsed. So getElementById will work. Good. No DOMContentLoaded needed.

Let me write the final files.

Let me reconsider the CSS for responsive/accessible. I think it's fine.

Let me also add `max-width` to main for readability. Done.

Let me reconsider the focus outline color contrast. The focus outline is #005fcc (blue). For it to be visible, it needs contrast against the background it's drawn over. On white, #005fcc has contrast... let me not worry too much; blue on white is generally visible. Actually, for the focus ring to meet WCAG 2.4.7, it needs a 3:1 contrast against adjacent colors. #005fcc on white:
#005fcc = rgb(0, 95, 204)
R: 0
G: 95/255 = 0.3725
B: 204/255 = 0.8

G: ((0.3725 + 0.055)/1.055)^2.4 = (0.4275/1.055)^2.4 = (0.4052)^2.4
ln(0.4052) = -0.9034
-0.9034 * 2.4 = -2.168
e^-2.168 = 0.1145
B: (0.8) = 0.6037 (computed earlier)
R: 0

L = 0.2126*0 + 0.7152*0.1145 + 0.0722*0.6037 = 0 + 0.0819 + 0.0436 = 0.1255
Contrast with white = (1.0 + 0.05)/(0.1255 + 0.05) = 1.05/0.1755 = 5.98

That's above 3:1, so the focus ring is visible. Good.

Now let me finalize everything.

Let me reconsider the overall layout once more and make it clean.

Final HTML:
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
      <caption>People</caption>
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
      <span id="page-info">Page 1 of 3</span>
      <button id="next" type="button">Next</button>
    </div>
  </main>

  <script src="data.js"></script>
  <script src="app.js"></script>
</body>
</html>
```

Wait, the initial page-info text — should I hardcode it or let JS set it? The requirement says initially page 1. JS render() will set it to "Page 1 of 3". But if JS fails to load, the hardcoded "Page 1 of 3" is a reasonable default. Actually, let me set it to "Page 1 of 3" to match the expected initial state (25 people, 3 pages). But it's better to let JS handle it. Let me set the initial text to "Page 1 of 3" as a fallback. Actually, render() runs on load and sets it. Let me keep the fallback as "Page 1 of 3".

Hmm, but if there were a different number of pages, the fallback would be wrong. But since we know there are 25 people = 3 pages, "Page 1 of 3" is correct. Let me keep it.

Actually, let me reconsider. The fallback text only matters if JS doesn't run. Since JS will run, it'll be set correctly. Let me keep "Page 1 of 3" as a sensible default.

Now the CSS:
```css
:root {
  --bg: #ffffff;
  --text: #1a1a1a;
  --border: #4a4a4a;
  --button-bg: #1a1a1a;
  --button-bg-hover: #333333;
  --button-text: #ffffff;
  --button-disabled-bg: #cccccc;
  --button-disabled-text: #333333;
  --focus: #005fcc;
}

* {
  box-sizing: border-box;
}

body {
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  margin: 0;
  padding: 1.5rem;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
}

main {
  max-width: 640px;
  margin: 0 auto;
}

h1 {
  font-size: 1.5rem;
  margin: 0 0 1rem;
}

label {
  display: block;
  font-weight: bold;
  margin-bottom: 0.25rem;
}

input[type="search"] {
  width: 100%;
  padding: 0.5rem;
  font-size: 1rem;
  margin-bottom: 1rem;
  border: 2px solid var(--border);
  border-radius: 4px;
  color: var(--text);
  background: var(--bg);
}

input[type="search"]:focus,
button:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

table {
  width: 100%;
  border-collapse: collapse;
  margin-bottom: 1rem;
}

caption {
  font-weight: bold;
  text-align: left;
  margin-bottom: 0.5rem;
}

th, td {
  padding:

Time is up. Stop thinking and write the final answer now.