Let me build this sortable, filterable, paginated data table. I need to edit `index.html`, `style.css`, and `app.js`.

Let me carefully go through the requirements:

1. A `<main>` with an `<h1>`, a `<label for="filter">Filter</label>` with `<input id="filter" type="search">`, and a `<table id="people">` with a `<caption>`, a `<thead>` with exactly 3 `<th scope="col">` in the order Name, Age, City (each containing a `<button>` with that text), and a `<tbody>`. Each data row has 3 `<td>`: name, age, city.

2. Pagination: 10 rows per page. Below the table: `<button id="prev">Previous</button>`, `<span id="page-info">` with the text `Page X of Y`, `<button id="next">Next</button>`. `#prev` is disabled on the first page, `#next` is disabled on the last page. Initially: page 1, rows in the original data order.

3. Sorting: clicking a header button sorts by that column ascending; clicking the same one again toggles to descending. Age sorts numerically; Name and City sort alphabetically (`localeCompare`). Sorting keeps the current filter and goes back to page 1. The sorted column's `<th>` has `aria-sort="ascending"` or `aria-sort="descending"`; the other `<th>` have no `aria-sort` or `aria-sort="none"`. For equal values (e.g. same city) keep the original data order (stable sort).

4. Filtering: while typing, show only rows whose name OR city contains the text (case-insensitive), go back to page 1 and update `#page-info`. If nothing matches, the `<tbody>` contains a single row whose text is "No results", and `#page-info` shows `Page 1 of 1`.

5. No WCAG 2 A/AA accessibility violations (colour contrast included).

Let me plan the structure.

For index.html, I need:
- `<main>` with `<h1>`
- `<label for="filter">Filter</label>` and `<input id="filter" type="search">`
- `<table id="people">` with `<caption>`, `<thead>` with 3 `<th scope="col">` each containing a `<button>`, and `<tbody>`
- Below the table: `<button id="prev">Previous</button>`, `<span id="page-info">`, `<button id="next">Next</button>`
- Load data.js before app.js

Let me write the HTML.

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
      <caption>People: name, age, and city</caption>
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

Now for app.js. Let me think about the logic.

State:
- `currentPage` = 1
- `sortKey` = null (or maybe default to null meaning original order)
- `sortDir` = 'ascending'
- `filterText` = ''

Rows per page = 10.

I need to keep track of original order for stable sort. Since the data array has an inherent order, I can use `indexOf` or a stable sort. JavaScript's `Array.prototype.sort` is stable (since ES2019 / modern browsers). So a stable sort will preserve original order for equal values. Good.

Actually, let me be careful. The requirement says "For equal values (e.g. same city) keep the original data order (stable sort)." Modern browsers use a stable sort (V8 in Chrome/Node, SpiderMonkey in Firefox, JavaScriptCore in Safari all use stable sorts now). So `Array.prototype.sort` is stable. But to be safe and explicit, I could add an index to each item. Let me just rely on stable sort but also add an index tiebreaker to be safe. Actually, let me add an index to be fully safe and deterministic.

Let me create a working copy with indices:

```js
const ROWS_PER_PAGE = 10;
const people = window.PEOPLE; // array of {name, age, city}
```

I'll keep a `data` array that starts as a copy of PEOPLE with original index.

Let me structure:

