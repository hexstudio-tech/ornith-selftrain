Let me build this data table. I need to edit three files: `index.html`, `style.css`, and `app.js`.

Let me plan out the structure.

### index.html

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
          <th scope="col"><button type="button">Name</button></th>
          <th scope="col"><button type="button">Age</button></th>
          <th scope="col"><button type="button">City</button></th>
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

Wait, the task says: "load it with `<script src="data.js"></script>` before `app.js`." So I need to add the data.js script before app.js.

### style.css

I need good color contrast (WCAG 2 AA). Let me use a dark text on light background, or a clear theme.

Let me use a light theme with dark text for good contrast.

Let me think about contrast:
- Text color: #1a1a1a on white background - contrast ratio is very high (~18:1)
- Buttons: white background with dark text, or dark background with light text

Let me design:
- Body background: #ffffff
- Text: #1a1a1a
- Table border: #444
- Header background: #f0f0f0 (light), text #1a1a1a
- Button: background #ffffff, border #1a1a1a, text #1a1a1a (for good contrast). Disabled: #999.

Actually for buttons, let me use a solid color with white text. Let me use a dark blue or dark gray.

Let me use:
- Primary button: background #1a1a1a? No, let me use a nice color.

For accessibility, let me pick:
- Text: #111 (very dark)
- Buttons: background #2e4053 (dark slate) with white text - good contrast
- Or buttons with border.

Let me just make it clean and accessible.

Let me compute contrast for a few options.

#111 on #fff: contrast ratio = (0.05 + 0.05) / (0.001 + 0.05)... let me just use very dark text, it's safe.

For buttons, dark background with white text is safe.

Let me write the CSS.

### app.js

```javascript
(function () {
  'use strict';

  const PEOPLE = window.PEOPLE;
  const ROWS_PER_PAGE = 10;

  const tbody = document.querySelector('#people tbody');
  const filterInput = document.getElementById('filter');
  const pageInfo = document.getElementById('page-info');
  const prevBtn = document.getElementById('prev');
  const nextBtn = document.getElementById('next');
  const headerButtons = Array.from(document.querySelectorAll('#people thead th button'));

  // State
  let state = {
    page: 1,
    sortKey: null,      // 'name' | 'age' | 'city' | null
    sortDir: 'asc',     // 'asc' | 'desc'
    filter: ''
  };

  // Keep original order index for stable sort
  const indexed = PEOPLE.map((item, i) => ({ item, index: i }));

  function matchesFilter(row) {
    const q = state.filter.trim().toLowerCase();
    if (!q) return true;
    return row.name.toLowerCase().includes(q) || row.city.toLowerCase().includes(q);
  }

  function compare(a, b) {
    let va, vb;
    if (state.sortKey === 'age') {
      va = a.item.age;
      vb = b.item.age;
      return va - vb;
    }
    // name or city
    va = a.item[state.sortKey].toLowerCase();
    vb = b.item[state.sortKey].toLowerCase();
    return va.localeCompare(vb);
  }

  function getFilteredSorted() {
    let data = indexed.filter(matchesFilter);
    if (state.sortKey) {
      data = [...data].sort((a, b) => {
        const c = compare(a, b);
        return c === 0 ? a.index - b.index : c;
      });
      if (state.sortDir === 'desc') {
        data.reverse();
      }
    }
    return data;
  }
```

Wait, there's an issue with stable sort and descending. If I sort ascending with stable tie-break, then reverse, the tie-break order reverses too. That's not ideal for stability. Let me handle it differently.

For descending, I should sort and then within ties keep original order, but reversed comparison. Actually, the requirement says: "For equal values (e.g. same city) keep the original data order (stable sort)."

Hmm, but does that apply to both ascending and descending? Typically stable sort means equal elements retain their original relative order. For descending, "keep original data order" would mean... hmm. Let me think.

Actually the cleanest interpretation: stable sort keeps equal elements in their original order regardless of direction. So for descending, equal elements should still be in original order (not reversed).

Let me implement the comparison to handle direction properly:

```javascript
function getFilteredSorted() {
  let data = indexed.filter(matchesFilter);
  if (state.sortKey) {
    const dir = state.sortDir === 'desc' ? -1 : 1;
    data = [...data].sort((a, b) => {
      const c = compare(a, b);
      const signed = c * dir;
      return signed === 0 ? a.index - b.index : signed;
    });
  }
  return data;
}
```

