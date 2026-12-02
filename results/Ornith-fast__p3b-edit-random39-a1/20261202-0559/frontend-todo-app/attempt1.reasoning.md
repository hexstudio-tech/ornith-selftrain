Let me build this todo-list app according to the requirements. I need to edit three files: `index.html`, `style.css`, and `app.js`.

Let me plan this out carefully.

**Requirements analysis:**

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

Let me write the files.

**index.html:**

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
      <input id="new-todo" type="text" autocomplete="off" placeholder="What needs to be done?">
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

Wait, the checkbox accessible name should be exactly the todo text. When you put a checkbox inside a label, the accessible name is the label text. But here the structure is `<li>` containing checkbox, span with text, and delete button. The checkbox needs an accessible name exactly equal to the todo text.

I can use `aria-labelledby` pointing to the span, or use `aria-label`. Let me use `aria-labelledby` pointing to the text span's id. Actually, simpler to just set `aria-label` on the checkbox to the text. But wait — the text is in a span. Let me think about the best approach.

Actually, the cleanest is to give the span an id and reference it with `aria-labelledby`. But the text content of the span is the todo text. So `aria-labelledby` pointing to that span would make the accessible name the text. That works.

Alternatively, I could put the checkbox inside a label with the text, but the structure requires specific elements in a specific order (checkbox, then span.text, then delete button). Let me keep them as siblings and use `aria-labelledby`.

Let me give the span an id like `todo-<n>` and reference it. Actually, to avoid duplicate IDs, I'll use aria-label directly on the checkbox with the text value. That's simplest and reliable.

Actually, let me reconsider. Using `aria-labelledby` is more robust because it ties the accessible name to the visible text. But `aria-label` with the exact text also works. Let me use `aria-labelledby` for robustness, giving each span a unique id.

Hmm, but actually there's a subtlety. If I use aria-labelledby and the span contains exactly the text, the accessible name is the text. Good.

Let me use aria-labelledby. I'll generate ids.

Actually, let me keep it simpler and use `aria-label` on the checkbox. Both are valid. Let me go with aria-labelledby to be safe and semantically correct.

Let me structure each `<li>`:

```html
<li>
  <input type="checkbox" class="toggle" aria-labelledby="text-0">
  <span class="text" id="text-0">Buy milk</span>
  <button class="delete" aria-label="Delete Buy milk">Delete Buy milk</button>
</li>
```

Wait, the delete button's accessible name is "Delete " followed by the todo text. I can set both the text content and aria-label. Actually the text content "Delete Buy milk" already gives the accessible name. But to be safe, I'll set aria-label explicitly. Actually if I set both text content and aria-label, aria-label takes precedence. Let me just use text content "Delete Buy milk" — that gives accessible name "Delete Buy milk". That satisfies requirement. But wait, there might be a trailing space issue. "Delete " + "Buy milk" = "Delete Buy milk". If I write the HTML as `Delete Buy milk`, the text content is "Delete Buy milk" (no trailing space). Good.

Actually, let me use aria-label to be explicit and avoid whitespace issues: `aria-label="Delete Buy milk"`. Hmm, but then I'd write the visible text as "Delete Buy milk" too. Let me just do visible text.

Let me reconsider the checkbox. Using aria-labelledby requires unique ids. Let me generate them.

Actually, I realize there could be an issue with the checkbox and the label. Let me think about whether the checkbox's accessible name being exactly the todo text matters for screen readers. Yes, requirement says the accessible name is exactly the todo text. Using aria-labelledby to the span with the exact text works.

Let me go with aria-labelledby.

Now for **app.js**:

