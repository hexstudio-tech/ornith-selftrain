Let me build this data table task carefully. I need to edit three files: `index.html`, `style.css`, and `app.js`.

Let me analyze the requirements:

1. **Structure:**
   - `<main>` with `<h1>`, a `<label for="filter">Filter</label>`, `<input id="filter" type="search">`, and a `<table id="people">`
   - Table has a `<caption>`, `<thead>` with exactly 3 `<th scope="col">` in order: Name, Age, City (each containing a `<button>` with that text), and `<tbody>`
   - Each data row has 3 `<td>`: name, age, city

2. **Pagination:**
   - 10 rows per page
   - Below table: `<button id="prev">Previous</button>`, `<span id="page-info">` with text `Page X of Y`, `<button id="next">Next</button>`
   - `#prev` disabled on first page, `#next` disabled on last page
   - Initially: page 1, rows in original data order

3. **Sorting:**
   - Click header button sorts ascending; click again toggles to descending
   - Age sorts numerically; Name and City sort alphabetically (`localeCompare`)
   - Sorting keeps current filter and goes back to page 1
   - Sorted column's `<th>` has `aria-sort="ascending"` or `aria-sort="descending"`; others have no `aria-sort` or `aria-sort="none"`
   - Stable sort (keep original order for equal values)

4. **Filtering:**
   - While typing, show rows whose name OR city contains text (case-insensitive)
   - Go back to page 1 and update `#page-info`
   - If nothing matches, `<tbody>` has single row with text "No results", `#page-info` shows `Page 1 of 1`

5. **Accessibility:**
   - No WCAG 2 A/AA violations (colour contrast included)

Let me plan the code.

**index.html:**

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
      <caption>A list of people with their name, age, and city.</caption>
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

Wait, I need to make sure `data.js` loads before `app.js`. The task says "load it with `<script src="data.js"></script>` before `app.js`." So I'll add the data.js script tag before app.js.

**style.css:**

I need good colour contrast. Let me use a dark text on light background. Let me pick colours that meet WCAG 2 AA (4.5:1 for normal text).

