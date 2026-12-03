# Task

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


# Editable files

index.html
```
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>TODO</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <!-- TODO: implement the task -->
  <script src="app.js"></script>
</body>
</html>
```

style.css
```
```

app.js
```
```


# Read-only files (for reference, do not edit)

data.js
```
// Read-only data for the table. Do not edit.
window.PEOPLE = [
  {
    "name": "Ada Lovelace",
    "age": 41,
    "city": "Naples"
  },
  {
    "name": "Alan Turing",
    "age": 30,
    "city": "Rome"
  },
  {
    "name": "Grace Hopper",
    "age": 46,
    "city": "Venice"
  },
  {
    "name": "Linus Torvalds",
    "age": 62,
    "city": "Rome"
  },
  {
    "name": "Margaret Hamilton",
    "age": 24,
    "city": "Naples"
  },
  {
    "name": "Dennis Ritchie",
    "age": 25,
    "city": "Rome"
  },
  {
    "name": "Barbara Liskov",
    "age": 73,
    "city": "Turin"
  },
  {
    "name": "Ken Thompson",
    "age": 55,
    "city": "Florence"
  },
  {
    "name": "Radia Perlman",
    "age": 27,
    "city": "Venice"
  },
  {
    "name": "Donald Knuth",
    "age": 44,
    "city": "Turin"
  },
  {
    "name": "Frances Allen",
    "age": 58,
    "city": "Milan"
  },
  {
    "name": "Tim Berners-Lee",
    "age": 75,
    "city": "Florence"
  },
  {
    "name": "Hedy Lamarr",
    "age": 53,
    "city": "Turin"
  },
  {
    "name": "John McCarthy",
    "age": 34,
    "city": "Milan"
  },
  {
    "name": "Katherine Johnson",
    "age": 23,
    "city": "Naples"
  },
  {
    "name": "Edsger Dijkstra",
    "age": 26,
    "city": "Bologna"
  },
  {
    "name": "Sophie Wilson",
    "age": 48,
    "city": "Milan"
  },
  {
    "name": "Guido van Rossum",
    "age": 47,
    "city": "Milan"
  },
  {
    "name": "Anita Borg",
    "age": 74,
    "city": "Rome"
  },
  {
    "name": "Bjarne Stroustrup",
    "age": 36,
    "city": "Naples"
  },
  {
    "name": "Shafi Goldwasser",
    "age": 64,
    "city": "Genoa"
  },
  {
    "name": "Niklaus Wirth",
    "age": 56,
    "city": "Venice"
  },
  {
    "name": "Adele Goldberg",
    "age": 63,
    "city": "Bologna"
  },
  {
    "name": "Brian Kernighan",
    "age": 68,
    "city": "Genoa"
  },
  {
    "name": "Jean Sammet",
    "age": 28,
    "city": "Genoa"
  }
];
```


Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.