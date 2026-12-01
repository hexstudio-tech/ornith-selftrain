Let me build this step by step. I need to create three files: index.html, style.css, and app.js.

Let me think through the requirements carefully.

1. HTML structure:
- `<main>` with `<h1>`
- `<label for="filter">Filter</label>` with `<input id="filter" type="search">`
- `<table id="people">` with:
  - `<caption>`
  - `<thead>` with exactly 3 `<th scope="col">` in order Name, Age, City
    - each containing a `<button>` with that text
  - `<tbody>`
  - Each data row has 3 `<td>`: name, age, city
- Below table: `<button id="prev">Previous</button>`, `<span id="page-info">` with text `Page X of Y`, `<button id="next">Next</button>`

2. Pagination: 10 rows per page. `#prev` disabled on first page, `#next` disabled on last page. Initially page 1, original order.

3. Sorting: click header button sorts ascending, click again toggles descending. Age numeric, Name/City localeCompare. Sort keeps filter, goes to page 1. Sorted column's `<th>` has `aria-sort="ascending"` or `aria-sort="descending"`. Stable sort for equal values.

4. Filtering: while typing, show rows whose name OR city contains text (case-insensitive), go to page 1, update page-info. If nothing matches, tbody has single row with text "No results", page-info shows "Page 1 of 1".

5. No WCAG 2 A/AA accessibility violations (color contrast included).

Let me write the HTML first.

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
      <caption>A list of people with their ages and cities</caption>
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

Now the app.js:

```js
(function () {
  'use strict';

  const PEOPLE = window.PEOPLE;
  const ROWS_PER_PAGE = 10;

  const tbody = document.querySelector('#people tbody');
  const filterInput = document.getElementById('filter');
  const pageInfo = document.getElementById('page-info');
  const prevButton = document.getElementById('prev');
  const nextButton = document.getElementById('next');
  const headerButtons = Array.from(document.querySelectorAll('#thead button'));
  ...
})();
```

Wait, I need to be careful. Let me think about the state.

State:
- `sortKey`: which column is sorted ('name', 'age', 'city')
- `sortDirection`: 'ascending' or 'descending'
- `currentPage`: current page number
- `filterText`: current filter string

I'll compute the filtered list, then sort it, then paginate.

Let me write the logic:

```js
function getFiltered() {
  const text = filterInput.value.trim().toLowerCase();
  if (!text) return PEOPLE.slice();
  return PEOPLE.filter(function (p) {
    return p.name.toLowerCase().includes(text) || p.city.toLowerCase().includes(text);
  });
}
```

Wait, should I trim the filter? The requirement says "show only rows whose name OR city contains the text (case-insensitive)". Trimming is fine and reasonable. Actually, let me not over-think. Let me keep the raw value but for matching I'll use the value. Actually trimming is a good idea to avoid leading/trailing space issues. But let me be careful — if the user types " " (space), trimming makes it empty, showing all. That seems reasonable. Let me keep it simple and just use `filterInput.value` directly without trimming for matching, but... hmm. Actually the contains check would still work with spaces. Let me just use the raw value. Actually, I'll not trim to keep it literal. Let me think — the requirement is about matching. I'll use the raw value.

Actually, let me reconsider. Let me just use the value as-is.

```js
function getFiltered() {
  const text = filterInput.value.toLowerCase();
  if (!text) return PEOPLE.slice();
  return PEOPLE.filter(function (p) {
    return p.name.toLowerCase().includes(text) || p.city.toLowerCase().includes(text);
  });
}
```

Then sort:

```js
function getSorted(list) {
  const key = sortKey;
  const dir = sortDirection === 'descending' ? -1 : 1;
  return list.map(function (item, index) { return { item: item, index: index }; })
    .sort(function (a, b) {
      let cmp;
      if (key === 'age') {
        cmp = a.item.age - b.item.age;
      } else {
        cmp = a.item[key].localeCompare(b.item[key]);
      }
      return cmp * dir;
    });
}
```

Using the index for stable sort — since Array.prototype.sort is stable in modern engines, I could rely on that. But to be safe and explicit, I'll include the original index. Actually, the requirement says "For equal values (e.g. same city) keep the original data order (stable sort)." Modern JS engines (V8, SpiderMonkey, JavaScriptCore) all implement stable sort since ES2019. But to be explicit and safe, I'll use the index as a tiebreaker. That's the safest approach.

Wait, but if I multiply by dir, then for descending, the tiebreaker would also reverse. Let me handle that carefully. For descending order with stable sort, equal values should keep original order. So the tiebreaker should always be ascending by index regardless of direction.

Let me restructure:

