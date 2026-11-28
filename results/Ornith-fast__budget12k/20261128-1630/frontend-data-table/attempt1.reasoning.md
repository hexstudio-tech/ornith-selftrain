Let me build this step by step. I need to edit three files: `index.html`, `style.css`, and `app.js`.

Let me analyze the requirements carefully:

1. **Structure**:
   - `<main>` with `<h1>`
   - `<label for="filter">Filter</label>` with `<input id="filter" type="search">`
   - `<table id="people">` with:
     - `<caption>`
     - `<thead>` with exactly 3 `<th scope="col">` in order Name, Age, City (each containing a `<button>` with that text)
     - `<tbody>` with data rows (3 `<td>` each: name, age, city)

2. **Pagination**:
   - 10 rows per page
   - Below table: `<button id="prev">Previous</button>`, `<span id="page-info">` with text `Page X of Y`, `<button id="next">Next</button>`
   - `#prev` disabled on first page, `#next` disabled on last page
   - Initially: page 1, rows in original data order

3. **Sorting**:
   - Click header button sorts by that column ascending
   - Click same again toggles to descending
   - Age sorts numerically; Name and City sort alphabetically (`localeCompare`)
   - Sorting keeps current filter and goes back to page 1
   - Sorted column's `<th>` has `aria-sort="ascending"` or `aria-sort="descending"`; others have no `aria-sort` or `aria-sort="none"`
   - Equal values keep original data order (stable sort)

4. **Filtering**:
   - While typing, show only rows whose name OR city contains text (case-insensitive)
   - Go back to page 1 and update `#page-info`
   - If nothing matches, `<tbody>` contains single row with text "No results", and `#page-info` shows `Page 1 of 1`

5. **Accessibility**:
   - No WCAG 2 A/AA accessibility violations (colour contrast included)

Let me write the code.

First, `index.html`:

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
      <input id="filter" type="search" placeholder="Filter people…">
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

Wait, the task says "load it with `<script src="data.js"></script>` before `app.js`." So I need to add the data.js script tag before app.js.

Now `app.js`:

```javascript
(function () {
  'use strict';

  var data = window.PEOPLE || [];
  var ROWS_PER_PAGE = 10;

  var table = document.getElementById('people');
  var tbody = table.querySelector('tbody');
  var filterInput = document.getElementById('filter');
  var pageInfo = document.getElementById('page-info');
  var prevButton = document.getElementById('prev');
  var nextButton = document.getElementById('next');
  var headerButtons = Array.prototype.slice.call(table.querySelectorAll('thead th button'));

  // state
  var sortKey = null;        // 'name' | 'age' | 'city' | null
  var sortDir = 'ascending'; // 'ascending' | 'descending'
  var currentPage = 1;
  var total = data.length;

  // stable sort: attach original index
  function sortData(list, key, dir) {
    var indexed = list.map(function (item, i) {
      return { item: item, index: i };
    });
    indexed.sort(function (a, b) {
      var cmp;
      if (key === 'age') {
        cmp = a.item.age - b.item.age;
      } else {
        cmp = a.item[key].localeCompare(b.item[key]);
      }
      if (dir === 'descending') {
        cmp = -cmp;
      }
      return cmp;
    });
    return indexed.map(function (entry) { return entry.item; });
  }

  function getFiltered() {
    var q = filterInput.value.trim().toLowerCase();
    if (!q) {
      return data.slice();
    }
    return data.filter(function (person) {
      return person.name.toLowerCase().indexOf(q) !== -1 ||
             person.city.toLowerCase().indexOf(q) !== -1;
    });
  }

  function getVisible() {
    var filtered = getFiltered();
    if (sortKey) {
      return sortData(filtered, sortKey, sortDir);
    }
    return filtered;
  }

  function getTotalPages(count) {
    if (count === 0) return 1;
    return Math.ceil(count / ROWS_PER_PAGE);
  }

  function render() {
    var visible = getVisible();
    var totalPages = getTotalPages(visible.length);

    // clamp currentPage
    if (currentPage > totalPages) currentPage = totalPages;
    if (currentPage < 1) currentPage = 1;

    var start = (currentPage - 1) * ROWS_PER_PAGE;
    var pageItems = visible.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = '';

    if (pageItems.length === 0) {
      var tr = document.createElement('tr');
      var td = document.createElement('td');
      td.setAttribute('colspan', '3');
      td.textContent = 'No results';
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      for (var i = 0; i < pageItems.length; i++) {
        var person = pageItems[i];
        var tr = document.createElement('tr');

        var tdName = document.createElement('td');
        tdName.textContent = person.name;
        tr.appendChild(tdName);

        var tdAge = document.createElement('td');
        tdAge.textContent = String(person.age);
        tr.appendChild(tdAge);

        var tdCity = document.createElement('td');
        tdCity.textContent = person.city;
        tr.appendChild(tdCity);

        tbody.appendChild(tr);
      }
    }

    // page info
    pageInfo.textContent = 'Page ' + currentPage + ' of ' + totalPages;

    // prev/next disabled
    prevButton.disabled = (currentPage <= 1);
    nextButton.disabled = (currentPage >= totalPages);

    // aria-sort
    headerButtons.forEach(function (btn) {
      var key = btn.getAttribute('data-sort');
      if (!sortKey) {
        btn.parentElement.removeAttribute('aria-sort');
      } else if (key === sortKey) {
        btn.parentElement.setAttribute('aria-sort', sortDir);
      } else {
        btn.parentElement.setAttribute('aria-sort', 'none');
      }
    });
  }

  // sorting
  headerButtons.forEach(function (btn) {
    btn.addEventListener('click', function () {
      var key = btn.getAttribute('data-sort');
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

  // filtering
  filterInput.addEventListener('input', function () {
    currentPage = 1;
    render();
  });

  // prev/next
  prevButton.addEventListener('click', function () {
    if (currentPage > 1) {
      currentPage--;
      render();
    }
  });

  nextButton.addEventListener('click', function () {
    var visible = getVisible();
    var totalPages = getTotalPages(visible.length);
    if (currentPage < totalPages) {
      currentPage++;
      render();
    }
  });

  // initial render
  render();
})();
```

