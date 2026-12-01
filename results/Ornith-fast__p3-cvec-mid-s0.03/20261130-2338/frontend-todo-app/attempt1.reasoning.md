Let me build a complete todo-list app with the three files: index.html, style.css, and app.js.

Let me think through the requirements carefully:

1. `<main>` with `<h1>`, `<form id="todo-form">` with `<label for="new-todo">`, `<input id="new-todo">`, submit button "Add".

2. Submitting adds trimmed text as new item at end of `<ul id="todo-list">`, clears input. Empty/whitespace adds nothing.

3. Each `<li>` contains:
   - checkbox `<input type="checkbox" class="toggle">` with accessible name = todo text
   - `<span class="text">` with todo text
   - `<button class="delete">` with accessible name "Delete " + todo text
   Checking marks done: li gets class `completed`. Unchecking removes it. Delete removes item.

4. `<p id="count">` shows number of NOT completed items.

5. Filter buttons in `<div id="filters">`: All, Active, Completed. One has aria-pressed="true". Items not matching not visible.

6. `<button id="clear-completed">Clear completed</button>` removes all completed items.

7. Persistence: save to localStorage key "todos" as JSON array of {text, done} in display order. On load, restore.

8. No WCAG 2.1 A/AA violations including colour contrast.

Let me write the HTML first.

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
  <main class="app">
    <h1>TODO</h1>
    <form id="todo-form" autocomplete="off">
      <label for="new-todo">New todo</label>
      <input id="new-todo" type="text" required>
      <button type="submit">Add</button>
    </form>

    <ul id="todo-list"></ul>

    <div id="filters">
      <button type="button" data-filter="all" aria-pressed="true">All</button>
      <button type="button" data-filter="active" aria-pressed="false">Active</button>
      <button type="button" data-filter="completed" aria-pressed="false">Completed</button>
    </div>

    <p id="count">0 items left</p>

    <button id="clear-completed" type="button">Clear completed</button>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Now the CSS. I need good colour contrast. Let me use a dark text on light background, and ensure the checkbox and buttons have good contrast.

Let me pick colors:
- Background: #f4f4f4 or white
- Text: #1a1a1a (very dark, good contrast)
- Accent color for buttons: something with good contrast. Let me use #2d6a4f (dark green) or a dark blue #1d4ed8.

Actually, let me use a clean design. Text color #222. Button primary color dark.

Let me make sure the checkbox has good contrast when checked.

Let me write CSS:

```css
:root {
  --bg: #f5f5f5;
  --card: #ffffff;
  --text: #1a1a1a;
  --muted: #4a4a4a;
  --border: #cccccc;
  --accent: #1d4ed8;
  --accent-text: #ffffff;
  --danger: #b91c1c;
  --danger-text: #ffffff;
  --completed: #888888;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 24px;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  line-height: 1.5;
}

main.app {
  max-width: 480px;
  margin: 0 auto;
  background: var(--card);
  padding: 24px;
  border-radius: 8px;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.12);
}

h1 {
  margin: 0 0 16px;
  font-size: 2rem;
  text-align: center;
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

#new-todo {
  flex: 1;
  padding: 10px 12px;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 6px;
}

#new-todo:focus {
  outline: 3px solid var(--accent);
  outline-offset: 1px;
  border-color: var(--accent);
}

#todo-form button {
  padding: 10px 18px;
  font-size: 1rem;
  font-weight: 600;
  color: var(--accent-text);
  background: var(--accent);
  border: 0;
  border-radius: 6px;
  cursor: pointer;
}

#todo-form button:hover {
  background: #1a3fb8;
}

#todo-list {
  list-style: none;
  margin: 0 0 16px;
  padding: 0;
}

#todo-list li {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 4px;
  border-bottom: 1px solid var(--border);
}

.toggle {
  width: 20px;
  height: 20px;
  flex: 0 0 auto;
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
  flex: 0 0 auto;
  padding: 6px 10px;
  font-size: 0.9rem;
  color: var(--danger-text);
  background: var(--danger);
  border: 0;
  border-radius: 6px;
  cursor: pointer;
}

.delete:hover {
  background: #991b1b;
}

#filters {
  display: flex;
  gap: 8px;
  margin-bottom: 16px;
}

#filters button {
  flex: 1;
  padding: 8px 12px;
  font-size: 1rem;
  color: var(--text);
  background: #e5e5e5;
  border: 2px solid var(--border);
  border-radius: 6px;
  cursor: pointer;
}

#filters button[aria-pressed="true"] {
  background: var(--accent);
  color: var(--accent-text);
  border-color: var(--accent);
  font-weight: 600;
}

#filters button:focus {
  outline: 3px solid var(--accent);
  outline-offset: 1px;
}

#count {
  margin: 0 0 16px;
  font-size: 0.95rem;
  color: var(--muted);
}

#clear-completed {
  width: 100%;
  padding: 10px;
  font-size: 1rem;
  font-weight: 600;
  color: var(--text);
  background: #e5e5e5;
  border: 2px solid var(--border);
  border-radius: 6px;
  cursor: pointer;
}

#clear-completed:hover {
  background: #d4d4d4;
}

#clear-completed:focus {
  outline: 3px solid var(--accent);
  outline-offset: 1px;
}

.hidden {
  display: none;
}
```

