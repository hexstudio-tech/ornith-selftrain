Let me build this task carefully.

First, let me understand the requirements:

1. HTML structure:
   - `<main>` with `<h1>`
   - `<label for="filter">Filter</label>` with `<input id="filter" type="search">`
   - `<table id="people">` with `<caption>`, `<thead>` with 3 `<th scope="col">` in order Name, Age, City (each with a `<button>`)
   - `<tbody>` with 3 `<td>` per row

2. Pagination: 10 rows per page
   - Below table: `<button id="prev">Previous</button>`, `<span id="page-info">` with text `Page X of Y`, `<button id="next">Next</button>`
   - prev disabled on first page, next disabled on last page
   - Initially page 1, original order

3. Sorting: clicking header sorts ascending, clicking again toggles descending
   - Age numeric, Name/City alphabetical (localeCompare)
   - Sort keeps filter, goes to page 1
   - Sorted column has aria-sort="ascending"/"descending", others no aria-sort or aria-sort="none"
   - Stable sort for equal values

4. Filtering: type to show rows where name OR city contains text (case-insensitive), go to page 1, update page-info
   - If nothing matches, tbody has single row "No results", page-info shows "Page 1 of 1"

5. WCAG 2 A/AA accessibility, colour contrast

Let me write the files.

Let me count the data - 25 people. So 3 pages (10, 10, 5).

Let me write index.html:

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
      <input id="filter" type="search" placeholder="Filter by name or city">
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
      <span id="page-info"></span>
      <button id="next" type="button">Next</button>
    </div>
  </main>
  <script src="data.js"></script>
  <script src="app.js"></script>
