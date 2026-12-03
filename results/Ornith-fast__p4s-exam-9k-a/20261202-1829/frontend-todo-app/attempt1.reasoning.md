Let me build a complete todo-list app. I need to edit all three files: `index.html`, `style.css`, and `app.js`.

Let me think through the requirements carefully:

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

Let me design the HTML structure:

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
      <input id="new-todo" type="text" autocomplete="off">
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

Wait, I need to think about the accessible name for the checkbox. The requirement says "a checkbox `<input type="checkbox" class="toggle">` whose accessible name is exactly the todo text". So I need to use `aria-label` on the checkbox, or wrap it in a label. But the text is also in a `<span class="text">` next to it. If I wrap the checkbox in a label along with the span, then the accessible name would be the whole text. But the requirement says the accessible name should be exactly the todo text.

Actually, let me think. If I use `<label><input type="checkbox" class="toggle"> <span class="text">text</span></label>`, the accessible name would be the text content of the label, which is the todo text. That works. But then clicking on the text toggles the checkbox, which is fine.

However, there's a subtlety. The checkbox's accessible name should be exactly the todo text. If I use aria-label, that's cleaner and guaranteed. Let me use `aria-label` on the checkbox.

Actually, using a label wrapping is more semantically correct and works without JS. But the requirement explicitly says the accessible name is exactly the todo text. Let me use aria-label to be safe and explicit. Actually, both work. Let me think about which is better.

If I use `<label>` wrapping, the accessible name is computed from the label's text content. If the text contains special characters, it should still be fine. But there could be issues if there's nested content. Let me just use aria-label which is deterministic.

Hmm, but actually there's a consideration: if I use aria-label, then the checkbox is still clickable via the label. Let me keep the label for the click-to-toggle behavior but also set aria-label. Actually, if I have both a wrapping label AND aria-label, the aria-label takes precedence for the accessible name. That's fine.

Wait, but actually, let me reconsider. Let me keep it simple:

```html
<li>
  <input type="checkbox" class="toggle" aria-label="Buy milk">
  <span class="text">Buy milk</span>
  <button class="delete" aria-label="Buy milk">Delete Buy milk</button>
</li>
```

Hmm, but for the delete button, the accessible name is "Delete " followed by the todo text. If I put the text "Delete Buy milk" inside the button, the accessible name would be "Delete Buy milk". That works. But wait, there might be a concern about the button having visible text AND an accessible name. Actually, the visible text IS the accessible name in that case. So `<button class="delete">Delete Buy milk</button>` has accessible name "Delete Buy milk". 

But actually, let me reconsider. The requirement says the accessible name is "Delete " followed by the todo text. If I put "Delete Buy milk" as visible text, the accessible name is "Delete Buy milk". That matches. Good.

But wait, should I use aria-label for the delete button too? If I have visible text "Delete Buy milk", that's the accessible name. I could also add aria-label="Delete Buy milk" to be explicit. But that's redundant. Let me just use visible text. Actually, to be safe and match exactly, let me think.

Actually, the cleanest approach: for the checkbox, use aria-label because the text is in a separate span, and we want the accessible name to be exactly the todo text (not "Delete ..."). For the delete button, visible text works as the accessible name.

Hmm, but let me reconsider the checkbox. If I wrap it in a label:
```html
<label class="todo-item">
  <input type="checkbox" class="toggle" aria-label="Buy milk">
  <span class="text">Buy milk</span>
  <button class="delete" aria-label="Delete Buy milk">Delete Buy milk</button>
</label>
```

Wait, but if I use a label wrapping, then the checkbox accessible name comes from the label content (which is "Buy milk Delete Buy milk" if I include the button text). That would be wrong. So I should NOT wrap the checkbox in a label if I want the accessible name to be exactly the todo text. Instead, use aria-label on the checkbox.

Let me use aria-label on the checkbox to guarantee the accessible name. And keep the label for click behavior? No, if I use aria-label, the wrapping label isn't needed. But then clicking on the text won't toggle. That's fine—the checkbox is still clickable.

Actually, let me reconsider. The requirement says the checkbox's accessible name is exactly the todo text. Using aria-label is the most reliable way. Let me do that.

For the delete button, the accessible name is "Delete " + text. I'll set visible text to "Delete " + text, which makes the accessible name correct. Or I could set aria-label. Let me use visible text for the delete button since it needs to be visible... wait, does the delete button need visible text? The requirement says the accessible name is "Delete " followed by the todo text. It doesn't say the button needs visible text. But typically delete buttons have some indication. Hmm.