Wait, I need to check the colour contrast. Let me verify:
- Text #1a1a1a on white: excellent contrast (about 18:1)
- #4a4a4a on white: about 7:1, good
- #888888 on white: #888888 = rgb(136,136,136). Contrast: luminance. Let me compute. Actually #888888 has contrast ratio about 3:1 which is NOT good for normal text. But it's used for completed text with line-through. This might be a concern.

Let me reconsider. For completed text, I should use a darker grey. Let me use #555555 which has contrast about 7:1.

Actually, let me recompute #888888 contrast.
Relative luminance: For each channel, divide by 255, apply gamma.
R=136: 136/255 = 0.533. Since > 0.03928: ((0.533+0.055)/1.055)^2.4 = (0.586/1.055)^2.4 = (0.5555)^2.4.
ln(0.5555) = -0.5878. *2.4 = -1.4107. e^-1.4107 = 0.244.
So R, G, B all = 0.244.
L = 0.2126*0.244 + 0.7152*0.244 + 0.0722*0.244 = 0.244*(1.0) = 0.244.
White L = 1.0.
Contrast = (1.0 + 0.05)/(0.244 + 0.05) = 1.05/0.294 = 3.57.

So #888888 gives 3.57:1. For large text this is OK (AA large text is 3:1), but for normal text AA requires 4.5:1. The completed text is normal size (1rem), so 3.57 is below 4.5. Not compliant for normal text.

Let me use #555555 for completed.
#555555 = rgb(85,85,85). 85/255 = 0.333. > 0.03928: ((0.333+0.055)/1.055)^2.4 = (0.388/1.055)^2.4 = (0.3679)^2.4.
ln(0.3679) = -0.9995. *2.4 = -2.399. e^-2.399 = 0.0908.
L = 0.0908.
Contrast = 1.05/(0.0908+0.05) = 1.05/0.1408 = 7.46. Good.

Let me use #555555.

Now for the accent button #1d4ed8 on white text.
#1d4ed8 = rgb(29, 78, 216).
R=29/255=0.1137. < 0.03928? No, 0.1137 > 0.03928. ((0.1137+0.055)/1.055)^2.4 = (0.1687/1.055)^2.4 = (0.1599)^2.4.
ln(0.1599) = -1.833. *2.4 = -4.399. e^-4.399 = 0.01227.
G=78/255=0.3059. ((0.3059+0.055)/1.055)^2.4 = (0.3609/1.055)^2.4 = (0.3421)^2.4.
ln(0.3421) = -1.0725. *2.4 = -2.574. e^-2.574 = 0.0762.
B=216/255=0.8471. ((0.8471+0.055)/1.055)^2.4 = (0.9021/1.055)^2.4 = (0.8551)^2.4.
ln(0.8551) = -0.1566. *2.4 = -0.3759. e^-0.3759 = 0.6867.
L = 0.2126*0.01227 + 0.7152*0.0762 + 0.0722*0.6867 = 0.002609 + 0.0545 + 0.04958 = 0.1067.
Contrast with white: (1.0+0.05)/(0.1067+0.05) = 1.05/0.1567 = 6.70. Good for white text on this blue.

Danger #b91c1c on white text.
#b91c1c = rgb(185, 28, 28).
R=185/255=0.7255. ((0.7255+0.055)/1.055)^2.4 = (0.7805/1.055)^2.4 = (0.7398)^2.4.
ln(0.7398) = -0.3014. *2.4 = -0.7234. e^-0.7234 = 0.4852.
G=28/255=0.1098. ((0.1098+0.055)/1.055)^2.4 = (0.1648/1.055)^2.4 = (0.1562)^2.4.
ln(0.1562) = -1.8567. *2.4 = -4.456. e^-4.456 = 0.0116.
L = 0.2126*0.4852 + 0.7152*0.0116 + 0.0722*0.0116 = 0.10315 + 0.008296 + 0.000837 = 0.1123.
Contrast with white: 1.05/(0.1123+0.05) = 1.05/0.1623 = 6.47. Good.