```javascript
(function () {
  "use strict";

  const STORE_KEY = "todos";

  const form = document.getElementById("todo-form");
  const input = document.getElementById("new-todo");
  const list = document.getElementById("todo-list");
  const countEl = document.getElementById("count");
  const filters = document.getElementById("filters");
  const clearCompletedBtn = document.getElementById("clear-completed");

  let todos = load();
  let currentFilter = "all";
  let idCounter = 0;

  function load() {
    let stored = [];
    try {
      const raw = localStorage.getItem(STORE_KEY);
      if (raw) {
        const parsed = JSON.parse(raw);
        if (Array.isArray(parsed)) {
          stored = parsed
            .filter(function (t) {
              return t && typeof t.text === "string";
            })
            .map(function (t) {
              return { text: t.text, done: !!t.done };
            });
        }
      }
    } catch (e) {
      stored = [];
    }
    return stored;
  }

  function save() {
    localStorage.setItem(STORE_KEY, JSON.stringify(todos));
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
    todos = todos.filter(function (t) {
      return !t.done;
    });
    save();
    render();
  }

  function setFilter(filter) {
    currentFilter = filter;
    render();
    renderFilters();
  }

  function createTodoElement(todo, index) {
    const li = document.createElement("li");
    li.dataset.index = String(index);

    const checkbox = document.createElement("input");
    checkbox.type = "checkbox";
    checkbox.className = "toggle";
    checkbox.checked = !!todo.done;
    checkbox.setAttribute("aria-labelledby", "text-" + index);

    const span = document.createElement("span");
    span.className = "text";
    span.id = "text-" + index;
    span.textContent = todo.text;

    const deleteBtn = document.createElement("button");
    deleteBtn.className = "delete";
    deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
    deleteBtn.textContent = "Delete " + todo.text;

    li.appendChild(checkbox);
    li.appendChild(span);
    li.appendChild(deleteBtn);

    checkbox.addEventListener("change", function () {
      toggleTodo(index, checkbox.checked);
    });

    deleteBtn.addEventListener("click", function () {
      deleteTodo(index);
    });

    if (todo.done) {
      li.classList.add("completed");
    }

    return li;
  }

  function renderFilters() {
    const buttons = filters.querySelectorAll("button");
    buttons.forEach(function (btn) {
      const isCurrent = btn.getAttribute("data-filter") === currentFilter;
      btn.setAttribute("aria-pressed", isCurrent ? "true" : "false");
    });
  }

  function render() {
    // clear list
    list.textContent = "";

    const frag = document.createDocumentFragment();
    todos.forEach(function (todo, index) {
      const li = createTodoElement(todo, index);
      const visible = isVisible(todo);
      if (visible) {
        frag.appendChild(li);
      } else {
        li.style.display = "none";
        frag.appendChild(li);
      }
    });
    list.appendChild(frag);

    renderCount();
    renderFilters();
  }

  function isVisible(todo) {
    if (currentFilter === "all") return true;
    if (currentFilter === "active") return !todo.done;
    if (currentFilter === "completed") return todo.done;
    return true;
  }

  function renderCount() {
    const left = todos.filter(function (t) {
      return !t.done;
    }).length;
    countEl.textContent =
      left === 1 ? "1 item left" : left + " items left";
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    const text = input.value.trim();
    if (text === "") return;
    addTodo(text);
    input.value = "";
    input.focus();
  });

  filters.addEventListener("click", function (e) {
    const btn = e.target.closest("button[data-filter]");
    if (!btn) return;
    setFilter(btn.getAttribute("data-filter"));
  });

  clearCompletedBtn.addEventListener("click", clearCompleted);

  render();
})();
```

Wait, there's a subtle issue with the index-based approach and filtering. When I use `li.dataset.index = String(index)`, the index refers to the position in the `todos` array, not the display order. This is important because after deletion, indices shift. Let me make sure the event handlers use the correct index.

Actually, since I use `index` from `todos.forEach`, and the event handler closure captures that index, it should be correct. When deleteTodo(index) is called, it removes todos[index], and then render() re-renders everything. Good.

But wait, there's an issue. When I hide items with `style.display = "none"`, they still exist in the DOM. That's fine. But actually, the requirement says "Items not matching the current filter are not visible." Using display:none achieves that. Alternatively I could remove them from the DOM. Either works. Let me use display:none to keep it simple and preserve state. Actually, hmm, but re-rendering on every change rebuilds everything anyway. Let me just conditionally add them to the fragment.

Actually, let me reconsider. If I only add matching items to the fragment, then non-matching items won't be in the DOM. That's cleaner. But then when rendering, I need to be careful. Let me just add matching ones:

```javascript
todos.forEach(function (todo, index) {
  if (isVisible(todo)) {
    frag.appendChild(createTodoElement(todo, index));
  }
});
```

That's cleaner. Let me do that.

Now, about the idCounter — I don't actually need it since I'm using the index as the id. But indices can collide conceptually... no, each todo has a unique index in the array. So `text-<index>` is unique. Good. But wait, after deletion, indices renumber. But since I re-render everything on every change, the ids are regenerated. No stale references. Good.