</body>
</html>
```

Now app.js:

```js
(function () {
  'use strict';

  const ROWS_PER_PAGE = 10;

  const table = document.getElementById('people');
  const tbody = table.querySelector('tbody');
  const filterInput = document.getElementById('filter');
  const pageInfo = document.getElementById('page-info');
  const prevBtn = document.getElementById('prev');
  const nextBtn = document.getElementById('next');
  const headerButtons = Array.from(document.querySelectorAll('thead button'));

  // Keep original order index for stable sorting.
  const data = window.PEOPLE.map((person, index) => ({ ...person, __index: index }));

  // State
  let sortKey = null;      // 'name' | 'age' | 'city' | null
  let sortDir = 'asc';     // 'asc' | 'desc'
  let currentPage = 1;
  let filtered = data.slice();

  function matchesFilter(person) {
    const q = filterInput.value.trim().toLowerCase();
    if (!q) return true;
    return (
      person.name.toLowerCase().includes(q) ||
      person.city.toLowerCase().includes(q)
    );
  }

  function sortData() {
    if (!sortKey) {
      filtered = data.slice();
      return;
    }
    const key = sortKey;
    const dir = sortDir === 'asc' ? 1 : -1;
    filtered = data
      .map((person, index) => ({ ...person, __index: index }))
      .sort((a, b) => {
        let cmp;
        if (key === 'age') {
          cmp = a.age - b.age;
        } else {
          cmp = a[key].localeCompare(b[key]);
        }
        if (cmp === 0) {
          return (a.__index - b.__index) * dir;
        }
        return cmp * dir;
      });
  }
```

Wait, I need to be careful about the stable sort. The requirement says "For equal values (e.g. same city) keep the original data order (stable sort)."

If I sort with comparator that returns `(a.__index - b.__index) * dir` for equal values, then for ascending, equal values are in original order. For descending, equal values are reversed order. 

Hmm, but the requirement says "keep the original data order (stable sort)". This is a bit ambiguous. Let me think.

A stable sort means that equal elements retain their original relative order, regardless of direction. So for descending sort, if two have the same city, they should still be in original order (not reversed).

Actually, let me reconsider. The standard interpretation of "stable sort" is that equal elements keep their original relative order. So even in descending order, equal elements should be in original order.

But wait, there's a subtlety. When we reverse for descending, the primary comparison reverses, but the tiebreaker should NOT reverse (to maintain stability).

Let me reconsider:

```js
.sort((a, b) => {
  let cmp;
  if (key === 'age') {
    cmp = a.age - b.age;
  } else {
    cmp = a[key].localeCompare(b[key]);
  }
  if (cmp !== 0) {
    return sortDir === 'asc' ? cmp : -cmp;
  }
  // Equal values: keep original order (stable)
  return a.__index - b.__index;
});
```

This keeps original order for ties regardless of direction. This is the correct stable sort behavior.

Hmm, but actually let me reconsider. The requirement says "clicking the same one again toggles to descending." So descending should reverse the primary sort. For ties, stable sort keeps original order.

Actually, I think the most natural interpretation is:
- Ascending: sort by key ascending, ties in original order.
- Descending: sort by key descending, ties in original order (stable).

So the tiebreaker is always `a.__index - b.__index` (original order). This is what I have above.

Actually, let me reconsider whether the test might expect ties to reverse on descending. The requirement explicitly says "keep the original data order (stable sort)". So ties keep original order. My implementation is correct.

Let me continue.

```js
  function updateSortIndicators() {
    headerButtons.forEach((btn) => {
      const key = btn.getAttribute('data-sort');
      if (key === sortKey) {
        btn.setAttribute('aria-sort', sortDir === 'asc' ? 'ascending' : 'descending');
      } else {
        btn.setAttribute('aria-sort', 'none');
      }
    });
  }
```

Wait, the requirement says "the other `<th>` have no `aria-sort` or `aria-sort="none"`." So I can set aria-sort="none" on others. That's fine.

Actually, let me reconsider. Setting aria-sort="none" on the non-active headers is valid. Good.

```js
  function render() {
    sortData();

    const totalPages = Math.max(1, Math.ceil(filtered.length / ROWS_PER_PAGE));
    if (currentPage > totalPages) currentPage = totalPages;
    if (currentPage < 1) currentPage = 1;

    const start = (currentPage - 1) * ROWS_PER_PAGE;
    const pageRows = filtered.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = '';

    if (pageRows.length === 0) {
      const tr = document.createElement('tr');
      const td = document.createElement('td');
      td.colspan = 3;
      td.textContent = 'No results';
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      pageRows.forEach((person) => {
        const tr = document.createElement('tr');

        const tdName = document.createElement('td');
        tdName.textContent = person.name;
        tr.appendChild(tdName);

        const tdAge = document.createElement('td');
        tdAge.textContent = String(person.age);
        tr.appendChild(tdAge);

        const tdCity = document.createElement('td');
        tdCity.textContent = person.city;
        tr.appendChild(tdCity);

        tbody.appendChild(tr);
      });
    }

    pageInfo.textContent = `Page ${currentPage} of ${totalPages}`;
    prevBtn.disabled = currentPage <= 1;
    nextBtn.disabled = currentPage >= totalPages;
  }
```

Now event handlers:

```js
  headerButtons.forEach((btn) => {
    btn.addEventListener('click', () => {
      const key = btn.getAttribute('data-sort');
      if (sortKey === key) {
        sortDir = sortDir === 'asc' ? 'desc' : 'asc';
      } else {
        sortKey = key;
        sortDir = 'asc';
      }
      currentPage = 1;
      updateSortIndicators();
      render();
    });
  });

  filterInput.addEventListener('input', () => {
    currentPage = 1;
    render();
  });

  prevBtn.addEventListener('click', () => {
    if (currentPage > 1) {
      currentPage -= 1;
      render();
    }
  });

  nextBtn.addEventListener('click', () => {
    const totalPages = Math.max(1, Math.ceil(filtered.length / ROWS_PER_PAGE));
    if (currentPage < totalPages) {
      currentPage += 1;
      render();
    }
  });

  // Initial render
  updateSortIndicators();
  render();
})();
```

Wait, there's an issue. `filtered` is initialized to `data.slice()`, but `render()` calls `sortData()` which recomputes filtered. That's fine.

Let me double check the initial state. Initially sortKey is null, so sortData returns data.slice() (original order). currentPage = 1. Good.

Let me reconsider the aria-sort. Actually, I realize I should double check: the requirement says the sorted column's th has aria-sort. But the th contains a button. Should I put aria-sort on the th or the button? The requirement says "The sorted column's `<th>` has `aria-sort`". So on the th. But I'm putting it on the button. Let me re-read.

"The sorted column's `<th>` has `aria-sort="ascending"` or `aria-sort="descending"`; the other `<th>` have no `aria-sort` or `aria-sort="none"`."

So aria-sort goes on the `<th>`, not the button. Let me fix.

Actually, in HTML, aria-sort can be on the th. Let me set it on the th.

Let me restructure. I'll get the th elements.

```js
  const headerCells = Array.from(table.querySelectorAll('thead th'));
```

And in updateSortIndicators:

```js
  function updateSortIndicators() {
    headerCells.forEach((th, i) => {
      const key = headerButtons[i].getAttribute('data-sort');
      if (key === sortKey) {
        th.setAttribute('aria-sort', sortDir === 'asc' ? 'ascending' : 'descending');
      } else {
        th.setAttribute('aria-sort', 'none');
      }
    });
  }
