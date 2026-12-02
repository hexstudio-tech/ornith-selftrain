Let me build this data table. I need to edit three files: index.html, style.css, and app.js.

Let me think through the requirements carefully.

1. A `<main>` with an `<h1>`, a `<label for="filter">Filter</label>` with `<input id="filter" type="search">`, and a `<table id="people">` with a `<caption>`, a `<thead>` with exactly 3 `<th scope="col">` in the order Name, Age, City (each containing a `<button>` with that text), and a `<tbody>`. Each data row has 3 `<td>`: name, age, city.

2. Pagination: 10 rows per page. Below the table: `<button id="prev">Previous</button>`, `<span id="page-info">` with the text `Page X of Y`, `<button id="next">Next</button>`. `#prev` is disabled on the first page, `#next` is disabled on the last page. Initially: page 1, rows in the original data order.

3. Sorting: clicking a header button sorts by that column ascending; clicking the same one again toggles to descending. Age sorts numerically; Name and City sort alphabetically (`localeCompare`). Sorting keeps the current filter and goes back to page 1. The sorted column's `<th>` has `aria-sort="ascending"` or `aria-sort="descending"`; the other `<th>` have no `aria-sort` or `aria-sort="none"`. For equal values (e.g. same city) keep the original data order (stable sort).

4. Filtering: while typing, show only rows whose name OR city contains the text (case-insensitive), go back to page 1 and update `#page-info`. If nothing matches, the `<tbody>` contains a single row whose text is "No results", and `#page-info` shows `Page 1 of 1`.

5. No WCAG 2 A/AA accessibility violations (colour contrast included).

Let me start with index.html.

I need to build the structure. Let me write it.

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
      <caption>People: name, age and city</caption>
      <thead>
        <tr>
          <th scope="col"><button type="button" data-sort="name">Name</button></th>
          <th scope="col"><button type="button" data-sort="age">Age</button></th>
          <th scope="col"><button type="button" data-sort="city">City</button></th>
        </tr>
      </thead>
      <tbody>
        <!-- rows inserted by app.js -->
      </tbody>
    </table>
    <div class="pagination">
      <button id="prev" type="button" disabled>Previous</button>
      <span id="page-info" role="status">Page 1 of 1</span>
      <button id="next" type="button">Next</button>
    </div>
  </main>
  <script src="data.js"></script>
  <script src="app.js"></script>
</body>
</html>
```

Wait, the requirement says "load it with `<script src="data.js"></script>` before `app.js`." So I need to add the data.js script before app.js. Good.

For the page-info span, I added `role="status"` which makes it an aria-live region. That's good for accessibility - announcing page changes. Actually, let me think about whether that's needed. It's not strictly required but it's good practice. Actually, let me keep it simple but accessible.

Now let me think about the sort state. I need to track:
- current sort column
- current sort direction (ascending/descending)

And the original order. Since the data array is fixed, the "original data order" is just the index in the PEOPLE array. For stable sort, I need to keep track of original indices.

Let me think about the algorithm:
1. Start with the data filtered by the filter text.
2. Sort the filtered data by the current sort column.
3. Paginate: take 10 rows per page.

For stable sort, I can use `Array.prototype.sort` which is stable in modern JavaScript engines (ES2019+). But to be safe, I can add the original index as a tiebreaker.

Let me write the sort function:

```javascript
function getSortKey(row, column) {
  return row[column];
}