This way, for descending, equal elements keep original order (a.index - b.index stays positive for a before b in original). Good.

Wait let me double check. compare returns c. For descending, dir = -1. signed = c * -1. For equal, c = 0, so tie-break = a.index - b.index. If a comes before b originally, a.index < b.index, so a.index - b.index < 0, so a comes first. Good, original order preserved.

For ascending, dir = 1, tie-break = a.index - b.index, original order preserved. Good.

Now the render function:

```javascript
  function render() {
    const data = getFilteredSorted();
    const totalPages = Math.max(1, Math.ceil(data.length / ROWS_PER_PAGE));
    if (state.page > totalPages) state.page = totalPages;
    if (state.page < 1) state.page = 1;

    const start = (state.page - 1) * ROWS_PER_PAGE;
    const pageData = data.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = '';

    if (pageData.length === 0) {
      const tr = document.createElement('tr');
      const td = document.createElement('td');
      td.colSpan = 3;
      td.textContent = 'No results';
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      for (const { item } of pageData) {
        const tr = document.createElement('tr');
        const tdName = document.createElement('td');
        tdName.textContent = item.name;
        const tdAge = document.createElement('td');
        tdAge.textContent = String(item.age);
        const tdCity = document.createElement('td');
        tdCity.textContent = item.city;
        tr.append(tdName, tdAge, tdCity);
        tbody.appendChild(tr);
      }
    }

    pageInfo.textContent = `Page ${state.page} of ${totalPages}`;

    prevBtn.disabled = state.page <= 1;
    nextBtn.disabled = state.page >= totalPages;

    // Update aria-sort
    headerButtons.forEach((btn) => {
      const col = btn.dataset.col;
      if (col === state.sortKey) {
        btn.setAttribute('aria-sort', state.sortDir === 'asc' ? 'ascending' : 'descending');
      } else {
        btn.setAttribute('aria-sort', 'none');
      }
    });
  }
```

Wait, I need to add data-col attribute to the buttons in HTML. Let me do that.

Event handlers:

```javascript
  headerButtons.forEach((btn) => {
    btn.addEventListener('click', () => {
      const col = btn.dataset.col;
      if (state.sortKey === col) {
        state.sortDir = state.sortDir === 'asc' ? 'desc' : 'asc';
      } else {
        state.sortKey = col;
        state.sortDir = 'asc';
      }
      state.page = 1;
      render();
    });
  });

  prevBtn.addEventListener('click', () => {
    if (state.page > 1) {
      state.page--;
      render();
    }
  });

  nextBtn.addEventListener('click', () => {
    const data = getFilteredSorted();
    const totalPages = Math.max(1, Math.ceil(data.length / ROWS_PER_PAGE));
    if (state.page < totalPages) {
      state.page++;
      render();
    }
  });

  filterInput.addEventListener('input', () => {
    state.filter = filterInput.value;
    state.page = 1;
    render();
  });

  render();
```

Now let me add data-col attributes to the buttons in HTML.

Let me refine the HTML and make sure everything is correct.

Let me reconsider the "No results" case. The requirement says: "If nothing matches, the `<tbody>` contains a single row whose text is 'No results', and `#page-info` shows `Page 1 of 1`."

My render handles this: if pageData.length === 0, totalPages = 1, page-info = "Page 1 of 1". Good. And the tbody gets a single td with "No results" and colSpan=3. Good.

Now let me double-check the aria-sort requirement: "The sorted column's `<th>` has `aria-sort="ascending"` or `aria-sort="descending"`; the other `<th>` have no `aria-sort` or `aria-sort="none"`."

I'm setting aria-sort="none" on the others, which is allowed. Good.

Now let me make sure the initial state: page 1, rows in original order, no sorting. render() at the end handles this.

Let me verify the initial render:
- state = { page: 1, sortKey: null, sortDir: 'asc', filter: '' }
- data = all 25 people (no filter)
- totalPages = ceil(25/10) = 3
- page 1: rows 0-9 (10 rows)
- pageInfo = "Page 1 of 3"
- prevBtn.disabled = true (page <= 1)
- nextBtn.disabled = false (page 1 < 3)
- aria-sort: none on all

Good.

Now let me think about accessibility more carefully.

WCAG 2 AA requirements:
1. Colour contrast: text and UI components need 4.5:1 (normal text) or 3:1 (large text).
2. Form labels: the `<label for="filter">` is properly associated. Good.
3. Buttons have visible text.
4. Table has caption and scope attributes.
5. Sorting buttons: aria-sort indicates sort state.