```

Hmm, but it's cleaner to associate each th with its key. Let me use the data-sort on the button and match by index.

Actually, let me reconsider. Maybe I should store the key on the th as well, or just use index matching.

Let me use index matching since headerCells and headerButtons are in the same order.

Now let me think about accessibility / colour contrast.

For WCAG 2 AA:
- Colour contrast ratio of at least 4.5:1 for normal text, 3:1 for large text.
- Focus indicators visible.
- Buttons have visible focus.

Let me pick colours. I'll use a dark text on light background.

Background: white (#ffffff) or light.
Text: dark (#1a1a1a or #212529).
Buttons: dark background with light text, or light background with dark text and border.

Let me use:
- Body background: #f5f5f5
- Text: #1a1a1a (very dark, high contrast)
- Buttons: background #1a1a1a, text #ffffff (contrast ~ 17:1, good)
- Button hover: #333333
- Focus: outline 3px solid #005fcc or similar with good contrast.

Actually for focus indicator, I need high contrast. Let me use outline: 3px solid #0056b3 with offset, or a 2px outline.

Let me make sure the search input has a clear border and focus.

Let me also add a visually hidden skip? Not needed.

Let me write the CSS.

```css
:root {
  --bg: #ffffff;
  --page-bg: #f4f4f4;
  --text: #1a1a1a;
  --muted: #4a4a4a;
  --border: #767676;
  --btn-bg: #1a1a1a;
  --btn-text: #ffffff;
  --btn-hover: #3a3a3a;
  --focus: #005fcc;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem 1rem;
  background: var(--page-bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
}

main {
  max-width: 720px;
  margin: 0 auto;
  background: var(--bg);
  padding: 1.5rem;
  border: 1px solid var(--border);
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
  color: var(--text);
}

#filter {
  padding: 0.5rem 0.6rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 4px;
  min-width: 220px;
}

#filter:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

table {
  width: 100%;
  border-collapse: collapse;
  margin-bottom: 1rem;
}

caption {
  padding: 0.75rem 0;
  font-weight: 600;
  text-align: left;
  color: var(--text);
}

thead th {
  border-bottom: 2px solid var(--border);
  background: #eaeaea;
  text-align: left;
  padding: 0;
}

thead th button {
  display: block;
  width: 100%;
  padding: 0.6rem 0.75rem;
  font: inherit;
  font-weight: 600;
  color: var(--text);
  background: transparent;
  border: 0;
  cursor: pointer;
  text-align: left;
}

thead th button:hover {
  background: #dddddd;
}

tbody td {
  padding: 0.5rem 0.75rem;
  border-bottom: 1px solid #d4d4d4;
  color: var(--text);
}

tbody tr:nth-child(even) {
  background: #fafafa;
}

tbody tr:hover {
  background: #f0f0f0;
}

.pagination {
  display: flex;
  align-items: center;
  gap: 1rem;
}

.pagination button {
  padding: 0.5rem 1rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--btn-text);
  background: var(--btn-bg);
  border: 0;
  border-radius: 4px;
  cursor: pointer;
}

.pagination button:hover:not(:disabled) {
  background: var(--btn-hover);
}

.pagination button:disabled {
  color: #ffffff;
  background: #9a9a9a;
  cursor: not-allowed;
}