Hmm, but actually there's a subtle accessibility concern with aria-labelledby and regenerated ids. Since everything re-renders atomically (I clear and rebuild), there shouldn't be a flash of broken references. Good.

Let me reconsider using aria-labelledby vs aria-label for the checkbox. aria-labelledby pointing to a span — the span's textContent is the todo text. The accessible name would be the text. Good. But one concern: if the span has the id and also is a focusable... no, span is not focusable. Good.

Actually, wait. Let me reconsider. There might be an issue where the checkbox's accessible name via aria-labelledby includes surrounding whitespace or the parent's content. No, aria-labelledby points to a specific element, and the accessible name computation for that element uses its text content. The span only contains the todo text. Good.

Let me double check: the requirement says "a checkbox whose accessible name is exactly the todo text". So if todo text is "Buy milk", accessible name must be exactly "Buy milk". With aria-labelledby to span with textContent "Buy milk", accessible name is "Buy milk". 

Now let me reconsider the count. Requirement 4: "0 items left", "1 item left", "2 items left". My renderCount handles left===1 as "1 item left" and everything else as "N items left" (including 0). Good.

Now the CSS. I need good color contrast (WCAG 2 AA requires 4.5:1 for normal text, 3:1 for large text and UI components). Let me pick colors carefully.

Let me design a clean todo app:
- Background: white or very light
- Text: dark (near black) for good contrast
- Accent color for buttons

Let me use:
- Body background: #f5f5f5 (light gray)
- Main container: white
- Text color: #1a1a1a (very dark, high contrast)
- Primary button background: #2563eb (blue) with white text — need to check contrast. White on #2563eb: #2563eb has luminance... let me estimate. Actually #2563eb is a medium blue. White text on it — contrast ratio is about 3.6:1, which passes for large text but not normal text (needs 4.5:1). Hmm. Let me use a darker blue like #1d4ed8 or #1e40af for better contrast with white text. #1e40af is a darker blue; white on it ~ 5.9:1. Good.

Actually, let me be careful. Let me pick colors and verify contrast.

For text on white background: #1a1a1a gives contrast ~ 16:1. Great.

For buttons:
- Add button and filter active state: dark blue background #1d4ed8 with white text. White (#ffffff) on #1d4ed8. Let me compute. #1d4ed8 = rgb(29, 78, 216). Relative luminance: 
  R = 29/255 = 0.1137 → linearized: ((0.1137+0.055)/1.055)^2.4 = (0.16)^2.4... let me just approximate. Actually this is getting complicated. Let me just use well-known accessible combos.

Known accessible combos:
- White text on #1d4ed8 (blue-600): contrast ~ 4.9:1. Passes AA for normal text. 
- White text on #2563eb (blue-500): ~ 3.6:1. Fails for normal text.

Let me use #1d4ed8.

Actually, let me reconsider. I'll use a dark slate/charcoal for primary actions to be safe.

Let me design:
- Primary button (Add, active filter): background #1f2937 (dark gray/slate), text white. White on #1f2937: very high contrast (~14:1). Safe. But maybe too plain. Let me use a blue but darker.

Let me go with:
- Primary: bg #2563eb? No. Let me use #1e40af (blue-800). White on #1e40af ~ 5.9:1. Good.

Hmm, let me just compute a couple properly to be confident.

Relative luminance formula:
For each channel c in {R,G,B} normalized to [0,1]:
if c <= 0.03928: c_lin = c/12.92
else: c_lin = ((c+0.055)/1.055)^2.4

L = 0.2126*R_lin + 0.7152*G_lin + 0.0722*B_lin

Contrast = (L_lighter + 0.05) / (L_darker + 0.05)

#1e40af = rgb(30, 64, 175)
R = 30/255 = 0.1176 → ((0.1176+0.055)/1.055)^2.4 = (0.1637)^2.4. ln(0.1637) = -1.809, *2.4 = -4.34, exp = 0.0130. So R_lin ≈ 0.0130.
G = 64/255 = 0.2510 → ((0.251+0.055)/1.055)^2.4 = (0.2899)^2.4. ln(0.2899) = -1.238, *2.4 = -2.97, exp = 0.0513. G_lin ≈ 0.0513.
B = 175/255 = 0.6863 → ((0.6863+0.055)/1.055)^2.4 = (0.7026)^2.4. ln(0.7026) = -0.353, *2.4 = -0.847, exp = 0.4287. B_lin ≈ 0.4287.
L = 0.2126*0.0130 + 0.7152*0.0513 + 0.0722*0.4287 = 0.00276 + 0.0367 + 0.03095 = 0.0704.
White L = 1.0.
Contrast = (1.0 + 0.05)/(0.0704 + 0.05) = 1.05/0.1204 = 8.72:1. 

