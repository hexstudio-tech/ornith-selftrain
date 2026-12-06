# Task

Build an accessible tabs widget with plain HTML, CSS and JavaScript (no frameworks, no external files or CDNs). Edit
`index.html`, `style.css` and `app.js`.

Requirements:
1. A `<main>` with an `<h1>` "Settings" and a `<div role="tablist" aria-label="Settings sections">` containing four
   `<button role="tab">` elements, in this order: "General" (`#tab-general`), "Privacy" (`#tab-privacy`), "Notifications"
   (`#tab-notifications`) and "Advanced" (`#tab-advanced`).
2. Each tab controls a panel: `<section role="tabpanel">` with id `panel-general`, `panel-privacy`, ... The tab has
   `aria-controls` with the id of its panel, and the panel has `aria-labelledby` with the id of its tab and `tabindex="0"`.
   Each panel contains a heading `<h2>` with the same text as its tab and at least one paragraph.
3. "Notifications" is disabled: it has `aria-disabled="true"`, stays focusable only through the mouse (see 5), and can
   never become the selected tab.
4. Exactly one tab is selected. The selected tab has `aria-selected="true"` and `tabindex="0"`; every other tab has
   `aria-selected="false"` and `tabindex="-1"`. Only the selected tab's panel is visible; the others are hidden with the
   `hidden` attribute.
5. Clicking an enabled tab selects it. Clicking the disabled tab changes nothing.
6. Keyboard, while focus is on a tab: `ArrowRight` and `ArrowLeft` move to the next or previous enabled tab, wrapping
   around at the ends and skipping the disabled one; `Home` and `End` go to the first and the last enabled tab. Moving
   also selects the tab and puts the keyboard focus on it.
7. On load, the selected tab is "General", unless the URL hash names an enabled tab: `#privacy` or `#advanced` (and
   `#general`). When the selection changes, the hash is updated to `#<name>` without adding a history entry and without
   scrolling the page.
8. No WCAG 2 A/AA accessibility violations (colour contrast included), with any tab selected. The selected tab must look
   different from the others, and keyboard focus must be visible.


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