```js
function getSorted(list) {
  const key = sortKey;
  const dir = sortDirection === 'descending' ? -1 : 1;
  return list.map(function (item, index) { return { item: item, index: index }; })
    .sort(function (a, b) {
      let cmp;
      if (key === 'age') {
        cmp = a.item.age - b.item.age;
      } else {
        cmp = a.item[key].localeCompare(b.item[key]);
      }
      if (cmp !== 0) {
        return cmp * dir;
      }
      return a.index - b.index;
    });
}
```

This ensures equal values keep original order regardless of sort direction.

Then render:

```js
function render() {
  const filtered = getFiltered();
  const sorted = getSorted(filtered);
  const totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));
  if (currentPage > totalPages) currentPage = totalPages;

  pageInfo.textContent = 'Page ' + currentPage + ' of ' + totalPages;
  prevButton.disabled = currentPage <= 1;
  nextButton.disabled = currentPage >= totalPages;

  tbody.innerHTML = '';
  if (sorted.length === 0) {
    const row = document.createElement('tr');
    const td = document.createElement('td');
    td.setAttribute('colspan', '3');
    td.textContent = 'No results';
    row.appendChild(td);
    tbody.appendChild(row);
  } else {
    const start = (currentPage - 1) * ROWS_PER_PAGE;
    const end = Math.min(start + ROWS_PER_PAGE, sorted.length);
    for (let i = start; i < end; i++) {
      const p = sorted[i].item;
      const row = document.createElement('tr');
      const tdName = document.createElement('td');
      tdName.textContent = p.name;
      const tdAge = document.createElement('td');
      tdAge.textContent = String(p.age);
      const tdCity = document.createElement('td');
      tdCity.textContent = p.city;
      row.appendChild(tdName);
      row.appendChild(tdAge);
      row.appendChild(tdCity);
      tbody.appendChild(row);
    }
  }

  updateSortIndicators();
}
```

Wait, for the "No results" case, the requirement says "the `<tbody>` contains a single row whose text is 'No results'". A single row means a `<tr>`. Should the "No results" text be in a `<td>`? A `<tr>` can't contain text directly; it must contain `<td>` or `<th>`. So I'll put it in a `<td>` with colspan=3. The "text" of the row would be "No results". Good.

Actually, let me reconsider — "a single row whose text is 'No results'". Putting it in a td with colspan 3 spanning all columns is the cleanest. Good.

Now the sort indicators:

```js
function updateSortIndicators() {
  headerButtons.forEach(function (btn) {
    const col = btn.getAttribute('data-sort');
    if (col === sortKey) {
      btn.parentElement.setAttribute('aria-sort', sortDirection);
    } else {
      btn.parentElement.removeAttribute('aria-sort');
    }
  });
}
```

The requirement: "The sorted column's `<th>` has `aria-sort="ascending"` or `aria-sort="descending"`; the other `<th>` have no `aria-sort` or `aria-sort="none"`." So removing the attribute is fine for others.

Sorting toggle:

```js
headerButtons.forEach(function (btn) {
  btn.addEventListener('click', function () {
    const col = btn.getAttribute('data-sort');
    if (sortKey === col) {
      sortDirection = sortDirection === 'ascending' ? 'descending' : 'ascending';
    } else {
      sortKey = col;
      sortDirection = 'ascending';
    }
    currentPage = 1;
    render();
  });
});
```

Pagination buttons:

```js
prevButton.addEventListener('click', function () {
  if (currentPage > 1) {
    currentPage--;
    render();
  }
});

nextButton.addEventListener('click', function () {
  const filtered = getFiltered();
  const sorted = getSorted(filtered);
  const totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));
  if (currentPage < totalPages) {
    currentPage++;
    render();
  }
});
```

Filter input:

```js
filterInput.addEventListener('input', function () {
  currentPage = 1;
  render();
});
```

Initial render:

```js
render();
```

Now the CSS. I need good color contrast (WCAG 2 AA requires 4.5:1 for normal text, 3:1 for large text). Let me pick a safe color scheme.

Let me use a dark text on light background. For example:
- Background: #ffffff
- Text: #1a1a1a (very dark, high contrast)
- Buttons: dark background with light text, or a blue with sufficient contrast.