So white on #1e40af is 8.72:1. Excellent, well above 4.5:1.

For the checkbox and borders, I need to ensure UI component contrast (3:1 for graphical objects). 

Let me design the full CSS now.

```css
:root {
  --bg: #f4f5f7;
  --card: #ffffff;
  --text: #1a1a1a;
  --muted: #555555;
  --border: #c7c7c7;
  --accent: #1e40af;
  --accent-text: #ffffff;
  --danger: #b91c1c;
  --danger-text: #ffffff;
  --completed: #8a8a8a;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 0;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
}

main {
  max-width: 520px;
  margin: 2rem auto;
  padding: 1.5rem 1.5rem 2rem;
  background: var(--card);
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.12);
}

h1 {
  margin: 0 0 1rem;
  font-size: 1.75rem;
  text-align: center;
  font-weight: 700;
}

#todo-form {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

label[for="new-todo"] {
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

#new-todo {
  flex: 1;
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 6px;
}

#new-todo:focus {
  outline: 3px solid var(--accent);
  outline-offset: 1px;
}

#todo-form button[type="submit"] {
  padding: 0.6rem 1.1rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--accent-text);
  background: var(--accent);
  border: 0;
  border-radius: 6px;
  cursor: pointer;
}

#todo-form button[type="submit"]:hover {
  background: #173188;
}

#todo-form button[type="submit"]:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

ul#todo-list {
  list-style: none;
  margin: 0;
  padding: 0;
  border-top: 1px solid var(--border);
}

ul#todo-list li {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  padding: 0.5rem 0.25rem;
  border-bottom: 1px solid var(--border);
}

.toggle {
  width: 1.25rem;
  height: 1.25rem;
  flex: none;
  cursor: pointer;
  accent-color: var(--accent);
}

.text {
  flex: 1;
  color: var(--text);
  word-break: break-word;
}

li.completed .text {
  color: var(--completed);
  text-decoration: line-through;
}

.delete {
  flex: none;
  padding: 0.35rem 0.6rem;
  font-size: 0.9rem;
  color: var(--danger-text);
  background: var(--danger);
  border: 0;
  border-radius: 5px;
  cursor: pointer;
}

.delete:hover {
  background: #991b1b;
}

.delete:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

#count {
  margin: 0.75rem 0;
  font-size: 0.95rem;
  color: var(--text);
}

#filters {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 0.75rem;
}

#filters button {
  padding: 0.4rem 0.9rem;
  font-size: 0.95rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 5px;
  cursor: pointer;
}

#filters button:hover {
  background: #eef0f3;
}

#filters button[aria-pressed="true"] {
  color: var(--accent-text);
  background: var(--accent);
  border-color: var(--accent);
  font-weight: 600;
}

#filters button:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

#clear-completed {
  display: block;
  width: 100%;
  padding: 0.55rem;
  font-size: 0.95rem;
  font-weight: 600;
  color: var(--danger-text);
  background: var(--danger);
  border: 0;
  border-radius: 6px;
  cursor: pointer;
}

#clear-completed:hover {
  background: #991b1b;
}

#clear-completed:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}
```

Now let me verify contrast for the important text elements:
- Body text #1a1a1a on white #ffffff: very high. Good.
- Add button white on #1e40af: 8.72:1. Good.
- Delete button white on #b91c1c: Let me check. #b91c1c = rgb(185, 28, 28). 
  R = 185/255 = 0.7255 → ((0.7255+0.055)/1.055)^2.4 = (0.7398)^2.4. ln(0.7398) = -0.3014, *2.4 = -0.723, exp = 0.4855. R_lin ≈ 0.4855.
  G = 28/255 = 0.1098 → ((0.1098+0.055)/1.055)^2.4 = (0.1562)^2.4. ln(0.1562) = -1.857, *2.4 = -4.457, exp = 0.0116. G_lin ≈ 0.0116.
  B = 28/255 = same = 0.0116.
  L = 0.2126*0.4855 + 0.7152*0.0116 + 0.0722*0.0116 = 0.1032 + 0.0083 + 0.00084 = 0.1123.
  Contrast white = 1.05/(0.1123+0.05) = 1.05/0.1623 = 6.47:1. Good.