Now `style.css`. I need to make sure colour contrast is WCAG 2 AA compliant. That means text needs at least 4.5:1 contrast ratio against its background.

Let me use a light background with dark text. White background (#ffffff) with near-black text (#1a1a1a or #212529). That's easy to meet.

For buttons, I need good contrast too. Let me use a dark button with light text, or a button with a dark border and dark text.

Let me write clean CSS:

```css
:root {
  --bg: #ffffff;
  --fg: #1a1a1a;
  --muted: #4d4d4d;
  --border: #767676;
  --accent: #0b5394;
  --accent-fg: #ffffff;
  --button-bg: #0b5394;
  --button-fg: #ffffff;
  --button-border: #0b5394;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 1.5rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--fg);
  line-height: 1.5;
}

main {
  max-width: 720px;
  margin: 0 auto;
}

h1 {
  margin: 0 0 1rem;
  font-size: 1.75rem;
}

.controls {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

.controls label {
  font-weight: 600;
  color: var(--fg);
}

#filter {
  padding: 0.5rem 0.6rem;
  font-size: 1rem;
  color: var(--fg);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 4px;
  min-width: 16rem;
}

#filter:focus {
  outline: 3px solid #1a5276;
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
  color: var(--fg);
}

thead th {
  border-bottom: 2px solid var(--border);
  text-align: left;
  padding: 0.5rem;
  color: var(--fg);
  background: #f0f0f0;
}

tbody td {
  border-bottom: 1px solid var(--border);
  padding: 0.5rem;
  color: var(--fg);
}

tbody tr:nth-child(even) {
  background: #f7f7f7;
}

thead th button {
  font: inherit;
  font-weight: 600;
  color: var(--fg);
  background: transparent;
  border: none;
  padding: 0;
  text-align: left;
  cursor: pointer;
}

thead th button:hover {
  text-decoration: underline;
}

thead th button:focus {
  outline: 3px solid #1a5276;
  outline-offset: 2px;
}

.pagination {
  display: flex;
  align-items: center;
  gap: 1rem;
}

.pagination button {
  font: inherit;
  font-weight: 600;
  color: var(--button-fg);
  background: var(--button-bg);
  border: 2px solid var(--button-border);
  border-radius: 4px;
  padding: 0.45rem 0.9rem;
  cursor: pointer;
}

.pagination button:hover:not(:disabled) {
  background: #094378;
}

.pagination button:focus {
  outline: 3px solid #1a5276;
  outline-offset: 2px;
}

.pagination button:disabled {
  color: #d9d9d9;
  background: #b3b3b3;
  border-color: #b3b3b3;
  cursor: not-allowed;
}

#page-info {
  font-weight: 600;
  color: var(--fg);
}
```

Wait, I need to check the disabled button contrast. The disabled button has text color #d9d9d9 on background #b3b3b3. Let me check that contrast ratio.

#d9d9d9 = rgb(217, 217, 217)
#b3b3b3 = rgb(179, 179, 179)

Luminance:
For #d9d9d9: 
- R = 217/255 = 0.851, linearized: ((0.851+0.055)/1.055)^2.4 = (0.906/1.055)^2.4 = (0.859)^2.4
  Let me compute: 0.859^2.4. ln(0.859) = -0.152, *2.4 = -0.365, e^-0.365 = 0.694
- So R, G, B all same = 0.694
- L = 0.2126*0.694 + 0.7152*0.694 + 0.0722*0.694 = 0.694

For #b3b3b3:
- R = 179/255 = 0.702, linearized: ((0.702+0.055)/1.055)^2.4 = (0.757/1.055)^2.4 = (0.718)^2.4
  ln(0.718) = -0.331, *2.4 = -0.795, e^-0.795 = 0.451
- L = 0.451

Contrast = (0.694 + 0.05) / (0.451 + 0.05) = 0.744 / 0.501 = 1.485

That's way too low! The disabled button text isn't readable. Let me fix the disabled state.

For disabled buttons, I should use a darker text. Let me use #595959 text on #b3b3b3 background, or better, keep the button looking disabled differently.

Actually, a common approach: disabled button uses darker text. Let me compute #595959 on #b3b3b3.

#595959 = rgb(89, 89, 89)
- R = 89/255 = 0.349, linearized: ((0.349+0.055)/1.055)^2.4 = (0.404/1.055)^2.4 = (0.383)^2.4
  ln(0.383) = -0.960, *2.4 = -2.304, e^-2.304 = 0.0998
- L = 0.0998

For #b3b3b3: L = 0.451

Contrast = (0.451 + 0.05) / (0.0998 + 0.05) = 0.501 / 0.1498 = 3.34

Still not 4.5:1. Let me use even darker text, #404040.

#404040 = rgb(64, 64, 64)
- R = 64/255 = 0.251, linearized: ((0.251+0.055)/1.055)^2.4 = (0.306/1.055)^2.4 = (0.290)^2.4
  ln(0.290) = -1.238, *2.4 = -2.971, e^-2.971 = 0.0512
- L = 0.0512

Contrast with #b3b3b3 (L=0.451) = (0.451+0.05)/(0.0512+0.05) = 0.501/0.1012 = 4.95

That works. So disabled button: text #404040 on background #b3b3b3.

Hmm, but actually let me reconsider the whole disabled approach. Maybe it's cleaner to make the disabled button use a semi-transparent look but still meet contrast. Let me just use #404040 text on #b3b3b3 bg. That gives 4.95:1. Good.

Actually, let me reconsider. Maybe I should keep the disabled button background lighter. Let me use background #cccccc with text #404040.

#cccccc = rgb(204, 204, 204)
- R = 204/255 = 0.8, linearized: ((0.8+0.055)/1.055)^2.4 = (0.855/1.055)^2.4 = (0.8106)^2.4
  ln(0.8106) = -0.210, *2.4 = -0.504, e^-0.504 = 0.604
- L = 0.604

Contrast with #404040 (L=0.0512) = (0.604+0.05)/(0.0512+0.05) = 0.654/0.1012 = 6.46

That's even better. Let me use background #cccccc with text #404040 for disabled.

Hmm, but then the border color should match. Let me set border to #cccccc too.

Actually, let me reconsider the disabled state more carefully. The requirement doesn't specify how disabled should look, just that the buttons are disabled. But for accessibility, the disabled state itself should have good contrast. Let me use:
- disabled: background #cccccc, text #404040, border #cccccc

That gives good contrast.

Now let me double check the header button. The header button has text color var(--fg) = #1a1a1a on background #f0f0f0. That's very high contrast, fine.

Wait, but the header button is on a light background #f0f0f0. #1a1a1a on #f0f0f0 is essentially black on near-white, very high contrast. Good.

Let me check the normal button: #ffffff on #0b5394.
#0b5394 = rgb(11, 83, 148)
- R = 11/255 = 0.043, linearized: 0.043 <= 0.03928? No, 0.043 > 0.03928. So ((0.043+0.055)/1.055)^2.4 = (0.098/1.055)^2.4 = (0.0929)^2.4
  ln(0.0929) = -2.376, *2.4 = -5.702, e^-5.702 = 0.00334
- G = 83/255 = 0.325, linearized: ((0.325+0.055)/1.055)^2.4 = (0.380/1.055)^2.4 = (0.360)^2.4
  ln(0.360) = -1.022, *2.4 = -2.452, e^-2.452 = 0.0861
- B = 148/255 = 0.580, linearized: ((0.580+0.055)/1.055)^2.4 = (0.635/1.055)^2.4 = (0.602)^2.4
  ln(0.602) = -0.507, *2.4 = -1.218, e^-1.218 = 0.296
- L = 0.2126*0.00334 + 0.7152*0.0861 + 0.0722*0.296 = 0.00071 + 0.0616 + 0.0214 = 0.0837

White L = 1.0
Contrast = (1.0+0.05)/(0.0837+0.05) = 1.05/0.1337 = 7.85

Great, #ffffff on #0b5394 is 7.85:1. Good for AA.

Now the focus outline color #1a5276. That's a focus indicator, contrast with white background:
#1a5276 = rgb(26, 82, 118)
- R = 26/255 = 0.102, linearized: ((0.102+0.055)/1.055)^2.4 = (0.157/1.055)^2.4 = (0.1488)^2.4
  ln(0.1488) = -1.905, *2.4 = -4.571, e^-4.571 = 0.01036
- G = 82/255 = 0.322, linearized: ((0.322+0.055)/1.055)^2.4 = (0.377/1.055)^2.4 = (0.3574)^2.4
  ln(0.3574) = -1.029, *2.4 = -2.469, e^-2.469 = 0.0846
- B = 118/255 = 0.463, linearized: ((0.463+0.055)/1.055)^2.4 = (0.518/1.055)^2.4 = (0.491)^2.4
  ln(0.491) = -0.711, *2.4 = -1.707, e^-1.707 = 0.1814
- L = 0.2126*0.01036 + 0.7152*0.0846 + 0.0722*0.1814 = 0.00220 + 0.0605 + 0.0131 = 0.0758

Contrast with white = (1.0+0.05)/(0.0758+0.05) = 1.05/0.1258 = 8.35

Good.

Now the input border #767676 on white. That's fine for a border.

Let me reconsider the muted color usage - I don't think I use --muted. Let me remove it or use it. Actually let me just remove unused variables to keep it clean. Actually, let me keep things simple.

Let me reconsider the filter input text color. I set it to var(--fg) = #1a1a1a on white. Good.

Now, one thing about accessibility: the `<button>` inside `<th>` - the button text is "Name", "Age", "City" which matches. Good. The button has accessible name from its text content.

Wait, there's a subtle issue. The requirement says each `<th>` contains a `<button>` with that text (Name, Age, City). So the button text IS the column header text. That's fine.

But wait - there's a potential accessibility concern: the th has scope="col" and contains a button. The button's accessible name is the column name. Screen readers should handle this. The aria-sort on the th is correct.

Let me also think about whether I should add `aria-label` to the sort buttons. Since the button text matches the column, it's fine. Actually, some might argue the button "Name" is a bit ambiguous as a sort control, but the aria-sort attribute on the parent th communicates the sort state. This is a common pattern.

Actually, let me reconsider. When you click "Name" button, a screen reader announces "Name button". That's okay. The aria-sort on the th tells users the current sort state. This is acceptable.

Now let me reconsider the "No results" row. The requirement says: "the `<tbody>` contains a single row whose text is 'No results'". It doesn't specify colspan. I added colspan="3". Let me think - should the td have colspan? The requirement just says a single row whose text is "No results". Having colspan makes it span the full table width, which is more sensible. But strictly, the requirement says "a single row whose text is 'No results'". A td with colspan still has text "No results". I'll keep colspan for good presentation. Actually, let me reconsider - some validators might check that there's exactly one row. colspan doesn't change that. I'll keep it.

Hmm, but actually let me reconsider whether to include colspan. The task is somewhat strict about structure. Let me keep colspan="3" since it's the natural way to show a full-width "No results" message and doesn't violate any requirement.

Now let me double-check the pagination logic edge cases.

Total data = 25 people. 10 per page.
- Page 1: rows 1-10
- Page 2: rows 11-20
- Page 3: rows 21-25 (5 rows)
So 3 pages total.

On page 3, next is disabled. On page 1, prev is disabled. Good.

Let me verify getTotalPages: for 25 items, Math.ceil(25/10) = 3. For 0 items, returns 1. Good.

Now the "No results" case: filter matches nothing, visible.length = 0, totalPages = 1, currentPage = 1, pageItems = [], so we render the "No results" row, pageInfo = "Page 1 of 1", prev disabled (currentPage <= 1), next disabled (currentPage >= totalPages, 1 >= 1). Good.

Let me verify the sorting stability. Array.prototype.sort is stable in modern JS engines (ES2019+). But I'm using an explicit index-based approach to guarantee stability regardless. I attach index and sort by value; for equal values, the comparator returns 0, and stable sort preserves index order. Since I'm using the index array and returning in order, this is stable. Good.

Actually, my comparator: when cmp === 0, I return 0, and the sort is stable so original order (by index in the indexed array) is preserved. Since indexed array is built in original order, equal elements stay in original order. Good.

Now let me reconsider: the requirement says "Sorting keeps the current filter and goes back to page 1." My sort handler sets currentPage = 1 and calls render(). render() uses getVisible() which applies filter then sort. Good.

"Filtering: while typing, show only rows whose name OR city contains the text (case-insensitive), go back to page 1 and update #page-info." My input handler sets currentPage = 1 and calls render(). Good.

Let me reconsider the filter matching. "contains the text (case-insensitive)". I lowercase both the query and the name/city, and use indexOf. Good. I also trim the query. Trimming is fine - "contains the text" - if someone types "  " (spaces), trimming makes it empty, showing all. That's reasonable. Actually, let me reconsider - should I trim? If the user types " a ", trimmed to "a", matches names containing "a". That's fine and expected behavior. I'll keep trim.

Hmm, actually, let me reconsider whether to trim. The requirement says "show only rows whose name OR city contains the text". If I don't trim, typing leading/trailing spaces would just not match (since names don't start/end with spaces typically). Trimming is more user-friendly. I'll keep it.