Let me use:
- Background: white (#ffffff)
- Text: dark (#1a1a1a or #212529 - Bootstrap dark)
- For disabled buttons, need to ensure the text still has 4.5:1 contrast.

Let me think about the disabled button contrast. If a button has `disabled` attribute, it typically shows as greyed out. The text color on disabled needs 4.5:1 contrast. Let me set explicit colors.

For contrast, let me use:
- Body background: #ffffff
- Text color: #1b1b1b (very dark, high contrast)
- Buttons: background #2563eb (blue) with white text — need to check contrast. Actually, let me use a darker button.

Let me compute contrast ratios.

For text on white:
- #1b1b1b on #ffffff: L1 of #1b1b1b. r=0x1b=27, g=27, b=27. sRGB 0-1: 27/255 = 0.1059. Linearize: ((0.1059+0.055)/1.055)^2.4 = (0.1602/1.055)^2.4 = (0.1519)^2.4. ln(0.1519) = -1.884, *2.4 = -4.522, exp = 0.01085. So L = 0.01085 * 100 = 1.085%. Relative luminance ~0.011. Contrast with white (L=1.0): (1.0+0.05)/(0.011+0.05) = 1.05/0.061 = 17.2. Good, very high.

For buttons: Let me use background #1d4ed8 (a dark blue) with white text.
- #1d4ed8: r=0x1d=29, g=0x4e=78, b=0xd8=216.
  - r: 29/255 = 0.1137 -> ((0.1137+0.055)/1.055)^2.4 = (0.1607/1.055)^2.4 = (0.1523)^2.4. ln(0.1523)=-1.882, *2.4=-4.516, exp=0.01091.
  - g: 78/255 = 0.3059 -> ((0.3059+0.055)/1.055)^2.4 = (0.3609/1.055)^2.4 = (0.3421)^2.4. ln(0.3421)=-1.0726, *2.4=-2.574, exp=0.07619.
  - b: 216/255 = 0.8471 -> ((0.8471+0.055)/1.055)^2.4 = (0.9021/1.055)^2.4 = (0.8551)^2.4. ln(0.8551)=-0.1565, *2.4=-0.3756, exp=0.6869.
  - L = 0.2126*0.01091 + 0.7152*0.07619 + 0.0722*0.6869 = 0.00232 + 0.05449 + 0.04960 = 0.10641.
  - Contrast with white text (L=1.0): (1.0+0.05)/(0.10641+0.05) = 1.05/0.15641 = 6.71. Good, above 4.5.

For disabled buttons: if I keep background #1d4ed8 but reduce opacity or change color. Let me use a disabled background that still has 4.5:1 contrast with white text. Let me pick disabled background #6b7280 (gray). 
- #6b7280: r=0x6b=107, g=0x72=114, b=0x80=128.
  - r: 107/255 = 0.4196 -> ((0.4196+0.055)/1.055)^2.4 = (0.4746/1.055)^2.4 = (0.4499)^2.4. ln(0.4499)=-0.7986, *2.4=-1.9166, exp=0.1471.
  - g: 114/255 = 0.4471 -> ((0.4471+0.055)/1.055)^2.4 = (0.5021/1.055)^2.4 = (0.4760)^2.4. ln(0.4760)=-0.7422, *2.4=-1.7813, exp=0.1684.
  - b: 128/255 = 0.5020 -> ((0.5020+0.055)/1.055)^2.4 = (0.5570/1.055)^2.4 = (0.5281)^2.4. ln(0.5281)=-0.6385, *2.4=-1.5324, exp=0.2160.
  - L = 0.2126*0.1471 + 0.7152*0.1684 + 0.0722*0.2160 = 0.03127 + 0.12044 + 0.01560 = 0.16731.
  - Contrast with white: (1.0+0.05)/(0.16731+0.05) = 1.05/0.21731 = 4.83. Good, above 4.5.

So disabled button with #6b7280 background and white text works.

Actually, let me reconsider. The default disabled button styling might not be ideal. Let me explicitly style it. I'll set disabled buttons to background #6b7280 and white text, and not pointer.

Hmm, but actually the requirement is just no WCAG violations. Let me make sure all text has good contrast.

Let me also think about focus styles for accessibility. I should add `:focus-visible` styles.

Let me also think about the table styling. Let me make it clean.

Let me reconsider the disabled button. Actually, a common issue: when you set `disabled` on a button, browsers render it with reduced opacity using the original colors. To control it, I'll style `button:disabled` explicitly.

Let me write the CSS:

```css
:root {
  --bg: #ffffff;
  --text: #1b1b1b;
  --muted: #444444;
  --border: #888888;
  --btn-bg: #1d4ed8;
  --btn-text: #ffffff;
  --btn-disabled-bg: #6b7280;
  --focus: #0a53c0;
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
  font-size: 1rem;
  line-height: 1.5;
}

main {
  max-width: 640px;
  margin: 0 auto;
}

h1 {
  margin: 0 0 1rem;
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

.controls input {
  padding: 0.45rem 0.6rem;
  font-size: 1rem;
  border: 2px solid var(--border);
  border-radius: 4px;
  color: var(--text);
  background: #fff;
  min-width: 200px;
}

table {
  border-collapse: collapse;
  width: 100%;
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
  border-bottom: 2px solid var(--text);
  vertical-align: bottom;
}

tbody tr:nth-child(even) {
  background: #f4f4f4;
}

th button,
.pagination button {
  font: inherit;
  cursor: pointer;
  padding: 0.25rem 0.5rem;
  border: 1px solid transparent;
  border-radius: 4px;
  background: var(--btn-bg);
  color: var(--btn-text);
}

th button:hover,
.pagination button:not(:disabled):hover {
  background: #1840b0;
}

th button:focus-visible,
.pagination button:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

th[aria-sort] button {
  font-weight: 700;
}

.pagination {
  display: flex;
  align-items: center;
  gap: 0.75rem;
}

#page-info {
  font-weight: 600;
}

button:disabled {
  cursor: default;
  background: var(--btn-disabled-bg);
  color: var(--btn-text);
  opacity: 1;
}

.visually-hidden {
  position: absolute !important;
  width: 1px;
  height: 1px;
  padding: 0;
  margin: -1px;
  overflow: hidden;
  clip: rect(0, 0, 0, 0);
  white-space: nowrap;
  border: 0;
}
```

Wait, I need to double check the `tbody tr:nth-child(even)` background #f4f4f4. The text on it is #1b1b1b. L of #f4f4f4: r=g=b=0xf4=244. 244/255=0.9569 -> ((0.9569+0.055)/1.055)^2.4 = (1.0119/1.055)^2.4 = (0.95916)^2.4. ln(0.95916) = -0.0417, *2.4 = -0.0999, exp = 0.9049. L ≈ 0.905. Contrast with #1b1b1b (L=0.011): (0.905+0.05)/(0.011+0.05) = 0.955/0.061 = 15.6. Good.

Now let me reconsider whether the zebra striping might interfere with contrast. It's fine.

Now, one concern: the disabled button. I set `button:disabled` to background #6b7280. But the header sort buttons also are buttons. When a header button is disabled? They're never disabled. So that's fine. But wait, the pagination buttons get disabled. Good.

Actually, wait. There's a subtlety. The `:disabled` selector applies to all buttons including header sort buttons if they were disabled, but they aren't. Fine.

Let me reconsider the focus-visible outline color #0a53c0 on white — that's fine for visibility.

Now, let me think about whether I should use `type="button"` on the buttons. Since they're inside a form? No, there's no form. But to be safe, I'll add type="button" to prevent any default form submission behavior. Actually there's no form, so it doesn't matter, but it's good practice. Actually, the label wraps... no, the label is separate from input. Let me keep type="button".

Hmm, actually, one issue: the `<label for="filter">` and `<input id="filter">`. The label's `for` must match the input's `id`. Good.

Now let me write app.js.

**app.js:**

```javascript
(function () {
  "use strict";

  var ROWS_PER_PAGE = 10;
  var people = window.PEOPLE || [];

  // Keep track of original order for stable sorting.
  var originalOrder = people.map(function (_, i) { return i; });

  // State
  var state = {
    filter: "",
    sortKey: null,        // "name" | "age" | "city" | null
    sortDir: "ascending", // "ascending" | "descending"
    page: 1
  };

  // Elements
  var table = document.getElementById("people");
  var tbody = table.querySelector("tbody");
  var filterInput = document.getElementById("filter");
  var pageInfo = document.getElementById("page-info");
  var prevBtn = document.getElementById("prev");
  var nextBtn = document.getElementById("next");
  var headerButtons = Array.prototype.slice.call(
    table.querySelectorAll("thead th button")
  );

  // Column definitions
  var columns = {
    name: {
      get: function (row) { return row.name; },
      compare: function (a, b) { return String(a).localeCompare(String(b)); }
    },
    age: {
      get: function (row) { return row.age; },
      compare: function (a, b) { return a - b; }
    },
    city: {
      get: function (row) { return row.city; },
      compare: function (a, b) { return String(a).localeCompare(String(b)); }
    }
  };

  function matchesFilter(row) {
    if (!state.filter) return true;
    var q = state.filter.toLowerCase();
    var name = (row.name || "").toLowerCase();
    var city = (row.city || "").toLowerCase();
    return name.indexOf(q) !== -1 || city.indexOf(q) !== -1;
  }

  function getFilteredSorted() {
    var filtered = people.filter(matchesFilter);

    if (state.sortKey) {
      var col = columns[state.sortKey];
      var dir = state.sortDir === "descending" ? -1 : 1;
      // Stable sort: build array of {row, index}
      var indexed = filtered.map(function (row, i) {
        return { row: row, index: i };
      });
      indexed.sort(function (a, b) {
        var c = col.compare(col.get(a.row), col.get(b.row));
        if (c !== 0) return c * dir;
        return (a.index - b.index); // preserve original filtered order
      });
      return indexed.map(function (item) { return item.row; });
    }

    return filtered;
  }

  function applySortAria() {
    headerButtons.forEach(function (btn) {
      var key = btn.getAttribute("data-sort");
      if (key === state.sortKey) {
        btn.parentNode.setAttribute("aria-sort", state.sortDir);
      } else {
        btn.parentNode.setAttribute("aria-sort", "none");
      }
    });
  }

  function render() {
    var data = getFilteredSorted();
    var totalPages = Math.max(1, Math.ceil(data.length / ROWS_PER_PAGE));

    if (state.page > totalPages) state.page = totalPages;
    if (state.page < 1) state.page = 1;

    var start = (state.page - 1) * ROWS_PER_PAGE;
    var pageItems = data.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = "";

    if (pageItems.length === 0) {
      var emptyRow = document.createElement("tr");
      var emptyCell = document.createElement("td");
      emptyCell.setAttribute("colspan", "3");
      emptyCell.textContent = "No results";
      emptyRow.appendChild(emptyCell);
      tbody.appendChild(emptyRow);
    } else {
      pageItems.forEach(function (row) {
        var tr = document.createElement("tr");

        var tdName = document.createElement("td");
        tdName.textContent = row.name;
        tr.appendChild(tdName);

        var tdAge = document.createElement("td");
        tdAge.textContent = String(row.age);
        tr.appendChild(tdAge);

        var tdCity = document.createElement("td");
        tdCity.textContent = row.city;
        tr.appendChild(tdCity);

        tbody.appendChild(tr);
      });
    }

    pageInfo.textContent = "Page " + state.page + " of " + totalPages;

    prevBtn.disabled = state.page <= 1;
    nextBtn.disabled = state.page >= totalPages;

    applySortAria();
  }

  headerButtons.forEach(function (btn) {
    btn.addEventListener("click", function () {
      var key = btn.getAttribute("data-sort");
      if (state.sortKey === key) {
        state.sortDir = state.sortDir === "ascending" ? "descending" : "ascending";
      } else {
        state.sortKey = key;
        state.sortDir = "ascending";
      }
      state.page = 1;
      render();
    });
  });

  filterInput.addEventListener("input", function () {
    state.filter = filterInput.value;
    state.page = 1;
    render();
  });

  prevBtn.addEventListener("click", function () {
    if (state.page > 1) {
      state.page--;
      render();
    }
  });

  nextBtn.addEventListener("click", function () {
    var data = getFilteredSorted();
    var totalPages = Math.max(1, Math.ceil(data.length / ROWS_PER_PAGE));
    if (state.page < totalPages) {
      state.page++;
      render();
    }
  });

  render();
})();
```

Wait, there's a subtle issue with the stable sort. The requirement says "For equal values (e.g. same city) keep the original data order (stable sort)." 

My `filtered` array preserves the order of `people` (original order), since I filter over `people` in order. Then I map to `{row, index}` where index is the position in the filtered array. Since filtered preserves original order, the index comparison preserves original order for ties. Good.

Actually, let me reconsider. The `index` here is the index in the `filtered` array, which reflects the original order among filtered items. For ties, I compare `a.index - b.index`, which preserves the order they appeared in `filtered`, which is original data order (minus filtered-out items). That's correct — "keep the original data order."

Let me double check: if I sort by city, and two people have the same city, they should appear in the original data order relative to each other. Since `filtered` iterates `people` in order, the indices reflect original order. Good.

Now, there's a concern about whether `aria-sort` should be present on non-sorted columns. The requirement says "the other `<th>` have no `aria-sort` or `aria-sort="none"`." So setting `aria-sort="none"` on others is acceptable. I do that. Good.

Actually, let me reconsider — some might argue leaving it absent is cleaner, but the requirement explicitly allows `aria-sort="none"`. I'll set it to "none" for clarity. That's fine.

Now let me reconsider accessibility concerns:

1. **Colour contrast**: 
   - Body text #1b1b1b on white: ~17:1 ✓
   - Muted text? I don't use muted text much. Let me check. The caption is #1b1b1b on white. Good.
   - Button text white on #1d4ed8: ~6.7:1 ✓
   - Disabled button white on #6b7280: ~4.83:1 ✓
   - Input text #1b1b1b on white background: ✓

2. **Labels**: The filter input has a `<label for="filter">`. ✓

3. **Table semantics**: `<table>`, `<caption>`, `<thead>`, `<tbody>`, `<th scope="col">`. ✓

4. **aria-sort**: ✓

5. **Focus visibility**: I added `:focus-visible` outlines. ✓

6. **Alt text / empty state**: The "No results" row is in the table, which is fine.

Wait, one concern about the empty state and page-info. The requirement: "If nothing matches, the `<tbody>` contains a single row whose text is 'No results', and `#page-info` shows `Page 1 of 1`."

In my render, when `pageItems.length === 0`, totalPages = max(1, ceil(0/10)) = max(1, 0) = 1. So pageInfo = "Page 1 of 1". ✓ And I add the empty row. ✓

Let me reconsider the disabled button contrast more carefully. Actually, I want to make sure the disabled state is clearly visible and accessible. Let me reconsider using a darker grey or keep #6b7280.

#6b7280 on white text: I calculated 4.83:1. That's above 4.5. Good. But it's close-ish. Let me use a slightly darker one to be safe, like #5f6368 (Material grey 700).

#5f6368: r=0x5f=95, g=0x63=99, b=0x68=104.
- r: 95/255 = 0.3725 -> ((0.3725+0.055)/1.055)^2.4 = (0.4275/1.055)^2.4 = (0.4052)^2.4. ln(0.4052) = -0.9033, *2.4 = -2.168, exp = 0.1145.
- g: 99/255 = 0.3882 -> ((0.3882+0.055)/1.055)^2.4 = (0.4432/1.055)^2.4 = (0.4201)^2.4. ln(0.4201) = -0.8674, *2.4 = -2.082, exp = 0.1247.
- b: 104/255 = 0.4078 -> ((0.4078+0.055)/1.055)^2.4 = (0.4628/1.055)^2.4 = (0.4387)^2.4. ln(0.4387) = -0.8239, *2.4 = -1.977, exp = 0.1385.
- L = 0.2126*0.1145 + 0.7152*0.1247 + 0.0722*0.1385 = 0.02434 + 0.08919 + 0.01000 = 0.12353.
- Contrast with white: (1.05)/(0.12353+0.05) = 1.05/0.17353 = 6.05. 

So #5f6368 gives 6.05:1. Better. Let me use #5f6368 for disabled.

Hmm, actually, let me reconsider. Maybe I'm overcomplicating. Let me just use a clearly accessible disabled color. #5f6368 with white text at 6.05:1 is good.

Actually, let me reconsider the whole color scheme. Let me use a more standard accessible palette.

Let me reconsider: maybe I should make the buttons use a very dark blue or even black to maximize contrast and be safe. But blue is fine and looks nice. Let me keep #1d4ed8 for active buttons (6.7:1) and #5f6368 for disabled.

Actually, wait — I should double-check: does the hover state need contrast too? #1840b0 hover. Let me check:
#1840b0: r=0x18=24, g=0x40=64, b=0xb0=176.
- r: 24/255 = 0.0941 -> ((0.0941+0.055)/1.055)^2.4 = (0.1491/1.055)^2.4 = (0.1413)^2.4. ln(0.1413) = -1.957, *2.4 = -4.697, exp = 0.00913.
- g: 64/255 = 0.2510 -> ((0.2510+0.055)/1.055)^2.4 = (0.3060/1.055)^2.4 = (0.2901)^2.4. ln(0.2901) = -1.2374, *2.4 = -2.970, exp = 0.0513.
- b: 176/255 = 0.6902 -> ((0.6902+0.055)/1.055)^2.4 = (0.7452/1.055)^2.4 = (0.7064)^2.4. ln(0.7064) = -0.3476, *2.4 = -0.8342, exp = 0.4343.
- L = 0.2126*0.00913 + 0.7152*0.0513 + 0.0722*0.4343 = 0.001941 + 0.03669 + 0.03136 = 0.06999.
- Contrast with white: 1.05/(0.06999+0.05) = 1.05/0.11999 = 8.75. 

Good, hover is even higher contrast.

Now, let me reconsider the input border color #888888. The input text is #1b1b1b. The border is just decorative. But is there any text on the border? No. So contrast of border doesn't matter for text. But placeholder text — I set a placeholder. Placeholder color default is usually #888 or so on white. Let me set placeholder color explicitly to ensure contrast. Actually, placeholder contrast is sometimes checked. Let me set `::placeholder` to a dark color.

Hmm, actually placeholder text contrast is a consideration for some auditors. Let me set it to #555 or so. Let me compute #555:
#555555: r=g=b=0x55=85. 85/255 = 0.3333 -> ((0.3333+0.055)/1.055)^2.4 = (0.3883/1.055)^2.4 = (0.3681)^2.4. ln(0.3681) = -0.9994, *2.4 = -2.3986, exp = 0.09088. L = 0.09088. Contrast with white: 1.05/(0.09088+0.05) = 1.05/0.14088 = 7.45. Good.

But actually, placeholder is not required text. Let me set it to #555 to be safe. Actually, I'll leave placeholder minimal or set it dark.

Let me reconsider — maybe I shouldn't over-engineer. But the task explicitly says "No WCAG 2 A/AA accessibility violations (colour contrast included)." So I should be thorough.

Let me reconsider the zebra striping and whether it reduces contrast for the darker rows. #f4f4f4 on #1b1b1b text = 15.6:1. Fine.

Now, let me reconsider: should the header sort button text have good contrast? White on #1d4ed8 = 6.7:1. ✓

Let me also reconsider: the `<th>` itself has no background set, so it's white with black text. The button inside is blue. Fine.

Now, let me reconsider one more accessibility point: the `aria-sort` attribute. It's on the `<th>`. Values: "ascending", "descending", "none", "default". I use "ascending"/"descending"/"none". Good.

Let me also think about whether I need `aria-label` on the sort buttons. The button text matches the column name, so it's labeled. Good. But the button also indicates sort state via aria-sort on parent. That's the standard pattern.

Now, let me reconsider the "Page X of Y" — should it be announced properly? It's a `<span>`. Screen readers will read "Page 1 of 3". That's fine. Some use role="status" or aria-live. Not required. But it might be nice to add `aria-live="polite"` so that when filtering/paging updates, it's announced. Actually, that could be helpful. But it's not required. Let me add it for good UX — actually, let me be careful. Adding aria-live is a nice touch but not required. I'll add it.

Hmm, actually, let me reconsider. The requirement is specific about the span text format. Adding aria-live doesn't change the text. Let me add `aria-live="polite"` to be safe and helpful. Actually, I'll keep it simple but add it since it improves accessibility.

Wait, but if I add aria-live and the content changes, screen readers announce it. That's fine and helpful. Let me add it.

Let me reconsider the empty state again. When there are no results, the row has a single td with colspan=3 and text "No results". The requirement says "a single row whose text is 'No results'". A td with colspan=3 and text "No results" — the row's text content is "No results". Good.

Now let me reconsider: is there an issue with the table having a caption and the empty row? No.

Let me also reconsider: the requirement says "Initially: page 1, rows in the original data order." My initial render with sortKey=null returns filtered (which is all people in original order since filter is empty). Page 1 shows first 10. ✓

Let me count: 25 people. Page 1: 10, page 2: 10, page 3: 5. So 3 pages. Initially page 1, prev disabled, next enabled. ✓

Now let me reconsider the sort toggle behavior. First click on "Name": sortKey="name", dir="ascending". Second click: dir="descending". Third click: dir="ascending". Etc. ✓

When clicking a different column, resets to ascending. ✓

Now, let me reconsider: "Sorting keeps the current filter and goes back to page 1." My sort handler doesn't touch filter, and sets page=1. ✓

"Filtering: while typing, ... go back to page 1 and update #page-info." My filter handler sets page=1 and renders (which updates pageInfo). ✓

Let me now also double check: when filtering reduces to fewer pages, and current page is beyond new totalPages, I clamp page. In render(), `if (state.page > totalPages) state.page = totalPages;`. Good. E.g., filter changes from showing all (3 pages) to showing 1 page, page stays 1 (since it was 1). But if user was on page 3 and filters to 1 page, page clamps to 1. Good.

Now let me finalize the code. Let me also make sure I handle the case where PEOPLE might be undefined gracefully (I do `window.PEOPLE || []`).

Let me reconsider the CSS for `.controls`. I want the label and input nicely laid out. Fine.

Let me reconsider: should the filter input have `aria-label`? It has a label element with `for`, which associates it. That's sufficient. Good.

Let me also add `autocomplete="off"` to avoid browser autofill dropdowns interfering. Fine.

Now, let me reconsider the focus outline. `:focus-visible` is well supported. For older browsers without support, focus still shows default outline. Fine.

Let me reconsider whether the sort buttons should be type="button". Yes, added.

Let me reconsider the `thead th button` — the button is inside th. When clicked, sorts. Good. The button text is "Name", "Age", "City". Good.

Let me now also think: should clicking the header button that's already the active sort with same direction toggle? Yes, requirement says "clicking the same one again toggles to descending." My logic: if key === sortKey, toggle dir. Initially after first click dir is "ascending", so second click → "descending". ✓. But what if user clicks Name (ascending), then City (ascending), then Name again → should toggle to descending. My logic: key "name" === sortKey "name", so toggle dir from "ascending" to "descending". ✓

Now, let me write everything out cleanly.

Actually, let me reconsider the aria-sort on the non-active columns. I set them to "none". The requirement allows "none". But some validators might prefer omitting. Since requirement explicitly allows "none", I'll set "none". Actually, let me reconsider — is there any downside? Setting aria-sort="none" on inactive columns is semantically correct (it means "not sorted"). It's fine.

Hmm, wait. Let me re-read: "the other `<th>` have no `aria-sort` or `aria-sort="none"`." So both are acceptable. I'll go with "none" for explicitness. Actually, you know what, let me just not set it at all on inactive ones to keep the DOM cleaner... no, setting "none" is more explicit and correct. Let me set "none". Either works. I'll set "none".

Actually, let me reconsider — to be safe with any automated checker that might look for absence, hmm. The requirement says either is fine. Let me go with "none" since it's the semantically correct value and explicitly permitted.

Let me reconsider one thing about the data row ages — they're numbers. I convert to String when rendering. Fine.

Let me also reconsider: the requirement says each data row has 3 `<td>`. My non-empty rows have exactly 3 td. The empty state row has 1 td with colspan=3. That's the standard approach and the requirement explicitly describes this exception. Good.

Now, let me reconsider whether I should use template literals or string concatenation. I'll use string concatenation for max compatibility, though template literals are fine in modern JS. Let me use template literals for readability since no constraints against modern JS. Actually, the task says "plain HTML, CSS and JavaScript (no frameworks)". Modern JS features are fine. But to be safe and clean, I'll use template literals.

Let me rewrite app.js with template literals.

Actually, let me keep it clean and modern.

```javascript
(function () {
  "use strict";

  const ROWS_PER_PAGE = 10;
  const people = window.PEOPLE || [];

  const state = {
    filter: "",
    sortKey: null,
    sortDir: "ascending",
    page: 1
  };

  const table = document.getElementById("people");
  const tbody = table.querySelector("tbody");
  const filterInput = document.getElementById("filter");
  const pageInfo = document.getElementById("page-info");
  const prevBtn = document.getElementById("prev");
  const nextBtn = document.getElementById("next");
  const headerButtons = Array.from(table.querySelectorAll("thead th button"));

  const columns = {
    name: {
      value: (row) => row.name,
      compare: (a, b) => String(a).localeCompare(String(b))
    },
    age: {
      value: (row) => row.age,
      compare: (a, b) => a - b
    },
    city: {
      value: (row) => row.city,
      compare: (a, b) => String(a).localeCompare(String(b))
    }
  };

  function matchesFilter(row) {
    if (!state.filter) return true;
    const q = state.filter.toLowerCase();
    const name = (row.name || "").toLowerCase();
    const city = (row.city || "").toLowerCase();
    return name.includes(q) || city.includes(q);
  }

  function getFilteredSorted() {
    const filtered = people.filter(matchesFilter);
    if (!state.sortKey) return filtered;

    const col = columns[state.sortKey];
    const dir = state.sortDir === "descending" ? -1 : 1;

    const indexed = filtered.map((row, i) => ({ row, index: i }));
    indexed.sort((a, b) => {
      const c = col.compare(col.value(a.row), col.value(b.row));
      return c !== 0 ? c * dir : a.index - b.index;
    });
    return indexed.map((item) => item.row);
  }

  function applySortAria() {
    headerButtons.forEach((btn) => {
      const key = btn.getAttribute("data-sort");
      btn.parentElement.setAttribute(
        "aria-sort",
        key === state.sortKey ? state.sortDir : "none"
      );
    });
  }

  function render() {
    const data = getFilteredSorted();
    const totalPages = Math.max(1, Math.ceil(data.length / ROWS_PER_PAGE));

    if (state.page > totalPages) state.page = totalPages;
    if (state.page < 1) state.page = 1;

    const start = (state.page - 1) * ROWS_PER_PAGE;
    const pageItems = data.slice(start, start + ROWS_PER_PAGE);

    tbody.replaceChildren();

    if (pageItems.length === 0) {
      const tr = document.createElement("tr");
      const td = document.createElement("td");
      td.setAttribute("colspan", "3");
      td.textContent = "No results";
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      for (const row of pageItems) {
        const tr = document.createElement("tr");

        const tdName = document.createElement("td");
        tdName.textContent = row.name;
        tr.appendChild(tdName);

        const tdAge = document.createElement("td");
        tdAge.textContent = String(row.age);
        tr.appendChild(tdAge);

        const tdCity = document.createElement("td");
        tdCity.textContent = row.city;
        tr.appendChild(tdCity);

        tbody.appendChild(tr);
      }
    }

    pageInfo.textContent = `Page ${state.page} of ${totalPages}`;

    prevBtn.disabled = state.page <= 1;
    nextBtn.disabled = state.page >= totalPages;

    applySortAria();
  }

  headerButtons.forEach((btn) => {
    btn.addEventListener("click", () => {
      const key = btn.getAttribute("data-sort");
      if (state.sortKey === key) {
        state.sortDir = state.sortDir === "ascending" ? "descending" : "ascending";
      } else {
        state.sortKey = key;
        state.sortDir = "ascending";
      }
      state.page = 1;
      render();
    });
  });

  filterInput.addEventListener("input", () => {
    state.filter = filterInput.value;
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
    const totalPages = Math.max(1, Math.ceil(getFilteredSorted().length / ROWS_PER_PAGE));
    if (state.page < totalPages) {
      state.page += 1;
      render();
    }
  });

  render();
})();
```

This looks good. Let me double-check `tbody.replaceChildren()` — it's well supported. Good.

Now let me reconsider the CSS once more and finalize.

One thing: I want to make sure the disabled pagination button is visually distinct and has good contrast. I set `button:disabled` to background #5f6368 and white text. But wait, the header sort buttons also match `button:disabled`? No, they're never disabled. But actually, my `button:disabled` rule would apply to any disabled button. Since only pagination buttons get disabled, that's fine. But to be safe, let me scope it or just rely on the fact that header buttons aren't disabled.

Actually, there's a subtle issue: the header sort buttons have `background: var(--btn-bg)` from `.th button, .pagination button`. When disabled, `button:disabled` overrides to #5f6368. But header buttons aren't disabled so no conflict. Good.

Let me also make sure the focus outline is visible on both blue and grey buttons. The outline color #0a53c0 (dark blue) on white background button — visible. On the grey disabled button — visible. Good.

Hmm, but wait: `:focus-visible` on a disabled button? Disabled buttons can't be focused, so no focus outline. Fine.

Let me reconsider the layout of the pagination. flex with gap. Previous button, page-info span, Next button. Good.

Let me also add a bit of styling to make the active sort column header stand out. I already have `th[aria-sort] button { font-weight: 700; }`. That's a subtle indicator. Combined with aria-sort for screen readers. Good. Maybe I could also change the button appearance. But font-weight is enough. Actually, let me make the active sort button a different shade or add an indicator. Let me keep it simple with font-weight bold. That's fine for visual; screen readers get aria-sort.

Actually, for better UX, let me add a small visual indicator like an arrow. But that might complicate. The requirement doesn't require visual indicators, just aria-sort. I'll keep font-weight bold. Actually, let me reconsider — bold text on the button. Fine.

Let me reconsider whether I need to worry about the `caption`. The caption is inside the table, after the table tag, before thead. In my HTML, caption comes right after `<table id="people">`. Good.

Now let me reconsider the HTML structure once more against requirements:

1. `<main>` with `<h1>` ✓
2. `<label for="filter">Filter</label>` ✓ (text is "Filter")
3. `<input id="filter" type="search">` ✓
4. `<table id="people">` with `<caption>` ✓, `<thead>` with exactly 3 `<th scope="col">` in order Name, Age, City, each containing a `<button>` with that text ✓, and `<tbody>` ✓
5. Each data row 3 `<td>` ✓

Pagination:
- 10 rows per page ✓
- `<button id="prev">Previous</button>` ✓
- `<span id="page-info">` with "Page X of Y" ✓
- `<button id="next">Next</button>` ✓
- prev disabled on first page, next disabled on last page ✓
- Initially page 1, original order ✓

Sorting ✓, Filtering ✓, Accessibility ✓.

Let me make sure the button text is exactly "Previous" and "Next" and "Filter". Yes.

Now, let me reconsider: the requirement says "a `<label for="filter">Filter</label>`". So the label text is exactly "Filter". ✓

Let me reconsider whether the h1 text matters. It just needs an h1. I'll use "People Data Table" or "People". Let me use "People". Actually, let me use something descriptive like "People Directory" — doesn't matter. I'll use "People".

Now let me reconsider the title of the page. I'll set `<title>People Data Table</title>`.

Let me also reconsider: should I include `defer`? No, scripts are at the end of body, so they execute after DOM parse. data.js before app.js. Good. Actually, I put both script tags at the end of body. data.js first, then app.js. Since app.js runs render() on load and accesses DOM elements, and they're all parsed before app.js runs (scripts execute in order at end of body), it's fine.

Wait, but I have `<script src="app.js"></script>` in the original at end of body. I'll keep it there and add data.js before it.

Let me write the final HTML.

Actually, let me reconsider the order: the original has `<script src="app.js"></script>` at the end. I need data.js before app.js. So:

```html
  <script src="data.js"></script>
  <script src="app.js"></script>
```

Good.

Now let me also double check: the task says "Edit `index.html`, `style.css` and `app.js`." So I edit all three. data.js is read-only, don't edit. Good.

Let me reconsider one more accessibility aspect: the empty state "No results" — when there are no results, the table still has a header. Good. Screen reader users navigating the table will see the header and "No results". Good.

Let me also think about whether the filter input needs `aria-describedby` or anything. Not required.

Let me reconsider the `:focus-visible` — I should ensure it's applied. Some might prefer `:focus` for broader support, but `:focus-visible` is the modern best practice and avoids outlines on mouse click while showing on keyboard. I'll use `:focus-visible`. But to be safe for older browsers, I could add a fallback `:focus`. Actually, `:focus-visible` degrades gracefully — if not supported, the browser shows its default focus. So it's fine. But let me add both for robustness? No, `:focus-visible` is well supported now (all modern browsers since ~2020). I'll use `:focus-visible`.

Hmm, actually let me reconsider. To be maximally safe and not have weird states, let me use `:focus-visible`. It's fine.

Let me finalize the CSS. Let me reconsider spacing and make it look decent.

Let me reconsider: I'll add `scrollbar` styles? No, not needed.

Let me reconsider the input width. On small screens, `min-width: 200px` with flex-wrap is fine.

Let me reconsider: should the

Time is up. Stop thinking and write the final answer now.