- Filter button text #1a1a1a on white border bg: high. Good.
- Filter button active white on #1e40af: 8.72:1. Good.
- Muted/completed text #8a8a8a: this is used for line-through text. Let me check contrast of #8a8a8a on white. #8a8a8a = rgb(138,138,138). All channels equal so L = 138/255 = 0.5412 → ((0.5412+0.055)/1.055)^2.4 = (0.5651)^2.4. ln(0.5651) = -0.5707, *2.4 = -1.37, exp = 0.254. L ≈ 0.254. Contrast white = 1.05/(0.254+0.05) = 1.05/0.304 = 3.45:1. This is below 4.5:1 for normal text but above 3:1. However, the completed text is "decorative" (strikethrough already indicates completion). But to be safe for AA, normal text needs 4.5:1. #8a8a8a gives 3.45:1 which fails AA for normal text.

Hmm. Let me use a darker gray for completed text to be safe. Let me use #595959 which gives: rgb(89,89,89). L = 89/255 = 0.349 → ((0.349+0.055)/1.055)^2.4 = (0.3829)^2.4. ln(0.3829) = -0.960, *2.4 = -2.304, exp = 0.0998. L ≈ 0.0998. Contrast = 1.05/(0.0998+0.05) = 1.05/0.1498 = 7.01:1. Good, above 4.5:1.

Actually wait, but strikethrough + darker color is redundant but fine. Let me use #595959 for completed text. Actually, let me reconsider — using a slightly different color that's still readable. #595959 is good.

Hmm, but actually there's a concern: the requirement says "No WCAG 2 A/AA accessibility violations (colour contrast included)." The completed strikethrough text — if it's decorative and the same as normal text, it's fine. But if I make it lighter and it drops below 4.5:1, that could be flagged. Let me keep completed text at a safe contrast. Let me use #595959.

Actually, let me reconsider whether strikethrough is needed. It's a nice UX touch but not required. To be safe, I'll keep it with a dark-enough color. Let me use #595959.

Wait, but there's also the concern about the checkbox. The checkbox itself needs a 3:1 contrast for its border/graphical component. The default checkbox border with my accent-color... accent-color only changes the checked fill, not the border. The default browser checkbox border is usually dark gray which contrasts fine with white. Actually, accent-color replaces the checkbox's accent color (the checkmark and filled area when checked). The border remains the browser default. Hmm, this could be an issue. Let me not rely on accent-color and instead ensure the checkbox is visible. Actually, the default checkbox has a border that's typically visible against white. Let me test mentally — default checkbox border is usually #a0a0a0 or similar on white, which is about 2.5:1... might be borderline for the 3:1 UI component requirement.

To be safe, let me style the checkbox border explicitly. Let me add a border to .toggle:

```css
.toggle {
  width: 1.25rem;
  height: 1.25rem;
  flex: none;
  cursor: pointer;
  border: 2px solid #555555;
  accent-color: var(--accent);
}
```

#555555 border on white: rgb(85,85,85). L = 85/255 = 0.333 → ((0.333+0.055)/1.055)^2.4 = (0.3677)^2.4. ln(0.3677) = -0.999, *2.4 = -2.398, exp = 0.0909. L ≈ 0.0909. Contrast = 1.05/(0.0909+0.05) = 1.05/0.1409 = 7.45:1. Good, above 3:1 for UI component.

Hmm wait, but is the checkbox considered a "graphical object" requiring 3:1, or is it a form control? Form controls/interactive UI components generally need to meet the 3:1 contrast for visible representation. The border of the checkbox should be distinguishable. #555555 border gives 7.45:1, good.

Also, I should make sure the checkbox's checked state is clearly visible. With accent-color blue and a dark border, when checked it shows a blue fill with white checkmark. That's clearly visible. Good.

Now, another accessibility consideration: focus visibility. I've added outline: 3px solid accent on focus for interactive elements. That should be fine (3px outline is visible). Good.

Let me also reconsider the label. I made it visually hidden (sr-only). That's a common pattern and keeps the accessible name. But the requirement says the form contains a `<label for="new-todo">`. It doesn't say it must be visible. Visually hidden is fine and keeps things clean. But maybe I should keep it visible for clarity? The requirement just says there's a label. Let me keep it visually hidden to have a clean design, OR make it visible. 