```js
(function () {
  'use strict';

  const ROWS_PER_PAGE = 10;

  const people = Array.prototype.map.call(window.PEOPLE, (p, i) => ({ ...p, _index: i }));

  // DOM refs
  const table = document.getElementById('people');
  const tbody = table.querySelector('tbody');
  const filterInput = document.getElementById('filter');
  const pageInfo = document.getElementById('page-info');
  const prevBtn = document.getElementById('prev');
  const nextBtn = document.getElementById('next');
  const headerButtons = Array.from(table.querySelectorAll('thead th button'));

  const sortColumns = {
    name: { type: 'string' },
    age: { type: 'number' },
    city: { type: 'string' },
  };

  // state
  let currentPage = 1;
  let sortKey = null; // null = original order
  let sortDir = 'ascending';

  function getFilteredData() {
    const q = filterInput.value.trim().toLowerCase();
    if (!q) return people.slice();
    return people.filter(p =>
      p.name.toLowerCase().includes(q) || p.city.toLowerCase().includes(q)
    );
  }

  function getSortedData(data) {
    if (!sortKey) {
      // original order — use index to be safe
      return data.slice().sort((a, b) => a._index - b._index);
    }
    const col = sortColumns[sortKey];
    const dir = sortDir === 'descending' ? -1 : 1;
    const sorted = data.slice().sort((a, b) => {
      let cmp;
      if (col.type === 'number') {
        cmp = a.age - b.age;
      } else {
        cmp = a[sortKey].localeCompare(b[sortKey]);
      }
      if (cmp !== 0) return cmp * dir;
      // stable: preserve original order
      return a._index - b._index;
    });
    return sorted;
  }

  function totalPages(data) {
    if (data.length === 0) return 1;
    return Math.ceil(data.length / ROWS_PER_PAGE);
  }

  function render() {
    const filtered = getFilteredData();
    const sorted = getSortedData(filtered);
    const total = totalPages(sorted);

    // clamp current page
    if (currentPage > total) currentPage = total;
    if (currentPage < 1) currentPage = 1;

    const start = (currentPage - 1) * ROWS_PER_PAGE;
    const pageItems = sorted.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = '';
    if (pageItems.length === 0) {
      const tr = document.createElement('tr');
      const td = document.createElement('td');
      td.colSpan = 3;
      td.textContent = 'No results';
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      for (const p of pageItems) {
        const tr = document.createElement('tr');
        const tdName = document.createElement('td');
        tdName.textContent = p.name;
        const tdAge = document.createElement('td');
        tdAge.textContent = String(p.age);
        const tdCity = document.createElement('td');
        tdCity.textContent = p.city;
        tr.appendChild(tdName);
        tr.appendChild(tdAge);
        tr.appendChild(tdCity);
        tbody.appendChild(tr);
      }
    }

    pageInfo.textContent = `Page ${currentPage} of ${total}`;
    prevBtn.disabled = currentPage <= 1;
    nextBtn.disabled = currentPage >= total;

    // update aria-sort
    headerButtons.forEach(btn => {
      const key = btn.getAttribute('data-sort');
      if (!sortColumns[key]) return;
      if (sortKey === key) {
        btn.parentElement.setAttribute('aria-sort', sortDir);
      } else {
        btn.parentElement.removeAttribute('aria-sort');
      }
    });

    // update button aria-pressed maybe
    headerButtons.forEach(btn => {
      const key = btn.getAttribute('data-sort');
      if (sortKey === key) {
        btn.setAttribute('aria-pressed', 'true');
        btn.setAttribute('aria-label', `${key} sorted ${sortDir}`);
      } else {
        btn.removeAttribute('aria-pressed');
      }
    });
  }

  headerButtons.forEach(btn => {
    btn.addEventListener('click', () => {
      const key = btn.getAttribute('data-sort');
      if (sortKey === key) {
        sortDir = sortDir === 'ascending' ? 'descending' : 'ascending';
      } else {
        sortKey = key;
        sortDir = 'ascending';
      }
      currentPage = 1;
      render();
    });
  });

  prevBtn.addEventListener('click', () => {
    if (currentPage > 1) {
      currentPage -= 1;
      render();
    }
  });

  nextBtn.addEventListener('click', () => {
    const total = totalPages(getSortedData(getFilteredData()));
    if (currentPage < total) {
      currentPage += 1;
      render();
    }
  });

  filterInput.addEventListener('input', () => {
    currentPage = 1;
    render();
  });

  render();
})();
```

Wait, there's a subtlety with the "No results" case and page info. The requirement says: "If nothing matches, the `<tbody>` contains a single row whose text is 'No results', and `#page-info` shows `Page 1 of 1`."

In my code, when filtered is empty, `sorted` is empty, `total = totalPages([]) = 1`, so pageInfo shows "Page 1 of 1". Good. And pageItems is empty, so it shows "No results". Good.

Now, let me think about the "No results" row. The requirement says "the `<tbody>` contains a single row whose text is 'No results'". I used a single `<td>` with colSpan=3. That should be fine — the row's text content is "No results". Some might argue it should be 3 tds, but a single td with colSpan is more semantically correct for a table. Let me keep colSpan=3. Actually, "a single row whose text is 'No results'" — the row contains the text. colSpan=3 is good for visual presentation.