Actually, let me re-read: "a `<button class="delete">` whose accessible name is "Delete " followed by the todo text (e.g. "Delete Buy milk")". So the accessible name should be "Delete Buy milk". This could be achieved with visible text "Delete Buy milk" or with aria-label="Delete Buy milk". 

I think having visible text is nice UX, but some might argue a delete button should have an icon. However, to be safe and meet the requirement clearly, let me put visible text "Delete Buy milk" inside the button. That gives an accessible name of "Delete Buy milk". 

Actually wait, I want to reconsider. Let me put the visible text as "Delete " + todoText. That's clean.

Hmm, but actually there's a subtle issue. If the button has visible text "Delete Buy milk", then screen readers announce "Delete Buy milk button". Good.

OK here's my plan for the `<li>` structure:
```html
<li>
  <input type="checkbox" class="toggle" aria-label="Buy milk">
  <span class="text">Buy milk</span>
  <button class="delete" aria-label="Delete Buy milk">Delete Buy milk</button>
</li>
```

Wait, but if I have both visible text "Delete Buy milk" and aria-label "Delete Buy milk", that's redundant but harmless. Let me just use visible text without aria-label for the delete button. Actually, let me use aria-label to be explicit and match exactly. Hmm, but then the button needs visible content for sighted users. Let me include visible text AND it will serve as the accessible name.

Let me go with visible text for the delete button: `<button class="delete">Delete Buy milk</button>`. The accessible name is automatically "Delete Buy milk".

Actually, I realize I should double check: is there any issue with the checkbox being inside the li but not in a label, and having aria-label? No, that's fine. aria-label provides the accessible name.

But wait, there's a concern: should the checkbox be focusable and have a clear association? Yes, checkboxes are natively focusable. Good.

Now, let me think about the "Items not matching the current filter are not visible." I'll use a class like `hidden` on the `<li>` elements that don't match, or set `hidden` attribute. Using CSS `.hidden { display: none; }` or the `hidden` attribute. Let me use a class approach where I toggle a `hidden` class. Actually, using the `hidden` attribute is more semantic. But for filtering, I might just add/remove a class. Let me use a class `hidden` with `display: none`.

Actually, let me think about whether to use the `hidden` attribute or a class. The `hidden` attribute is nice because it's semantic and works without CSS. But I need to make sure the count and other logic works. Let me use a class `hidden` applied to non-matching items.

Let me now think about the data model. I'll keep an array of `{text, done}` objects. On every change, I save this array to localStorage under "todos". On load, I read it and rebuild the list.

Let me write the app.js:

```javascript
(function () {
  "use strict";

  const STORAGE_KEY = "todos";
  const listEl = document.getElementById("todo-list");
  const form = document.getElementById("todo-form");
  const input = document.getElementById("new-todo");
  const countEl = document.getElementById("count");
  const filtersEl = document.getElementById("filters");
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
        .map((t) => ({ text: t.text, done: !!t.done }));
    } catch (e) {
      return [];
    }
  }

  function save() {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
  }

  function addTodo(text) {
    todos.push({ text: text, done: false });
    save();
    render();
  }

  function toggleTodo(index, done) {
    todos[index].done = done;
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
    renderFilters();
    render();
  }

  function matchesFilter(todo) {
    if (currentFilter === "all") return true;
    if (currentFilter === "active") return !todo.done;
    if (currentFilter === "completed") return todo.done;
    return true;
  }

  function render() {
    // Rebuild list DOM
    listEl.innerHTML = "";
    todos.forEach((todo, index) => {
      const li = document.createElement("li");
      if (!matchesFilter(todo)) {
        li.classList.add("hidden");
      }
      if (todo.done) {
        li.classList.add("completed");
      }

      const checkbox = document.createElement("input");
      checkbox.type = "checkbox";
      checkbox.className = "toggle";
      checkbox.checked = todo.done;
      checkbox.setAttribute("aria-label", todo.text);
      checkbox.addEventListener("change", function () {
        toggleTodo(index, this.checked);
      });

      const span = document.createElement("span");
      span.className = "text";
      span.textContent = todo.text;

      const deleteBtn = document.createElement("button");
      deleteBtn.className = "delete";
      deleteBtn.textContent = "Delete " + todo.text;
      deleteBtn.addEventListener("click", function () {
        deleteTodo(index);
      });

      li.appendChild(checkbox);
      li.appendChild(span);
      li.appendChild(deleteBtn);
      listEl.appendChild(li);
    });

    updateCount();
    renderFilters();
  }

  function updateCount() {
    const left = todos.filter((t) => !t.done).length;
    countEl.textContent =
      left === 1 ? "1 item left" : left + " items left";
  }

  function renderFilters() {
    const buttons = filtersEl.querySelectorAll("button[data-filter]");
    buttons.forEach(function (btn) {
      const isActive = btn.getAttribute("data-filter") === currentFilter;
      btn.setAttribute("aria-pressed", isActive ? "true" : "false");
    });
  }

  // Event listeners
  form.addEventListener("submit", function (e) {
    e.preventDefault();
    const text = input.value.trim();
    if (text === "") return;
    addTodo(text);
    input.value = "";
    input.focus();
  });

  filtersEl.addEventListener("click", function (e) {
    const btn = e.target.closest("button[data-filter]");
    if (!btn) return;
    setFilter(btn.getAttribute("data-filter"));
  });

  clearCompletedBtn.addEventListener("click", clearCompleted);

  // Initial render
  render();
})();
```