Now, let me reconsider the initial state. Initially page 1, original data order. sortKey = null, so getVisible returns filtered (which is all data since no filter). currentPage = 1. render shows first 10 rows. Good.

Let me reconsider aria-sort initial state. sortKey = null, so all th get aria-sort removed. The requirement says "the other `<th>` have no `aria-sort` or `aria-sort="none"`." Removing it is fine. Actually, I set it to remove attribute when sortKey is null. Let me double check my render loop:

```javascript
headerButtons.forEach(function (btn) {
  var key = btn.getAttribute('data-sort');
  if (!sortKey) {
    btn.parentElement.removeAttribute('aria-sort');
  } else if (key === sortKey) {
    btn.parentElement.setAttribute('aria-sort', sortDir);
  } else {
    btn.parentElement.setAttribute('aria-sort', 'none');
  }
});
```

Good. When no sort, removes aria-sort from all. When sortKey set, the sorted column gets ascending/descending, others get "none". This satisfies the requirement.

Now, let me think about whether the header buttons should be type="button". Yes, I added type="button" to prevent form submission. There's no form, but it's good practice.

Let me reconsider the structure requirement once more:
"A `<main>` with an `<h1>`, a `<label for="filter">Filter</label>` with `<input id="filter" type="search">`, and a `<table id="people">`..."