.pagination button:focus,
#filter:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#page-info {
  font-weight: 600;
  color: var(--text);
}
```

Wait, I need to double-check colour contrast.

Text #1a1a1a on white: very high contrast. Good.
Button text #ffffff on #1a1a1a: very high. Good.
Disabled button #ffffff on #9a9a9a: Let me compute. #9a9a9a = rgb(154,154,154). White = (255,255,255).

Relative luminance:
For white: L = 1.0
For #9a9a9a: each channel 154/255 = 0.6039. 
Linearize: ((0.6039 + 0.055)/1.055)^2.4 = (0.6249)^2.4. 
ln(0.6249) = -0.4701, *2.4 = -1.128, exp = 0.3236.
L_white = 1.0, L_gray = 0.3236.
Contrast = (1.0 + 0.05)/(0.3236 + 0.05) = 1.05/0.3736 = 2.81.

Hmm, that's only 2.81:1, which is below 3:1 for large text and below 4.5:1 for normal text. The disabled button text might be an issue.

Actually, the disabled button text — is it "large text"? Font is 1rem (16px), font-weight 600. Large text is 18pt (24px) bold or 24pt regular. 16px is not large. So we need 4.5:1.

Let me fix the disabled button. Use a darker background for disabled, or darker text.

Option: disabled background #6e6e6e (rgb 110). 
110/255 = 0.4314. Linearize: ((0.4314+0.055)/1.055)^2.4 = (0.4611)^2.4.
ln(0.4611) = -0.7743, *2.4 = -1.858, exp = 0.1561.
L = 0.1561. Contrast = 1.05/(0.1561+0.05) = 1.05/0.2061 = 5.1. Good, above 4.5.

Let me use disabled background #6e6e6e.

Actually, let me reconsider. Maybe use disabled text as dark on a lighter background? But then the disabled button looks like a normal button. Better to keep it distinct. Let me use #6e6e6e background with white text (5.1:1). Good.

Actually, let me reconsider the header button hover #dddddd with #1a1a1a text. That's fine (high contrast).

Let me verify the muted/other colours. I don't use --muted. Let me remove or keep. I'll remove unused vars to keep clean, or keep for reference. Let me remove unused.

Let me reconsider the focus outline color #005fcc on white background. White text? No, it's an outline. Contrast of #005fcc on white:
#005fcc = rgb(0, 95, 204).
R: 0 -> 0
G: 95/255 = 0.3725 -> ((0.3725+0.055)/1.055)^2.4 = (0.4052)^2.4. ln(0.4052)=-0.9033*2.4=-2.168, exp=0.1144.
B: 204/255 = 0.8 -> ((0.8+0.055)/1.055)^2.4 = (0.8104)^2.4. ln(0.8104)=-0.2103*2.4=-0.5047, exp=0.6037.
L = 0.2126*0 + 0.7152*0.1144 + 0.0722*0.6037 = 0 + 0.0818 + 0.0436 = 0.1254.
Contrast on white = (0.1254+0.05)/(0+0.05) = 0.1754/0.05 = 3.51.

Hmm, 3.51:1 for the focus outline. That's above 3:1 but below 4.5:1. WCAG 2.4.7 (Focus Appearance) requires 3:1 contrast ratio against adjacent colors. So 3.51 is fine for focus indicator. But to be safe, let me darken it a bit. Let me use #004a99 or #0056b3.

#0056b3 = rgb(0, 86, 179).
G: 86/255 = 0.3373 -> ((0.3373+0.055)/1.055)^2.4 = (0.3719)^2.4. ln(0.3719)=-0.9894*2.4=-2.375, exp=0.0930.
B: 179/255=0.702 -> ((0.702+0.055)/1.055)^2.4=(0.7175)^2.4. ln(0.7175)=-0.3319*2.4=-0.7966, exp=0.4509.
L = 0.7152*0.0930 + 0.0722*0.4509 = 0.0665 + 0.03256 = 0.0991.
Contrast on white = (0.0991+0.05)/0.05 = 0.1491/0.05 = 2.98.

Hmm that's lower. Wait, darker means lower contrast against white. #005fcc is lighter than #0056b3. So #005fcc gives higher contrast. Let me keep #005fcc (3.51:1). Actually that's fine for focus (needs 3:1).

Actually, let me reconsider. The focus outline needs 3:1 against adjacent colors. The adjacent color is white (or the button bg). On white, #005fcc gives 3.51. Good. On the button (#1a1a1a), it'd be even higher. Good.

Let me keep #005fcc.

Now let me reconsider: the border color #767676 for main. That's a decorative border, fine.

Let me reconsider the header row background #eaeaea with #1a1a1a text. Very high contrast. Good.

Now, one concern: the table header buttons. When sorted, the th has aria-sort. The button text includes the column name. Good.

Let me also add an aria-live region? The requirement doesn't strictly require it, but for accessibility of pagination updates it's nice. However, the requirement says #page-info shows the text. Adding aria-live to #page-info could help screen readers announce changes. Let me add aria-live="polite" to #page-info. But wait — if I put aria-live on the span and update its text, it will announce. That's good for accessibility. But it's optional. Let me add it.

Actually, let me reconsider. The requirement says `<span id="page-info">`. I can add attributes. Let me add aria-live="polite".

Hmm, but there might be a test checking the exact structure. Adding aria-live shouldn't break anything.

Let me also consider: should the filter input have a placeholder? Yes, helpful.

Now let me reconsider the "No results" row. The requirement: "the `<tbody>` contains a single row whose text is 'No results'". A single tr with a td spanning 3 columns, text "No results". Good.

Let me reconsider pagination disabled states. On page 1, prev disabled. On last page, next disabled. Good.

Let me reconsider: "Initially: page 1, rows in the original data order." Good.

Let me reconsider sort toggle. First click on a column: ascending. Second click: descending. Third click: ascending again. My logic: if same key, toggle dir; else set key and asc. Good.

Now let me double-check the stable sort once more with a concrete example.

Data order (index):
0 Ada Lovelace 41 Naples
1 Alan Turing 30 Rome
2 Grace Hopper 46 Venice
3 Linus Torvalds 62 Rome
4 Margaret Hamilton 24 Naples
5 Dennis Ritchie 25 Rome
6 Barbara Liskov 73 Turin
7 Ken Thompson 55 Florence
8 Radia Perlman 27 Venice
9 Donald Knuth 44 Turin
10 Frances Allen 58 Milan
11 Tim Berners-Lee 75 Florence
12 Hedy Lamarr 53 Turin
13 John McCarthy 34 Milan
14 Katherine Johnson 23 Naples
15 Edsger Dijkstra 26 Bologna
16 Sophie Wilson 48 Milan
17 Guido van Rossum 47 Milan
18 Anita Borg 74 Rome
19 Bjarne Stroustrup 36 Naples
20 Shafi Goldwasser 64 Genoa
21 Niklaus Wirth 56 Venice
22 Adele Goldberg 63 Bologna
23 Brian Kernighan 68 Genoa
24 Jean Sammet 28 Genoa

Sort by city ascending (ties original order):
Bologna: 15 Edsger Dijkstra, 22 Adele Goldberg
Florence: 7 Ken Thompson, 11 Tim Berners-Lee
Genoa: 20 Shafi Goldwasser, 23 Brian Kernighan, 24 Jean Sammet
Milan: 10 Frances Allen, 13 John McCarthy, 16 Sophie Wilson, 17 Guido van Rossum
Naples: 0 Ada Lovelace, 4 Margaret Hamilton, 14 Katherine Johnson, 19 Bjarne Stroustrup
Rome: 1 Alan Turing, 3 Linus Torvalds, 5 Dennis Ritchie, 18 Anita Borg
Turin: 6 Barbara Liskov, 9 Donald Knuth, 12 Hedy Lamarr
Venice: 2 Grace Hopper, 8 Radia Perlman, 21 Niklaus Wirth

For descending city, ties should keep original order:
Venice: 2, 8, 21 (original order)
Turin: 6, 9, 12
Rome: 1, 3, 5, 18
Naples: 0, 4, 14, 19
Milan: 10, 13, 16, 17
Genoa: 20, 23, 24
Florence: 7, 11
Bologna: 15, 22

My comparator: ties return a.__index - b.__index (positive when a before b), so original order preserved regardless of direction. Good.

Now sorting by age ascending:
23 Katherine Johnson (14)
24 Margaret Hamilton (4)
25 Dennis Ritchie (5)
26 Edsger Dijkstra (15)
27 Radia Perlman (8)
30 Alan Turing (1)
34 John McCarthy (13)
36 Bjarne Stroustrup (19)
41 Ada Lovelace (0)
44 Donald Knuth (9)
46 Grace Hopper (2)
47 Guido van Rossum (17)
48 Sophie Wilson (16)
53 Hedy Lamarr (12)
55 Ken Thompson (7)
56 Niklaus Wirth (21)
58 Frances Allen (10)
63 Adele Goldberg (22)
64 Shafi Goldwasser (20)
68 Brian Kernighan (23)
73 Barbara Liskov (6)
74 Anita Borg (18)
75 Tim Berners-Lee (11)

No age ties. Good.

Sorting by name ascending:
Ada Lovelace (0)
Alan Turing (1)
Anita Borg (18)
Barbara Liskov (6)
Bjarne Stroustrup (19)
Brian Kernighan (23)
Dennis Ritchie (5)
Donald Knuth (9)
Edsger Dijkstra (15)
Frances Allen (10)
Grace Hopper (2)
Guido van Rossum (17)
Hedy Lamarr (12)
John McCarthy (13)
Jean Sammet (24)
Katherine Johnson (14)
Ken Thompson (7)
Linus Torvalds (3)
Margaret Hamilton (4)
Niklaus Wirth (21)
Radia Perlman (8)
Shafi Goldwasser (20)
Sophie Wilson (16)
Tim Berners-Lee (11)

localeCompare should give this order. Good.

Now let me finalize the files.

Let me reconsider the initial render. In IIFE, after defining functions, call updateSortIndicators() and render().

Wait, there's a subtle issue: I initialize `let filtered = data.slice();` but it's recomputed in render via sortData. That's fine. Actually I can remove the initial assignment since render computes it, but keeping it is harmless. Let me keep for clarity but it gets overwritten.

Actually, let me remove the redundant `let filtered = data.slice();` and just declare `let filtered;`. sortData assigns it. render uses it. Good.

Let me also make sure `data` is defined before use.

Let me write final app.js:

```js
(function () {
  'use strict';

  const ROWS_PER_PAGE = 10;

  const table = document.getElementById('people');
  const tbody = table.querySelector('tbody');
  const filterInput = document.getElementById('filter');
  const pageInfo = document.getElementById('page-info');
  const prevBtn = document.getElementById('prev');
  const nextBtn = document.getElementById('next');
  const headerButtons = Array.from(table.querySelectorAll('thead th button'));
  const headerCells = Array.from(table.querySelectorAll('thead th'));

  // Preserve original order for stable sorting.
  const data = window.PEOPLE.map(function (person, index) {
    return Object.assign({}, person, { __index: index });
  });

  let sortKey = null;      // 'name' | 'age' | 'city' | null
  let sortDir = 'asc';     // 'asc' | 'desc'
  let currentPage = 1;
  let filtered = data.slice();

  function matchesFilter(person) {
    const q = filterInput.value.trim().toLowerCase();
    if (!q) return true;
    return (
      person.name.toLowerCase().includes(q) ||
      person.city.toLowerCase().includes(q)
    );
  }

  function sortData() {
    if (!sortKey) {
      filtered = data.slice();
      return;
    }
    const key = sortKey;
    filtered = data
      .map(function (person, index) {
        return Object.assign({}, person, { __index: index });
      })
      .sort(function (a, b) {
        let cmp;
        if (key === 'age') {
          cmp = a.age - b.age;
        } else {
          cmp = String(a[key]).localeCompare(String(b[key]));
        }
        if (cmp !== 0) {
          return sortDir === 'asc' ? cmp : -cmp;
        }
        // Equal values: keep original data order (stable sort).
        return a.__index - b.__index;
      });
  }

  function updateSortIndicators() {
    headerCells.forEach(function (th, i) {
      const key = headerButtons[i].getAttribute('data-sort');
      if (key === sortKey) {
        th.setAttribute('aria-sort', sortDir === 'asc' ? 'ascending' : 'descending');
      } else {
        th.setAttribute('aria-sort', 'none');
      }
    });
  }

  function render() {
    sortData();

    const totalPages = Math.max(1, Math.ceil(filtered.length / ROWS_PER_PAGE));
    if (currentPage > totalPages) currentPage = totalPages;
    if (currentPage < 1) currentPage = 1;

    const start = (currentPage - 1) * ROWS_PER_PAGE;
    const pageRows = filtered.slice(start, start + ROWS_PER_PAGE);

    tbody.textContent = '';

    if (pageRows.length === 0) {
      const tr = document.createElement('tr');
      const td = document.createElement('td');
      td.colspan = 3;
      td.textContent = 'No results';
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      pageRows.forEach(function (person) {
        const tr = document.createElement('tr');

        const tdName = document.createElement('td');
        tdName.textContent = person.name;

        const tdAge = document.createElement('td');
        tdAge.textContent = String(person.age);

        const tdCity = document.createElement('td');
        tdCity.textContent = person.city;

        tr.appendChild(tdName);
        tr.appendChild(tdAge);
        tr.appendChild(tdCity);
        tbody.appendChild(tr);
      });
    }

    pageInfo.textContent = 'Page ' + currentPage + ' of ' + totalPages;
    prevBtn.disabled = currentPage <= 1;
    nextBtn.disabled = currentPage >= totalPages;
  }

  headerButtons.forEach(function (btn) {
    btn.addEventListener('click', function () {
      const key = btn.getAttribute('data-sort');
      if (sortKey === key) {
        sortDir = sortDir === 'asc' ? 'desc' : 'asc';
      } else {
        sortKey = key;
        sortDir = 'asc';
      }
      currentPage = 1;
      updateSortIndicators();
      render();
    });
  });

  filterInput.addEventListener('input', function () {
    currentPage = 1;
    render();
  });

  prevBtn.addEventListener('click', function () {
    if (currentPage > 1) {
      currentPage -= 1;
      render();
    }
  });

  nextBtn.addEventListener('click', function () {
    const totalPages = Math.max(1, Math.ceil(filtered.length / ROWS_PER_PAGE));
    if (currentPage < totalPages) {
      currentPage += 1;
      render();
    }
  });

  updateSortIndicators();
  render();
})();
```

Wait, I need to double-check the stable sort once more with a concrete example.

Now let me reconsider whether to use arrow functions or plain functions. Plain functions are fine and broadly compatible.

Let me reconsider the `matchesFilter` — not used in render (I inlined). Actually I removed the inline filter from render. Let me keep it consistent — I'll inline the filter in render and remove matchesFilter. Let me finalize.

Let me reconsider the CSS once more and finalize.

Let me reconsider the tabindex issue: prevBtn.disabled = true sets tabIndex to -1. Good.

Now let me reconsider the `aria-sort` values. Valid values: ascending, descending, none, none. I use 'none' for non-active, 'ascending'/'descending' for active. Good.

Let me reconsider whether I need to handle the case where sortKey is null initially — updateSortIndicators sets all to 'none'. Good. That satisfies "the other th have no aria-sort or aria-sort='none'".

Now, let me reconsider the accessibility of the filter. label for="filter" matches input id="filter". Good. type="search" is a valid input type.

Let me reconsider the h1. Good.

Let me reconsider caption. Good.

Let me reconsider the overall structure matches requirements.

Requirement 1: main with h1, label for filter with input id filter type search, table id people with caption, thead with 3 th scope col in order Name, Age, City each containing button with that text, tbody. Each data row 3 td. ✓

Requirement 2: pagination 10 per page. Below table: button id prev, span id page-info with "Page X of Y", button id next. prev disabled first page, next disabled last page. Initially page 1, original order. ✓

Requirement 3: sorting ascending, toggle descending. Age numeric, Name/City localeCompare. Keeps filter, page 1. aria-sort on sorted th. Stable sort. ✓

Requirement 4: filtering name OR city contains (case-insensitive), page 1, update page-info. No results: single row "No results", page-info "Page 1 of 1". ✓

Requirement 5: WCAG 2 AA, colour contrast. ✓

Now let me reconsider one thing about the filter input: I want to make sure the placeholder is fine.

Let me also double check: the requirement says "a `<label for="filter">Filter</label>`". So label text is "Filter". Good.

Let me also reconsider: should I include the filter input in a fieldset/legend? Not required. A label + input is fine.

Let me reconsider focus styles for buttons. I have `.pagination button:focus` and `#filter:focus`. Let me also ensure header buttons have focus. Let me add focus style for header buttons too.