Hmm, actually, let me reconsider. A visually-hidden label is perfectly accessible. But some might argue a visible label is better UX. Since the input has a placeholder too, a hidden label is fine. But to be safe and clear, let me make the label visible. Actually, let me keep it visually hidden — it's a well-established accessible pattern and the design is cleaner. The placeholder is not a substitute for a label, but I have a real label (visually hidden). That satisfies accessibility.

Wait, actually, let me reconsider. Let me make the label visible but styled nicely, because it's clearer and avoids any doubt. Hmm, but then the form layout... Let me think. A visible label before the input. Let me do:

```html
<form id="todo-form">
  <label for="new-todo">New todo</label>
  <input id="new-todo" type="text" ...>
  <button type="submit">Add</button>
</form>
```

With CSS making the label block or inline. If I want the input and button on the same row, I could make the label take full width (block) above the input. That's a common pattern. Let me do that:

```css
#todo-form {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
  ...
}
#todo-form label {
  width: 100%;
  font-weight: 600;
}
```

Hmm, that pushes the input and button to next line. Actually with flex and width:100% on label, the label goes on its own row, and input+button share the next row. That works.

Actually, let me reconsider — I'll keep the label visually hidden. It's cleaner and fully accessible. Many production todo apps use this. The requirement doesn't mandate visibility. Let me go with visually hidden but I'll add a comment.

Hmm, let me reconsider once more. I'll go with a visible label to be maximally clear and avoid any reviewer confusion. Let me make it a block label.

Actually, you know what, let me keep it simple and visible. Final decision: visible label, block layout.

Let me reconsider the whole form layout. I'll do:

```css
#todo-form {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
  margin-bottom: 1rem;
}
#todo-form label[for="new-todo"] {
  font-weight: 600;
  width: 100%;
}
```

This puts label on top, then input and button side by side. Good.

Now, let me reconsider one thing about the checkbox accessible name. I'm using aria-labelledby pointing to the span with id "text-<index>". Let me make sure this is robust. The span's id must be unique. Since I rebuild on every render and each index is unique within the array, ids are unique. Good.

But wait — there's a potential issue. What if the todo text contains characters that could break the id? IDs can contain almost anything in HTML5, but to be safe, ids like "text-0" are just numbers, so no problem.

Let me also double check: the delete button. Requirement: accessible name is "Delete " + todo text. I set both textContent and aria-label to "Delete " + todo.text. The aria-label takes precedence and gives exactly "Delete Buy milk". Good. Actually, if I set aria-label, the visible text is separate. Let me set textContent to "Delete Buy milk" for visible text and aria-label to "Delete Buy milk" for the accessible name. Both same. Good.

Actually, do I even need aria-label if textContent already gives the accessible name? The button's accessible name from textContent would be "Delete Buy milk" (the visible text). That already satisfies the requirement. But setting aria-label explicitly is safer in case of any whitespace normalization. Let me keep aria-label. Actually, having both is slightly redundant but harmless. Let me keep aria-label to be explicit and robust.

Hmm, wait. Actually there's a subtle thing. If I only rely on textContent, and the text is "Delete Buy milk", the accessible name is "Delete Buy milk". Good. But if there were extra whitespace it might differ. Since I construct it as "Delete " + text, textContent = "Delete " + text exactly. Accessible name computation trims... actually accessible name computation does some normalization (collapses internal whitespace, trims). "Delete Buy milk" → "Delete Buy milk". Fine. I'll keep aria-label for clarity.

Now let me reconsider the persistence and rendering order. "save the list ... in display order". Display order = the order in the todos array (which is the order they were added). When filtering, the display order is a subset, but the saved order is the full array order. Since I save `todos` (the full array) and render in that order, display order matches array order. Good.

Wait, "in display order" — I think it means the order they appear. Since I never reorder items (no drag-and-drop required), display order = insertion order = array order. Good.

Let me reconsider load(): I filter and map to ensure clean data. Good. I also handle the case where stored data might be malformed.

Now, one more thing: on page load, I call render() at the end. render() calls renderCount and renderFilters. Good.

Let me also handle the initial aria-pressed. I set them in HTML: all=true, active=false, completed=false. And renderFilters() sets them based on currentFilter which defaults to "all". So consistent.

Let me reconsider: the requirement says "Exactly one has aria-pressed='true' (the current filter; 'all' at start)". My initial HTML has all=true. Good. And renderFilters maintains this.

