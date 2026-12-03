# Task

Build an accessible sign-up form with client-side validation using plain HTML, CSS and JavaScript
(no frameworks, no external files or CDNs). Edit `index.html`, `style.css` and `app.js`.

Requirements:
1. A `<main>` with an `<h1>`, and a `<form id="signup" novalidate>` with these fields, each with a visible `<label for=...>`:
   `#name` (label "Full name"), `#email` (type email, label "Email"), `#password` (type password, label "Password"),
   `#confirm` (type password, label "Confirm password"), and a submit button "Create account".
2. Every field has an error element `<p id="<field id>-error">` (e.g. `#email-error`) referenced by the field's `aria-describedby`.
3. Rules:
   - name: not empty after trimming;
   - email: matches `^[^\s@]+@[^\s@]+\.[^\s@]+$`;
   - password: at least 8 characters and at least one digit;
   - confirm: equal to password (and not empty).
4. On submit, validate all fields:
   - an invalid field gets `aria-invalid="true"` and a non-empty message in its error element;
   - a valid field has no `aria-invalid="true"` and an empty error element;
   - if anything is invalid, keyboard focus moves to the FIRST invalid field (in the order above) and nothing else happens.
5. When all fields are valid: the form is hidden, and `<div id="success" role="status">` becomes visible with the text
   `Welcome, <trimmed name>!` (e.g. "Welcome, Ada Lovelace!"). Before that, `#success` is not visible.
6. The page must not reload or navigate on submit.
7. No WCAG 2 A/AA accessibility violations (colour contrast included), also while errors are shown.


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