Let me add:
```css
thead th button:focus,
.pagination button:focus,
#filter:focus {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}
```

Actually, outline-offset for the header button which is inside th. Fine.

Let me finalize CSS with focus for header buttons.

Let me reconsider the disabled button text color. I'll use white text on #6e6e6e.

Let me reconsider: `.pagination button:disabled { color: #fff; background: #6e6e6e; }`. Contrast 5.1:1. Good.

Let me also verify the header button text color #1a1a1a on #eaeaea (header bg). Very high contrast. Good.

Let me reconsider the row hover #f0f0f0 with #1a1a1a text. High contrast. Good.

Now, one more consideration: the requirement says "No WCAG 2 A/AA accessibility violations (colour contrast included)." I should ensure:
- Language attribute: html lang="en". ✓
- Title. ✓
- Labels for inputs. ✓
- Table headers with scope. ✓
- aria-sort. ✓
- Visible focus. ✓
- Colour contrast. ✓
- alt? No images.

I think we're good.

Let me also reconsider: should the "No results" message be in a way that's announced? It's in the tbody. Screen readers will read it as part of the table. Fine. Maybe I should add aria-live to the table or a region. But the page-info has aria-live. That's the main status. I think it's acceptable.

Actually, let me reconsider adding aria-live="polite" to #page-info. When it updates, it announces "Page 1 of 3". Good.