Let me make sure contrast is good.

Colors:
- Background: #ffffff
- Text: #1a1a1a (contrast with white: very high)
- Table header background: #f5f5f5? Text on it should be dark. #1a1a1a on #f5f5f5: contrast high. Let me verify. #f5f5f5 is light, so dark text has high contrast. Good.
- Table borders: #333 or #666.

For buttons:
- Default button: Let me use a solid fill. Background #1a1a1a, text #ffffff. Contrast: black bg with white text = very high. But then the button border might be invisible. Let me add a border or use a distinct color.

Actually, let me use a blue for the primary buttons which is common and accessible.

Let me pick:
- Button background: #0b5394 (a medium-dark blue) - white text. Contrast of white on #0b5394?
  #0b5394 = rgb(11, 83, 148). Let me compute relative luminance.
  
Actually, let me just use dark colors to be safe.

Let me use:
- Buttons: background #212529 (near black), text white, border #212529. This is high contrast.

Hmm, but buttons that look like near-black rectangles are fine.

Actually, let me use a slightly different approach with borders so disabled state is visible.

Let me define:
- Button: background #ffffff, color #1a1a1a, border 2px solid #1a1a1a. Contrast of #1a1a1a text on white bg = high. Border visible.
- Button hover: background #1a1a1a, color #ffffff.
- Button disabled: color #767676, border #767676, background #ffffff. Text #767676 on white: contrast ~ 2.8:1. Hmm, that's below 4.5. But disabled buttons... WCAG doesn't strictly require disabled controls to meet contrast, but it's better. Actually, let me make disabled text darker.

Actually, for disabled buttons, the requirement is less strict, but let me use a reasonable color. #767676 on white is about 2.8:1. Let me use #595959 for disabled text which is ~4.5:1.

Let me compute #595959: rgb(89, 89, 89). 
L = 0.2126*0.037 + 0.7152*0.037 + 0.0722*0.037 ≈ 0.037 (since 89/255 = 0.349, gamma = 0.349^2.2-ish... let me just estimate contrast ~4.6:1). Good enough.

Actually, let me reconsider. Let me use a filled button design which is more modern and clearly accessible.

Let me go with:
- Primary button: background #0b5394 (blue), color white, border none or subtle.

Let me compute contrast for white on #0b5394.
#0b5394: R=11, G=83, B=148.
Normalize: r = 11/255 = 0.0431, g = 83/255 = 0.3255, b = 148/255 = 0.5804.
Linearize:
r_lin: 0.0431 <= 0.03928? No. ((0.0431+0.055)/1.055)^2.4 = (0.0981/1.055)^2.4 = (0.0930)^2.4. 
Hmm wait, 0.0431 > 0.03928, so use ((c+0.055)/1.055)^2.4.
(0.0431+0.055)/1.055 = 0.0981/1.055 = 0.0930. 0.0930^2.4: ln(0.0930) = -2.375, *2.4 = -5.70, e^-5.70 = 0.00335.
g: 0.3255 > 0.03928. ((0.3255+0.055)/1.055)^2.4 = (0.3805/1.055)^2.4 = (0.3607)^2.4. ln(0.3607) = -1.020, *2.4 = -2.448, e^-2.448 = 0.0864.
b: 0.5804 > 0.03928. ((0.5804+0.055)/1.055)^2.4 = (0.6354/1.055)^2.4 = (0.6023)^2.4. ln(0.6023) = -0.507, *2.4 = -1.217, e^-1.217 = 0.296.
L = 0.2126*0.00335 + 0.7152*0.0864 + 0.0722*0.296 = 0.000712 + 0.0618 + 0.02137 = 0.0839.
White L = 1.0.
Contrast = (1.0 + 0.05) / (0.0839 + 0.05) = 1.05 / 0.1339 = 7.84:1. 

So white on #0b5394 is 7.84:1, passes AA.

For disabled, let me use a lighter blue or just reduce opacity. Actually, let me keep disabled buttons with reduced opacity on the same blue. Opacity 0.5 on white: the effective color would be a mix. Let me just use a specific disabled color.

