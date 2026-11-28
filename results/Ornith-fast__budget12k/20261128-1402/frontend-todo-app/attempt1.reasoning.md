Let me build a complete todo-list app following all the requirements. Let me carefully go through each requirement.

1. A `<main>` with an `<h1>`, and a `<form id="todo-form">` containing a `<label for="new-todo">`, an `<input id="new-todo">` and a submit button "Add".

2. Submitting the form adds the trimmed text as a new item at the end of `<ul id="todo-list">` and clears the input. Empty or whitespace-only text adds nothing.

3. Each item is an `<li>` containing:
   - a checkbox `<input type="checkbox" class="toggle">` whose accessible name is exactly the todo text;
   - a `<span class="text">` with the todo text;
   - a `<button class="delete">` whose accessible name is "Delete " followed by the todo text (e.g. "Delete Buy milk").
   Checking the checkbox marks the item done: the `<li>` gets the class `completed`. Unchecking removes it. Delete removes the item.

4. `<p id="count">` always shows the number of NOT completed items: "0 items left", "1 item left", "2 items left", ...

5. Filter buttons inside `<div id="filters">`: `<button data-filter="all">All</button>`, `data-filter="active"` (Active), `data-filter="completed"` (Completed). Exactly one has `aria-pressed="true"` (the current filter; "all" at start), the others `aria-pressed="false"`. Items not matching the current filter are not visible.

6. `<button id="clear-completed">Clear completed</button>` removes all completed items.

7. Persistence: after every change, save the list to `localStorage` under the key `"todos"` as a JSON array of `{"text": string, "done": boolean}` in display order. On page load, restore the list from that key.

8. No WCAG 2 A/AA accessibility violations (colour contrast included).

Let me think about the accessible name for the checkbox. The checkbox has class "toggle". Its accessible name should be exactly the todo text. I can use `aria-label` on the checkbox. But wait, the todo text could contain special characters. Using `aria-label` is fine. Actually, let me think - the checkbox should have an accessible name exactly equal to the todo text. I'll use `aria-label`.

Actually, there's a subtlety. The checkbox and the text span and the delete button are all inside the same `<li>`. If I use `aria-label` on the checkbox, its accessible name is the todo text. Good.

For the delete button, accessible name is "Delete " + todo text. I'll set the button text to "Delete <text>" or use `aria-label`. But if I put the text inside the button, the accessible name would be "Delete <text>" naturally. But the requirement says the accessible name is "Delete " followed by the todo text. Let me just use aria-label to be safe and consistent, OR put text in the button. Let me think about what's cleaner.

Actually, for the delete button, I could put a text label inside. But then it needs an accessible name. Let me use aria-label for both to be precise. Actually, using aria-label on a button with visible text can cause issues (aria-label overrides). Let me just use aria-label with the exact text for both checkbox and delete button.

Wait, but for the checkbox, there's no visible text, so aria-label is the accessible name. Good.

For the delete button, I want it to have a visible icon maybe, or visible text. Let me make it have a visible text "Delete" plus the todo text, or just use aria-label. Let me keep it simple and use aria-label for both to guarantee the exact accessible name.

Hmm, but actually if I put visible text in the delete button, the accessible name would be that visible text. Let me just use aria-label to be safe. But then the visible content... I could add a screen-reader-only label. Let me just use aria-label with the full text "Delete <text>" and give it a visible "Delete" plus sr-only text, or just aria-label.

Let me keep it simple:
- Checkbox: `<input type="checkbox" class="toggle" aria-label="Buy milk">`
- Delete button: `<button class="delete" aria-label="Delete Buy milk">Delete</button>` — but then the accessible name would be "Delete Buy milk" from aria-label, and visible text "Delete". That works. Actually aria-label overrides visible text, so accessible name = "Delete Buy milk". Good.

Wait, but the requirement says accessible name is "Delete " followed by the todo text. So "Delete Buy milk". Yes.

Hmm, but actually there might be a concern: should the delete button's accessible name be exactly "Delete Buy milk" (with single space)? Yes, "Delete " + "Buy milk" = "Delete Buy milk". Good.

Let me now think about the structure. I'll build the DOM dynamically in JavaScript. Let me write the app.js to handle everything.

Let me think about the overall approach:
- State: array of {text, done}
- render() function that rebuilds the list based on state and current filter
- save() function that saves to localStorage
- Event listeners

Let me write the code.