Button backgrounds #e5e5e5 with text #1a1a1a:
#e5e5e5 = rgb(229,229,229). 229/255 = 0.898. ((0.898+0.055)/1.055)^2.4 = (0.953/1.055)^2.4 = (0.9033)^2.4.
ln(0.9033) = -0.1017. *2.4 = -0.244. e^-0.244 = 0.783.
L = 0.783.
Contrast #1a1a1a on #e5e5e5:
#1a1a1a = rgb(26,26,26). 26/255=0.102. ((0.102+0.055)/1.055)^2.4 = (0.157/1.055)^2.4 = (0.1488)^2.4.
ln(0.1488) = -1.905. *2.4 = -4.572. e^-4.572 = 0.01034.
L = 0.01034.
Contrast = (0.783+0.05)/(0.01034+0.05) = 0.833/0.06034 = 13.8. Good.

The border #cccccc - used for borders, not text, so fine.

Now for the input border #cccccc, focus outline #1d4ed8 - good.

Let me also make sure the checkbox accent-color is fine. accent-color: var(--accent) = #1d4ed8. The checkbox border is native. Should be fine.

Now the accessible names. The label for="new-todo" associates with input. Good.

For the checkbox accessible name = todo text. I'll set aria-label on the checkbox to the text. Actually, the requirement says "whose accessible name is exactly the todo text". I can use aria-label="text". But if text contains special characters, aria-label handles it. Alternatively wrap the checkbox with a label, but that's more complex. Let me use aria-label.

Actually wait — using aria-label on the checkbox gives it an accessible name exactly the text. Good.

For delete button: accessible name "Delete " + text. Set aria-label="Delete " + text.

Now app.js:

```js
(function () {
  "use strict";

  const STORAGE_KEY = "todos";

  const form = document.getElementById("todo-form");
  const input = document.getElementById("new-todo");
  const list = document.getElementById("todo-list");
  const countEl = document.getElementById("count");
  const filtersEl = document.getElementById("filters");
  const clearBtn = document.getElementById("clear-completed");

  let todos = load();
  let currentFilter = "all";

  function load() {
    try {
      const raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return [];
      const data = JSON.parse(raw);
      if (!Array.isArray(data)) return [];
      return data
        .filter((t) => t && typeof t.text === "string")
        .map((t) => ({ text: t.text, done: Boolean(t.done) }));
    } catch (e) {
      return [];
    }
  }

  function save() {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
    } catch (e) {}
  }

  function escapeHtml(str) {
    return str
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;")
      .replace(/'/g, "&#39;");
  }

  function addItem(text) {
    todos.push({ text: text, done: false });
  }

  function render() {
    list.textContent = "";

    todos.forEach((todo, index) => {
      const li = document.createElement("li");
      if (todo.done) li.classList.add("completed");

      const checkbox = document.createElement("input");
      checkbox.type = "checkbox";
      checkbox.className = "toggle";
      checkbox.checked = todo.done;
      checkbox.setAttribute("aria-label", todo.text);
      checkbox.addEventListener("change", () => {
        todos[index].done = checkbox.checked;
        save();
        render();
      });

      const span = document.createElement("span");
      span.className = "text";
      span.textContent = todo.text;

      const deleteBtn = document.createElement("button");
      deleteBtn.type = "button";
      deleteBtn.className = "delete";
      deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
      deleteBtn.textContent = "Delete";
      deleteBtn.addEventListener("click", () => {
        todos.splice(index, 1);
        save();
        render();
      });

      li.append(checkbox, span, deleteBtn);
      list.append(li);
    });

    applyFilter();
    updateCount();
  }

  function updateCount() {
    const remaining = todos.filter((t) => !t.done).length;
    countEl.textContent =
      remaining === 1 ? "1 item left" : remaining + " items left";
  }

  function applyFilter() {
    const items = list.querySelectorAll("li");
    items.forEach((li, i) => {
      const todo = todos[i];
      let show = true;
      if (currentFilter === "active") show = !todo.done;
      else if (currentFilter === "completed") show = todo.done;
      li.classList.toggle("hidden", !show);
    });
  }

  function setFilter(filter) {
    currentFilter = filter;
    filtersEl.querySelectorAll("button").forEach((btn) => {
      btn.setAttribute("aria-pressed", btn.dataset.filter === filter ? "true" : "false");
    });
    applyFilter();
  }

  form.addEventListener("submit", (e) => {
    e.preventDefault();
    const text = input.value.trim();
    if (!text) return;
    addItem(text);
    input.value = "";
    save();
    render();
    input.focus();
  });

  filtersEl.addEventListener("click", (e) => {
    const btn = e.target.closest("button[data-filter]");
    if (!btn) return;
    setFilter(btn.dataset.filter);
  });

  clearBtn.addEventListener("click", () => {
    todos = todos.filter((t) => !t.done);
    save();
    render();
  });

  render();
})();
```