Let me use disabled: background #6c9bc4 (lighter blue), text white. 
#6c9bc4: R=108, G=155, B=196.
r = 108/255 = 0.4235, g = 155/255 = 0.6078, b = 196/255 = 0.7686.
r_lin: ((0.4235+0.055)/1.055)^2.4 = (0.4785/1.055)^2.4 = (0.4536)^2.4. ln(0.4536)=-0.7906, *2.4=-1.897, e^-1.897=0.150.
g_lin: ((0.6078+0.055)/1.055)^2.4 = (0.6628/1.055)^2.4 = (0.6282)^2.4. ln(0.6282)=-0.4648, *2.4=-1.116, e^-1.116=0.328.
b_lin: ((0.7686+0.055)/1.055)^2.4 = (0.8236/1.055)^2.4 = (0.7807)^2.4. ln(0.7807)=-0.2475, *2.4=-0.594, e^-0.594=0.552.
L = 0.2126*0.150 + 0.7152*0.328 + 0.0722*0.552 = 0.0319 + 0.2346 + 0.0399 = 0.3064.
Contrast white on #6c9bc4 = 1.05/(0.3064+0.05) = 1.05/0.3564 = 2.95:1. That's below 4.5 for text but... disabled button text. Hmm.

Actually, let me reconsider. Maybe I should keep the button design simpler. Let me use the outlined button style (white bg, dark border, dark text) for the main buttons, which guarantees high contrast, and use opacity for disabled.

Outlined button:
- background: #ffffff
- color: #1a1a1a (contrast 13:1 on white)
- border: 2px solid #1a1a1a

Disabled:
- Use opacity 0.5, color still dark. Or set color to #555.
- #555 on white: R=G=B=85. L ≈ 0.037 (85/255=0.333, gamma^2.4... (0.333+0.055)/1.055 = 0.3677, ^2.4: ln(0.3677)=-0.9997, *2.4=-2.399, e^-2.399=0.0908). Wait that doesn't seem right for gray. Let me recompute. Actually for gray, L = (value/255) linearized.

Hmm, let me just use #595959 for disabled which is known to be ~4.54:1 on white. That's fine.

Actually, let me reconsider the whole design. I'll go with filled buttons using a dark color for maximum contrast and clarity.

Decision:
- Buttons (default): background #1a1a1a, color #ffffff, border 2px solid #1a1a1a.
  - White on #1a1a1a: #1a1a1a = rgb(26,26,26). L: (26/255=0.102, linearize: ((0.102+0.055)/1.055)^2.4 = (0.1488)^2.4. ln(0.1488)=-1.905, *2.4=-4.57, e^-4.57=0.0104). L=0.0104. Contrast = 1.05/(0.0104+0.05)=1.05/0.0604=17.4:1. 
- Buttons (hover): background #000000 (or keep same). Let me make hover slightly different, maybe #333.
- Buttons (disabled): background #ffffff, color #595959, border 2px solid #595959.
  - #595959 on white: 4.54:1. OK for AA.
  - Actually disabled buttons don't strictly need to meet contrast, but 4.54 is fine.

Hmm, but filled dark buttons with white text, and disabled with white bg dark text — visually distinct. Good.

But wait, if the default button is dark filled, and it's inside a table header, the header row would be dark. That's fine.

Actually, let me reconsider. Let me make the header buttons outlined to distinguish from the header background. Let me think about the visual hierarchy:
- Thead background: light gray #f0f0f0.
- Header buttons: filled dark #1a1a1a with white text. These stand out.

That works.

Actually, I realize I should double check: are the sort buttons meant to look like buttons? Yes. Let me make them clear buttons.

Let me also add focus styles for keyboard accessibility:
- :focus-visible outline: 3px solid #0b5394, offset 2px.

Let me write the CSS now.