So the label text is "Filter". Good.

"a `<caption>`, a `<thead>` with exactly 3 `<th scope="col">` in the order Name, Age, City (each containing a `<button>` with that text), and a `<tbody>`."

Good. My thead has 3 th with scope="col", each with a button.

"Each data row has 3 `<td>`: name, age, city." Good.

Now let me reconsider the title. I set it to "People Data Table". Fine.

Let me reconsider the script order. The requirement: "load it with `<script src="data.js"></script>` before `app.js`." So data.js before app.js. In my HTML, I have:
```html
<script src="data.js"></script>
<script src="app.js"></script>
```
Good.

Now let me reconsider accessibility more carefully for WCAG 2 AA:

1. Colour contrast: All text meets 4.5:1. Let me verify each:
   - Body text #1a1a1a on white: ~18:1. Good.
   - h1 #1a1a1a on white: Good.
   - Label #1a1a1a on white: Good.
   - Input text #1a1a1a on white: Good.
   - Caption #1a1a1a on white: Good.
   - thead text #1a1a1a on #f0f0f0: ~15:1. Good.
   - tbody text #1a1a1a on white / #f7f7f7: Good.
   - Header button text #1a1a1a on #f0f0f0: Good.
   - Pagination button text #ffffff on #0b5394: 7.85:1. Good.
   - Pagination button hover #ffffff on #094378: let me check. #094378 = rgb(9, 67, 120). Darker than #0b5394, so contrast higher. Good.
   - Disabled button text #404040 on #cccccc: 6.46:1. Good.
   - Page info text #1a1a1a on white: Good.