function compareRows(a, b, column, direction) {
  let result;
  if (column === 'age') {
    result = a.age - b.age;
  } else {
    result = a[column].localeCompare(b[column]);
  }
  if (direction === 'descending') {
    result = -result;
  }
  return result;
}
```

For stable sort, since JS sort is stable, I don't strictly need the index tiebreaker, but let me add it to be safe across environments.

Actually, let me track original indices. When I filter, I create an array of objects with the original data plus an index. Then sorting with index as tiebreaker ensures stability.

Let me write the full app.js:

```javascript
(function () {
  'use strict';

  var ROWS_PER_PAGE = 10;
  var data = window.PEOPLE || [];

  // State
  var state = {
    filter: '',
    sortColumn: null,   // 'name' | 'age' | 'city' | null
    direction: 'ascending'
  };

  // Grab DOM elements
  var table = document.getElementById('people');
  var tbody = table.querySelector('tbody');
  var filterInput = document.getElementById('filter');
  var pageInfo = document.getElementById('page-info');
  var prevButton = document.getElementById('prev');
  var nextButton = document.getElementById('next');
  var headerButtons = Array.prototype.slice.call(table.querySelectorAll('thead th button'));

  function getFilteredData() {
    var term = state.filter.trim().toLowerCase();
    if (!term) {
      return data.map(function (item, index) {
        return { item: item, index: index };
      });
    }
    return data
      .map(function (item, index) {
        return { item: item, index: index };
      })
      .filter(function (entry) {
        return entry.item.name.toLowerCase().indexOf(term) !== -1 ||
               entry.item.city.toLowerCase().indexOf(term) !== -1;
      });
  }

  function getSortedData(filtered) {
    if (!state.sortColumn) {
      // preserve original order (already in original order from getFilteredData)
      return filtered;
    }
    var column = state.sortColumn;
    var direction = state.direction;
    var sorted = filtered.slice();
    sorted.sort(function (a, b) {
      var result;
      if (column === 'age') {
        result = a.item.age - b.item.age;
      } else {
        result = a.item[column].localeCompare(b.item[column]);
      }
      if (direction === 'descending') {
        result = -result;
      }
      if (result === 0) {
        return a.index - b.index;
      }
      return result;
    });
    return sorted;
  }

  function render() {
    var filtered = getFilteredData();
    var sorted = getSortedData(filtered);
    var totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));

    if (state.page > totalPages) {
      state.page = totalPages;
    }

    var start = (state.page - 1) * ROWS_PER_PAGE;
    var pageRows = sorted.slice(start, start + ROWS_PER_PAGE);

    // Build rows
    if (pageRows.length === 0) {
      tbody.innerHTML = '<tr><td colspan="3">No results</td></tr>';
    } else {
      tbody.innerHTML = '';
      pageRows.forEach(function (entry) {
        var tr = document.createElement('tr');

        var tdName = document.createElement('td');
        tdName.textContent = entry.item.name;
        tr.appendChild(tdName);

        var tdAge = document.createElement('td');
        tdAge.textContent = String(entry.item.age);
        tr.appendChild(tdAge);

        var tdCity = document.createElement('td');
        tdCity.textContent = entry.item.city;
        tr.appendChild(tdCity);

        tbody.appendChild(tr);
      });
    }

    // Update page info
    pageInfo.textContent = 'Page ' + state.page + ' of ' + totalPages;

    // Update buttons
    prevButton.disabled = (state.page <= 1);
    nextButton.disabled = (state.page >= totalPages);

    // Update aria-sort on headers
    headerButtons.forEach(function (btn) {
      var col = btn.getAttribute('data-sort');
      if (col === state.sortColumn) {
        btn.parentElement.setAttribute('aria-sort', state.direction);
      } else {
        btn.removeAttribute('aria-sort');
      }
      // Update button aria-pressed? optional
    });
  }
```

Wait, I need to initialize `state.page = 1`. Let me add that to the state.

Also, I need to update the header buttons to reflect the sort direction. Let me also set `aria-pressed` on the buttons for clarity, though not strictly required.

Let me reconsider the aria-sort. The requirement says: "The sorted column's `<th>` has `aria-sort="ascending"` or `aria-sort="descending"`; the other `<th>` have no `aria-sort` or `aria-sort="none"`." So I set aria-sort on the sorted th, and remove it (or set to "none") on others. I'll remove it, which satisfies "no aria-sort".

Now, let me think about the filter event. I'll use 'input' event on the filter input.

```javascript
  filterInput.addEventListener('input', function () {
    state.filter = filterInput.value;
    state.page = 1;
    render();
  });

  headerButtons.forEach(function (btn) {
    btn.addEventListener('click', function () {
      var col = btn.getAttribute('data-sort');
      if (state.sortColumn === col) {
        state.direction = state.direction === 'ascending' ? 'descending' : 'ascending';
      } else {
        state.sortColumn = col;
        state.direction = 'ascending';
      }
      state.page = 1;
      render();
    });
  });

  prevButton.addEventListener('click', function () {
    if (state.page > 1) {
      state.page -= 1;
      render();
    }
  });

  nextButton.addEventListener('click', function () {
    var filtered = getFilteredData();
    var sorted = getSortedData(filtered);
    var totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));
    if (state.page < totalPages) {
      state.page += 1;
      render();
    }
  });

  render();