```css
:root {
  --bg: #ffffff;
  --text: #1a1a1a;
  --muted: #595959;
  --border: #1a1a1a;
  --header-bg: #f0f0f0;
  --accent: #0b5394;
  --focus: #0b5394;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  background: var(--bg);
  color: var(--text);
  font-size: 1rem;
  line-height: 1.5;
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
  font-weight: 600;
  margin-bottom: 0.35rem;
}

#filter {
  width: 100%;
  max-width: 320px;
  padding: 0.55rem 0.65rem;
  font-size: 1rem;
  color: var(--text);
  background: #ffffff;
  border: 2px solid var(--border);
  border-radius: 4px;
}

#filter:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

table {
  width: 100%;
  border-collapse: collapse;
  margin-top: 1.25rem;
}

caption {
  padding: 0.5rem;
  font-weight: 600;
  text-align: left;
  caption-side: top;
}

thead th {
  background: var(--header-bg);
  border: 1px solid var(--border);
  padding: 0.5rem;
  text-align: left;
  vertical-align: top;
}

tbody td {
  border: 1px solid var(--border);
  padding: 0.5rem 0.6rem;
}

tbody tr:nth-child(even) {
  background: #fafafa;
}

button {
  font: inherit;
  font-size: 0.95rem;
  color: #ffffff;
  background: var(--border);
  border: 2px solid var(--border);
  border-radius: 4px;
  padding: 0.35rem 0.7rem;
  cursor: pointer;
}

button:hover {
  background: #000000;
}

button:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

thead th button {
  text-align: left;
  width: 100%;
}

button[disabled] {
  color: var(--muted);
  background: #ffffff;
  border-color: var(--muted);
  cursor: not-allowed;
  opacity: 1;
}

.pagination {
  display: flex;
  align-items: center;
  gap: 1rem;
  margin-top: 1rem;
}

#page-info {
  font-weight: 600;
  min-width: 5.5rem;
  text-align: center;
}

tbody tr > td.no-results {
  text-align: center;
  font-style: italic;
}
```

Wait, for the "No results" row, I create a single td with colSpan=3. Let me style it. I'll add a class or just style td[colspan].

Let me use `td[colspan]` or add a specific class. I'll add a class in JS. Actually, let me just set the td with a class "no-results".

Let me update JS to add class.

Now, one concern: the header buttons are filled dark, but the thead background is light gray. The buttons are within the th. That's fine.

But wait — there might be an issue with the sort indicator. When sorted, I set aria-sort. Should I also show an up/down arrow? The requirement only mentions aria-sort, so I'll rely on that. But for sighted users, aria-sort isn't visible. However, the requirement doesn't ask for a visual arrow, only aria-sort. I'll keep it simple but maybe add a subtle indicator. Actually, let me not over-engineer; aria-sort is what's required. But I could add a small visual cue via CSS based on aria-sort. That's a nice touch and doesn't hurt.

Let me add:
```css
th[aria-sort="ascending"]::after { content: " \25B2"; }  ▲
th[aria-sort="descending"]::after { content: " \25BC"; }  ▼
th[aria-sort="none"]::after { content: ""; }
```

Hmm, but the button text is "Name", "Age", "City". The ::after on th would add the arrow after the button. That's fine.

Actually, let me reconsider — the arrow after the button is fine. Let me include it for better UX. But I need to make sure the arrow color has contrast. Default text color is dark, so arrows will be dark on light header. Good.

Wait, but the buttons themselves are dark filled. The th ::after arrow appears after the button, on the light header background. Dark arrow on light bg = good contrast.

Let me include the arrows.

Actually, let me reconsider whether to put the arrow inside the button or after the th. Let me put it after the th so it's clearly indicating the column.

Let me finalize.

Let me reconsider the aria-sort="none" — I set it explicitly. The requirement says "the other `<th>` have no `aria-sort` or `aria-sort="none"`." So setting "none" is fine.

Now, let me also double check: the sort toggle. "clicking a header button sorts by that column ascending; clicking the same one again toggles to descending." So first click on a new column = ascending. Clicking same column again = descending. Clicking a different column = ascending on that column. My logic handles this.

Let me also verify: "Sorting keeps the current filter and goes back to page 1." Yes, render() uses current filter, and I set state.page = 1.

"For equal values (e.g. same city) keep the original data order (stable sort)." Handled via index tie-break.

Let me verify the compare for name/city is case-insensitive. Requirement says Name and City sort alphabetically (localeCompare). It doesn't explicitly say case-insensitive for sorting, but localeCompare with default is case-sensitive-ish. To be safe and natural, I'll use localeCompare with sensitivity. Actually, let me use `a.localeCompare(b)` on lowercased strings. Hmm, but localeCompare already handles case reasonably. Let me just use localeCompare on the raw values but with numeric option off. Actually to ensure "alphabetical" regardless of case, lowercasing first is safer. Let me lowercase.

Wait, but for age it's numeric. For name/city I'll lowercase then localeCompare.

Let me reconsider: should I use `localeCompare` with options? `str.localeCompare(other, undefined, { sensitivity: 'base' })` would treat case-insensitively. But to be safe, I'll lowercase both and use plain localeCompare.

Now let me also make sure the filter is case-insensitive: I lowercase the query and the values. Good.