Hmm, but wait — should I worry about whether the test checks for `<td>` count? The requirement for data rows says "Each data row has 3 `<td>`". The No results row is special. I'll use colSpan=3 which is the standard approach. Let me keep it.

Now for accessibility (WCAG 2 A/AA):

1. Colour contrast: I need to ensure good contrast. Default browser buttons have decent contrast. But let me make sure my styling has good contrast. Let me use a dark text on light background, and a button with a dark background and light text, or a button with a border. Let me pick colors carefully.

Let me think about the button contrast. If I make buttons with a colored background, the text needs 4.5:1 contrast ratio against the background. Let me use a dark blue (#1a1a1a or #0056b3) for buttons.

Actually, for header sort buttons, they're inside table headers. Let me design:
- Table header background: white or light, text dark
- Sort buttons: maybe just look like links or buttons

Let me think about the filter input and buttons.

For the "Previous"/"Next" buttons, they need 4.5:1 contrast. If disabled, they should have reduced opacity but the requirement doesn't strictly say disabled buttons need contrast (disabled controls are exempt from contrast in some interpretations, but let me keep them readable anyway).

Let me design a clean accessible theme:
- Background: #ffffff
- Text: #1a1a1a (very dark gray, contrast ~16:1 against white)
- Primary button background: #0b5cad (a medium-dark blue). Text white (#ffffff). Need to check contrast of white on #0b5cad. #0b5cad has RGB (11, 92, 173). Let me compute relative luminance.

Actually, let me just use a safe dark blue. Let me use #0051a3 or similar. Hmm, let me compute.

Actually, let me use a well-known accessible blue. Bootstrap's primary is #0d6efd which might not have enough contrast for text. Let me use a darker one.

Let me compute contrast for white (#ffffff) on #0b4ca8:
RGB = (11, 76, 168)
Normalize: 
R = 11/255 = 0.0431, G = 76/255 = 0.298, B = 168/255 = 0.659
Linearize:
R_lin = ((0.0431 + 0.055)/1.055)^2.4 = (0.0976/1.055)^2.4 = (0.0925)^2.4. Hmm, let me be more careful.
Actually the sRGB to linear: if c <= 0.03928, c/12.92, else ((c+0.055)/1.055)^2.4.
R = 0.0431 > 0.03928, so ((0.0431+0.055)/1.055)^2.4 = (0.0981/1.055)^2.4 = (0.0930)^2.4
0.0930^2.4: ln(0.0930) = -2.375, *2.4 = -5.70, exp = 0.00334
G = 0.298 > 0.03928: ((0.298+0.055)/1.055)^2.4 = (0.353/1.055)^2.4 = (0.3346)^2.4
ln(0.3346) = -1.095, *2.4 = -2.628, exp = 0.0722
B = 0.659 > 0.03928: ((0.659+0.055)/1.055)^2.4 = (0.714/1.055)^2.4 = (0.6768)^2.4
ln(0.6768) = -0.3904, *2.4 = -0.937, exp = 0.3917
Luminance = 0.2126*0.00334 + 0.7152*0.0722 + 0.0722*0.3917
= 0.00071 + 0.05164 + 0.02829 = 0.08064
Contrast with white (L=1): (1 + 0.05)/(0.08064 + 0.05) = 1.05/0.13064 = 8.04

So white on #0b4ca8 gives ~8:1 contrast. Good, that's above 4.5:1.

Let me just use a safe dark blue like #0b4ca8 or #0051a3 for buttons. Actually let me use #0051a3.

Let me reconsider. I want a clean design. Let me use:
- Buttons: background #0051a3, text white, border none, padding
- On hover: darker
- Focus: visible outline

Let me compute #0051a3: RGB (0, 81, 163)
R = 0, G = 81/255 = 0.3176, B = 163/255 = 0.6392
R_lin: 0 <= 0.03928, so 0/12.92 = 0
G: ((0.3176+0.055)/1.055)^2.4 = (0.3726/1.055)^2.4 = (0.3532)^2.4
ln(0.3532) = -1.0407, *2.4 = -2.498, exp = 0.0822
B: ((0.6392+0.055)/1.055)^2.4 = (0.6942/1.055)^2.4 = (0.6580)^2.4
ln(0.6580) = -0.4186, *2.4 = -1.0047, exp = 0.3661
L = 0.2126*0 + 0.7152*0.0822 + 0.0722*0.3661 = 0 + 0.05879 + 0.02643 = 0.08522
Contrast white: 1.05/(0.08522+0.05) = 1.05/0.13522 = 7.76

Good, ~7.76:1. White on #0051a3 is fine.

For disabled buttons, I'll reduce opacity but keep text. Actually, disabled buttons — the text might become hard to read. Let me set disabled background to a light gray and text to a dark gray to maintain contrast. E.g., disabled bg #e0e0e0, text #4d4d4d. Contrast of #4d4d4d on #e0e0e0?
#4d4d4d = 77/255 = 0.302. Linear: ((0.302+0.055)/1.055)^2.4 = (0.3384)^2.4. ln(0.3384)=-1.0835*2.4=-2.600, exp=0.0743. L=0.0743 (grayscale, all channels equal so L = same value).
Actually for grayscale, L = the linearized value.
#e0e0e0 = 224/255 = 0.878. Linear: ((0.878+0.055)/1.055)^2.4 = (0.933/1.055)^2.4 = (0.8844)^2.4. ln(0.8844)=-0.1229*2.4=-0.295, exp=0.7445.
Contrast: 1.05/(0.7445+0.05) = 1.05/0.7945 = 1.32. That's too low!

So #4d4d4d on #e0e0e0 is only 1.32:1. Not good. Let me use darker text for disabled. #333333 on #e0e0e0?
#333333 = 51/255 = 0.2. Linear: ((0.2+0.055)/1.055)^2.4 = (0.244)^2.4. ln(0.244)=-1.410*2.4=-3.384, exp=0.0339.
Contrast with #e0e0e0 (L=0.7445): 1.05/(0.7445+0.05) = 1.32. Wait that's the same because #333333 luminance 0.0339 is small.
(1.05)/(0.7445+0.05) vs (1.05)/(0.0339+0.05)... 

Contrast ratio = (L1 + 0.05)/(L2 + 0.05) where L1 is lighter.
L1 = 0.7445 (#e0e0e0), L2 = 0.0339 (#333333).
= (0.7445+0.05)/(0.0339+0.05) = 0.7945/0.0839 = 9.47. 

So #333333 on #e0e0e0 is 9.47:1. Good. Let me use #333333 for disabled button text and #e0e0e0 for background. Hmm, but that makes disabled buttons look almost as strong as enabled. That's fine actually — it's clear they're disabled via opacity maybe.

Actually, let me reconsider the disabled style. A common accessible approach: keep the same colors but add reduced opacity or a different indicator. But simplest is to make disabled buttons a light gray background with dark text. Let me use background #cccccc and text #333333? 
#cccccc = 204/255 = 0.8. Linear: ((0.8+0.055)/1.055)^2.4 = (0.8578)^2.4. ln(0.8578) = -0.1534*2.4 = -0.368, exp = 0.692.
Contrast #333333 (0.0339) on #cccccc (0.692): (0.692+0.05)/(0.0339+0.05) = 0.742/0.0839 = 8.84. Good.

Let me use disabled bg #d4d4d4, text #333333. That's fine.

Actually, I realize I'm overcomplicating. Let me keep it simple and accessible.

Let me also think about the sort buttons in the header. They should be buttons with good contrast against the header background. If header bg is white and button is #0051a3 with white text, that's 7.76:1. Good. But when a column is sorted, I might want to indicate it. I could change the button background to a darker shade. Let me use a darker blue for the active sort column, e.g., #003d7d. Let me check contrast white on #003d7d.
#003d7d = (0, 61, 125). 
G = 61/255 = 0.239. Linear: ((0.239+0.055)/1.055)^2.4 = (0.2806)^2.4. ln(0.2806) = -1.2707*2.4 = -3.05, exp = 0.0474.
B = 125/255 = 0.490. Linear: ((0.490+0.055)/1.055)^2.4 = (0.5166)^2.4. ln(0.5166) = -0.6606*2.4 = -1.585, exp = 0.205.
L = 0.7152*0.0474 + 0.0722*0.205 = 0.0339 + 0.0148 = 0.0487
Contrast white: 1.05/(0.0487+0.05) = 1.05/0.0987 = 10.6. Good.

So active sort button: #003d7d bg, white text. Non-active: #0051a3 bg, white text.

Time is up. Stop thinking and write the final answer now.