index.html:
```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>TODO</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <main>
    <h1>TODO</h1>
    <form id="todo-form">
      <label for="new-todo">New todo</label>
      <input id="new-todo" type="text" autocomplete="off" required>
      <button type="submit">Add</button>
    </form>
    <ul id="todo-list"></ul>
    <p id="count">0 items left</p>
    <div id="filters">
      <button data-filter="all" aria-pressed="true">All</button>
      <button data-filter="active" aria-pressed="false">Active</button>
      <button data-filter="completed" aria-pressed="false">Completed</button>
    </div>
    <button id="clear-completed">Clear completed</button>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Wait, the original HTML has the script at the bottom inside body. Let me keep the structure but add the content. The original had `<script src="app.js"></script>` before `</body>`. I'll keep it there.

Now let me think about the `<p id="count">`. Requirement 4 says it always shows the number of NOT completed items. So I need to update it on every change.

Now the filter buttons. Requirement 5 says exactly one has aria-pressed="true". At start "all". Items not matching are not visible.

For "not visible" - I should hide them. I can use a class like "hidden" or set display. But the requirement says "Items not matching the current filter are not visible." I'll add a class to hide them, or set a style. Let me use a class `hidden` that sets display:none. But actually, for accessibility, using display:none removes them from accessibility tree, which is fine.

Hmm, but should I use `hidden` attribute or a CSS class? Let me use a CSS class to control visibility. Actually, let me think - the count should still count not-completed items regardless of filter. Yes, count is about not-completed items, independent of filter.

Let me write app.js:

```javascript
(function () {
  "use strict";

  const STORAGE_KEY = "todos";

  const form = document.getElementById("todo-form");
  const input = document.getElementById("new-todo");
  const list = document.getElementById("todo-list");
  const countEl = document.getElementById("count");
  const filters = document.getElementById("filters");
  const clearCompletedBtn = document.getElementById("clear-completed");

  let todos = load();
  let currentFilter = "all";

  function load() {
    try {
      const raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return [];
      const parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return [];
      return parsed
        .filter((t) => t && typeof t.text === "string")
        .map((t) => ({
          text: t.text,
          done: Boolean(t.done),
        }));
    } catch (e) {
      return [];
    }
  }

  function save() {
    const data = todos.map((t) => ({ text: t.text, done: t.done }));
    localStorage.setItem(STORAGE_KEY, JSON.stringify(data));
  }

  function addTodo(text) {
    todos.push({ text: text, done: false });
    save();
    render();
  }

  function toggleTodo(index) {
    todos[index].done = !todos[index].done;
    save();
    render();
  }

  function deleteTodo(index) {
    todos.splice(index, 1);
    save();
    render();
  }

  function clearCompleted() {
    todos = todos.filter((t) => !t.done);
    save();
    render();
  }

  function setFilter(filter) {
    currentFilter = filter;
    render();
  }

  function createTodoElement(todo, index) {
    const li = document.createElement("li");
    li.dataset.index = String(index);

    const checkbox = document.createElement("input");
    checkbox.type = "checkbox";
    checkbox.className = "toggle";
    checkbox.checked = todo.done;
    checkbox.setAttribute("aria-label", todo.text);
    checkbox.addEventListener("change", function () {
      toggleTodo(index);
    });

    const span = document.createElement("span");
    span.className = "text";
    span.textContent = todo.text;

    const deleteBtn = document.createElement("button");
    deleteBtn.type = "button";
    deleteBtn.className = "delete";
    deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
    deleteBtn.textContent = "Delete";

    li.appendChild(checkbox);
    li.appendChild(span);
    li.appendChild(deleteBtn);

    return li;
  }

  function render() {
    list.textContent = "";

    todos.forEach(function (todo, index) {
      const li = createTodoElement(todo, index);

      if (todo.done) {
        li.classList.add("completed");
      }

      const matches =
        currentFilter === "all" ||
        (currentFilter === "active" && !todo.done) ||
        (currentFilter === "completed" && todo.done);

      if (!matches) {
        li.classList.add("hidden");
      }

      list.appendChild(li);
    });

    const leftCount = todos.filter((t) => !t.done).length;
    countEl.textContent =
      leftCount === 1 ? "1 item left" : leftCount + " items left";

    // Update filter buttons
    filters.querySelectorAll("button[data-filter]").forEach(function (btn) {
      const isActive = btn.dataset.filter === currentFilter;
      btn.setAttribute("aria-pressed", isActive ? "true" : "false");
    });

    // Show/hide clear completed button
    const hasCompleted = todos.some((t) => t.done);
    clearCompletedBtn.style.display = hasCompleted ? "" : "none";
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    const text = input.value.trim();
    if (!text) return;
    addTodo(text);
    input.value = "";
    input.focus();
  });

  filters.addEventListener("click", function (e) {
    const btn = e.target.closest("button[data-filter]");
    if (!btn) return;
    setFilter(btn.dataset.filter);
  });

  clearCompletedBtn.addEventListener("click", clearCompleted);

  render();
})();
```

Now the CSS. I need good color contrast for WCAG 2 AA. Let me pick colors.

For text on white background, I need a contrast ratio of at least 4.5:1 for normal text. Let me use dark gray/near-black text.

Let me design:
- Background: white (#ffffff) or a light color
- Text: #1a1a1a or #222 (very dark, high contrast)
- Buttons: I need to be careful with button text contrast.

Let me use:
- Body background: #f5f5f5 or white
- main: centered card
- Text color: #1a1a1a (contrast ~16:1 on white) - good
- Primary button (Add): dark background with white text. E.g., background #222, text white. Contrast: black bg with white text = 21:1. Good.
- Filter buttons: default state light with dark text, active state dark with white text.

Let me be careful about the filter button states. Default: background white, text dark (#1a1a1a), border. Active: background dark, text white.

Let me write reasonable CSS.

```css
:root {
  --bg: #ffffff;
  --text: #1a1a1a;
  --muted: #4a4a4a;
  --border: #b0b0b0;
  --accent: #1a1a1a;
  --accent-text: #ffffff;
  --danger: #7a1f1f;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem 1rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  color: var(--text);
  background: #efefef;
  line-height: 1.5;
}