Let me also handle the filter trim? The requirement says "contains the text (case-insensitive)". Trimming isn't required but is nice. Actually, if the user types spaces, trimming would change behavior. Let me not trim, just lowercase and includes. Actually, leading/trailing spaces in a search are unusual; but to match "contains the text" literally, I'll not trim. Hmm, but "  " (spaces) would match nothing since names don't have leading spaces... actually "Ada" doesn't contain "  ". So it'd show no results. That's acceptable. Let me not trim to keep it literal. Actually, let me trim to be user-friendly. Hmm. I'll not trim to strictly follow "contains the text". Wait, but a space in the middle like "ada l" would still work. Let me not trim.

Actually, I'll keep it simple: `state.filter = filterInput.value` (raw), and in matchesFilter lowercase both and use includes. No trim.

Now let me write the final files.

Let me reconsider the HTML structure once more against requirements:

1. `<main>` with `<h1>` ✓
2. `<label for="filter">Filter</label>` ✓
3. `<input id="filter" type="search">` ✓
4. `<table id="people">` with `<caption>` ✓
5. `<thead>` with exactly 3 `<th scope="col">` in order Name, Age, City, each containing a `<button>` with that text ✓
6. `<tbody>` ✓
7. Each data row has 3 `<td>` ✓
8. Pagination: 10 rows/page. Below table: `<button id="prev">Previous</button>`, `<span id="page-info">` with "Page X of Y", `<button id="next">Next</button>` ✓
9. #prev disabled on first page, #next disabled on last page ✓
10. Initially page 1, original order ✓

Let me make sure I put the pagination buttons directly below the table. I'll wrap in a div or just place them. The requirement lists them as siblings below the table. Let me put them in a container for layout, but they need the given IDs. A wrapper div is fine.

Let me write everything.

One more consideration: I should ensure the `data-col` attribute on buttons. Name → "name", Age → "age", City → "city".