Wait, there's an issue with re-rendering. When I re-render the entire list on every change, the focus might be lost. But that's probably fine for this task. Actually, re-rendering on toggle/delete is a bit wasteful but works. Let me keep it simple.

Actually, there's a subtle issue: when I re-render, I rebuild all the `<li>` elements. This is fine functionally. But focus on the checkbox would be lost after toggling. That's acceptable.

Hmm, but let me reconsider. Re-rendering the whole list each time is simpler and less error-prone. Let me go with that.

Now let me think about the count. The requirement says: `<p id="count">` always shows the number of NOT completed items. So it's based on all todos (not filtered). My updateCount does that. Good.

Now let me think about accessibility and color contrast. I need to make sure:
- The text color vs background color has sufficient contrast (at least 4.5:1 for normal text).
- Focus indicators are visible.
- The checkbox and buttons are usable.

Let me choose colors carefully. A common dark text on light background. Let me use a light background with dark text.

Let me design:
- Background: #f5f5f5 or white
- Container: white with subtle border
- Text: #2b2b2b (dark gray) - good contrast on white
- Accent color for buttons: a dark blue or green with good contrast

Let me think about the "completed" style. When an item is completed, the text should show a line-through. Let me use a lighter color for completed text but ensure contrast.

For the filter buttons, the active one (aria-pressed="true") should be visually distinct.

Let me also make sure the "items left" count and clear completed button are styled.