Wait, there's an issue with the filter applying to items by index. Since render() creates items in order, and I apply filter using index i matching todos[i], this works because order is preserved.

Let me double check the "items not matching current filter are not visible" - using hidden class display:none. Good.

Let me verify the count for 0 items: "0 items left". Good.

One concern: the requirement says the checkbox accessible name is exactly the todo text. Using aria-label. Good.

The delete button accessible name is "Delete " + text. Good.

Now let me reconsider accessibility:
- Semantic structure: main, h1, form, label, input, buttons. Good.
- Focus visible styles. Good.
- Colour contrast verified. Good.
- The label is visually hidden but associated. This is fine for accessibility (screen readers announce it). Alternatively I could show a label, but the requirement says a label for="new-todo" - it doesn't specify visibility. A visually-hidden label is accessible. But some might prefer a visible label. Let me keep the visually hidden label since it satisfies "a label for=new-todo". Actually, to be safe and clean, I'll keep the sr-only label.

Hmm, but actually let me reconsider — a visually hidden label is perfectly accessible and common. I'll keep it.

Let me also add aria-live for the count? Not required but nice. The requirement says `<p id="count">`. I'll keep it simple. Actually adding aria-live="polite" would help screen readers announce changes. Let me add it. But it's not required. I'll add aria-live="polite" to count for better UX.

Actually, let me keep it minimal but add aria-live on count. That's a nice accessibility touch and doesn't violate anything.

Let me also think: should the "Add" button be type="submit"? Yes, it's inside a form, so type="submit" (default). I set type="submit" explicitly.

Let me reconsider the input required attribute - good for accessibility and prevents empty submit via validation. But I also trim and check in JS. Good.

Let me finalize.

Actually, one more thing about the filter - I need to make sure the initial aria-pressed is correct in HTML: all=true, active=false, completed=false. Yes.

Let me also double-check: "Items not matching the current filter are not visible." My applyFilter toggles hidden class. Good.

Let me also verify the completed text color contrast again with #555555 - 7.46:1, good.

Let me reconsider whether I should keep the sr-only label or make it visible. The task explicitly requires `<label for="new-todo">`. A visually-hidden label is standard and accessible. I'll keep it.

Actually, let me reconsider - I want to be careful that there are no focus issues and everything is clean.

Let me write the final files.

For the CSS, let me reconsider the body padding and layout. Looks good.

Let me also make sure the delete button text is "Delete" but accessible name is "Delete " + text. The visible text "Delete" is fine; the accessible name includes the todo text.

Let me finalize all three files.

Actually, I realize I should double-check: when I create the checkbox with aria-label, and there's a span after it. The li has checkbox + span + button. Good.

Let me also handle the edge case where todos list is empty - count shows "0 items left". Good.

Let me write it all out.

One more consideration on accessibility: The `<p id="count">` - I'll add aria-live="polite". This is good practice.

Also for clear-completed, it's always visible. Fine.

Let me also reconsider: the requirement says filter buttons have text "All", "Active", "Completed". My buttons have those. Good.

Final answer.

Let me reconsider the focus styles once more. I have focus-visible style via :focus. That's good enough for WCAG 2.4.7 (focus visible).

I think everything is complete. Let me write the files.

Actually, let me reconsider the label. Instead of fully visually hidden, maybe I should make it visible to be more user-friendly? But the task doesn't require visibility. A visually-hidden label is accessible and clean. I'll keep it visually hidden to match the typical todo app layout where the input placeholder or inline label works. Actually, let me keep the sr-only approach — it's clean and accessible.

Hmm, but wait. Let me reconsider. Some automated a11y checkers might complain if a label is visually hidden without proper technique. But the sr-only technique (clip path) is the recommended accessible technique. So it's fine.

Let me write final.

Let me reconsider one thing about contrast for the muted text #4a4a4a on white:
#4a4a4a = rgb(74,74,74). 74/255 = 0.2902. ((0.2902+0.055)/1.055)^2.4 = (0.3452/1.055)^2.4 = (0.3272)^2.4.
ln(0.3272) = -1.117. *2.4 = -2.681. e^-2.681 = 0.0685.
L = 0.0685.
Contrast with white: 1.05/(0.0685+0.05) = 1.05/0.1185 = 8.86. Good.

All good. Finalizing.

Let me make the code clean and well-commented.