```

Wait, there's a subtlety. The requirement says "Age sorts numerically". Since ages are numbers, `a.age - b.age` works. Good.

Let me double check the "No results" case. If filtered is empty, totalPages = max(1, ceil(0/10)) = max(1, 0) = 1. So page-info shows "Page 1 of 1". And pageRows is empty, so tbody gets the "No results" row. 

Now let me think about accessibility. The filter label is associated with the input via `for`/`id`. Good. The buttons have text. The table has a caption. The th have scope="col". Good.

For colour contrast, I need to make sure the text colour against the background has sufficient contrast (4.5:1 for normal text). Let me use a dark text on light background. Let me pick a colour scheme.

Let me use a white background with near-black text (#1a1a1a or #212529). Buttons with a dark background and white text, or white background with dark text. Let me make sure buttons meet contrast.

Let me think about the button state. Disabled buttons should still be distinguishable. WCAG requires that disabled/inactive states are visually evident. Let me use reduced opacity or a distinct style.

Let me write the CSS:

```css
:root {
  --bg: #ffffff;
  --fg: #1a1a1a;
  --muted: #555555;
  --accent: #0b5394;  /* dark blue for good contrast */
  --accent-fg: #ffffff;
  --border: #767676;
  --hover: #e7f0f9;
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
  background: var(--bg);
  color: var(--fg);
}

main {
  max-width: 720px;
  margin: 0 auto;
}

h1 {
  margin: 0 0 1rem;
}

.controls {
  margin-bottom: 1rem;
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
  font-family: inherit;
  border: 2px solid var(--border);
  border-radius: 4px;
  min-width: 18rem;
  color: var(--fg);
  background: #fff;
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
  border-bottom: 2px solid var(--border);
  background: #f0f0f0;
}

tbody tr:nth-child(even) {
  background: #fafafa;
}

th button {
  font: inherit;
  font-size: 1rem;
  font-weight: 600;
  color: var(--accent);
  background: transparent;
  border: none;
  padding: 0;
  cursor: pointer;
  text-align: left;
}

th button:hover {
  text-decoration: underline;
  background: var(--hover);
}

th button:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

.pagination {
  display: flex;
  align-items: center;
  gap: 1rem;
}

.pagination button {
  font: inherit;
  font-size: 1rem;
  padding: 0.5rem 1rem;
  color: var(--accent-fg);
  background: var(--accent);
  border: 2px solid var(--accent);
  border-radius: 4px;
  cursor: pointer;
}

.pagination button:hover:not(:disabled) {
  background: #083d6d;
  border-color: #083d6d;
}

.pagination button:focus-visible {
  outline: 3px solid var(--fg);
  outline-offset: 2px;
}

.pagination button:disabled {
  color: #a0a0a0;
  background: #eaeaea;
  border-color: #d0d0d0;
  cursor: not-allowed;
  opacity: 0.7;
}

#page-info {
  font-weight: 600;
}
```

Let me check the colour contrast:
- `--accent: #0b5394` - this is a dark blue. Against white, contrast ratio? Let me compute. #0b5394 = rgb(11, 83, 148). White = rgb(255,255,255). 

Relative luminance:
- For white: L = 1.0
- For (11, 83, 148): 
  - R: 11/255 = 0.0431, linearized: 0.0431^2.2-ish... let me use the sRGB formula.
  - Actually, the formula: c <= 0.03928 → c/16.0, else ((c+0.055)/1.055)^2.4
  - R: 0.0431 > 0.03928, so ((0.0431+0.055)/1.055)^2.4 = (0.0981/1.055)^2.4 = (0.0930)^2.4
    - ln(0.0930) = -2.375, *2.4 = -5.70, exp = 0.00333
  - G: 83/255 = 0.3255, ((0.3255+0.055)/1.055)^2.4 = (0.3805/1.055)^2.4 = (0.3607)^2.4
    - ln(0.3607) = -1.020, *2.4 = -2.448, exp = 0.0864
  - B: 148/255 = 0.5804, ((0.5804+0.055)/1.055)^2.4 = (0.6354/1.055)^2.4 = (0.6023)^2.4
    - ln(0.6023) = -0.507, *2.4 = -1.217, exp = 0.296
  - L = 0.2126*0.00333 + 0.7152*0.0864 + 0.0722*0.296 = 0.000708 + 0.0618 + 0.02137 = 0.0839
- Contrast = (1.0 + 0.05) / (0.0839 + 0.05) = 1.05 / 0.1339 = 7.84

That's good, well above 4.5:1. White text on #0b5394 is fine.