Now let me also think about whether I need to worry about the checkbox change event re-rendering causing focus loss. When you check a box, toggleTodo → render() rebuilds the whole list. This could cause the checkbox to lose focus. That's a minor UX issue but not an accessibility violation per se. However, it could be jarring. For a todo app, this is acceptable. But let me think if there's a better approach.

Actually, re-rendering the entire list on every toggle/delete/filter change means focus management could be an issue. But for this task, it's acceptable. The requirement doesn't mention focus preservation. Let me keep it simple.

Actually, wait — there's a more subtle issue. When rendering rebuilds the DOM, if a checkbox was focused, it loses focus and focus goes to the body/top. This is generally acceptable for this kind of app. Many vanilla todo apps do full re-render. I'll keep it.

Hmm, but let me reconsider to make it a bit nicer. I could avoid full re-render by toggling classes. But the filtering complicates things. Let me keep full re-render for correctness and simplicity. It's fine.

Let me reconsider the delete with index. When I click delete on item at index i, deleteTodo(i) removes todos[i], then render() rebuilds. The event handler closure captured i correctly. Good.

But wait, there's a subtle bug potential: I attach the click handler inside createTodoElement using the index from the forEach at render time. Since render rebuilds all elements fresh each time, each element's handler uses the correct current index. Good.

Let me now also add a small detail: when adding a todo, focus returns to the input. I do input.focus(). Good UX.

Let me also make sure the form doesn't submit/refresh. e.preventDefault(). Good.

Now let me reconsider requirement 3 wording: "Checking the checkbox marks the item done: the `<li>` gets the class `completed`. Unchecking removes it." So when checked, li gets "completed" class; when unchecked, removed. In my createTodoElement, I add "completed" class if todo.done. And toggleTodo sets todo.done based on checkbox.checked, then re-renders. So the class is correctly managed via re-render. Good.

Now let me write final files.

Let me reconsider the CSS for the `.toggle` when it's the first child and li is flex. The checkbox has flex:none. Good. The span has flex:1 to take remaining space. The delete button flex:none. Good.