main {
  max-width: 480px;
  margin: 0 auto;
  background: var(--bg);
  padding: 1.5rem;
  border: 1px solid var(--border);
  border-radius: 8px;
}

h1 {
  margin: 0 0 1rem;
  text-align: center;
  font-size: 2rem;
  letter-spacing: 0.1em;
}

#todo-form {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

#todo-form label {
  position: absolute;
  width: 1px;
  height: 1px;
  padding: 0;
  margin: -1px;
  overflow: hidden;
  clip: rect(0 0 0 0);
  white-space: nowrap;
  border: 0;
}

#new-todo {
  flex: 1;
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 1px solid var(--border);
  border-radius: 4px;
}

#new-todo:focus {
  outline: 2px solid #005cc5;
  outline-offset: 1px;
}

#todo-form button[type="submit"] {
  padding: 0.6rem 1.25rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--accent-text);
  background: var(--accent);
  border: 0;
  border-radius: 4px;
  cursor: pointer;
}

#todo-form button[type="submit"]:hover {
  background: #000;
}

#todo-form button[type="submit"]:focus {
  outline: 2px solid #005cc5;
  outline-offset: 2px;
}

ul#todo-list {
  list-style: none;
  margin: 0;
  padding: 0;
}

ul#todo-list li {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  padding: 0.5rem 0;
  border-bottom: 1px solid #e0e0e0;
}

.toggle {
  width: 1.2rem;
  height: 1.2rem;
  flex: none;
  cursor: pointer;
}

.toggle:focus {
  outline: 2px solid #005cc5;
  outline-offset: 2px;
}

.text {
  flex: 1;
  color: var(--text);
}

li.completed .text {
  text-decoration: line-through;
  color: var(--muted);
}

.delete {
  flex: none;
  padding: 0.35rem 0.6rem;
  font-size: 0.9rem;
  color: var(--danger);
  background: transparent;
  border: 1px solid var(--danger);
  border-radius: 4px;
  cursor: pointer;
}

.delete:hover {
  background: var(--danger);
  color: #fff;
}

.delete:focus {
  outline: 2px solid #005cc5;
  outline-offset: 2px;
}

#count {
  margin: 1rem 0 0.5rem;
  font-size: 0.95rem;
  color: var(--muted);
}

#filters {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 0.75rem;
}

#filters button {
  flex: 1;
  padding: 0.5rem;
  font-size: 0.95rem;
  color: var(--text);
  background: #fff;
  border: 1px solid var(--border);
  border-radius: 4px;
  cursor: pointer;
}

#filters button[aria-pressed="true"] {
  background: var(--accent);
  color: var(--accent-text);
  border-color: var(--accent);
  font-weight: 600;
}

#filters button:focus {
  outline: 2px solid #005cc5;
  outline-offset: 2px;
}

#clear-completed {
  width: 100%;
  padding: 0.5rem;
  font-size: 0.95rem;
  color: var(--text);
  background: #fff;
  border: 1px solid var(--border);
  border-radius: 4px;
  cursor: pointer;
}

#clear-completed:hover {
  background: #eaeaea;
}

#clear-completed:focus {
  outline: 2px solid #005cc5;
  outline-offset: 2px;
}