- `--fg: #1a1a1a` on white: near black, contrast ~ 17:1. Good.
- `--muted: #555555` - I'm not using this actually. Let me remove it.
- The header button text `--accent` on `#f0f0f0` background (light grey). Let me check contrast of #0b5394 on #f0f0f0.
  - #f0f0f0 = rgb(240,240,240). 
  - L for 240: 240/255 = 0.941, ((0.941+0.055)/1.055)^2.4 = (0.996/1.055)^2.4 = (0.944)^2.4
    - ln(0.944) = -0.0576, *2.4 = -0.138, exp = 0.871
  - L = 0.871 (all channels equal)
  - Contrast = (0.871 + 0.05) / (0.0839 + 0.05) = 0.921 / 0.1339 = 6.88
  
  Good, above 4.5:1.

- Disabled button: grey text #a0a0a0 on #eaeaea background. That's low contrast, but disabled buttons are exempt from contrast requirements (they're inactive). WCAG 1.4.11 Non-text Contrast requires that visual presentation of a component has a contrast ratio of at least 3:1 against adjacent colours. But disabled buttons... Actually, the requirement for disabled state is more about 2.4.3 Focusable / 2.4.7 Focus Visible and 3.2.2. The key is that the disabled state is visually evident. With opacity 0.7 and a distinct grey, it should be fine. Actually let me make the disabled state clearer.

Actually, let me reconsider. The main concern is that the active buttons have good contrast, which they do. The disabled state just needs to be visibly different, which it is (greyed out).

Let me also make sure focus-visible outlines are visible. The outline on the pagination buttons is 3px solid var(--fg) (near black), visible. On header buttons, 3px solid var(--accent). Good.