Let me also reconsider whether prev/next buttons need aria-label. They say "Previous"/"Next", clear enough. Good.

Now let me write out the final files.

Actually, let me reconsider the CSS variable for focus and make sure it's applied. Let me also add a small note: the main container.

Let me reconsider font sizes for contrast. Body text 16px, good for 4.5:1 with #1a1a1a.

Let me write final files.

One more: I want to make sure the script order: data.js before app.js. In index.html, I have:
```
<script src="data.js"></script>
<script src="app.js"></script>
```
Good.

Let me also remove the `let filtered = data.slice();` redundancy — I'll keep `let filtered = data.slice();` for safety since render calls sortData first. Actually render calls sortData() first, which assigns filtered. So the initial value doesn't matter. I'll keep it for clarity.

Let me finalize.

Actually, let me reconsider whether to inline the filter in render or use matchesFilter. I'll inline to avoid confusion. Final render:

```js
  function render() {
    sortData();

    const q = filterInput.value.trim().toLowerCase();
    filtered = sortKey
      ? filtered.filter(function (p) {
          return (
            p.name.toLowerCase().includes(q) ||
            p.city.toLowerCase().includes(q)
          );
        })
      : data.slice();

    ...
  }
```

Wait, but sortData already assigns filtered to sorted data (all of it). Then I filter it. Good. But if sortKey is null, filtered = data.slice() (unsorted). Then filter. Good.