.hidden {
  display: none !important;
}
```

Let me check color contrast:
- --text #1a1a1a on white: very high contrast. Good.
- --muted #4a4a4a on white: contrast ratio? #4a4a4a = rgb(74,74,74). Relative luminance... Let me estimate. #4a4a4a luminance ≈ 0.13ish. White = 1.0. Contrast = (1.0+0.05)/(0.13+0.05) = 1.05/0.18 ≈ 5.8. That's above 4.5. Good for normal text. Actually let me compute more precisely.

Relative luminance formula:
For each channel, normalize to [0,1], if <= 0.03928 then divide by 12.92 else ((x+0.055)/1.055)^2.4.

#4a4a4a: 0x4a = 74. 74/255 = 0.2902. (0.2902+0.055)/1.055 = 0.3463. ^2.4 = ?
0.3463^2.4: ln(0.3463) = -1.060, *2.4 = -2.544, exp = 0.0785.
So each channel ~0.0785. Luminance = 0.2126*0.0785 + 0.7152*0.0785 + 0.0722*0.0785 = 0.0785*(1.0) = 0.0785.
Contrast with white: (1.0+0.05)/(0.0785+0.05) = 1.05/0.1285 = 8.17. Good, above 4.5.

Actually #4a4a4a gives ~8:1 contrast, plenty.

- --danger #7a1f1f on white: 0x7a = 122, /255 = 0.4784. (0.4784+0.055)/1.055 = 0.5056. ^2.4: ln(0.5056)=-0.682, *2.4=-1.637, exp=0.1945. 0x1f=31,/255=0.1216, (0.1216+0.055)/1.055=0.1674,^2.4: ln(0.1674)=-1.787,*2.4=-4.289,exp=0.0137. 0x1f=31 same =0.0137.
Luminance = 0.2126*0.1945 + 0.7152*0.0137 + 0.0722*0.0137 = 0.04135 + 0.00980 + 0.000989 = 0.05214.
Contrast with white: 1.05/(0.05214+0.05) = 1.05/0.10214 = 10.28. Good.

- #005cc5 (focus outline blue) on white: 0x00=0, 0x5c=92,/255=0.3608, (0.3608+0.055)/1.055=0.3941,^2.4: ln(0.3941)=-0.931,*2.4=-2.234,exp=0.1072. 0x00=0 ->0. Luminance=0.2126*0+0.7152*0.1072+0.0722*0=0.07667. Contrast with white: 1.05/(0.07667+0.05)=1.05/0.12667=8.29. Good for outline.

- Filter button default: text #1a1a1a on white bg. Good contrast. Active: white text on #1a1a1a bg = 21:1. Good.

- #clear-completed: text #1a1a1a on white. Good.

Now, the checkbox: default checkbox styling. The requirement says no WCAG violations. The checkbox itself is a native control. Should be fine.

One concern: the `<label>` is visually hidden but associated with the input via `for`. That's fine for accessibility. But should I hide it? The requirement just says there's a label. I could show it or hide it. Let me hide it visually but keep it accessible (sr-only). That's a common pattern. Actually, maybe it's nicer to show the label. But the form has input + button in a flex row; a visible label would break the layout. Let me use sr-only. That's accessible.

Actually, wait — should the input have a visible label? It's fine to have an accessible-only label. The requirement says "a `<label for="new-todo">`". It doesn't say visible. sr-only is accessible and meets requirement.

Hmm, but some might argue a visually-hidden label is less ideal. But it's perfectly WCAG compliant. Let me keep sr-only.

Let me reconsider the checkbox accessible name. I'm using aria-label="Buy milk". The accessible name is exactly the todo text. Good.

But wait, there's a subtle issue. The checkbox is inside an `<li>` that also contains a `<span class="text">` with the text and a button. Does the checkbox's accessible name get affected by its contents? No, because the checkbox is an input element, it doesn't contain the span. The span is a sibling. So the checkbox's accessible name comes from aria-label. Good.

Actually, let me double check: the `<li>` contains input, span, button as siblings. The checkbox input's accessible name = aria-label value = todo text. Good.

Now, one more consideration: when I hide items with the `.hidden` class (display:none), they're removed from the accessibility tree. That satisfies "Items not matching the current filter are not visible." Good.

Let me reconsider requirement 2: "Submitting the form adds the trimmed text as a new item at the end of `<ul id="todo-list">`". Since I rebuild the whole list each time and todos is an array in display order, adding to the end of the array and re-rendering puts it at the end. Good.

Requirement 7: save after every change. My addTodo, toggleTodo, deleteTodo, clearCompleted, and setFilter all call save() (well, setFilter doesn't change data, so no need to save, but it calls render which doesn't save — that's fine, filter isn't persisted). Actually should filter be persisted? The requirement doesn't say to persist the filter. Only the list. So I won't persist filter. Good.

Wait, but setFilter doesn't call save. That's correct because filter isn't part of the persisted data.

Let me double-check the save format: JSON array of {"text": string, "done": boolean} in display order. My save() maps todos (which is in display order) to {text, done}. Good.

On load, I restore. Good.

Now let me reconsider: the count element. Requirement 4: "0 items left", "1 item left", "2 items left". My code: leftCount === 1 ? "1 item left" : leftCount + " items left". For 0: "0 items left". For 2: "2 items left". Good.

Let me reconsider the filter aria-pressed. Requirement 5: exactly one has aria-pressed="true". At start "all". My render updates all filter buttons' aria-pressed. Initially in HTML I set all to false except all=true. Then render() runs and sets them correctly. Good.

Wait, in my HTML I wrote `<button data-filter="all" aria-pressed="true">All</button>` and others false. Then render() will set them all correctly based on currentFilter="all". So all=true, others=false. Good.

Now, let me reconsider whether I should use `aria-pressed` with role. Buttons have implicit role="button" which supports aria-pressed. Good.

Let me reconsider the delete button. It's a `<button class="delete">`. I set aria-label="Delete " + text. And textContent = "Delete". The accessible name from aria-label overrides the text content, so accessible name = "Delete Buy milk". Good.

Hmm wait, actually, will the visible text "Delete" plus... no. When aria-label is present, it takes precedence over the button's text content for the accessible name. So accessible name = "Delete Buy milk". Good. The visible text shows "Delete". That's fine.

Actually, let me reconsider - maybe I should show the full "Delete Buy milk" text or use an icon with sr-only label. Using aria-label with visible "Delete" is fine. But let me reconsider: is it weird to have visible "Delete" and accessible "Delete Buy milk"? It's fine. The accessible name includes the todo text so screen reader users know which item. Good.

Alternatively, I could put the full text as the visible content: textContent = "Delete " + text. Then accessible name = "Delete Buy milk" naturally. But then the button is wider. Either works. Let me use aria-label approach but make visible text just an icon or "Delete". Actually, let me make it cleaner: visible text "Delete" and aria-label full. That's good.

Hmm, actually let me reconsider. Some automated checks might look for the accessible name. aria-label gives exactly "Delete Buy milk". Good.

Let me also think: should the checkbox have a role? Input type=checkbox has implicit role="checkbox". Good.

Now let me reconsider one thing about the checkbox and the "completed" class. When checked, li gets "completed" class. When unchecked, removed. My render() adds "completed" if todo.done. Good.

Now, let me reconsider the focus styles and whether there are any contrast issues with focus outlines. The focus outline is #005cc5 on white = 8.29:1 contrast. Good.

Let me also make sure there's no issue with the checkbox being too small. 1.2rem = ~19px. That's a reasonable touch target, above 24px? 1.2rem * 16 = 19.2px. WCAG 2.5.5 targets 24x24 CSS pixels, but that's Level AAA (Target Size). For AA, target size isn't required. So 19px is fine for AA. But to be safe, let me make it a bit bigger, 1.3rem. Actually, let me not over-think. AA doesn't require target size. But let me make checkboxes reasonably sized.

Actually, let me reconsider requirement 8: "No WCAG 2 A/AA accessibility violations". Target size (2.5.5) is AAA, not AA. So I don't need to worry. But let me make it comfortable anyway.

Let me reconsider: Are there any other AA issues?
- Color contrast: checked. Good.
- Language: html lang="en". Good.
- Title present. Good.
- Form label association: label for=new-todo matches input id=new-todo. Good.
- Heading structure: single h1. Good.
- Button accessible names: All, Active, Completed, Add, Delete <text>, Clear completed. Good.
- Checkbox accessible name: todo text. Good.
- aria-pressed on filter buttons. Good.

Let me also add `type="button"` to filter buttons? They're inside no form, so default type is "submit" which would submit the form. Wait, filter buttons are inside `<div id="filters">` which is inside `<main>`, not inside the form. So they won't submit. But to be safe, I could set type="button". Actually they're not in the form, so it doesn't matter. But let me set type="button" anyway for the filter and clear-completed and delete buttons to be safe. Actually, filter buttons and clear-completed are outside the form. Delete buttons are inside `<li>` inside `<ul>` inside `<main>`, outside the form. So none are in the form. But setting type="button" is good practice. Let me add it.

Wait, in my createTodoElement, I already set deleteBtn.type = "button". Good. Let me add type="button" to filter buttons and clear-completed in HTML too. Actually, let me add them in HTML for clarity.

Let me also reconsider: the clear-completed button. Requirement 6 says it removes all completed items. My clearCompleted filters out done items. Good. I also hide it when there are no completed items (style.display = none). That's a nice touch but not required. Actually, wait — if I hide it, is that a problem? No. But let me reconsider whether hiding could cause issues. It's fine. Actually, let me keep it visible always to be simple, or hide when no completed. Hiding is a common pattern for this classic todo app. Let me keep the hide behavior. Actually, let me reconsider — the requirement doesn't mention it. Hiding it when there's nothing to clear is reasonable and doesn't violate anything. I'll keep it.

Hmm, but actually, let me reconsider. If I set style.display = "none", the button is removed from accessibility tree. That's fine. When completed items exist, it shows again. Good.

Now let me reconsider the render() for filter. When I set currentFilter, render() hides non-matching items. But the count still counts all not-completed regardless of filter. Good.

Let me also double check: when filter is "completed", all active items are hidden, and count shows total not-completed (which might be 0 if all completed, but some hidden... no wait). Count is about not-completed items total, not filtered. So even if filter=completed shows only completed items, count shows the real number of not-completed items. That matches requirement 4 ("always shows the number of NOT completed items"). Good.

Now let me finalize. Let me also think about whether I need to handle the input clearing properly. On submit, I trim, check non-empty, add, then clear input.value = "". Good. If empty, I return without clearing (or should I clear?). Requirement says empty adds nothing. It doesn't say to clear. I'll leave input as is (or it doesn't matter). Actually, if empty, returning without clearing is fine.

Let me also focus the input after adding for better UX.

Let me reconsider the load function robustness. If localStorage has garbage, I catch and return []. Good. If parsed isn't array, return []. Good. I filter items with string text. Good.

Now, let me reconsider one subtle thing: the requirement says "save the list to localStorage under the key "todos" as a JSON array of {"text": string, "done": boolean} in display order." My todos array is in display order (I never reorder). Good.

Let me write the final files.

Actually, let me reconsider the visible label. I'll keep the label visually hidden but accessible. But wait, maybe I should show a placeholder instead. Let me add a placeholder "What needs to be done?" and keep the sr-only label. That's good UX and accessible.

Let me also double-check: the label is `<label for="new-todo">New todo</label>`. With sr-only styling, it's accessible but hidden. Good.

Let me reconsider whether to include the label text visibly. I think sr-only is fine and standard. Let me keep it.

Now let me reconsider the CSS for `.hidden` — I use `display: none !important`. The !important ensures it overrides any other display setting. Since list items default to display: block (from my `ul#todo-list li { display: flex }`), the .hidden sets display:none. Good.