Now, let me reconsider the filter input border. It's 2px solid #767676. That's fine for visibility (3:1 against white? #767676 = rgb(118,118,118). L: 118/255 = 0.463, ((0.463+0.055)/1.055)^2.4 = (0.518/1.055)^2.4 = (0.491)^2.4. ln(0.491) = -0.711, *2.4 = -1.706, exp = 0.181. Contrast = (1.05)/(0.181+0.05) = 1.05/0.231 = 4.54. OK just above 3:1, fine for UI component).

Now let me reconsider a subtle issue: the requirement says the filter should match name OR city. I did that. Good.

Let me reconsider the sort toggle. "clicking a header button sorts by that column ascending; clicking the same one again toggles to descending." So first click on a new column = ascending. Second click on same = descending. Third click = ascending again. My logic handles that. Good.

Now, "Sorting keeps the current filter and goes back to page 1." My render() uses current filter and sets page to 1. Good.

Let me reconsider the aria-sort removal. When I removeAttribute, the th has no aria-sort. That satisfies "no aria-sort". Good.

Now let me reconsider: should the header buttons have aria-pressed? It's good practice but not required. Let me add aria-pressed to indicate sort state. Actually, when a column is sorted, the button is "pressed". Let me add it for better UX. But I need to make sure it doesn't cause issues. Let me add `aria-pressed` = true/false.

Actually, let me reconsider. aria-pressed on a button used for sorting is a bit unusual. The more appropriate ARIA pattern is aria-sort on the th (which I'm doing). Let me keep aria-pressed as a nice-to-have but it's optional. I'll include it since it helps convey state, but actually it might be redundant. Let me keep it minimal and just rely on aria-sort. Actually, let me add aria-pressed for clarity since the button is the interactive element. Hmm, but aria-pressed implies toggle behavior. Sorting does toggle. Let me add it.

Actually, I'll keep it simple. Let me not add aria-pressed to avoid confusion, and rely on aria-sort which is the correct attribute for table headers. Actually, you know what, many examples add aria-pressed. Let me think about what's cleanest for accessibility testing.

The task says "No WCAG 2 A/AA accessibility violations". aria-pressed is not required by WCAG. aria-sort is the correct attribute. Let me just use aria-sort. But I'll add aria-label to buttons? No, buttons have text. 

Let me reconsider focus management. When clicking sort or pagination, focus stays on the button, which is fine. The page-info updates via textContent; if I add role="status" (polite live region), screen readers will announce it. But actually, since focus stays on the button which has the label, the user will hear the button label. Adding a live region is a bonus. Let me add role="status" to the page-info span so changes are announced. That's a good accessibility practice.

Wait, but if I add role="status" and update textContent, it announces "Page 2 of 3". That's helpful. Let me keep it.

Now, let me reconsider the initial render. On load, state.page = 1, no filter, no sort. So rows in original order, page 1. 25 rows → 3 pages (10, 10, 5). Page 1 shows rows 0-9. prev disabled, next enabled. Good.

Let me double-check: 25 rows, 10 per page. ceil(25/10) = 3 pages. Page 1: rows 0-9, page 2: rows 10-19, page 3: rows 20-24. prev disabled on page 1, next disabled on page 3. Good.

Let me also handle the edge case where filtering reduces to fewer than 10 rows. totalPages = 1, so next disabled on page 1. Good.

Now let me finalize the code. Let me also make sure I use `data.js` loaded before `app.js`. In the HTML, I'll put `<script src="data.js"></script>` before `<script src="app.js"></script>`.

Let me reconsider whether I should reference `window.PEOPLE`. The data.js sets `window.PEOPLE`. Since it's loaded before app.js, `window.PEOPLE` will be available when app.js runs. But app.js runs at the end of body, after DOM is parsed. Actually, the script tags are at the end of body, so DOM is ready. But to be safe, I could wrap in DOMContentLoaded or just rely on position. Since scripts are at the bottom, the DOM is parsed. My getElementById calls will work. Good.

Actually, wait - the original HTML has `<script src="app.js"></script>` at the end of body. If I keep the script at the end, the DOM is available. Good. Let me keep that structure and just add data.js before it.

Let me now also think: the task says the tbody should initially have content. Actually, "Initially: page 1, rows in the original data order." So app.js renders the initial rows. The tbody starts empty in HTML and gets populated by app.js. That's fine.

Let me reconsider the "No results" row. It should have a single cell spanning all columns (colspan="3") with text "No results". The requirement says "the `<tbody>` contains a single row whose text is 'No results'". A single td with colspan=3 works, and the row's text is "No results". Good.

Now let me reconsider the structure of the th. The requirement: "a `<thead>` with exactly 3 `<th scope="col">` in the order Name, Age, City (each containing a `<button>` with that text)". So each th contains a button with the column name text. I have `<th scope="col"><button ...>Name</button></th>`. Good.

Let me write the final files.

Actually, let me reconsider the sort comparison for localeCompare. For names like "Ada Lovelace" vs "Alan Turing", localeCompare handles it. For cities, similar. Good.

Let me reconsider numeric sort for age. Ages are integers. `a.age - b.age`. Good. But what if age is stored as string? In data.js, ages are numbers. So numeric comparison works. But to be robust, I could coerce. Let me just use the values directly since they're numbers.

Let me also double check: the requirement says "Age sorts numerically". If I used localeCompare on numbers, it would sort lexicographically which is wrong. So I must use subtraction for age. I do. Good.

Now, let me reconsider one thing about the filter. "show only rows whose name OR city contains the text (case-insensitive)". I lowercase the term and compare against lowercased name/city using indexOf. Good. Actually, I could use includes() which is cleaner. Let me use includes().

```javascript
.filter(function (entry) {
  return entry.item.name.toLowerCase().includes(term) ||
         entry.item.city.toLowerCase().includes(term);
});
```

includes is well supported. Good.

Let me reconsider trim(). The requirement says "contains the text". If the user types spaces, trimming might change behavior. Let me not trim, just use the raw value lowercased. Actually, if the filter is empty string, includes() would match everything (empty string is included in everything). So I need to handle empty case. Let me check: if term is '', then `'Ada'.includes('')` is true. So all rows match. That's fine actually - empty filter shows all. But I have a special case for empty term that returns all data. Either way works. Let me simplify: I don't need the special case because empty term matches all. But the special case avoids the map/filter overhead and is clearer. Let me keep the special case for empty (returns all in original order).

Actually, let me just handle it uniformly. If term is empty, `.filter` with includes('') returns all. That's the same as the special case. So I can drop the special case. But wait, I want original order preserved. The map preserves order, and filter preserves order. So even without the special case, original order is preserved. Let me simplify by removing the special case. Actually, let me keep it simple and just always map+filter. It's cleaner.

Hmm, but there's a subtle issue: if term is empty, `term = state.filter.trim().toLowerCase()`. If state.filter is "  " (spaces), trim makes it '', and includes('') matches all. Without trim, "  " wouldn't match anything. The requirement says "contains the text". If someone types spaces, technically nothing contains spaces unless the data has spaces. Names/cities don't have leading spaces. So typing spaces should show no results. But that's an edge case. Let me not trim, to be literal about "contains the text". Actually, let me reconsider.

The requirement: "show only rows whose name OR city contains the text (case-insensitive)". "the text" = the current input value. So if input is "  ", does any name contain "  "? No. So no results. That's the literal interpretation. Let me not trim. But then empty input "" → includes('') → all match. That's the correct behavior for empty. Good.

So:
```javascript
function getFilteredData() {
  var term = state.filter.toLowerCase();
  return data
    .map(function (item, index) {
      return { item: item, index: index };
    })
    .filter(function (entry) {
      return entry.item.name.toLowerCase().includes(term) ||
             entry.item.city.toLowerCase().includes(term);
    });
}
```

When term is '', includes('') is true for all, so all match. Good. No special case needed.

Let me finalize.

One more consideration: the `role="status"` on page-info. When focus is on a button and I update the live region, it announces. But there might be a concern: if the live region text doesn't change, it won't re-announce. That's fine.

Also, I should make sure the page-info is not just visually present but announced. role="status" (polite) is good.

Let me also reconsider: should the table have `role="grid"` or is a native table enough? A native table with proper th scope and caption is accessible as a table. Screen readers announce it as a table. No need for grid role. Good.

Let me write the final version.

Actually, let me reconsider the sort button aria. When a button sorts a column, it might be nice to indicate. But aria-sort on th is the standard. Let me also set the button's text to reflect direction? No, keep it simple. The th aria-sort conveys it.

Let me reconsider whether I need to update the header button to show which column is active visually. I could add a class or the aria-sort handles it. The aria-sort on th is enough for screen readers. For sighted users, the hover underline and the sorted column... hmm, maybe I should add a visual indicator. But it's not required. Let me add a subtle visual: when sorted, maybe the th has a different background or the button shows an arrow. Actually, let me add an arrow indicator based on direction. But that requires modifying the button text. Let me keep it minimal - the aria-sort is the accessibility requirement, and I'll leave visual as is. Actually, let me add a small visual cue by adding a class to the active th. Hmm, but that's extra. Let me keep it clean with just aria-sort.

Actually, for good UX and to clearly show sort state, let me add a visual indicator. I'll set aria-sort (required) AND add a class to the active button/th. But to keep it simple, let me just rely on aria-sort. The task emphasizes accessibility, and aria-sort is the key. Let me keep it.

Wait, but let me reconsider - the task says "The sorted column's `<th>` has `aria-sort`". So the th must have aria-sort. I do that. Good.

Let me reconsider the disabled button styling for contrast. WCAG 1.4.11 (Non-text contrast) is a Level AA success criterion. It applies to "visual presentation of boundaries of interactive components". For a disabled button, the boundary... hmm. Actually, WCAG 1.4.11 applies to graphical objects like form fields, icons, etc. A disabled button's contrast... The button still has a border. Let me make sure the disabled button border has 3:1 contrast against the page background.

Disabled button: background #eaeaea, border 2px solid #d0d0d0. Is #d0d0d0 against #ffffff (page bg) at least 3:1? 
- #d0d0d0 = rgb(208,208,208). L: 208/255 = 0.816, ((0.816+0.055)/1.055)^2.4 = (0.871/1.055)^2.4 = (0.8255)^2.4. ln(0.8255) = -0.1917, *2.4 = -0.460, exp = 0.631.
- Page bg white L = 1.0.
- Contrast = (1.0+0.05)/(0.631+0.05) = 1.05/0.681 = 1.54. That's below 3:1!

So the disabled button's border might not meet 3:1 contrast against the white page. But wait, the disabled button sits on the white page, and its border is #d0d0d0. Hmm. Actually, the concern is whether the button is distinguishable. With opacity 0.7 applied to the whole button, it visually appears greyed. But the border color #d0d0d0 on white is low contrast.

Let me reconsider. Actually, the disabled state is usually conveyed by the fill color difference, not the border. The disabled button has background #eaeaea vs enabled #0b5394. That's a big visual difference. And the text colour changes from white to grey. So the disabled state is evident. 

But to be safe with 1.4.11, let me make sure the button shape is distinguishable. Actually, the whole point of 1.4.11 is that users who can't perceive certain colour distinctions can still find the component. A disabled button that's clearly greyed out (different fill) should be fine. The 3:1 requirement is for the boundary, and while my border is light, the fill difference makes it clear.

Let me reconsider - maybe I'm overcomplicating. Let me just make the disabled button clearly different. Actually, let me keep opacity but ensure the fill is clearly different from the page. #eaeaea vs #ffffff is a subtle difference. Combined with the grey text and light border, a low-vision user might struggle. 

Let me change the disabled button to have a more distinct appearance. Perhaps a solid grey fill that's clearly different, like #bdbdbd, with darker text. But then the text contrast... #333333 on #bdbdbd: 
- #333333 = rgb(51,51,51). L: 51/255 = 0.2, ((0.2+0.055)/1.055)^2.4 = (0.255/1.055)^2.4 = (0.2417)^2.4. ln(0.2417) = -1.42, *2.4 = -3.41, exp = 0.033.
- #bdbdbd L: 189/255 = 0.741, ((0.741+0.055)/1.055)^2.4 = (0.796/1.055)^2.4 = (0.7546)^2.4. ln(0.7546) = -0.2814, *2.4 = -0.675, exp = 0.509.
- Contrast = (0.509+0.05)/(0.033+0.05) = 0.559/0.083 = 6.7. Good.

So disabled button with #bdbdbd fill and #333333 text has good contrast (6.7:1) and is clearly different from enabled. But is it clearly "disabled"? A grey button that's not clickable... The convention is grey = disabled. Let me use that. But actually, some might argue a fully greyed button should have even lower contrast to signal disabled. But for accessibility, having good contrast is fine; the disabled attribute + visual difference conveys it.

Hmm, let me reconsider. Actually, the cleanest accessible approach: keep enabled buttons with strong contrast, and make disabled buttons clearly distinct (lighter fill, different cursor, and the disabled attribute). Let me use:
- Disabled: background #e0e0e0, border #bdbdbd, text #666666. 
  - Text #666666 on #e0e0e0: 
    - #666666 = rgb(102,102,102). L: 102/255 = 0.4, ((0.4+0.055)/1.055)^2.4 = (0.455/1.055)^2.4 = (0.4313)^2.4. ln(0.4313) = -0.841, *2.4 = -2.018, exp = 0.133.
    - #e0e0e0 = rgb(224,224,224). L: 224/255 = 0.878, ((0.878+0.055)/1.055)^2.4 = (0.933/1.055)^2.4 = (0.8844)^2.4. ln(0.8844) = -0.1228, *2.4 = -0.295, exp = 0.744.
    - Contrast = (0.744+0.05)/(0.133+0.05) = 0.794/0.183 = 4.34. Above 4.5? No, 4.34 is below 4.5 but above 3. For text, normal text needs 4.5:1. Hmm, 4.34 is just below. Let me use darker text.
  
Let me use text #555555 on #e0e0e0:
- #555555 L: computed earlier ~0.211.
- Contrast = (0.744+0.05)/(0.211+0.05) = 0.794/0.261 = 3.04. Below 4.5.

Hmm. Let me use text #444444 on #e0e0e0:
- #444444 L: 68/255 = 0.2667, ((0.2667+0.055)/1.055)^2.4 = (0.3217/1.055)^2.4 = (0.305)^2.4. ln(0.305) = -1.187, *2.4 = -2.849, exp = 0.0579.
- Contrast = (0.744+0.05)/(0.0579+0.05) = 0.794/0.108 = 7.34. Good.

So disabled button: background #e0e0e0, text #444444, border #bdbdbd. Contrast 7.34:1 for text. 

But wait, is a disabled button required to have text contrast ≥ 4.5:1? WCAG 1.4.3 (Contrast (Minimum)) applies to text. A disabled button's text is still text. But actually, disabled text is often exempt because it's not interactive. However, to be safe, let me make sure it has good contrast anyway. 7.34:1 is fine.

Also 1.4.11 non-text contrast for the button boundary: border #bdbdbd on white page. #bdbdbd L = 0.509 (computed earlier). Contrast with white = (1.05)/(0.559) = 1.88. Below 3:1. Hmm.

But actually, the disabled button fill #e0e0e0 is adjacent to the white page. The "boundary" of the button... The button's boundary is its border. If the border is low contrast, the button outline isn't clearly visible against the page. But the fill #e0e0e0 vs white #ffffff: L(e0e0e0) = 0.744, contrast with white = (1.05)/(0.794) = 1.32. Also low.

So the disabled button is hard to distinguish from the page by contrast alone. But it's clearly different from the ENABLED button (which is dark blue). Since there are two buttons (prev and next), and one is disabled while the other is active, the contrast between them is high. But each individual disabled button against the page background is low contrast.

For 1.4.11, the requirement is about the visual presentation being clear. A common interpretation is that the component must be distinguishable. Given that disabled buttons are visually greyed and the enabled ones are blue, and focus rings are available, I think it's acceptable. But to be extra safe, let me give the disabled button a border that's more visible, or add a subtle shadow.

Alternatively, I could keep the disabled button border at a darker colour. Let me use border #999999 for disabled. #999999 L: 153/255 = 0.6, ((0.6+0.055)/1.055)^2.4 = (0.655/1.055)^2.4 = (0.6208)^2.4. ln(0.6208) = -0.4768, *2.4 = -1.144, exp = 0.3185. Contrast with white = (1.05)/(0.3685) = 2.85. Still below 3.

Hmm. Let me use border #767676 (which I computed has 4.54:1 with white). That meets 3:1. So disabled button border #767676. And fill #e0e0e0, text #444444.

Wait, but if the disabled button has a dark-ish border (#767676) but light fill (#e0e0e0), it might look odd. Let me reconsider.

Actually, maybe simpler: don't change the fill much, just make the border prominent. Or, honestly, the cleanest approach for accessibility is to keep disabled buttons visually distinct via a combination of fill and border.

Let me reconsider the whole approach. Maybe I'm overthinking 1.4.11. Let me re-read: "Visual presentation of boundaries of interactive components ... have a contrast ratio of at least 3:1 against adjacent colours." For disabled components, they're not interactive. But the button is still a "component". The disabled state just means it's currently not usable.

I think the safest bet is to make the disabled button clearly different from both the page and the enabled buttons. Let me use:
- Disabled fill: #d4d4d4 (a medium grey, clearly different from white page)
- Disabled border: #999999 (darker, for boundary contrast)
- Disabled text: #333333 (dark)

Check:
- #d4d4d4 L: 212/255 = 0.831, ((0.831+0.055)/1.055)^2.4 = (0.886/1.055)^2.4 = (0.84)^2.4. ln(0.84) = -0.174, *2.4 = -0.418, exp = 0.658. Contrast with white = (1.05)/(0.708) = 1.48. Low, but the fill difference from white is subtle.
- Border #999999 L = 0.3185, contrast with white = 2.85. Below 3.

Ugh, still not quite. Let me use border #666666 for disabled:
- #666666 L = 0.133, contrast with white = (1.05)/(0.183) = 5.74. Above 3. Good.

So disabled button: fill #d4d4d4, border #666666, text #333333.
- Text #333333 on fill #d4d4d4: #333333 L = 0.033, #d4d4d4 L = 0.658. Contrast = (0.658+0.05)/(0.033+0.05) = 0.708/0.083 = 8.53. Good.
- Border #666666 on white: 5.74. Good for boundary.

But does a #d4d4d4 fill with #666666 border look like a disabled button? It's a grey button with a darker grey border. Yes, that reads as disabled. And it's clearly different from the blue enabled buttons. 

Actually, let me simplify and just make the disabled button have a clearly visible outline. Let me go with:
```css
.pagination button:disabled {
  color: #333333;
  background: #d4d4d4;
  border-color: #666666;
  cursor: not-allowed;
}
```

That gives good contrast for text and boundary, and is clearly distinct from enabled buttons.

OK here's my concern - I might be overengineering. Let me step back. The enabled buttons have excellent contrast. The disabled buttons need to be visibly distinct. The simplest robust approach: disabled buttons get a grey fill and darker text and a visible border, which I've sorted out. Let me go with the values above.

Now let me also double check the enabled button hover. Enabled: #0b5394 fill, white text. Hover: #083d6d fill (darker). White text on #083d6d: 
- #083d6d = rgb(8,61,109). L: 
  - R: 8/255 = 0.0314 < 0.03928, so 0.0314/16 = 0.00196
  - G: 61/255 = 0.239, ((0.239+0.055)/1.055)^2.4 = (0.294/1.055)^2.4 = (0.2787)^2.4. ln(0.2787) = -1.277, *2.4 = -3.065, exp = 0.0466
  - B: 109/255 = 0.4275, ((0.4275+0.055)/1.055)^2.4 = (0.4825/1.055)^2.4 = (0.4574)^2.4. ln(0.4574) = -0.782, *2.4 = -1.877, exp = 0.153
  - L = 0.2126*0.00196 + 0.7152*0.0466 + 0.0722*0.153 = 0.000417 + 0.03333 + 0.01105 = 0.0448
- Contrast white on #083d6d = (1.05)/(0.0948) = 11.07. Good.

OK. Now let me also reconsider: the header buttons. They have text #0b5394 on th background #f0f0f0. Contrast 6.88 (computed). Good. On hover, background #e7f0f9 (lighter). #0b5394 on #e7f0f9:
- #e7f0f9 = rgb(231,240,249). L ≈ high. 
  - R: 231/255 = 0.906, ((0.906+0.055)/1.055)^2.4 = (0.961/1.055)^2.4 = (0.9109)^2.4. ln(0.9109) = -0.0933, *2.4

Time is up. Stop thinking and write the final answer now.