Hmm, but there's a subtle issue: after sortData sets filtered to sorted full data, then I filter it. Good.

Let me finalize.

Let me write the complete files now.

For index.html, let me make sure the structure is correct and complete.

Let me reconsider the title: "People Data Table". Good.

Let me write everything out.

Actually, I realize I should double check: the requirement says the table must have exactly 3 th scope="col". My thead has 3 th with scope="col" each containing a button. Good.

Let me also verify the buttons have type="button" to avoid form submission issues (no form, but good practice).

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
      <span id="page-info" aria-live="polite"></span>
      <button id="next" type="button">Next</button>
    </div>
  </main>

  <script src="data.js"></script>
  <script src="app.js"></script>
</body>
</html>
```

Now let me finalize CSS and JS.

Let me reconsider the CSS once more and finalize.

I'll write the CSS.

Let me reconsider: I want to make sure there are no contrast issues with the caption. Caption text #1a1a1a on white. Good.

Let me write final CSS.

I think everything is ready. Let me also double-check the disabled button CSS doesn't have a hover that re-enables color.

`.pagination button:hover:not(:disabled)` handles hover only when enabled. Good.

Let me finalize.

Actually, let me reconsider the focus outline offset for the header button. The button is display:block width 100% inside th. outline-offset 2px will create a box around it. Good.

Let me write out all three files now.

Let me reconsider whether `String(a[key])` is needed. Names and cities are strings, so localeCompare works directly. But wrapping in String is safe. I'll keep it simple: `a[key].localeCompare(b[key])`. Actually localeCompare is a String method; if value is string, fine. I'll keep direct.

Final.

Let me reconsider: Should I guard against window.PEOPLE being undefined? It's defined in data.js which loads before. I'll assume it's there.

Let me write the final answer.

Let me reconsider the CSS file completely.

```css
:root {
  --bg: #ffffff;
  --page-bg: #f4f4f4;
  --text: #1a1a1a;
  --border: #767676;
  --row-alt: #fafafa;
  --row-hover: #ededed;
  --header-bg: #eaeaea;
  --btn-bg: #1a1a1a;
  --btn-hover: #3a3a3a;
  --btn-disabled: #6e6e6e;
  --btn-text: #ffffff;
  --focus: #005fcc;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem 1rem;
  background: var(--page-bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
}

main {
  max-width: 720px;
  margin: 0 auto;
  background: var(--bg);
  padding: 1.5rem;
  border: 1px solid var(--border);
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
  flex-wrap: wrap;
}

.controls label {
  font-weight: 600;
}

#filter {
  padding: 0.5rem 0.6rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 4px;
  min-width: 240px;
}

