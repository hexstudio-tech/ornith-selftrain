Build a todo-list app using plain HTML, CSS and JavaScript (no frameworks, no external files or CDNs).
Edit `index.html`, `style.css` and `app.js`.

Requirements:
1. A `<main>` with an `<h1>`, and a `<form id="todo-form">` containing a `<label for="new-todo">`, an `<input id="new-todo">`
   and a submit button "Add".
2. Submitting the form adds the trimmed text as a new item at the end of `<ul id="todo-list">` and clears the input.
   Empty or whitespace-only text adds nothing.
3. Each item is an `<li>` containing:
   - a checkbox `<input type="checkbox" class="toggle">` whose accessible name is exactly the todo text;
   - a `<span class="text">` with the todo text;
   - a `<button class="delete">` whose accessible name is "Delete " followed by the todo text (e.g. "Delete Buy milk").
   Checking the checkbox marks the item done: the `<li>` gets the class `completed`. Unchecking removes it. Delete removes the item.
4. `<p id="count">` always shows the number of NOT completed items: "0 items left", "1 item left", "2 items left", ...
5. Filter buttons inside `<div id="filters">`: `<button data-filter="all">All</button>`, `data-filter="active"` (Active),
   `data-filter="completed"` (Completed). Exactly one has `aria-pressed="true"` (the current filter; "all" at start), the others `aria-pressed="false"`.
   Items not matching the current filter are not visible.
6. `<button id="clear-completed">Clear completed</button>` removes all completed items.
7. Persistence: after every change, save the list to `localStorage` under the key `"todos"` as a JSON array of
   `{"text": string, "done": boolean}` in display order. On page load, restore the list from that key.
8. No WCAG 2 A/AA accessibility violations (colour contrast included).