Actually, wait. There's a potential issue: I set `ul#todo-list li { display: flex; }` and `.hidden { display: none !important; }`. The .hidden class is added to the li. So it becomes display:none. Good.

Let me reconsider: do I even need to rebuild the entire list on every change? It's simpler and less error-prone. For a todo app it's fine. Let me keep render() rebuilding.

Let me also reconsider event delegation vs individual listeners. I'm adding listeners to each checkbox. Since I rebuild the list each time, the listeners are attached to fresh elements. That works but creates new listeners each render. For a todo app, fine. Alternatively, use event delegation on the list. Let me use delegation for cleanliness and to avoid stale listeners. Actually, since I rebuild fully, individual listeners are fine and simpler to reason about. But delegation is more robust. Let me use delegation.

Actually, let me use delegation for the list (checkbox change and delete click) and for filters. This avoids attaching/removing listeners.

```javascript
list.addEventListener("change", function (e) {
  const checkbox = e.target.closest(".toggle");
  if (!checkbox) return;
  const li = checkbox.closest("li");
  const index = Number(li.dataset.index);
  toggleTodo(index);
});

list.addEventListener("click", function (e) {
  const deleteBtn = e.target.closest(".delete");
  if (!deleteBtn) return;
  const li = deleteBtn.closest("li");
  const index = Number(li.dataset.index);
  deleteTodo(index);
});
```

