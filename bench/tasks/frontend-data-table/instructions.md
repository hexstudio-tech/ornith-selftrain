Build a sortable, filterable, paginated data table using plain HTML, CSS and JavaScript (no frameworks, no external files or CDNs).
Edit `index.html`, `style.css` and `app.js`. The data is in the read-only file `data.js`, which defines `window.PEOPLE`
(an array of `{name, age, city}`); load it with `<script src="data.js"></script>` before `app.js`.

Requirements:
1. A `<main>` with an `<h1>`, a `<label for="filter">Filter</label>` with `<input id="filter" type="search">`, and a
   `<table id="people">` with a `<caption>`, a `<thead>` with exactly 3 `<th scope="col">` in the order Name, Age, City
   (each containing a `<button>` with that text), and a `<tbody>`. Each data row has 3 `<td>`: name, age, city.
2. Pagination: 10 rows per page. Below the table: `<button id="prev">Previous</button>`, `<span id="page-info">` with the text
   `Page X of Y`, `<button id="next">Next</button>`. `#prev` is disabled on the first page, `#next` is disabled on the last page.
   Initially: page 1, rows in the original data order.
3. Sorting: clicking a header button sorts by that column ascending; clicking the same one again toggles to descending.
   Age sorts numerically; Name and City sort alphabetically (`localeCompare`). Sorting keeps the current filter and goes back to page 1.
   The sorted column's `<th>` has `aria-sort="ascending"` or `aria-sort="descending"`; the other `<th>` have no `aria-sort` or `aria-sort="none"`.
   For equal values (e.g. same city) keep the original data order (stable sort).
4. Filtering: while typing, show only rows whose name OR city contains the text (case-insensitive), go back to page 1 and update `#page-info`.
   If nothing matches, the `<tbody>` contains a single row whose text is "No results", and `#page-info` shows `Page 1 of 1`.
5. No WCAG 2 A/AA accessibility violations (colour contrast included).