Let me think about WCAG requirements:
1. Color contrast 4.5:1 for text.
2. Focus visible for keyboard navigation.
3. Accessible names for all interactive elements.
4. Language attribute (already there).
5. Form labels (there's a label).

Let me also add a skip link? Not required, but nice. Actually, let me not over-engineer. Let me focus on the requirements.

Let me think about the color scheme more carefully.

For contrast, let me use:
- Body background: #ffffff (white)
- Text color: #1a1a1a or #333333 (dark) - both have great contrast on white.
  - #333333 on white: contrast ratio ~12.6:1. Good.
  - #1a1a1a on white: even better.
- Primary button (Add): Let me use a dark background with light text. E.g., background #1a1a1a, text #ffffff. Contrast is great.
- Actually, let me use a nice accent color. Let me use a green for the Add button: background #2e7d32 (dark green), text white. #2e7d32 on white text: contrast ~ 3.5:1? Let me check. #2e7d32 is rgb(46, 125, 50). White text on it... Let me compute. Actually that might be too low. Let me use a darker green.

Actually, let me just use neutral dark colors to be safe with contrast, and use color only as an additional indicator (not the sole indicator).

Let me use:
- Add button: background #24292e (near black), text white. Great contrast.
- Delete button: text color #c0392b or similar, but ensure contrast on white. #c0392b on white is about 3.9:1, might be too low for normal text. Let me use a darker red #a93226 or just use the button with border. Hmm.

Actually, for delete buttons, a common pattern is a text button with a colored text. But to ensure contrast, let me make the delete button have a border and use dark text. Or I could make delete buttons subtle.

Let me reconsider the whole design. Let me make it clean:

Colors:
- Background: #f0f2f5 (light gray)
- Card: #ffffff (white)
- Text: #1b1b1b (very dark)
- Muted text (count, completed): #4a4a4a
- Add button: #1b1b1b background, white text
- Filter active: underline or different background
- Completed text: line-through, color #6b6b6b (still has decent contrast ~ 4.7:1? Let me check. #6b6b6b on white is about 4.2:1. Hmm, might be borderline. Let me use #595959 which is darker.)

Actually, let me be careful. Let me just compute a few contrasts:
- #1b1b1b on #ffffff: L1 (dark) ~ 0.015, L2 (white) = 1.0. Contrast = (1.0 + 0.05)/(0.015 + 0.05) = 1.05/0.065 = 16.15:1. Great.
- #4a4a4a on #ffffff: L ≈ 0.146. Contrast = 1.05/(0.146+0.05) = 1.05/0.196 = 5.36:1. Good for normal text.
- #6b6b6b on white: L ≈ 0.275. Contrast = 1.05/0.325 = 3.23:1. Too low for normal text (need 4.5). But for large text (18pt or 14pt bold) it's OK (3:1). Completed text might be small, so let me use a darker color. Let me use #555555: L ≈ 0.215. Contrast = 1.05/0.265 = 3.96:1. Still a bit low. Let me use #4d4d4d: L ≈ 0.184. Contrast = 1.05/0.234 = 4.49:1. Borderline. Let me use #404040: L ≈ 0.146. Contrast = 5.36:1. Good.

So for completed text, let me use #404040 or darker, with line-through. Actually, since completed text also has line-through as an additional indicator, the color doesn't need to be super dark. But to be safe, let me use #4a4a4a for completed (5.36:1).

Hmm, but actually the completed text is the same size as normal text. Let me use #4a4a4a which is 5.36:1. That's fine.

Wait, but the normal text is #1b1b1b (16:1) and completed is #4a4a4a (5.36:1). Both fine.

For the delete button text: if it's a plain button, let me give it a border. Let me make delete buttons have a subtle look. Let me use text color #8a1c1c (dark red) which has good contrast. #8a1c1c on white: L? rgb(138, 28, 28). Let me estimate. Actually let me just use a darker red or make the delete button have a background.

Alternatively, I'll make the delete button look like a text button with a border and use dark text. Let me make delete buttons: background transparent, border 1px solid #b0b0b0, text #2b2b2b. That ensures contrast.

Hmm, let me simplify. Let me make delete buttons have a clear border and dark red text. Let me compute #8a1c1c contrast. 

#8a1c1c = rgb(138, 28, 28).
R: 138/255 = 0.541, sRGB: ((0.541+0.055)/1.055)^2.4 = (0.596/1.055)^2.4 = (0.565)^2.4. ln(0.565) = -0.571, *2.4 = -1.37, e^-1.37 = 0.254.
G: 28/255 = 0.110, ((0.110+0.055)/1.055)^2.4 = (0.165/1.055)^2.4 = (0.156)^2.4. ln(0.156) = -1.86, *2.4 = -4.46, e^-4.46 = 0.0115.
B: same as G = 0.0115.
L = 0.2126*0.254 + 0.7152*0.0115 + 0.0722*0.0115 = 0.054 + 0.00823 + 0.00083 = 0.063.
Contrast on white = (1.05)/(0.063+0.05) = 1.05/0.113 = 9.29:1. Good.

So #8a1c1c (dark red) has 9.29:1 contrast on white. 

Actually, let me reconsider the whole thing. I want a clean, professional look. Let me go with a design like the classic "todo" app but accessible.

Let me finalize the CSS:

```css
:root {
  --bg: #f4f5f7;
  --card-bg: #ffffff;
  --text: #1b1b1b;
  --muted: #4a4a4a;
  --border: #d0d0d0;
  --accent: #1b1b1b;
  --accent-text: #ffffff;
  --danger: #8a1c1c;
  --completed-text: #4a4a4a;
  --focus: #0056d6;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 24px 16px;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  font-size: 16px;
  line-height: 1.5;
}

main {
  max-width: 480px;
  margin: 0 auto;
  background: var(--card-bg);
  padding: 24px;
  border-radius: 8px;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.12);
}

h1 {
  margin: 0 0 16px;
  font-size: 1.75rem;
  text-align: center;
  font-weight: 700;
}

#todo-form {
  display: flex;
  gap: 8px;
  margin-bottom: 16px;
}

#todo-form label {
  position: absolute;
  width: 1px;
  height: 1px;
  padding: 0;
  margin: -1px;
  overflow: hidden;
  clip: rect(0, 0, 0, 0);
  white-space: nowrap;
  border: 0;
}
```

Wait, I'm hiding the label visually. But the requirement says "a `<label for="new-todo">`". It doesn't say it must be visible. But hiding it visually is a common pattern. However, to be safe and clear, maybe I should keep the label visible. Let me keep it visible but styled. Actually, a visible label is clearer and avoids any confusion. Let me keep it visible.

Hmm, but a visible label + input + button in a flex layout. Let me do:

```css
#todo-form {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
```

Then label is on top, input below, button below. That's clean and the label is visible.

Actually, let me reconsider. A row layout with label visually hidden is more compact. But visible is clearer. Let me go with visible label in a column layout. Actually, let me do a nicer layout: label + input in a row, button to the right. Hmm.

Let me just do column layout for simplicity and clarity:

```html
<form id="todo-form">
  <label for="new-todo">Add a todo</label>
  <input id="new-todo" type="text" placeholder="What needs doing?" autocomplete="off">
  <button type="submit">Add</button>
</form>
```

CSS:
```css
#todo-form {
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin-bottom: 16px;
}

#new-todo {
  padding: 10px 12px;
  font-size: 1rem;
  border: 1px solid var(--border);
  border-radius: 6px;
  color: var(--text);
  background: #fff;
}

#new-todo:focus {
  outline: 2px solid var(--focus);
  outline-offset: 1px;
}

button {
  font-size: 1rem;
  font-family: inherit;
  cursor: pointer;
}

#todo-form button[type="submit"] {
  padding: 10px 16px;
  background: var(--accent);
  color: var(--accent-text);
  border: none;
  border-radius: 6px;
  font-weight: 600;
}

#todo-form button[type="submit"]:hover {
  background: #000;
}
```

Wait, #000 on the button - that's fine. But let me make hover slightly different. Actually #1b1b1b hover to #000 is fine.

Now the list:
```css
#todo-list {
  list-style: none;
  margin: 0 0 16px;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

#todo-list li {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 10px;
  border: 1px solid var(--border);
  border-radius: 6px;
}

.toggle {
  width: 18px;
  height: 18px;
  cursor: pointer;
  flex-shrink: 0;
}

.text {
  flex: 1;
  word-break: break-word;
}

li.completed .text {
  text-decoration: line-through;
  color: var(--completed-text);
}

.delete {
  padding: 6px 10px;
  background: transparent;
  color: var(--danger);
  border: 1px solid var(--danger);
  border-radius: 6px;
  font-weight: 600;
}

.delete:hover {
  background: var(--danger);
  color: #fff;
}
```

Wait, delete button hover: background var(--danger) (#8a1c1c), text white. White on #8a1c1c is 9.29:1. Good. And the border stays. Fine.

Hidden class:
```css
.hidden {
  display: none;
}
```

Count:
```css
#count {
  margin: 0 0 16px;
  color: var(--muted);
  font-size: 0.95rem;
}
```

Filters:
```css
#filters {
  display: flex;
  gap: 8px;
  margin-bottom: 16px;
}

#filters button {
  flex: 1;
  padding: 8px 12px;
  background: transparent;
  color: var(--muted);
  border: 1px solid var(--border);
  border-radius: 6px;
  font-weight: 600;
}

#filters button[aria-pressed="true"] {
  background: var(--accent);
  color: var(--accent-text);
  border-color: var(--accent);
}
```

Wait, for the filter button active state, background #1b1b1b, text white. Good contrast. Inactive: transparent bg, text #4a4a4a on... well, the button bg is transparent so it's #4a4a4a on the card bg #ffffff = 5.36:1. Good.

But wait, when hovering over inactive filter buttons, should I add a hover effect? Let me add a subtle hover. But I need to ensure contrast. Let me add a light background on hover.

Clear completed:
```css
#clear-completed {
  display: block;
  width: 100%;
  padding: 10px 16px;
  background: transparent;
  color: var(--muted);
  border: 1px solid var(--border);
  border-radius: 6px;
  font-weight: 600;
}

#clear-completed:hover {
  background: #eef0f2;
}
```

Focus styles for all buttons:
```css
button:focus-visible,
.toggle:focus-visible,
#new-todo:focus-visible {
  outline: 2px solid var(--focus);
  outline-offset: 2px;
}
```

Hmm, but the checkbox (toggle) focus-visible outline might be covered by the checkbox styling. Let me make sure focus is visible. Actually, native checkboxes have their own focus indicator in most browsers, but adding an explicit outline ensures it.

Wait, there might be an issue: the checkbox has a 2px outline and the button has its own. Let me make focus styles consistent.

Let me reconsider the focus color. #0056d6 is a medium blue. On white, it has good contrast. Good for focus ring.

Now, let me reconsider: the requirement says "No WCAG 2 A/AA accessibility violations (colour contrast included)." So I need to make sure all text has sufficient contrast. Let me double check all text colors:
- h1: #1b1b1b on #ffffff = 16:1. Good.
- label: #1b1b1b. Good.
- input text: #1b1b1b. Good.
- Add button text: #ffffff on #1b1b1b = 16:1. Good.
- todo text: #1b1b1b. Good.
- completed text: #4a4a4a on #ffffff = 5.36:1. Good.
- delete button text: #8a1c1c on #ffffff (transparent bg) = 9.29:1. Good. On hover, #8a1c1c on #8a1c1c? No, on hover bg is #8a1c1c and text is white. Good.
- count text: #4a4a4a = 5.36:1. Good.
- filter inactive text: #4a4a4a on transparent = 5.36:1. Good.
- filter active text: #ffffff on #1b1b1b = 16:1. Good.
- clear completed text: #4a4a4a = 5.36:1. Good.

All good.

Now, one concern: the checkbox. When checked, it shows a checkmark. The default checkbox styling should be fine. But let me make sure the checkbox is large enough (touch target). 18px might be small. WCAG 2.5.5 Target Size (Minimum) recommends 24x24 CSS pixels, but this is an A requirement? Actually, Target Size Minimum is a AA level criterion in WCAG 2.5.5. But it's not implemented in most browsers' conformance. Hmm. Actually, WCAG 2.5.5 is an AA criterion. But it has an exception: "Intrinsic elements" - if the element has the appropriate intrinsic size. Checkboxes have intrinsic sizes. Actually, the exception says: "This criterion only applies to non-text UI components. It does not apply to form controls that have the appropriate markup and semantics." Hmm, actually let me recall.

WCAG 2.5.5 Target Size (Minimum), AA: All user interface components have a target size of at least 24 by 24 CSS pixels... Exception: "Inline": where the component receives focus on hover and the target size is that of an inline element; and "Minimal API": where the host application provides the target size or larger.

Checkboxes are form controls with intrinsic markup, so they might be exempt. But to be safe, let me make the checkbox a bit larger, like 20px. Actually, let me not worry too much about this since it's a native control. But let me make it 20px to be a bit bigger. Hmm, actually, let me reconsider whether to make it larger for better usability. Let me keep it reasonable.

Actually, I realize the focus ring and target size for checkboxes might be a concern, but native checkboxes are generally considered acceptable. Let me keep the checkbox at a reasonable size.

Now, let me reconsider the structure and think about potential issues with my render approach.

When I re-render the entire list on each change, the checkboxes get rebuilt. The `aria-label` is set correctly. Good.

But there's a subtle issue: when I re-render after toggling, focus moves. That's a minor UX issue but acceptable. Actually, for accessibility, losing focus on toggle isn't ideal but not a violation.

Let me also handle the case where the input should be cleared after adding. Yes, I do `input.value = ""`.

Let me also think about the initial state. On load, currentFilter is "all", all items shown, count shows non-completed count. Filters: all has aria-pressed="true", others "false". Good.

Now let me reconsider the `renderFilters` being called in `render`. That's fine, it just updates aria-pressed. Actually, I call it in render and also in setFilter. Let me just call it once in render. Actually, render calls renderFilters, and setFilter calls render which calls renderFilters. Redundant but fine. Let me simplify: render() calls updateCount() and renderFilters(). And setFilter just sets currentFilter and calls render(). Let me remove the separate renderFilters call in setFilter.

Wait, in my code above, render() calls renderFilters() and updateCount(). And setFilter() calls renderFilters() then render(). That's double. Let me clean up: setFilter just sets currentFilter and calls render(). render() does everything.

Let me rewrite:

```javascript
function setFilter(filter) {
  currentFilter = filter;
  render();
}

function render() {
  listEl.innerHTML = "";
  todos.forEach((todo, index) => {
    const li = document.createElement("li");
    if (todo.done) li.classList.add("completed");
    if (!matchesFilter(todo)) li.classList.add("hidden");

    const checkbox = document.createElement("input");
    checkbox

Time is up. Stop thinking and write the final answer now.