This is cleaner. Let me use delegation.

For filters, delegation on filters container:
```javascript
filters.addEventListener("click", function (e) {
  const btn = e.target.closest("button[data-filter]");
  if (!btn) return;
  setFilter(btn.dataset.filter);
});
```

Good.

Now, toggleTodo toggles todos[index].done. With delegation, index comes from li.dataset.index. Since I rebuild with fresh indices each render, this is consistent. Good.

Let me finalize the code.

Let me reconsider: in toggleTodo, I do `todos[index].done = !todos[index].done`. Good.

Let me write everything out cleanly.

One more thing: the requirement says the checkbox's accessible name is "exactly the todo text". If the todo text contains an ampersand or special HTML chars, aria-label handles it as a plain string. Good. And the span textContent also handles it as plain text. Good.

Let me also reconsider: should the delete button's accessible name be exactly "Delete " + text? Yes. aria-label = "Delete " + text. Good. Note the space after "Delete".

Let me write final files.

Actually, let me reconsider the `#count` position. Requirement lists it after the list. I'll place it after ul. Good.

Let me also reconsider: should filters come before or after count? The requirement lists count (4) then filters (5) then clear-completed (6). So order: form, list, count, filters, clear-completed. Good.

Let me write the final HTML.

Actually, I realize I should double check the contrast of the line-through text color --muted #4a4a4a. It's ~8:1, fine. But line-through on it might be hard to read. Let me keep it. Actually, let me use a slightly darker muted for completed to ensure readability with line-through. #4a4a4a is fine at 8:1. Let me keep.

Hmm, but line-through combined with the strikethrough might reduce readability. Let me keep color readable. #4a4a4a is fine.

Let me reconsider the overall design to make it clean and professional.

Let me also add `min-width: 0` to the text span so long text can wrap if needed. Actually with flex:1 and no flex-basis constraints, it should be fine. Let me add `word-break: break-word` maybe. Let me keep simple.

Let me finalize.