Let me also add `type="button"` to buttons to prevent any form submission issues (though there's no form). Good practice.

Let me finalize app.js.

Actually, let me reconsider the descending stable sort once more with a concrete example.

Data (original order, index):
0: Ada, 41, Naples
1: Alan, 30, Rome
...

Sort by city descending. Cities: Naples(0), Rome(1), Venice(2), Rome(3), Naples(4), Rome(5), Turin(6), Florence(7), Venice(8), Turin(9), Milan(10), Florence(11), Turin(12), Milan(13), Naples(14), Bologna(15), Milan(16), Milan(17), Rome(18), Naples(19), Genoa(20), Venice(21), Bologna(22), Genoa(23), Genoa(24).

Cities sorted descending alphabetically: Venice, Turin, Rome, Naples, Milan, Genoa, Florence, Bologna.

For Venice: indices 2, 8, 21. In descending sort, dir=-1. compare returns 0 for equal cities, tie-break = a.index - b.index. So 2, 8, 21 stay in that order. Good, original order preserved.

For the actual city comparison: Venice vs Turin: localeCompare("venice","turin") → "venice" > "turin" so positive. dir=-1 → negative, so Venice comes before Turin. Correct descending.

Good.

Now ascending Venice: indices 2,8,21 in order. Good.

Now let me also double-check: when sortKey is null, I don't sort, just filter. Original order. Good.

Let me write it all out.

For the "No results" cell, I'll add class "no-results".

Let me also think: should the table have `role` or anything? Not required. The caption + scope="col" + aria-sort handles accessibility.

Let me also add `aria-label` maybe not needed.

Let me write final files.

Actually, I want to double check the contrast of the muted color #595959 on white for disabled buttons once more, since disabled might be scrutinized.

#595959 = rgb(89, 89, 89).
value/255 = 89/255 = 0.349.
Linearize: 0.349 > 0.03928, so ((0.349+0.055)/1.055)^2.4 = (0.404/1.055)^2.4 = (0.3830)^2.4.
ln(0.3830) = -0.960. *2.4 = -2.304. e^-2.304 = 0.10.
L = 0.10 (gray, all channels equal so L = that value).
Contrast = (1.0+0.05)/(0.10+0.05) = 1.05/0.15 = 7.0:1. 

Wait, that's higher than I thought. Let me recompute. For a gray with value v, L = linearize(v/255).
0.3830^2.4: let me recompute. 0.3830^2.4 = e^(2.4 * ln(0.3830)). ln(0.3830): ln(0.38) ≈ -0.9676. More precisely ln(0.383) = ? ln(0.4) = -0.9163, ln(0.38) = -0.9676. 0.383 is between. ln(0.383) ≈ -0.96. *2.4 = -2.304. e^-2.304 ≈ 0.10. So L ≈ 0.10. Contrast 7:1. Great, that's actually very high. Good.

Hmm wait, that seems too high for a medium gray. Let me sanity check with known: #808080 (128) on white is about 2.8:1. #595959 (89) is darker, so higher contrast. #404040 (64) is about 4.54:1 (commonly cited). #595959 (89) is lighter than 64, so less than 4.54. Let me recompute more carefully.

For #404040 = 64: 64/255 = 0.251. ((0.251+0.055)/1.055)^2.4 = (0.306/1.055)^2.4 = (0.290)^2.4. ln(0.290) = -1.238. *2.4 = -2.971. e^-2.971 = 0.0512. L=0.0512. Contrast = 1.05/(0.0512+0.05) = 1.05/0.1012 = 10.37? That can't be right; #404040 on white is known to be ~7:1 actually. Let me recompute.

Hmm, let me recompute #404040 properly.
64/255 = 0.25098.
0.25098 > 0.03928, so ((0.25098 + 0.055)/1.055)^2.4.
= (0.30598/1.055)^2.4 = (0.29003)^2.4.
ln(0.29003) = ? ln(0.29) = ln(29) - ln(100) = 3.3673 - 4.6052 = -1.2379.
2.4 * -1.2379 = -2.971.
e^-2.971 = ? e^-3 = 0.0498, e^0.029 = 1.0294, so e^-2.971 = 0.0498 * 1.0294 = 0.05127.
L = 0.05127.
Contrast = (0.05127 + 0.05) → wait, formula: (L_light + 0.05)/(L_dark + 0.05). White L = 1.0.
= (1.0 + 0.05)/(0.05127 + 0.05) = 1.05/0.10127 = 10.37.

Hmm, so #404040 on white is 10.37:1? But I thought it was ~7:1. Let me check the commonly cited value. Actually, #404040 on white: many sources cite contrast ratio around 7:1... but my calc says 10.37. Let me recheck the luminance formula.

Relative luminance: for each channel c in [0,1]:
if c <= 0.03928: c/12.92
else: ((c+0.055)/1.055)^2.4

L = 0.2126*R + 0.7152*G + 0.0722*B.

For #404040, R=G=B=0.251.
L = 0.251 linearized (since all equal) = 0.05127 (computed above).
Wait, but that gives L=0.05127 for the gray. Then contrast with white (L=1):
(1 + 0.05)/(0.05127 + 0.05) = 1.05/0.10127 = 10.37.

Hmm, so it IS about 10:1. I was wrong about the 7:1. Let me verify with #808080 (128).
128/255 = 0.50196.
((0.50196+0.055)/1.055)^2.4 = (0.55696/1.055)^2.4 = (0.5280)^2.4.
ln(0.528) = -0.6388. *2.4 = -1.533. e^-1.533 = 0.2159.
L = 0.2159.
Contrast = 1.05/(0.2159+0.05) = 1.05/0.2659 = 3.95.

So #808080 on white ≈ 3.95:1. That matches known (~4:1). Good, so my formula is right. And #404040 ≈ 10:1. And #595959 (89):

89/255 = 0.349.
((0.349+0.055)/1.055)^2.4 = (0.404/1.055)^2.4 = (0.3830)^2.4.
ln(0.3830) = ? ln(0.383): ln(0.38) = -0.9676, ln(0.383) ≈ -0.960. Let me be more precise. 0.383. ln(0.383) = ln(383) - ln(1000) = 5.948 - 6.9078 = -0.9598. *2.4 = -2.3035. e^-2.3035 = 0.10.
L = 0.10.
Contrast = 1.05/(0.10+0.05) = 1.05/0.15 = 7.0.

So #595959 on white = 7.0:1. Great, well above 4.5. 

So disabled buttons with #595959 text/border on white pass AA.

Now let me also verify the header text. thead background #f0f0f0, text #1a1a1a.
#f0f0f0 = 240. 240/255 = 0.941. ((0.941+0.055)/1.055)^2.4 = (0.996/1.055)^2.4 = (0.9441)^2.4. ln(0.9441) = -0.0575. *2.4 = -0.138. e^-0.138 = 0.871. L=0.871.
#1a1a1a = 26. 26/255 = 0.102. ((0.102+0.055)/1.055)^2.4 = (0.157/1.055)^2.4 = (0.1488)^2.4. ln(0.1488) = -1.905. *2.4 = -4.572. e^-4.572 = 0.01036. L=0.01036.
Contrast = (0.871+0.05)/(0.01036+0.05) = 0.921/0.06036 = 15.26:1. 

But wait, the header contains buttons (dark filled), so the visible header text is inside buttons (white on dark). The th background is only visible around buttons. Fine.

Body text #1a1a1a on #ffffff: 
#1a1a1a L = 0.01036. White L = 1.0.
Contrast = (1.0+0.05)/(0.01036+0.05) = 1.05/0.06036 = 17.4:1. 

Now focus outline color #0b5394 on white and on dark: focus outline should be visible. On white bg, #0b5394 outline — is it visible? It's a medium blue. Should be visible enough. To be safe, focus outline could be a contrasting color. Let me keep #0b5394; it's visible on white and on light header. On dark buttons, the blue outline might blend. Let me use a focus color that works everywhere. Maybe black outline? #000 with 3px. On dark button, black outline invisible. Hmm.

Let me use a focus outline that's visible on both light and dark: a bright color like #005fcc or use a thick outline. Actually, let me use a focus ring with offset so it sits on the background. With outline-offset: 2px, the outline sits partly on the button edge and partly on the background. For dark buttons, a light outline would show on the background. For light areas, dark outline shows.

Let me use a focus color that contrasts with both white and dark: maybe #0057b7 (blue) or a two-part approach. Simplest: use a dark blue #0049b0 with offset 2px. On white bg it's visible (blue on white, contrast ~4.6). On dark button, the offset exposes white background behind the outline, so blue outline on white-ish = visible.

Actually, let me just use a focus-visible outline of 3px solid #005cb and offset 2px. The offset ensures it's seen against the underlying background.

Hmm, let me reconsider. Common accessible focus: 2-3px solid with high contrast. Let me use #0b5394 (which I computed white-on is 7.84, so it's a fairly dark blue). On white background, dark blue outline = high contrast. Good. Let me keep it.

Actually, I realize the buttons are dark filled with white text. A dark blue outline on them with offset 2px would show a dark blue ring against the white page behind. That's visible. Good.

Let me finalize.

Let me reconsider: should the input placeholder have enough contrast? Placeholder color is browser default (usually #767676 or similar), which is fine. I could set it explicitly: `::placeholder { color: #595959; }`. #595959 on white = 7:1, fine. Actually placeholder is not really "text content" per WCAG, but let me set it to a reasonable color.

Now let me write the final code.

Let me reconsider the CSS for the results cell. I'll add class in JS.

Let me also make sure I set the aria-sort on the buttons (not the th). The requirement: "The sorted column's `<th>` has `aria-sort=...`". Technically aria-sort goes on the th. But I'm setting it on the button inside. Let me set it on the th instead to be correct. Actually, aria-sort is defined on th elements. Let me set it on the th.

Hmm, but I have a reference to buttons. Let me also get the th elements. Or I can set aria-sort on the button AND th. The requirement says th has it. Let me set on th.

Let me get th elements: `const headerRows = ...` Actually, let me select `#people thead th` for setting aria-sort, and buttons for clicking.

Let me restructure:
```javascript
const ths = Array.from(document.querySelectorAll('#people thead th'));
const buttons = Array.from(document.querySelectorAll('#people thead th button'));
```

In render:
```javascript
ths.forEach((th, i) => {
  const col = buttons[i].dataset.col;
  if (col === state.sortKey) {
    th.setAttribute('aria-sort', state.sortDir === 'asc' ? 'ascending' : 'descending');
  } else {
    th.setAttribute('aria-sort', 'none');
  }
});
```

And CSS arrow on th[aria-sort].

Let me finalize all files.

Let me write app.js completely:

```javascript
(function () {
  'use strict';

  var PEOPLE = window.PEOPLE || [];
  var ROWS_PER_PAGE = 10;

  var tbody = document.querySelector('#people tbody');
  var filterInput = document.getElementById('filter');
  var pageInfo = document.getElementById('page-info');
  var prevBtn = document.getElementById('prev');
  var nextBtn = document.getElementById('next');
 

Time is up. Stop thinking and write the final answer now.