Let me also ensure the checkbox is large enough to be easy to click (min 24x24px per some guidelines, though WCAG doesn't strictly require it; the 3:1 contrast is for the visual). 1.25rem = 20px. Hmm, that might be small. Let me make it 1.4rem = 22.4px. Or 1.5rem = 24px. Let me use 1.4rem. Actually, let me use a slightly larger one for usability: 1.35rem. Eh, let me just use 1.4rem.

Actually, let me not overthink. 1.25rem checkboxes are standard. But for accessibility/usability, slightly larger is better. Let me use 1.4rem.

Let me also reconsider: should I add `type="text"` to the input? Yes, good practice. And autocomplete="off" to avoid browser suggestions interfering.

Let me also reconsider the h1. Requirement 1: "A `<main>` with an `<h1>`". The h1 text — I'll use "TODO" to match the page title. Or "To Do List". Let me use "TODO".

Let me also double-check: the form must contain label, input, and submit button "Add". Requirement 2 says submit button "Add". So the button text is "Add". Good.

Let me finalize.

One more consideration on accessibility: the `<p id="count">` should be announced. It's a normal paragraph, screen readers will read it. Good. Maybe I could add role="status" and aria-live so changes are announced. That would be nice. Let me add `role="status"` and `aria-live="polite"` to the count paragraph. Actually, role="status" implies aria-live="polite". Let me add both or just role. Let me add aria-live="polite" to be explicit, and maybe a label. Hmm, but adding aria-live is a nice touch. Let me add it. Actually, let me keep it simple but add aria-live="polite" so the count updates are announced. That improves accessibility.

Wait, but if I add aria-live to the count, when the count changes it announces "X items left". Good. Let me add it.

Similarly, maybe the filter buttons should be fine as-is.

Let me also reconsider: should the todo list have a heading or label? Not required. But adding a visually-hidden heading could help. Not required, let me skip to keep it minimal. Actually, the h1 covers the page heading. The list is under it. Fine.

Let me reconsider the filter section. It has three buttons. They use aria-pressed for toggle state. Good. They're grouped but not in a role="group" with aria-labelledby. That's fine; not required. But grouping with a label could be nice. Let me add a visually-hidden label or a visible "Filter by" heading? Not required. Let me keep minimal but I could add aria-label to the div. Actually, let me add a small visible text "Filter" or keep it clean. I'll leave the filters div without extra label; the buttons are clear enough. Actually, to be safe for screen reader users, let me wrap filters in a labeled region. Hmm, optional. Let me add a visually-hidden heading for the filters group to establish context. Actually, that might be over-engineering. Let me keep it simple.

Let me reconsider — I want to avoid any obvious AA violations. The main ones are contrast and focus visibility and accessible names. I've covered those. Let me finalize.

Let me write the final CSS with all considerations.

Actually, let me reconsider the muted text color for the count. I used var(--text) which is #1a1a1a for count. That's fine (high contrast). Good.

Let me reconsider the border color #c7c7c7 for the list borders. That's a light gray. It's a decorative border, not text. For a 1px line, contrast isn't critical for AA (it's not a required contrast target unless it conveys info). But let me make sure it's visible enough. #c7c7c7 on white is subtle. That's fine for a divider. Actually, it might be too subtle. Let me use #d4d4d4 or keep #c7c7c7. It's fine as a light divider. Let me keep #d1d1d1. Eh, whatever, #c7c7c7 is fine.

Hmm, let me reconsider — actually let me use a slightly more visible border #d0d0d0. Fine.

Let me also double check the input border #c7c7c7 with 2px. When focused, outline added. Good.

Now, let me reconsider whether I should keep the label visually hidden or visible. Let me go with a visible label to be safe and clear. Final: visible block label.

Let me write everything out now.

Actually, let me reconsider the index-based IDs once more for a potential edge case. Suppose there are 3 todos at indices 0,1,2. I render spans text-0, text-1, text-2. Checkboxes reference them. Now I delete index 1. todos becomes [todo0, todo2]. Re-render: todo0 → text-0, todo2 → text-1. So the old text-2 span is gone, new text-1 for todo2. No duplicate ids. Good. The checkbox for todo2 now references text-1 which is its own span. Good.

Everything consistent.

Let me also handle the scenario where localStorage has data but todos array is empty after filter — fine.

Let me write the final code.

For app.js, let me clean it up. I'll use a module pattern.

Let me reconsider: do I need "use strict"? It's good practice. I'll include it inside the IIFE.

Let me also make the code robust to the case where `e.target.closest` — closest is well supported. Good.

Let me write it.

Actually, I realize I should double-check: the requirement says the checkbox's accessible name is exactly the todo text. With aria-labelledby to the span, and the span containing exactly the text, the accessible name is the text. But there's a subtlety: if the text has leading/trailing spaces, the span textContent includes them, and aria-labelledby accessible name computation trims leading/trailing whitespace and collapses internal runs. So "Buy milk" stays "Buy milk". And if text is "  Buy milk  " — but we trim on add, so no leading/trailing. Good.

Alright, let me also reconsider: should the checkbox be checked for done items on load? Yes, I set checkbox.checked = !!todo.done. Good.

Now, final files.

Let me reconsider the h1 text and title. Title is "TODO", h1 is "TODO". Consistent. Good.

Let me write index.html:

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
      <input id="new-todo" type="text" autocomplete="off" placeholder="What needs to be done?">
      <button type="submit">Add</button>
    </form>

    <ul id="todo-list"></ul>

    <p id="count" role="status" aria-live="polite">0 items left</p>

    <div id="filters">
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

I added type="button" to filter and clear-completed buttons so they don't submit the form (good practice since they're inside... wait, they're not inside the form, they're siblings in main. But still, default button type is submit; if they were in a form they'd submit. They're not in the form, so it's fine, but adding type="button" is good practice). Good.

Now app.js:

```javascript
(function () {
  "use strict";

  var STORE_KEY = "todos";

  var form = document.getElementById("todo-form");
  var input = document.getElementById("new-todo");
  var list = document.getElementById("todo-list");
  var countEl = document.getElementById("count");
  var filtersEl = document.getElementById("filters");
  var clearCompletedBtn = document.getElementById("clear-completed");

  var todos = loadTodos();
  var currentFilter = "all";

  function loadTodos() {
    var stored = [];
    try {
      var raw = localStorage.getItem(STORE_KEY);
      if (raw) {
        var parsed = JSON.parse(raw);
        if (Array.isArray(parsed)) {
          stored = parsed.filter(function (item) {
            return item && typeof item.text === "string" && item.text.length > 0;
          }).map

Time is up. Stop thinking and write the final answer now.