For the body, let me use a light gray background and white card.

Let me write it all out now.

Let me reconsider one thing about `aria-pressed` initial state and the requirement "Exactly one has aria-pressed="true"". Since I render and set them, at load all=true. Good.

Also, I want to make sure the filter buttons have type="button". Let me add.

Let me also reconsider: the clear-completed button visibility. If I hide it with style.display=none, and it's the only content, that's fine. But let me reconsider whether hiding is expected. The classic vanilla-extract todo app shows it always or hides it. I'll hide when no completed. Actually, let me reconsider—hiding might be seen as removing it from the accessibility tree unnecessarily. But it's a reasonable UX. Let me keep it visible always actually, to be safe and simple, OR hide it. Hmm.

Let me hide it when there are no completed items. This is standard and fine. But wait, if I hide it, then a screen reader user can't find it. But it's only hidden when there's nothing to clear, so there's no harm. OK let me keep it hidden when empty.

Actually, you know what, let me just keep it always visible to avoid any edge cases. It's simpler and the requirement doesn't say to hide it. Hmm, but always-visible "Clear completed" when there's nothing to clear is slightly odd. Let me hide it when empty—standard behavior. I'll keep the hide.

Let me reconsider: is there any requirement that clear-completed must always be present? No. Hiding is fine.

OK let me finalize.

Let me reconsider focus visibility on buttons. I have focus outlines. Good. Let me make sure all interactive elements have visible focus. Inputs, checkboxes, buttons. Good.

Let me write the final answer.

Let me reconsider the checkbox styling to make it clear it's a checkbox. Native checkboxes are fine. Let me keep native but size it.

Let me also reconsider: for the checkbox, I should ensure it's not disabled. It's enabled. Good.

Final code:

index.html:
```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>TODO</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <main>
    <h1>TODO</h1>

    <form id="todo-form">
      <label for="new-todo">New todo</label>
      <input id="new-todo" type="text" placeholder="What needs to be done?" autocomplete="off" required>
      <button type="submit">Add</button>
    </form>

    <ul id="todo-list"></ul>

    <p id="count">0 items left</p>

    <div id="filters" role="group" aria-label="Filter todos">
      <button type="button" data-filter="all" aria-pressed="true">All</button>
      <button type="button" data-filter="active" aria-pressed="false">Active</button>
      <button type="button" data-filter="completed" aria-pressed="false">Completed</button>
    </div>

    <button id="clear-completed" type="button">Clear completed</button>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

Wait, I added role="group" and aria-label to filters. That's fine, groups the filter buttons. It's a nice touch but not required. It doesn't hurt. Actually, let me keep it simple and remove role/aria-label to avoid any confusion. Actually, a group with a label is good for accessibility. But it's optional. Let me keep it minimal and remove to reduce risk. Hmm, it's harmless. Let me remove it to keep exactly what's required. Actually, I'll keep it minimal—remove role and aria-label. The requirement just says `<div id="filters">`.

Let me keep `<div id="filters">` as is.

app.js:
```javascript
(function () {
  "use strict";

  var STORAGE_KEY = "todos";

  var form = document.getElementById("todo-form");
  var input = document.getElementById("new-todo");
  var list = document.getElementById("todo-list");
  var countEl = document.getElementById("count");
  var filters = document.getElementById("filters");
  var clearCompletedBtn = document.getElementById("clear-completed");

  var todos = load();
  var currentFilter = "all";

  function load() {
    try {
      var raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) {
        return [];
      }
      var parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) {
        return [];
      }
      return parsed
        .filter(function (t) {
          return t && typeof t.text === "string";
        })
        .map(function (t) {
          return { text: t.text, done: Boolean(t.done) };
        });
    } catch (e) {
      return [];
    }
  }

  function save() {
    var data = todos.map(function (t) {
      return { text: t.text, done: t.done };
    });
    localStorage.setItem(STORAGE_KEY, JSON.stringify(data));
  }

  function addTodo(text) {
    todos.push({ text: text, done: false });
    save();
    render();
  }

  function toggleTodo(index) {
    todos[index].done = !todos[index].done;
    save();
    render();
  }

  function deleteTodo(index) {
    todos.splice(index, 1);
    save();
    render();
  }

  function clearCompleted() {
    todos = todos.filter(function (t) {
      return !t.done;
    });
    save();
    render();
  }

  function setFilter(filter) {
    currentFilter = filter;
    render();
  }

  function createTodoElement(todo, index) {
    var li = document.createElement("li");
    li.dataset.index = String(index);

    var checkbox = document.createElement("input");
    checkbox.type = "checkbox";
    checkbox.className = "toggle";
    checkbox.checked = Boolean(todo.done);
    checkbox.setAttribute("aria-label", todo.text);

    var textEl = document.createElement("span");
    textEl.className = "text";
    textEl.textContent = todo.text;

    var deleteBtn = document.createElement("button");
    deleteBtn.type = "button";
    deleteBtn.className = "delete";
    deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
    deleteBtn.textContent = "Delete";

    li.appendChild(checkbox);
    li.appendChild(textEl);
    li.appendChild(deleteBtn);

    return li;
  }

  function render() {
    list.textContent = "";

    todos.forEach(function (todo, index) {
      var li = createTodoElement(todo, index);

      if (todo.done) {
        li.classList.add("completed");
      }

      var matches;
      if (currentFilter === "all") {
        matches = true;
      } else if (currentFilter === "active") {
        matches = !todo.done;
      } else {
        matches = todo.done;
      }

      if (!matches) {
        li.classList.add("hidden");
      }

      list.appendChild(li);
    });

    var leftCount = 0;
    todos.forEach(function (t) {
      if (!t.done) {
        leftCount++;
      }
    });
    countEl.textContent = leftCount === 1 ? "1 item left" : leftCount + " items left";

    filters.querySelectorAll("button[data-filter]").forEach(function (btn) {
      var isActive = btn.dataset.filter === currentFilter;
      btn.setAttribute("aria-pressed", isActive ? "true" : "false");
    });

    var hasCompleted = todos.some(function (t) {
      return t.done;
    });
    clearCompletedBtn.style.display = hasCompleted ? "" : "none";
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    var text = input.value.trim();
    if (!text) {
      return;
    }
    addTodo(text);
    input.value = "";
    input.focus();
  });

  list.addEventListener("change", function (e) {
    var checkbox = e.target.closest(".toggle");
    if (!checkbox) {
      return;
    }
    var li = checkbox.closest("li");
    toggleTodo(Number(li.dataset.index));
  });

  list.addEventListener("click", function (e) {
    var deleteBtn = e.target.closest(".delete");
    if (!deleteBtn) {
      return;
    }
    var li = deleteBtn.closest("li");
    deleteTodo(Number(li.dataset.index));
  });

  filters.addEventListener("click", function (e) {
    var btn = e.target.closest("button[data-filter]");
    if (!btn) {
      return;
    }
    setFilter(btn.dataset.filter);
  });

  clearCompletedBtn.addEventListener("click", clearCompleted);

  render();
})();
```

This looks good. Let me double check `e.target.closest` — e.target could be the checkbox itself or a child. Since checkbox has no children, e.target is the checkbox. closest(".toggle") returns it. Good. For delete, e.target could be the button. closest(".delete") returns it. Good.

Now CSS. Let me finalize.

Let me reconsider the `.hidden` display:none. When list has all items hidden (e.g., filter=completed and no completed), the list is empty visually. That's fine.

Let me also make sure `ul#todo-list li` default display is flex, and .hidden overrides to none. Yes.