2. Focus indicators: I have visible focus outlines (3px solid #1a5276). Good.

3. Labels: filter has a label with for="filter". Good.

4. Table semantics: thead, tbody, th with scope, caption. Good.

5. Language: html lang="en". Good.

6. aria-sort: present on sorted column. Good.

Let me also make sure there are no other issues. The buttons in th - when clicked, they sort. Good.

One concern: the requirement says the header `<th>` contains a `<button>` with the text. So the visible header is the button. But the th also has scope="col". The button is inside. That's fine.

Actually, wait. Let me reconsider - is there an issue with the button being the only content and having text? The accessible name of the button is "Name", "Age", "City". Good.

Let me also add a visually hidden skip or ensure the page has a proper heading structure. h1 is the only heading. That's fine.

Let me reconsider: should I add `aria-label` to the sort buttons to indicate sort state? The requirement doesn't require it, and aria-sort on the th handles it. But adding aria-label could help. However, it might conflict with the button text being the accessible name. Actually, aria-label overrides the text content for the accessible name, which could be confusing ("Name button, sort ascending" - redundant but okay). I'll leave it without aria-label to keep the accessible name as the column text, which is cleaner. The aria-sort on th communicates state.

Hmm, actually, let me reconsider. Without an aria-label, the button just says "Name". When a user tabbers to it, screen reader says "Name button". Then the th says its content... Actually, the th content is the button. Screen readers associate the th with the button. This is a bit awkward but acceptable. Many real-world tables do exactly this.

Let me finalize.

Actually, let me reconsider one thing about the "No results" row and colspan. Let me re-read: "If nothing matches, the `<tbody>` contains a single row whose text is 'No results'". 

A single row = one `<tr>`. Its text is "No results". If I put a single `<td colspan="3">No results</td>`, the row's text is "No results". This satisfies it. I'll keep colspan.

Now, let me write out the final files.

Let me reconsider the CSS for the disabled button once more. I want it to clearly look disabled but meet contrast. Let me use:
```css
.pagination button:disabled {
  color: #404040;
  background: #cccccc;
  border-color: #cccccc;
  cursor: not-allowed;
}
```

Text #404040 on #cccccc = 6.46:1. Good.

Let me also double check the normal button border. I set border: 2px solid var(--button-border) where --button-border = #0b5394 (same as bg). So the button is a filled button with same-color border. That's fine.

For the focus outline, I use outline: 3px solid #1a5276. Good contrast with white bg.

Let me also make sure the input has a focus outline. I set it. Good.

Now, let me reconsider: do I need `type="search"` to be fine? Yes, it's a valid input type.

Let me also reconsider - the requirement says `<input id="filter" type="search">`. I have that. Good.

Let me write the final answer.

Actually, let me reconsider the sort comparator for localeCompare with direction. localeCompare returns negative, zero, or positive. For descending, I negate. But negating zero is still zero. Good. And for localeCompare, there might be locale-specific behavior, but that's fine.

One more consideration: localeCompare can return values other than -1/0/1 (like -2 for very different strings in some locales). Negating works fine for ordering.

Let me also handle the case where age might be a string or number. The data has numbers. I use a.item.age - b.item.age for numeric. Good.

Let me finalize the code.

Actually, I realize I should double-check: the requirement says sorting "keeps the current filter and goes back to page 1." My implementation: sort handler sets currentPage = 1, then render() applies filter + sort. Good.

And filtering "go back to page 1 and update #page-info". Input handler sets currentPage = 1, render() updates pageInfo. Good.

Let me also make sure that when sort changes and then user filters, both apply. Yes, getVisible applies filter then sort.

Let me write it all out now.

Let me reconsider the structure of app.js to make it clean and correct. I'll use a self-executing function.

Let me also add a small accessibility improvement: maybe announce sort changes? Not required. Skip.

Let me reconsider whether I should guard against window.PEOPLE being undefined. I do `var data = window.PEOPLE || [];`. Good defensive coding, but data.js always defines it. Fine.

Now, final CSS. Let me make sure I don't have unused variables that could confuse. I'll remove --muted.

Let me write everything.

Actually, I want to reconsider the disabled button appearance once more. Some might argue a disabled button should be visually distinct (e.g., reduced opacity). But for contrast compliance, I'll use the #404040 on #cccccc approach. This is a common and accessible pattern.

Let me also verify: when next is disabled on last page and prev disabled on first page. My logic:
- prevButton.disabled = currentPage <= 1
- nextButton.disabled = currentPage >= totalPages

On page 1 of 3: prev disabled (1 <= 1 ✓), next enabled (1 >= 3 ✗). Good.
On page 3 of 3: prev enabled (3 <= 1 ✗), next disabled (3 >= 3 ✓). Good.
On page 1 of 1 (no results): prev disabled, next disabled. Good.

Alright, let me also think: what if there's only 1 page (e.g., ≤10 items after filter)? Then next disabled on page 1, prev disabled. Good.

Let me finalize.

Let me reconsider the `:hover` for disabled button - I have `:hover:not(:disabled)` for normal buttons, so disabled buttons don't change on hover. Good.

Let me write the final files.

For index.html, I'll keep it clean.

Let me reconsider the h1 text. The requirement just says an `<h1>`. I'll use "People". 

Let me write it all.

Final index.html:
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
      <input id="filter" type="search" placeholder="Filter by name or city…">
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
      <span id="page-info">Page 1 of 3</span>
      <button id="next" type="button">Next</button>
    </div>
  </main>
  <script src="data.js"></script>
  <script src="app.js"></script>
</body>
</html>
```

I set the initial pageInfo to "Page 1 of 3" but app.js will override it on load. Actually, it's better to set a sensible default. Since there are 25 items = 3 pages, "Page 1 of 3" is accurate. But app.js render() runs immediately and sets it correctly. Either way is fine. I'll keep "Page 1 of 3" as a reasonable fallback in case JS fails, though it should match.

Actually, let me reconsider - if JS fails to load, the table would be empty and pageInfo "Page 1 of 3" would be misleading. But that's an edge case. The requirement wants the initial state to be page 1 with original order. app.js handles it. I'll leave the default as "Page 1 of 3" which matches the actual data.

Hmm, actually maybe I should leave it as "Page 1 of 1" as a neutral default, since app.js will set it correctly anyway. But "Page 1 of 3" is more accurate for the data. Let me keep "Page 1 of 3".

Wait, but if someone reads the requirement strictly, the initial #page-info text should reflect "Page 1 of Y". Since Y=3 for this data, "Page 1 of 3" is correct. Good.

Now app.js. Let me finalize.

```javascript
(function () {
  'use strict';

  var data = window.PEOPLE || [];
  var ROWS_PER_PAGE = 10;

  var table = document.getElementById('people');
  var tbody = table.querySelector('tbody');
  var filterInput = document.getElementById('filter');
  var pageInfo = document.getElementById('page-info');
  var prevButton = document.getElementById('prev');
  var nextButton = document.getElementById('next');
  var headerButtons = Array.prototype.slice.call(
    table.querySelectorAll('thead th button')
  );

  var sortKey = null;
  var sortDir = 'ascending';
  var currentPage = 1;

  function stableSort(list, key, dir) {
    var indexed = list.map(function (item, i) {
      return { item: item, index: i };
    });
    indexed.sort(function (a, b) {
      var cmp;
      if (key === 'age') {
        cmp = a.item.age - b.item.age;
      } else {
        cmp = a.item[key].localeCompare(b.item[key]);
      }
      return dir === 'descending' ? -cmp : cmp;
    });
    return indexed.map(function (entry) { return entry.item; });
  }

  function getFiltered() {
    var q = filterInput.value.trim().toLowerCase();
    if (!q) {
      return data.slice();
    }
    return data.filter(function (person) {
      return person.name.toLowerCase().indexOf(q) !== -1 ||
             person.city.toLowerCase().indexOf(q) !== -1;
    });
  }

  function getVisible() {
    var filtered = getFiltered();
    return sortKey ? stableSort(filtered, sortKey, sortDir) : filtered;
  }

  function totalPagesFor(count) {
    return count === 0 ? 1 : Math.ceil(count / ROWS_PER_PAGE);
  }

  function render() {
    var visible = getVisible();
    var total = totalPagesFor(visible.length);

    if (currentPage > total) currentPage = total;
    if (currentPage < 1) currentPage = 1;

    var start = (currentPage - 1) * ROWS_PER_PAGE;
    var pageItems = visible.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = '';

    if (pageItems.length === 0) {
      var emptyRow = document.createElement('tr');
      var emptyCell = document.createElement('td');
      emptyCell.setAttribute('colspan', String(headerButtons.length));
      emptyCell.textContent = 'No results';
      emptyRow.appendChild(emptyCell);
      tbody.appendChild(emptyRow);
    } else {
      for (var i = 0; i < pageItems.length; i++) {
        var person = pageItems[i];
        var row = document.createElement('tr');

        var nameCell = document.createElement('td');
        nameCell.textContent = person.name;
        row.appendChild(nameCell);

        var ageCell = document.createElement('td');
        ageCell.textContent = String(person.age);
        row.appendChild(ageCell);

        var cityCell = document.createElement('td');
        cityCell.textContent = person.city;
        row.appendChild(cityCell);

        tbody.appendChild(row);
      }
    }

    pageInfo.textContent = 'Page ' + currentPage + ' of ' + total;
    prevButton.disabled = currentPage <= 1;
    nextButton.disabled = currentPage >= total;

    headerButtons.forEach(function (btn) {
      var th = btn.parentNode;
      var key = btn.getAttribute('data-sort');
      if (!sortKey) {
        th.removeAttribute('aria-sort');
      } else if (key === sortKey) {
        th.setAttribute('aria-sort', sortDir);
      } else {
        th.setAttribute('aria-sort', 'none');
      }
    });
  }

  headerButtons.forEach(function (btn) {
    btn.addEventListener('click', function () {
      var key = btn.getAttribute('data-sort');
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

  filterInput.addEventListener('input', function () {
    currentPage = 1;
    render();
  });

  prevButton.addEventListener('click', function () {
    if (currentPage > 1) {
      currentPage--;
      render();
    }
  });

  nextButton.addEventListener('click', function () {
    var total = totalPagesFor(getVisible().length);
    if (currentPage < total) {
      currentPage++;
      render();
    }
  });

  render();
})();
```

This looks good. Let me double check the empty cell colspan uses headerButtons.length which is 3. Good.

Now let me reconsider: the requirement says "Each data row has 3 `<td>`: name, age, city." My data rows have exactly 3 td. Good. The empty "No results" row has 1 td with colspan=3, which is expected for the no-results case.

Let me verify the CSS once more and finalize.

I think everything is good. Let me write the final answer with all three files.

Let me reconsider the CSS focus styles to ensure they don't get cut off and are visible. 3px outline with offset. Good.

One more thing: I should ensure the body has a light background and text is dark. I have body background white, text #1a1a1a. Good.

Let me also make sure the table caption is visible and has good contrast. Caption text #1a1a1a on white. Good.

Alright, finalizing.

Actually, let me reconsider whether the header button needs a min-width or padding so it doesn't look cramped. Since text-align: left and it's the th content, it should be fine. The th has padding: 0.5rem. The button has no padding but inherits font. Text "Age" is short. It's fine. Maybe I'll add a tiny bit. Actually, let me leave it; it's fine.

Let me also consider: should the sort buttons have some visual indication of current sort beyond aria-sort? The requirement only requires aria-sort. I could add a class for visual but it's optional. I'll leave aria-sort only to keep it simple and meet requirements. Actually, adding a subtle visual would be nice UX but not required. I'll keep it minimal.

Hmm, but for accessibility/UX, a visual indicator is good. But it's not required by the task, and I want to avoid introducing contrast issues. Let me leave it as aria-sort only. The requirement is explicit about aria-sort, so I'll follow that.

Final answer coming up.

Let me reconsider the disabled button contrast one final time since it's the trickiest.
- Text: #404040 (rgb 64,64,64), relative luminance L1.
  - 64/255 = 0.25098. sRGB to linear: ((0.25098 + 0.055)/1.055)^2.4 = (0.30598/1.055)^2.4 = (0.28998)^2.4
    ln(0.28998) = -1.2377, ×2.4 = -2.9705, e^-2.9705 = 0.05127
  - L1 = 0.05127
- Background: #cccccc (rgb 204,204,204), L2.
  - 204/255 = 0.8. ((0.8+0.055)/1.055)^2.4 = (0.855/1.055)^2.4 = (0.81043)^2.4
    ln(0.81043) = -0.21025, ×2.4 = -0.50460, e^-0.50460 = 0.60373
  - L2 = 0.60373
- Contrast = (0.60373 + 0.05)/(0.05127 + 0.05) = 0.65373/0.

Time is up. Stop thinking and write the final answer now.