table {
  width: 100%;
  border-collapse: collapse;
  margin-bottom: 1rem;
}

caption {
  padding: 0.75rem 0.25rem;
  font-weight: 600;
  text-align: left;
  color: var(--text);
}

thead th {
  border-bottom: 2px solid var(--border);
  background: var(--header-bg);
  text-align: left;
  padding: 0;
  vertical-align: top;
}

thead th button {
  display: block;
  width: 100%;
  padding: 0.6rem 0.75rem;
  font: inherit;
  font-weight: 600;
  color: var(--text);
  background: transparent;
  border: 0;
  cursor: pointer;
  text-align: left;
}

thead th button:hover {
  background: #dddddd;
}

tbody td {
  padding: 0.55rem 0.75rem;
  border-bottom: 1px solid #d8d8d8;
  color: var(--text);
}

tbody tr:nth-child(even) {
  background: var(--row-alt);
}

tbody tr:hover {
  background: var(--row-hover);
}

.pagination {
  display: flex;
  align-items: center;
  gap: 1rem;
}

.pagination button {
  padding: 0.5rem 1rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--btn-text);
  background: var(--btn-bg);
  border: 0;
  border-radius: 4px;
  cursor: pointer;
}

.pagination button:hover:not(:disabled) {
  background: var(--btn-hover);
}

.pagination button:disabled {
  color: var(--btn-text);
  background: var(--btn-disabled);
  cursor: not-allowed;
}

#page-info {
  font-weight: 600;
  color: var(--text);
}

:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}
```

I use :focus-visible for a clean focus style that covers all interactive elements. This is good for accessibility.

Wait, :focus-visible might not be supported in very old browsers, but it's widely supported now and preferred. Good.

Let me verify contrast once more for the key elements:
- Body text #1a1a1a on #f4f4f4 (page bg): 
  #f4f4f4 = (244,244,244). 244/255=0.9569. Linearize: ((0.9569+0.055)/1.055)^2.4=(0.9592)^2.4. ln(0.9592)=-0.04166*2.4=-0.09998, exp=0.9049.
  L_page = 0.9049.
  #1a1a1a = (26,26,26). 26/2

Time is up. Stop thinking and write the final answer now.