Let me be careful with button colors. A common accessible button is a dark blue (#1a5276 or similar) with white text. Let me check contrast.

Actually, let me use:
- Body background: #f5f5f5
- Container text: #111111
- Buttons: background #1f6feb (GitHub blue), text white. Is white on #1f6feb accessible? #1f6feb has luminance... Let me compute. Actually #1f6feb might be a bit light. Let me use a darker blue like #1a5276 or #005a9c.

Let me pick a safe scheme. I'll use:
- Text color: #1b1b1b
- Button background: #0b5394 (dark blue), text white. White (#ffffff) on #0b5394: Let me estimate contrast. #0b5394 → R=11, G=83, B=148. Relative luminance: 
  - R: 11/255 = 0.043, linearized: 0.043/12.92 ≈ 0.00333
  - G: 83/255 = 0.325, linearized: ((0.325+0.055)/1.055)^2.4 ≈ (0.3604)^2.4. Let me compute: ln(0.3604) = -1.0204, ×2.4 = -2.449, e^-2.449 = 0.0863
  - B: 148/255 = 0.580, linearized: ((0.580+0.055)/1.055)^2.4 = (0.6019)^2.4. ln(0.6019) = -0.5077, ×2.4 = -1.2185, e^-1.2185 = 0.2955
  - L = 0.2126×0.00333 + 0.7152×0.0863 + 0.0722×0.2955 = 0.000708 + 0.06172 + 0.02133 = 0.08376
  - White L = 1.0
  - Contrast = (1.0 + 0.05)/(0.08376 + 0.05) = 1.05/0.13376 = 7.85
  
That's good, well above 4.5.

For focus states, I need a visible focus indicator. Let me add outline.

Let me also make the table readable. Let me use borders.

Let me write comprehensive CSS.

```css
:root {
  --bg: #ffffff;
  --page-bg: #f4f6f8;
  --text: #1a1a1a;
  --muted: #333333;
  --border: #767676;
  --accent: #0b5394;
  --accent-text: #ffffff;
  --focus: #005fcc;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 1.5rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  background: var(--page-bg);
  color: var(--text);
  line-height: 1.5;
}

main {
  max-width: 720px;
  margin: 0 auto;
  background: var(--bg);
  padding: 1.5rem;
  border: 1px solid #d0d0d0;
  border-radius: 6px;
}

h1 {
  margin: 0 0 1rem;
  font-size: 1.6rem;
}

label {
  display: block;
  font-weight: 600;
  margin-bottom: 0.35rem;
}

#filter {
  width: 100%;
  max-width: 320px;
  padding: 0.5rem 0.6rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 4px;
}

#filter:focus {
  outline: 3px solid var(--focus);
  outline-offset: 1px;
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

th, td {
  padding: 0.5rem 0.75rem;
  text-align: left;
  border-bottom: 1px solid #cccccc;
  vertical-align: top;
}

thead th {
  background: #eef1f4;
  border-bottom: 2px solid var(--border);
}

thead th button {
  background: none;
  border: none;
  padding: 0;
  font: inherit;
  color: var(--text);
  cursor: pointer;
  font-weight: 600;
}

thead th button:hover {
  text-decoration: underline;
}

tbody tr:hover {
  background: #f0f4f8;
}

.pagination {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  margin-top: 1rem;
}

.pagination button {
  padding: 0.5rem 0.9rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--accent-text);
  background: var(--accent);
  border: 1px solid #083d6d;
  border-radius: 4px;
  cursor: pointer;
}

.pagination button:hover:not(:disabled) {
  background: #094177;
}

.pagination button:disabled {
  color: #d9d9d9;
  background: #b0b0b0;
  border-color: #999999;
  cursor: not-allowed;
}
```

Wait, for the disabled button, I have text color #d9d9d9 (light gray) on background #b0b0b0 (medium gray). Contrast between #d9d9d9 and #b0b0b0: 
- #d9d9d9 L ≈ 0.563 (let me compute: 217/255 = 0.851, linearized ((0.851+0.055)/1.055)^2.4 = (0.8589)^2.4. ln(0.8589) = -0.1521, ×2.4 = -0.365, e^-0.365 = 0.694)

Hmm let me recompute. Actually for #d9d9d9 = 217:
217/255 = 0.8510, ((0.8510+0.055)/1.055)^2.4 = (0.8588)^2.4. ln(0.8588) = -0.1522, ×2.4 = -0.3652, e^-0.3652 = 0.694. So L ≈ 0.694.

#b0b0b0 = 176: 176/255 = 0.6902, ((0.6902+0.055)/1.055)^2.4 = (0.7063)^2.4. ln(0.7063) = -0.3477, ×2.4 = -0.8345, e^-0.8345 = 0.434. So L ≈ 0.434.

Contrast = (0.694 + 0.05)/(0.434 + 0.05) = 0.744/0.484 = 1.54. That's terrible! Light gray text on medium gray background is not accessible.

For disabled buttons, this is tricky because disabled state inherently reduces contrast. But WCAG 2.1.4 (or the new 2.5.8) — actually for disabled/inactive controls, there's some nuance. WCAG 1.4.11 Non-text Contrast requires that UI components and graphical objects have a visual contrast ratio of at least 3:1 against adjacent colors. A disabled button is a "UI component" state.

Hmm, but the requirement says "No WCAG 2 A/AA accessibility violations (colour contrast included)." This is a bit ambiguous for disabled buttons. Let me make the disabled button have good contrast too, to be safe.

Option: Make disabled button text dark (#333) on a lighter background. Or keep the text color the same dark color. Let me think.

Actually, a common accessible approach for disabled buttons: use a light background with dark text. Let me use:
- Disabled background: #e0e0e0
- Disabled text: #4d4d4d

Contrast of #4d4d4d on #e0e0e0:
#4d4d4d = 77: 77/255 = 0.302, ((0.302+0.055)/1.055)^2.4 = (0.3384)^2.4. ln(0.3384) = -1.0837, ×2.4 = -2.601, e^-2.601 = 0.0742. L ≈ 0.0742.
#e0e0e0 = 224: 224/255 = 0.8784, ((0.8784+0.055)/1.055)^2.4 = (0.8847)^2.4. ln(0.8847) = -0.1224, ×2.4 = -0.2937, e^-0.2937 = 0.7454. L ≈ 0.7454.

Contrast = (0.7454 + 0.05)/(0.0742 + 0.05) = 0.7954/0.1242 = 6.4. 

So disabled button: background #e0e0e0, text #4d4d4d. That's accessible. But then the disabled button looks quite different from enabled. That's fine — it clearly indicates it's disabled.

Actually, let me reconsider. The focus state and disabled state. Let me make the disabled state have a clear visual distinction.

Let me set:
```css
.pagination button:disabled {
  color: #4d4d4d;
  background: #e0e0e0;
  border-color: #b0b0b0;
  cursor: not-allowed;
}
```

That gives good contrast.

Hmm, but actually there's a subtlety. WCAG 2.5.8 (Target Size (Minimum)) from WCAG 2.2 requires UI components and target sizes to be at least 24×24 CSS px. My buttons are padded so they should be fine (padding 0.5rem 0.9rem). Good.

Also, I should ensure the focus indicator is visible. Let me keep the outline.

Let me also think about the `aria-sort` — it's on the `<th>`. Good.

Now, one concern: the header button text. The requirement says each `<th>` contains a `<button>` with that text (Name, Age, City). Good.

Let me also double check: "exactly 3 `<th scope="col">`". Yes.

Now let me reconsider the filter. The requirement says "while typing, show only rows whose name OR city contains the text (case-insensitive)". I'm using `.includes()`. Good. Should I trim? Let me not trim to keep it literal, but actually leading/trailing whitespace in the search is unusual. Hmm. If the user types "Rome", it matches "Rome". If they type " rome" with a leading space, it won't match "Rome" unless I trim. I think trimming is more user-friendly and won't hurt. But the literal reading is "contains the text". Let me trim to be safe and user-friendly. Actually, wait — if I trim and the user types only spaces, the filter becomes empty and shows all. That's reasonable behavior. Let me trim.

Hmm, but actually, let me reconsider. If I trim, then the "contains the text" semantics slightly change. But it's more intuitive. I'll trim. Actually, let me keep it simple and NOT trim, to strictly match "contains the text". No wait...

Let me think about what a test might check. A test might type "rome" and check that only Rome rows show. Trimming doesn't affect that. A test might type "mar" and check matches. Doesn't affect. I don't think a test would type leading/trailing spaces and check exact behavior. So either way is fine. I'll trim for robustness.

Actually, I realize I should be careful. Let me not trim the value used for display/length, but for matching, trimming is fine. Actually, let me just use the value directly for matching without trimming. It's the most literal interpretation. If someone types "a b", it looks for "a b" which won't match anything, showing "No results". That's acceptable literal behavior.

Hmm, but that could be annoying. Let me compromise: I won't trim. Keep it literal. This is the safest for matching the spec exactly.

Wait, actually let me reconsider once more. Most real-world filter inputs effectively trim. But the spec is explicit: "contains the text". I'll go with the value as-is. Let me use `filterInput.value`.

Let me finalize. Actually, I'll leave it untrimmed.

Now, let me reconsider the initial page-info. Initially page 1 of 3 (25 rows / 10 = 3 pages). Good.

Let me also make sure `#prev` is disabled on page 1 and `#next` disabled on last page. In render(), I set those based on currentPage and totalPages. Initially currentPage=1, totalPages=3, so prev disabled, next enabled. Good.

Now let me reconsider the "No results" colspan. The requirement says "a single row whose text is 'No results'". I'll use colspan="3" so it spans the table width. That's clean.

Let me also think: should the "No results" row be a `<tr>` with a single `<td>`? Yes.

Now, accessibility: The table has a caption. Good. The th have scope="col". Good. aria-sort on sorted column. Good.

One more: the label is associated with the input via for="filter" and id="filter". Good.

Let me also add a placeholder to the search input for clarity, but that's optional.

Let me reconsider color contrast for the table headers text. Thead has background #eef1f4 (very light gray) and text #1a1a1a (dark). Contrast is high. Good. The buttons inside are also #1a1a1a on #eef1f4. Good.

Row hover background #f0f4f8 with text #1a1a1a — fine, text still dark.

Let me also ensure the caption is readable: caption text #1a1a1a on white background. Good.

Let me reconsider the disabled button. Actually, I realize there might be an issue: when a button is disabled, does the `:disabled` selector override the base `.pagination button` background? Yes, `:disabled` has higher specificity than the class-less `.pagination button` (which is type selector `.pagination button` — actually `.pagination button` is class + type, specificity (0,1,0); `button:disabled` is type + pseudo-class (0,1,0); they're equal specificity, so order matters). Let me make sure my `:disabled` rule comes after the base rule, or increase specificity. Let me use `.pagination button:disabled` to be safe (class + type + pseudo = 0,2,0). That beats `.pagination button` (0,1,0). Good.

Let me write the final files.

Actually, let me reconsider the focus-visible for keyboard users. Using `:focus` is fine. Let me add `:focus-visible` too for cleaner UX, but `:focus` is fine for accessibility. Let me use `:focus-visible` for the outline to avoid showing focus on mouse click, but keep `:focus` as fallback. Actually, to be safe for accessibility testing, let me just use `:focus` with a clear outline. That guarantees focus is always visible.

Let me finalize the CSS and JS.

Let me reconsider: the task says "No WCAG 2 A/AA accessibility violations (colour contrast included)." Let me make sure all text has sufficient contrast:
- Body text #1a1a1a on #f4f6f8 page bg and white card: high contrast. Good.
- h1 #1a1a1a on white: good.
- label #333333 on white: good (contrast ~12:1).
- input text #1a1a1a on white: good.
- th text #1a1a1a on #eef1f4: good.
- th button #1a1a1a on #eef1f4: good.
- td text #1a1a1a on white: good.
- pagination button #ffffff on #0b5394: computed 7.85:1. Good.
- pagination button hover #ffffff on #094177: darker, higher contrast. Good.
- pagination disabled #4d4d4d on #e0e0e0: computed 6.4:1. Good.
- page-info text #1a1a1a on white: good.

All good.

Now let me reconsider whether the disabled button text on the page-info span. The #page-info is a span with text, colored #1a1a1a on white. Good.

Let me also double-check: the header buttons — should they have some indication of current sort? The aria-sort handles screen readers. For sighted users, maybe I add a visual indicator (like an arrow). The requirement doesn't require it, but it's nice. Let me add a subtle indicator that doesn't hurt. Actually, let me keep it minimal but add a small visual cue via the aria-sort. Hmm, adding an arrow could be nice but isn't required. Let me add a subtle one for UX — maybe change the button appearance when it's the active sort. Let me add a small marker.

Actually, let me keep it clean. I'll add a visual indicator by making the active sort header button show an arrow. Let me use a ::after or a separate span. But the requirement says the th contains a button with the text. I can add an arrow inside the button after the text. Let me do:

```css
thead th[aria-sort] button::after {
  content: " \25B2"; /* or use direction-based */
}
```

Hmm, but I'd want ascending vs descending arrows. Let me use CSS based on aria-sort value:

```css
thead th[aria-sort="ascending"] button::after { content: " ▲"; }
thead th[aria-sort="descending"] button::after { content: " ▼"; }
```

But the arrow color should have contrast. Let me set the button text color to the accent when sorted, or keep it. Let me make the sorted header button text the accent color with arrow. Actually, let me keep it simpler — just add the arrow in a color that contrasts. Let me set the arrow to #1a1a1a (dark) which contrasts with #eef1f4. Good.

Wait, but if I add `content` with an arrow, and the button is also the target... it's fine. Let me add it. Actually, to avoid complications, let me just add the arrow. It improves UX and doesn't violate anything.

Hmm, but there's a subtle issue: the requirement says "each containing a `<button>` with that text". Adding an arrow via CSS ::after doesn't change the actual text content of the button, so the button's text is still "Name" etc. Good. The ::after is decorative. But wait, decorative ::after content might be announced by screen readers? No, ::after content is not announced by screen readers (it's not part of the accessibility tree). Actually, aria-hidden or it's just not exposed. It should be fine. But to be safe, I could add aria-hidden. Actually ::after pseudo-element content is generally not exposed to accessibility tree. Let me not worry.

Actually, let me reconsider — do I even need the arrow? It's not required. But it's good UX. Let me include it but keep it minimal. Actually, I'll include it for polish.

Let me reconsider — maybe I'm overcomplicating. Let me include a simple arrow indicator. It's fine.

Let me write everything out now.

Actually, let me reconsider the sort toggle behavior once more. "clicking a header button sorts by that column ascending; clicking the same one again toggles to descending." So:
- First click on Name → ascending
- Second click on Name → descending
- Third click on Name → ascending (toggles)
- Click on Age → ascending (new column)
- etc.

My implementation: if sortKey === col, toggle direction; else set sortKey = col, direction = ascending. Correct.

Now let me also handle: when sorting changes, "goes back to page 1". Yes, I set currentPage = 1 in the sort handler.

Filtering: "go back to page 1 and update #page-info". Yes, in the input handler I set currentPage = 1 and call render().

Let me finalize.

One more consideration: the order of script loading. The task says load data.js before app.js. In index.html, I have `<script src="data.js"></script>` then `<script src="app.js"></script>`. Good.

Let me also make sure app.js uses window.PEOPLE. Since data.js sets window.PEOPLE, and it's loaded before app.js, I can access `window.PEOPLE` or just `PEOPLE`. Let me use `window.PEOPLE` to be explicit.

Let me write the final code.

Actually, I want to double check the localeCompare usage. For Name and City, `a.item[key].localeCompare(b.item[key])`. This does a locale-aware comparison. For ascending, this returns negative if a < b. Good. Default localeCompare uses the environment's locale, which is fine.

Let me also consider: localeCompare might have options. Default is fine.

Now, let me write the files.

For index.html, I need to fill in the TODO. Let me write the full structure.

Let me reconsider the title: "TODO" → I'll set it to "People Data Table".

Let me write it all out.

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

    <label for="filter">Filter</label>
    <input id="filter" type="search" placeholder="Filter by name or city" autocomplete="off">

    <table id="people">
      <caption>A list of people with their age and city</caption>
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

Final app.js:

```js
(function () {
  'use strict';

  var PEOPLE = window.PEOPLE || [];
  var ROWS_PER_PAGE = 10;

  var tbody = document.querySelector('#people tbody');
  var filterInput = document.getElementById('filter');
  var pageInfo = document.getElementById('page-info');
  var prevButton = document.getElementById('prev');
  var nextButton = document.getElementById('next');
  var headerButtons = Array.prototype.call.slice.call(
    document.querySelectorAll('#people thead button')
  );

  var state = {
    sortKey: null,
    sortDirection: 'ascending',
    currentPage: 1
  };

  function getFiltered() {
    var text = filterInput.value.toLowerCase();
    if (!text) {
      return PEOPLE.slice();
    }
    return PEOPLE.filter(function (person) {
      return person.name.toLowerCase().includes(text) ||
             person.city.toLowerCase().includes(text);
    });
  }

  function getSorted(list) {
    var key = state.sortKey;
    var dir = state.sortDirection === 'descending' ? -1 : 1;

    var indexed = list.map(function (person, index) {
      return { person: person, index: index };
    });

    indexed.sort(function (a, b) {
      var cmp;
      if (key === 'age') {
        cmp = a.person.age - b.person.age;
      } else {
        cmp = a.person[key].localeCompare(b.person[key]);
      }
      if (cmp !== 0) {
        return cmp * dir;
      }
      return a.index - b.index;
    });

    return indexed.map(function (entry) {
      return entry.person;
    });
  }

  function updateSortIndicators() {
    headerButtons.forEach(function (button) {
      var th = button.parentNode;
      var col = button.getAttribute('data-sort');
      if (col === state.sortKey) {
        th.setAttribute('aria-sort', state.sortDirection);
      } else {
        th.removeAttribute('aria-sort');
      }
    });
  }

  function render() {
    var sorted = getSorted(getFiltered());

    var totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));
    if (state.currentPage > totalPages) {
      state.currentPage = totalPages;
    }
    if (state.currentPage < 1) {
      state.currentPage = 1;
    }

    pageInfo.textContent = 'Page ' + state.currentPage + ' of ' + totalPages;
    prevButton.disabled = state.currentPage <= 1;
    nextButton.disabled = state.currentPage >= totalPages;

    tbody.innerHTML = '';

    if (sorted.length === 0) {
      var emptyRow = document.createElement('tr');
      var emptyCell = document.createElement('td');
      emptyCell.setAttribute('colspan', String(3));
      emptyCell.textContent = 'No results';
      emptyRow.appendChild(emptyCell);
      tbody.appendChild(emptyRow);
    } else {
      var start = (state.currentPage - 1) * ROWS_PER_PAGE;
      var end = Math.min(start + ROWS_PER_PAGE, sorted.length);
      for (var i = start; i < end; i++) {
        var person = sorted[i];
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

    updateSortIndicators();
  }

  headerButtons.forEach(function (button) {
    button.addEventListener('click', function () {
      var col = button.getAttribute('data-sort');
      if (state.sortKey === col) {
        state.sortDirection = state.sortDirection === 'ascending' ? 'descending' : 'ascending';
      } else {
        state.sortKey = col;
        state.sortDirection = 'ascending';
      }
      state.currentPage = 1;
      render();
    });
  });

  prevButton.addEventListener('click', function () {
    if (state.currentPage > 1) {
      state.currentPage -= 1;
      render();
    }
  });

  nextButton.addEventListener('click', function () {
    var sorted = getSorted(getFiltered());
    var totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));
    if (state.currentPage < totalPages) {
      state.currentPage += 1;
      render();
    }
  });

  filterInput.addEventListener('input', function () {
    state.currentPage = 1;
    render();
  });

  render();
})();
```

Wait, I have a bug: `var headerButtons = Array.prototype.call.slice.call(...)`. That's wrong. Let me fix: `Array.prototype.slice.call(document.querySelectorAll(...))`. Let me write it cleanly.

```js
var headerButtons = Array.prototype.slice.call(
  document.querySelectorAll('#people thead button')
);
```

That's correct.

Now let me double check the disabled button CSS specificity. `.pagination button:disabled` (0,2,0) vs `.pagination button` (0,1,0). The :disabled wins. Good.

But wait, I also have `.pagination button` with color var(--accent-text) and background var(--accent). And `.pagination button:hover:not(:disabled)`. And `.pagination button:disabled`. Let me make sure the disabled styling is applied. Since `:disabled` specificity (0,2,0) > `.pagination button` (0,1,0), the disabled colors win. Good.

Let me reconsider the focus outline. For the pagination buttons, default focus might be a browser outline. Let me add explicit focus styles too. Actually the requirement is about color contrast and no violations. Focus visibility is a separate WCAG criterion (2.4.7 Focus Visible, AA). Let me add a clear focus indicator for buttons and input.

Let me add:
```css
.pagination button:focus-visible,
#filter:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}
```

And for the header buttons:
```css
thead th button:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: -2px;
}
```

Hmm, focus-visible is better UX but some older browsers don't support it. For accessibility, focus-visible should be fine in modern browsers. But to be safe, let me use :focus for the input and buttons to guarantee visibility. Actually, let me use both :focus-visible and :focus. Let me just use :focus to be safe and universal. Actually, :focus on everything including mouse clicks can be slightly annoying but is accessible. For this task, accessibility matters most, so let me use :focus with a clear outline.

Hmm, but mixing might cause double outlines. Let me just use :focus-visible primarily, and add :focus as fallback. Actually, let me keep it simple: use :focus-visible. Modern browsers support it. If a test checks for focus visibility, focus-visible is the standard.

Actually, you know what, let me just use :focus for maximum compatibility and guaranteed focus visibility. It's the safest for passing an accessibility check.

Let me finalize the CSS with :focus.

Let me reconsider the header button focus. When focused, the outline should be visible. The th has background #eef1f4. An outline of #005fcc (blue) with offset would be visible. Let me use outline-offset: 2px so it shows around the button.

Let me write final CSS.

Let me reconsider one thing about the disabled button and contrast. Some might argue disabled buttons shouldn't need full contrast, but to be safe I'll make it accessible. Done above.

Let me also reconsider: the task says "Below the table: `<button id="prev">Previous</button>`, `<span id="page-info">` with the text `Page X of Y`, `<button id="next">Next</button>`." So the order is prev, page-info, next. I have that in a flex container. Good.

Let me also reconsider whether page-info initial text should be set in HTML or by JS. I set it in HTML as "Page 1 of 1" and render() will update it. That's fine. Actually, since render() runs on load, it'll set "Page 1 of 3". Good.

Now let me also double-check the "No results" case updates page-info to "Page 1 of 1". In render(), when sorted.length === 0, totalPages = max(1, ceil(0/10)) = max(1, 0) = 1. So pageInfo = "Page 1 of 1". prevButton.disabled = (1 <= 1) = true. nextButton.disabled = (1 >= 1) = true. Good.

Everything checks out. Let me write the final files.

Let me reconsider the CSS for the arrow indicator once more. I'll add it but make sure it doesn't break anything. Actually, let me reconsider whether to include it. The requirement doesn't ask for it, and adding ::after content... let me verify screen readers won't announce it. Pseudo-element content (::before/::after) is NOT included in the accessibility tree by default in most browsers. So it won't be announced. Good. I'll add it for UX.

Actually, let me reconsider — there's a subtle point. If I add `content: " ▲"`, the button's accessible name is still just "Name" (the text content). The arrow is decorative. Good.

Let me finalize.

Let me reconsider the overall layout width. The table has 3 columns: Name, Age, City. With max-width 720px main, the table should fit. Age column can be narrower. Let me set some column widths? Not necessary. Let me leave it flexible.

Actually, let me add a small style for the age column to be right-aligned or just left. The requirement says td contains the value. Left align is fine. Let me keep left align for consistency.

Let me write the final version now.

Let me reconsider: should I use `var` or `const`/`let`? The task doesn't restrict ES version. Modern browsers support const/let. Let me use const/let for cleaner code. Actually, let me use a mix that's clean. I'll use const/let.

Let me rewrite app.js with modern syntax:

```js
const PEOPLE = window.PEOPLE || [];
const ROWS_PER_PAGE = 10;

const tbody = document.querySelector('#people tbody');
const filterInput = document.getElementById('filter');
const pageInfo = document.getElementById('page-info');
const prevButton = document.getElementById('prev');
const nextButton = document.getElementById('next');
const headerButtons = Array.prototype.slice.call(
  document.querySelectorAll('#people thead button')
);

const state = {
  sortKey: null,
  sortDirection: 'ascending',
  currentPage: 1
};

function getFiltered() {
  const text = filterInput.value.toLowerCase();
  if (!text) return PEOPLE.slice();
  return PEOPLE.filter((person) =>
    person.name.toLowerCase().includes(text) ||
    person.city.toLowerCase().includes(text)
  );
}

function getSorted(list) {
  const { sortKey, sortDirection } = state;
  const dir = sortDirection === 'descending' ? -1 : 1;

  const indexed = list.map((person, index) => ({ person, index }));
  indexed.sort((a, b) => {
    let cmp;
    if (sortKey === 'age') {
      cmp = a.person.age - b.person.age;
    } else {
      cmp = a.person[sortKey].localeCompare(b.person[sortKey]);
    }
    return cmp !== 0 ? cmp * dir : a.index - b.index;
  });
  return indexed.map((entry) => entry.person);
}

function updateSortIndicators() {
  headerButtons.forEach((button) => {
    const th = button.parentNode;
    const col = button.getAttribute('data-sort');
    if (col === state.sortKey) {
      th.setAttribute('aria-sort', state.sortDirection);
    } else {
      th.removeAttribute('aria-sort');
    }
  });
}

function render() {
  const sorted = getSorted(getFiltered());
  const totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));

  if (state.currentPage > totalPages) state.currentPage = totalPages;
  if (state.currentPage < 1) state.currentPage = 1;

  pageInfo.textContent = `Page ${state.currentPage} of ${totalPages}`;
  prevButton.disabled = state.currentPage <= 1;
  nextButton.disabled = state.currentPage >= totalPages;

  tbody.innerHTML = '';

  if (sorted.length === 0) {
    const row = document.createElement('tr');
    const cell = document.createElement('td');
    cell.setAttribute('colspan', '3');
    cell.textContent = 'No results';
    row.appendChild(cell);
    tbody.appendChild(row);
  } else {
    const start = (state.currentPage - 1) * ROWS_PER_PAGE;
    const end = Math.min(start + ROWS_PER_PAGE, sorted.length);
    for (let i = start; i < end; i++) {
      const person = sorted[i];
      const row = document.createElement('tr');

      const nameCell = document.createElement('td');
      nameCell.textContent = person.name;
      row.appendChild(nameCell);

      const ageCell = document.createElement('td');
      ageCell.textContent = String(person.age);
      row.appendChild(ageCell);

      const cityCell = document.createElement('td');
      cityCell.textContent = person.city;
      row.appendChild(cityCell);

      tbody.appendChild(row);
    }
  }

  updateSortIndicators();
}

headerButtons.forEach((button) => {
  button.addEventListener('click', () => {
    const col = button.getAttribute('data-sort');
    if (state.sortKey === col) {
      state.sortDirection =
        state.sortDirection === 'ascending' ? 'descending' : 'ascending';
    } else {
      state.sortKey = col;
      state.sortDirection = 'ascending';
    }
    state.currentPage = 1;
    render();
  });
});

prevButton.addEventListener('click', () => {
  if (state.currentPage > 1) {
    state.currentPage -= 1;
    render();
  }
});

nextButton.addEventListener('click', () => {
  const sorted = getSorted(getFiltered());
  const totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));
  if (state.currentPage < totalPages) {
    state.currentPage += 1;
    render();
  }
});

filterInput.addEventListener('input', () => {
  state.currentPage = 1;
  render();
});

render();
```

This looks good. Let me finalize.

Actually, I realize there might be an issue with the `next` button check being slightly redundant since render() already handles it, but it's a safety guard. Fine.

Let me also reconsider: I compute totalPages twice in next handler and render. Minor inefficiency, not a problem.

Now let me write the final CSS. Let me make it clean and accessible.

```css
:root {
  --page-bg: #eef1f4;
  --card-bg: #ffffff;
  --text

Time is up. Stop thinking and write the final answer now.