Let me write final CSS.

Let me reconsider the input focus outline and make sure it's visible. Good.

Let me reconsider: I want the design to look polished. Let me add some spacing and a subtle border.

Let me finalize CSS:

```css
:root {
  --bg: #ffffff;
  --page-bg: #ececec;
  --text: #191919;
  --muted: #444444;
  --border: #a8a8a8;
  --accent: #191919;
  --accent-text: #ffffff;
  --danger: #7a1f1f;
  --focus: #005a9c;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem 1rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  color: var(--text);
  background: var(--page-bg);
  line-height: 1.5;
}

main {
  max-width: 520px;
  margin: 0 auto;
  background: var(--bg);
  padding: 1.75rem 1.5rem 1.5rem;
  border: 1px solid var(--border);
  border-radius: 10px;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.08);
}

h1 {
  margin: 0 0 1.25rem;
  text-align: center;
  font-size: 2rem;
  letter-spacing: 0.12em;
  font-weight: 700;
}

#todo-form {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

#todo-form label {
  position: absolute;
  width: 1px;
  height: 1px;
  padding: 0;
  margin: -1px;
  overflow: hidden;
  clip: rect(0 0 0 0);
  white-space: nowrap;
  border: 0;
}

#new-todo {
  flex: 1;
  min-width: 0;
  padding: 0.65rem 0.75rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 1px solid var(--border);
  border-radius: 6px;
}

#new-todo::placeholder {
  color: var(--muted);
}

#new-todo:focus {
  outline: 2px solid var(--focus);
  outline-offset: 1px;
}

#todo-form button[type="submit"] {
  padding: 0.65rem 1.25rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--accent-text);
  background: var(--accent);
  border: 0;
  border-radius: 6px;
  cursor: pointer;
}

#todo-form button[type="submit"]:hover {
  background: #000;
}

#todo-form button[type="submit"]:focus {
  outline: 2px solid var(--focus);
  outline-offset: 2px;
}

ul#todo-list {
  list-style: none;
  margin: 0;
  padding: 0;
}

ul#todo-list

Time is up. Stop thinking and write the final answer now.