# Task

Build a responsive pricing section using plain HTML and CSS (JavaScript optional; no frameworks, no external files or CDNs).
Edit `index.html`, `style.css` and `app.js`.

Requirements:
1. A `<main>` with an `<h1>` "Pricing" and a container `<div class="pricing">` that uses CSS Grid (`display: grid`).
2. Inside `.pricing`, exactly 3 `<article class="card">`, in this order: Basic, Pro, Team. Each card has:
   an `<h2>` with the plan name, a `<p class="price">` (e.g. "€9 / month"), a `<ul>` with at least 3 features,
   and a link `<a class="cta" href="#signup-basic">Choose Basic</a>` (`#signup-pro` / "Choose Pro", `#signup-team` / "Choose Team").
3. The Pro card also has the class `featured`, contains a visible `<span class="badge">Most popular</span>`,
   and has a top border at least 3px wide; the other cards have a top border thinner than 3px.
4. Layout of `.pricing`:
   - viewport 1024px and wider: 3 columns on one row, cards of equal width (±2px) and equal height (±2px);
   - 640px to 1023px: 2 columns (Basic and Pro on the first row, Team below);
   - below 640px: 1 column, cards stacked, each card at least 90% of the `.pricing` width.
5. Each `.cta` is at least 44px tall and 44px wide.
6. No horizontal scrolling at a 320px-wide viewport.
7. No WCAG 2 A/AA accessibility violations (colour contrast included).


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


Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.