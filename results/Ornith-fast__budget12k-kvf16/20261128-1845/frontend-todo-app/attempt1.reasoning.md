Let me build a complete todo-list app following all the requirements. Let me carefully go through each requirement.

1. A `<main>` with an `<h1>`, and a `<form id="todo-form">` containing a `<label for="new-todo">`, an `<input id="new-todo">` and a submit button "Add".

2. Submitting the form adds the trimmed text as a new item at the end of `<ul id="todo-list">` and clears the input. Empty or whitespace-only text adds nothing.

3. Each item is an `<li>` containing:
   - a checkbox `<input type="checkbox" class="toggle">` whose accessible name is exactly the todo text;
   - a `<span class="text">` with the todo text;
   - a `<button class="delete">` whose accessible name is "Delete " followed by the todo text.
   Checking the checkbox marks the item done: the `<li>` gets the class `completed`. Unchecking removes it. Delete removes the item.

4. `<p id="count">` always shows the number of NOT completed items: "0 items left", "1 item left", "2 items left", ...

5. Filter buttons inside `<div id="filters">`: `<button data-filter="all">All</button>`, `data-filter="active"`, `data-filter="completed"`. Exactly one has `aria-pressed="true"` (the current filter; "all" at start), the others `aria-pressed="false"`. Items not matching the current filter are not visible.

6. `<button id="clear-completed">Clear completed</button>` removes all completed items.

7. Persistence: after every change, save the list to `localStorage` under the key `"todos"` as a JSON array of `{"text": string, "done": boolean}` in display order. On page load, restore the list from that key.

8. No WCAG 2 A/AA accessibility violations (colour contrast included).

Let me think about the structure.

The requirement says "Items not matching the current filter are not visible." This could be done with CSS `display: none` or by not rendering them. But for the count, we count NOT completed items regardless of filter. Let me think... The count should always show the number of NOT completed items. So filtering shouldn't affect the count.

Let me think about whether to hide items with CSS or remove them from DOM. The requirement says "Items not matching the current filter are not visible." I'll use CSS to hide them, but keep them in the DOM so that the state is preserved. Actually, either approach works. Let me hide them with a class like `hidden`.

Actually, let me think about persistence. The persistence saves in "display order". Hmm, "display order" — does that mean the order they appear after filtering, or the order in the list? I think it means the order they are in the list (the natural order). Since filtering only changes visibility, the order is preserved. Let me save in list order.

Wait, "in display order" — I interpret this as the order in which items appear in the list (their natural order). Filtering doesn't reorder, so display order = list order. Let me save in list order.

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

Now the CSS. I need to ensure colour contrast meets WCAG 2 AA (4.5:1 for normal text, 3:1 for large text and UI components).

Let me pick colors. White background (#ffffff) with dark text (#1a1a1a or similar). Buttons need contrast too.

Let me think about the design:
- Background: #f5f5f5 or white
- Text: #333 (dark enough)
- Accent color for buttons: a dark blue or green

Let me use a clean design. I'll go with a dark text on light background.

For the contrast, let me use:
- Body text: #222222 on #ffffff — contrast ratio is very high (about 16:1)
- Buttons: white text on a dark background

Let me think about the checkbox and completed styling. When completed, text gets a line-through and maybe gray color. But I need to ensure the completed text still has contrast if it's visible. Actually, when completed, it might be hidden if the filter is "active". But if filter is "all" or "completed", completed items are visible. So the completed text should still have contrast.

Let me use #666 for completed text on white — contrast ratio of #666 on #fff is about 5.74:1, which passes AA for normal text. Actually let me double check. #666666 luminance... Let me compute. 

Actually, let me just use a darker gray like #595959 or #555 to be safe. #555 on #fff has contrast ~9.3:1? Let me not overthink; #595959 is a common accessible gray.

Hmm, let me actually compute properly.

Relative luminance formula:
For each channel, divide by 255, then if <= 0.03928, divide by 12.92, else ((x+0.055)/1.055)^2.4.

L = 0.2126*R + 0.7152*G + 0.0722*B

For white #ffffff: R=G=B=255 → 1.0 each → L=1.0
For #595959: 0x59 = 89. 89/255 = 0.349. (0.349+0.055)/1.055 = 0.383. 0.383^2.4 ≈ ?
0.383^2.4: ln(0.383) = -0.960, *2.4 = -2.304, e^-2.304 = 0.0998. So L ≈ 0.0998 for each channel.
L = 0.0998 (same for all channels). 
Contrast = (1.0 + 0.05)/(0.0998 + 0.05) = 1.05/0.1498 = 7.01:1. Good, passes AA.

For #666666: 0x66 = 102. 102/255 = 0.4. (0.4+0.055)/1.055 = 0.4313. 0.4313^2.4: ln(0.4313) = -0.841, *2.4 = -2.018, e^-2.018 = 0.133. L = 0.133.
Contrast = 1.05/(0.133+0.05) = 1.05/0.183 = 5.74:1. Passes AA.

OK so #666 works but let me use #555 to be safe. Actually #666 is fine. Let me use #666 for completed to look subtle but still accessible. Actually, I'll use a slightly darker shade to be safe.

Let me design the whole thing.

For the filter buttons, I need to indicate the active one. I'll use a background color for the active filter. The active filter should have good contrast too.

Let me use:
- Active filter: dark background (#2c3e50 or similar) with white text
- Inactive filter: light background with dark text

Let me pick a color scheme. I'll go with a modern look.

Primary color: #4a90d9 (a blue)? Let me check contrast for white text on #4a90d9.
0x4a = 74, 0x90 = 144, 0xd9 = 217.
74/255 = 0.290 → (0.290+0.055)/1.055 = 0.327 → 0.327^2.4: ln(0.327)=-1.118, *2.4=-2.683, e^-2.683=0.0684
144/255 = 0.565 → (0.565+0.055)/1.055 = 0.5876 → 0.5876^2.4: ln(0.5876)=-0.5316, *2.4=-1.276, e^-1.276=0.279
217/255 = 0.851 → (0.851+0.055)/1.055 = 0.8588 → 0.8588^2.4: ln(0.8588)=-0.1522, *2.4=-0.365, e^-0.365=0.694
L = 0.2126*0.0684 + 0.7152*0.279 + 0.0722*0.694 = 0.01454 + 0.1995 + 0.0501 = 0.264
Contrast white on #4a90d9 = (1.0+0.05)/(0.264+0.05) = 1.05/0.314 = 3.34:1. That's OK for large text/UI components (3:1) but not for normal text (4.5:1).

Hmm, filter buttons text might be considered normal text. Let me use a darker blue to be safe. Let me use #2c5f8f or similar.

Actually, let me use a darker primary color. Let me use #1565c0 (a darker blue).
0x15 = 21, 0x65 = 101, 0xc0 = 192.
21/255 = 0.0824 → <= 0.03928? No, 0.0824 > 0.03928. So ((0.0824+0.055)/1.055)^2.4 = (0.1306)^2.4. ln(0.1306) = -2.035, *2.4 = -4.884, e^-4.884 = 0.00757
101/255 = 0.396 → (0.396+0.055)/1.055 = 0.4275 → 0.4275^2.4: ln(0.4275)=-0.850, *2.4=-2.040, e^-2.040=0.130
192/255 = 0.753 → (0.753+0.055)/1.055 = 0.766 → 0.766^2.4: ln(0.766)=-0.2666, *2.4=-0.640, e^-0.640=0.527
L = 0.2126*0.00757 + 0.7152*0.130 + 0.0722*0.527 = 0.00161 + 0.0930 + 0.0380 = 0.1326
Contrast white on #1565c0 = 1.05/(0.1326+0.05) = 1.05/0.1826 = 5.75:1. Good, passes AA for normal text.

So I'll use #1565c0 as the primary/accent color.

Actually, let me simplify. Let me use a dark slate/charcoal for the main accent and buttons. Let me use #2c3e50 (dark blue-gray).
0x2c = 44, 0x3e = 62, 0x50 = 80.
44/255 = 0.1725 → (0.1725+0.055)/1.055 = 0.2157 → 0.2157^2.4: ln(0.2157)=-1.533, *2.4=-3.679, e^-3.679=0.0253
62/255 = 0.243 → (0.243+0.055)/1.055 = 0.2825 → 0.2825^2.4: ln(0.2825)=-1.264, *2.4=-3.034, e^-3.034=0.0481
80/255 = 0.314 → (0.314+0.055)/1.055 = 0.3498 → 0.3498^2.4: ln(0.3498)=-1.050, *2.4=-2.521, e^-2.521=0.0804
L = 0.2126*0.0253 + 0.7152*0.0481 + 0.0722*0.0804 = 0.00538 + 0.0344 + 0.00580 = 0.0456
Contrast white on #2c3e50 = 1.05/(0.0456+0.05) = 1.05/0.0956 = 10.98:1. 

So #2c3e50 is a great accent. Let me use a dark slate for primary buttons.

Let me design:
- Body background: #f0f2f5 (light gray) — but need to check text contrast. Actually the main content area can be white.
- Main container: white background, centered.
- h1: dark text #2c3e50 or #222.
- Input border: #ccc.
- Add button: #2c3e50 background, white text.
- List items: white with border.
- Delete button: red-ish, but need contrast. Let me use a dark red #c0392b for the delete button text/background. Hmm, delete buttons are often red. Let me make the delete button have a red border and red text on light background, or red background with white text.

Let me make delete button: background transparent, border #d9534f, text #c9302c? Let me check contrast of #c9302c on white. That's a medium red, contrast maybe ~3.5:1. Might not pass for normal text. Let me use a darker red like #a93226.
Actually, let me make delete button have red text #b03029 or use a filled button.

Let me keep it simple and accessible:
- Delete button: text color #b21f24 (dark red) — let me check contrast. 0xb2=178, 0x1f=31, 0x24=36.
178/255=0.698 → (0.698+0.055)/1.055=0.7137 → 0.7137^2.4: ln(0.7137)=-0.3373, *2.4=-0.8095, e^-0.8095=0.445
31/255=0.1216 → (0.1216+0.055)/1.055=0.1674 → 0.1674^2.4: ln(0.1674)=-1.787, *2.4=-4.289, e^-4.289=0.0137
36/255=0.141 → (0.141+0.055)/1.055=0.1858 → 0.1858^2.4: ln(0.1858)=-1.683, *2.4=-4.039, e^-4.039=0.0176
L = 0.2126*0.0137 + 0.7152*0.0176 + 0.0722*0.0176 = 0.00291 + 0.01259 + 0.00127 = 0.01677
Wait that doesn't look right. Let me recompute. Actually the G and B are similar so L ≈ small.
Contrast white on #b21f24 = 1.05/(0.01677+0.05) = 1.05/0.06677 = 15.7:1. So white text on #b21f24 background is very high contrast.

So for delete, let me use background #b21f24 (or a slightly lighter red) with white text. That's clean and accessible.

Hmm, but a filled red delete button might look heavy. Let me use it with a light red background and dark red text instead. Or just use red text with a red hover.

Let me do: delete button with transparent background, text color #b21f24 is too dark (looks maroon). Let me use text #d9534f (bootstrap danger) — contrast?
0xd9=217, 0x53=83, 0x4f=79.
217/255=0.851 → computed before 0.694
83/255=0.3255 → (0.3255+0.055)/1.055=0.3616 → 0.3616^2.4: ln(0.3616)=-1.0174, *2.4=-2.442, e^-2.442=0.087
79/255=0.3098 → (0.3098+0.055)/1.055=0.3458 → 0.3458^2.4: ln(0.3458)=-1.0622, *2.4=-2.549, e^-2.549=0.0782
L = 0.2126*0.694 + 0.7152*0.087 + 0.0722*0.0782 = 0.1476 + 0.0622 + 0.00564 = 0.2154
Contrast white on #d9534f = 1.05/(0.2154+0.05) = 1.05/0.2654 = 3.96:1. Not quite AA for normal text (4.5).

So white text on #d9534f doesn't pass AA. Let me instead use dark red text on white background. Let me use #c0392b.
0xc0=192, 0x39=57, 0x2b=43.
192/255=0.753 → 0.527 (computed before)
57/255=0.2235 → (0.2235+0.055)/1.055=0.2640 → 0.2640^2.4: ln(0.264)=-1.3317, *2.4=-3.196, e^-3.196=0.0409
43/255=0.1686 → (0.1686+0.055)/1.055=0.2110 → 0.2110^2.4: ln(0.211)=-1.5558, *2.4=-3.734, e^-3.734=0.0239
L = 0.2126*0.527 + 0.7152*0.0409 + 0.0722*0.0239 = 0.1120 + 0.02925 + 0.001725 = 0.143
Contrast white on #c0392b = 1.05/(0.143+0.05) = 1.05/0.193 = 5.44:1. Good.
Contrast #c0392b on white background = same 5.44:1. Good.

So I'll use #c0392b for delete text, which gives 5.44:1 on white. That passes AA. 

Let me finalize the design with these colors:
- Accent/primary: #2c3e50 (dark slate)
- Delete: #c0392b (red)
- Completed text: #666666 (5.74:1 on white) — passes AA
- Input border: #bbb or #999
- Filter active: #2c3e50 bg, white text
- Filter inactive: white bg, #2c3e50 text with border

Wait, for inactive filter buttons, if they have white background and #2c3e50 text, that's fine (10.98:1). But I want them visually distinct from the add button. Let me give them a border.

Let me also make sure the checkbox focus is visible (focus outline).

Let me now write the CSS.

```css
:root {
  --bg: #eef1f4;
  --card: #ffffff;
  --text: #1f2933;
  --muted: #666666;
  --accent: #2c3e50;
  --danger: #c0392b;
  --border: #c5ccd3;
  --focus: #1565c0;
}

* { box-sizing: border-box; }

body {
  margin: 0;
  padding: 24px 16px;
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
}

main {
  max-width: 480px;
  margin: 0 auto;
  background: var(--card);
  padding: 24px;
  border-radius: 8px;
  box-shadow: 0 1px 3px rgba(0,0,0,0.12);
}

h1 {
  margin: 0 0 16px;
  font-size: 2rem;
  text-align: center;
  color: var(--accent);
  letter-spacing: 2px;
}

#todo-form {
  display: flex;
  gap: 8px;
  margin-bottom: 16px;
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

/* Actually, hiding the label might reduce discoverability. But it's fine for a11y. Let me keep it visible but styled. */
```

Hmm, let me reconsider. The requirement says there must be a `<label for="new-todo">`. Whether it's visually hidden or not is up to me. For accessibility, a visually-hidden label is acceptable as long as it has an accessible name for the input (which it does via the `for` association). But some might argue it reduces discoverability. However, the "Add" button also indicates the action. Let me keep the label visible but styled nicely, OR visually hidden. 

Actually, having a visible label "New todo" is clearer. But then the input already has the button "Add" next to it. Let me make the label visible. Actually, let me make it visible but subtle. Hmm, but then the layout is label + input + button in a flex row which might look cramped. Let me use a grid or just let the label sit above.

Let me reconsider the form layout. A common pattern: input full width + Add button, with a label that's visually hidden (since "Add" button is self-explanatory and the input has an accessible name via the hidden label). Actually, let me keep the label visible for clarity.

Let me do:
```
#todo-form { display: flex; flex-direction: column; gap: 8px; }
```
Label, then input+button row.

Actually, let me do a cleaner layout:
```
#todo-form {
  display: grid;
  grid-template-columns: 1fr auto;
  grid-template-areas:
    "label input"
    "submit submit";
  gap: 8px 8px;
  ...
}
```
Hmm, that's complex. Let me just do column layout:

```css
#todo-form {
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin-bottom: 16px;
}

#todo-form label {
  font-weight: 600;
  font-size: 0.95rem;
}

#new-todo {
  padding: 10px 12px;
  font-size: 1rem;
  border: 1px solid var(--border);
  border-radius: 6px;
}

#new-todo:focus {
  outline: 2px solid var(--focus);
  outline-offset: 1px;
}

#todo-form button[type="submit"] {
  align-self: flex-start;
  ...
}
```

That works. Let me go with column layout.

Now for the list:
```css
#todo-list {
  list-style: none;
  margin: 0 0 16px;
  padding: 0;
}

#todo-list li {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 8px;
  border-bottom: 1px solid var(--border);
}

#todo-list li:last-child { border-bottom: 0; }

.toggle {
  width: 18px;
  height: 18px;
  flex-shrink: 0;
  cursor: pointer;
}

.text {
  flex: 1;
  word-break: break-word;
}

li.completed .text {
  color: var(--muted);
  text-decoration: line-through;
}

.delete {
  background: transparent;
  color: var(--danger);
  border: 1px solid var(--danger);
  border-radius: 6px;
  padding: 6px 10px;
  font-size: 0.875rem;
  cursor: pointer;
}

.delete:hover { background: var(--danger); color: #fff; }
```

Wait, for the delete button, when it has a border and transparent background, the text #c0392b on white gives 5.44:1. Good. On hover, background becomes #c0392b with white text, also good.

But there's a subtlety: the delete button's accessible name is "Delete <text>". If the text is long, the button might be wide. That's fine.

For focus visibility, I need outlines on interactive elements.

Now filters and count:
```css
#count {
  font-size: 0.95rem;
  color: var(--text);
  margin: 0 0 12px;
}

#filters {
  display: flex;
  gap: 8px;
  margin-bottom: 12px;
}

#filters button {
  padding: 8px 14px;
  border-radius: 6px;
  font-size: 0.9rem;
  cursor: pointer;
  background: #fff;
  color: var(--accent);
  border: 1px solid var(--border);
}

#filters button[aria-pressed="true"] {
  background: var(--accent);
  color: #fff;
  border-color: var(--accent);
}

#clear-completed {
  ...
}

li.hidden { display: none; }
```

For the filter buttons, inactive: white bg, #2c3e50 text, border #c5ccd3. Text contrast #2c3e50 on white = 10.98:1. Good. Active: #2c3e50 bg, white text = 10.98:1. Good.

The aria-pressed state also provides a non-color indicator (the pressed state), so colorblind users can distinguish. Good.

For clear-completed button, let me style it similar to filters or as a text button. If there are no completed items, maybe disable it. Let me disable it when there are no completed items (good UX and a11y). Actually, the requirement doesn't say to disable it, but it's nice. Let me disable it when no completed items exist. Hmm, but then I need to manage that. Let me keep it simple and just leave it enabled. Actually, disabling is better UX. But let me not overcomplicate. I'll leave it enabled but it does nothing if no completed items. Actually, let me disable it when there are no completed items for better a11y/UX. I'll handle that in JS.

Wait, but if I disable it, screen readers announce "disabled". That's fine.

Let me handle focus states:
```css
:focus-visible {
  outline: 2px solid var(--focus);
  outline-offset: 2px;
}
```

This ensures all interactive elements have a visible focus indicator.

Now let me write the JavaScript.

```javascript
(function () {
  "use strict";

  const STORE_KEY = "todos";
  const listEl = document.getElementById("todo-list");
  const form = document.getElementById("todo-form");
  const input = document.getElementById("new-todo");
  const countEl = document.getElementById("count");
  const filtersEl = document.getElementById("filters");
  const clearBtn = document.getElementById("clear-completed");

  let todos = load();
  let currentFilter = "all";

  function load() {
    try {
      const raw = localStorage.getItem(STORE_KEY);
      if (!raw) return [];
      const data = JSON.parse(raw);
      if (!Array.isArray(data)) return [];
      return data
        .filter((t) => t && typeof t.text === "string")
        .map((t) => ({
          text: t.text,
          done: !!t.done,
        }));
    } catch (e) {
      return [];
    }
  }

  function save() {
    try {
      localStorage.setItem(STORE_KEY, JSON.stringify(todos));
    } catch (e) {
      /* ignore */
    }
  }

  function escapeHTML(str) {
    return str
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;")
      .replace(/'/g, "&#39;");
  }

  function addItem(text) {
    todos.push({ text: text, done: false });
    render();
    save();
  }

  function toggleItem(index, done) {
    todos[index].done = done;
    render();
    save();
  }

  function deleteItem(index) {
    todos.splice(index, 1);
    render();
    save();
  }

  function clearCompleted() {
    todos = todos.filter((t) => !t.done);
    render();
    save();
  }

  function setFilter(filter) {
    currentFilter = filter;
    render();
  }

  function render() {
    // Build the list items
    listEl.textContent = "";
    todos.forEach((todo, index) => {
      const li = document.createElement("li");
      if (todo.done) li.classList.add("completed");

      const matches =
        currentFilter === "all" ||
        (currentFilter === "active" && !todo.done) ||
        (currentFilter === "completed" && todo.done);
      if (!matches) li.classList.add("hidden");

      const checkbox = document.createElement("input");
      checkbox.type = "checkbox";
      checkbox.className = "toggle";
      checkbox.checked = todo.done;
      checkbox.setAttribute("aria-label", todo.text);

      const span = document.createElement("span");
      span.className = "text";
      span.textContent = todo.text;

      const delBtn = document.createElement("button");
      delBtn.className = "delete";
      delBtn.type = "button";
      delBtn.textContent = "Delete " + todo.text;
      delBtn.setAttribute("aria-label", "Delete " + todo.text);

      li.append(checkbox, span, delBtn);
      listEl.append(li);
    });

    updateCount();
    updateFilters();
    updateClear();
  }

  function updateCount() {
    const left = todos.filter((t) => !t.done).length;
    countEl.textContent =
      left === 1 ? "1 item left" : left + " items left";
  }

  function updateFilters() {
    const buttons = filtersEl.querySelectorAll("button");
    buttons.forEach((btn) => {
      btn.setAttribute(
        "aria-pressed",
        btn.getAttribute("data-filter") === currentFilter ? "true" : "false"
      );
    });
  }

  function updateClear() {
    const hasCompleted = todos.some((t) => t.done);
    clearBtn.disabled = !hasCompleted;
  }

  form.addEventListener("submit", (e) => {
    e.preventDefault();
    const text = input.value.trim();
    if (!text) return;
    addItem(text);
    input.value = "";
    input.focus();
  });

  listEl.addEventListener("click", (e) => {
    const li = e.target.closest("li");
    if (!li) return;
    const index = Array.prototype.call.call(listEl.children, li);
    // Better: compute index
  });
```

Hmm, let me use a cleaner index lookup. I'll use `Array.from(listEl.children).indexOf(li)`.

Actually, let me use event delegation but compute index properly. Or I could attach listeners per item. Event delegation is cleaner. Let me do:

```javascript
listEl.addEventListener("click", (e) => {
  const li = e.target.closest("li");
  if (!li) return;
  const index = Array.from(listEl.children).indexOf(li);
  if (index === -1) return;

  if (e.target.classList.contains("toggle")) {
    toggleItem(index, e.target.checked);
  } else if (e.target.classList.contains("delete")) {
    deleteItem(index);
  }
});

listEl.addEventListener("change", (e) => {
  if (e.target.classList.contains("toggle")) {
    const li = e.target.closest("li");
    const index = Array.from(listEl.children).indexOf(li);
    toggleItem(index, e.target.checked);
  }
});
```

Actually, checkbox toggling fires both change and click. Let me just use change for toggle and click for delete. Or handle both in one. Let me use a single listener for change (toggle) and click (delete). Actually checkbox `change` is the right event for toggle. Delete is a click. Let me combine:

```javascript
listEl.addEventListener("change", (e) => {
  if (e.target.classList.contains("toggle")) {
    const li = e.target.closest("li");
    const index = Array.from(listEl.children).indexOf(li);
    toggleItem(index, e.target.checked);
  }
});

listEl.addEventListener("click", (e) => {
  const btn = e.target.closest("button.delete");
  if (!btn) return;
  const li = btn.closest("li");
  const index = Array.from(listEl.children).indexOf(li);
  deleteItem(index);
});
```

That's clean.

For filters:
```javascript
filtersEl.addEventListener("click", (e) => {
  const btn = e.target.closest("button[data-filter]");
  if (!btn) return;
  setFilter(btn.getAttribute("data-filter"));
});
```

For clear:
```javascript
clearBtn.addEventListener("click", clearCompleted);
```

Now, one issue: when I set aria-label on the checkbox to the todo text, that's the accessible name. Good. But the checkbox also might have an implicit name? No, checkboxes don't have accessible names unless labeled. So setting aria-label is correct. Actually, I could also wrap or use aria-labelledby. aria-label is simplest.

Wait, but there's a subtle issue: the checkbox's accessible name should be "exactly the todo text". If I set aria-label to todo.text, that's exactly the text. Good. But note: if the text contains special characters, the aria-label value is the raw string, which is correct.

For the delete button, accessible name is "Delete " + text. I set both textContent and aria-label to "Delete " + text. The textContent provides the accessible name (button label). Actually, for a button, the accessible name is computed from text content. So I don't strictly need aria-label, but having it explicit doesn't hurt. Actually, having both textContent and aria-label with the same value is fine. Let me keep aria-label to be explicit and safe.

Hmm, actually, wait. If I set aria-label, it overrides the text content for the accessible name. So the accessible name = "Delete " + text. Good.

Now, the order of operations in render: I clear the list, rebuild, then update count/filters/clear. But updateCount and updateFilters and updateClear don't depend on the DOM list being rebuilt (they operate on the todos array). Actually updateFilters reads the buttons in filtersEl which I never rebuild, so it's fine. Let me just make sure render order is correct.

Actually, there's a potential issue: after I clear listEl and rebuild, the focus might be lost. But since render is called after form submit, and I restore focus to input after addItem... wait, addItem calls render which rebuilds the list. The input is separate from the list, so focus on input is preserved. But I call input.focus() after addItem anyway. Let me make sure addItem doesn't disturb input focus. It rebuilds listEl only, so input focus is preserved. Good. But I also call input.focus() to be safe.

Hmm wait, actually there's a subtle issue. When the form is submitted, the browser might move focus. Calling input.focus() in the submit handler after addItem/render restores it. Good.

Let me also think: should the checkbox `change` event and the render's rebuild cause issues? When I call toggleItem, it calls render which rebuilds the entire list. The checkbox that was changed gets replaced by a new checkbox. That's fine functionally. But there might be a brief flash. Not a concern for correctness.

Actually, rebuilding the entire DOM on every change is a bit inefficient but totally fine for this task and keeps the code simple and correct.

Let me reconsider: the requirement says "Checking the checkbox marks the item done: the `<li>` gets the class `completed`. Unchecking removes it." My render adds/removes the `completed` class based on todo.done. Good.

"Delete removes the item." My deleteItem splices and re-renders. Good.

Now, let me reconsider the "hidden" class. I add `hidden` class to items not matching filter. The CSS sets `li.hidden { display: none; }`. Good. But I should make sure the `hidden` class doesn't conflict. Let me name it clearly. Maybe use `data-hidden` or just `hidden`. The global `hidden` attribute would also hide it, but I'm using a CSS class. Let me use a class named `hidden` and define it in CSS. Actually, to avoid confusion with the native `hidden` attribute, let me use a class `filter-hidden`. Hmm, but it doesn't matter much. Let me use `hidden` class for simplicity, defined in CSS. Actually, let me use `data-hidden="true"` or a class. I'll go with a class `hidden`.

Wait, one concern: if I add a class `hidden` and someone has a UA style or something... no, it's fine. Let me define `ul#todo-list li.hidden { display: none; }`.

Let me also double check: the count should show NOT completed items regardless of filter. My updateCount counts todos where !done. Good, unaffected by filter.

Now let me reconsider accessibility more carefully:

1. Color contrast: 
   - Body text #1f2933 on #ffffff: very high contrast. Good.
   - h1 #2c3e50 on white: 10.98:1. Good.
   - Muted text #666 on white: 5.74:1. Good.
   - Buttons: accent #2c3e50 on white text: 10.98:1. Good.
   - Delete text #c0392b on white: 5.44:1. Good.
   - Filter inactive text #2c3e50 on white: 10.98:1. Good.
   - Filter active white on #2c3e50: 10.98:1. Good.

2. Focus indicators: I have :focus-visible outline. Good.

3. Labels: input has label via for/id. Good.

4. Buttons have accessible names (text content). Good.

5. Checkbox has aria-label = todo text. Good.

6. Language: html lang="en". Good.

7. The h1 exists. Good.

8. Semantic structure: main, form, ul/li. Good.

Let me also add a skip or just ensure the structure is clean.

One thing: the `<label>` — should it be visible? Let me make it visible for better UX. Let me style it.

Actually, wait. Let me reconsider whether to visually hide the label. If I make it visible, the form has: "New todo" label, then input, then Add button. In a column layout, that's:
```
New todo
[input____________]
[Add]
```
That's clean. Let me make the label visible.

Hmm, but actually a nicer layout might be the input and button on the same row with the label above spanning full width. Let me do:
```
#todo-form {
  display: grid;
  grid-template-columns: 1fr auto;
  grid-template-areas:
    "label area"
    "submit submit";
  ...
}
```
That's more complex. Let me keep the column layout:
```
New todo label
[input] [Add button]  <- wait, in column, input and button stack
```

Let me do a two-row grid:
Row 1: label (full) 
Row 2: input (flex 1) + Add button (auto)

```css
#todo-form {
  display: grid;
  grid-template-columns: 1fr auto;
  grid-template-rows: auto auto;
  grid-template-areas:
    "label label"
    "input submit";
  gap: 8px;
  margin-bottom: 16px;
}

#todo-form label { grid-area: label; font-weight: 600; }
#new-todo { grid-area: input; }
#todo-form button[type="submit"] { grid-area: submit; }
```

That gives a nice layout. Let me use this.

Actually, simpler: just use flex column and let input+button each be their own row. But then label, input, button each on own row. That's also fine and simpler:
```
New todo
[input________________]
[Add]
```
Let me go with this simpler column layout. It's clean and accessible.

Hmm, but I'd prefer input and Add button on the same row. Let me use the grid approach for nicer UX. Actually, let me just do flex with input and button in a row and label above:

```css
#todo-form {
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin-bottom: 16px;
}
#todo-form label { align-self: flex-start; font-weight: 600; }
.row { display: flex; gap: 8px; }
```

I'd need a wrapper div for input+button. But I can only edit the given files and should keep the structure. I can add wrapper divs in HTML though — the requirement specifies the form must contain label, input, and button; it doesn't forbid other elements. But to keep it minimal, let me just use the grid approach without extra divs.

Let me use grid:
```css
#todo-form {
  display: grid;
  grid-template-columns: 1fr auto;
  grid-template-areas:
    "l l"
    "i s";
  gap: 8px;
  margin-bottom: 16px;
}
#todo-form label { grid-area: l; font-weight: 600; }
#new-todo { grid-area: i; }
#todo-form button[type="submit"] { grid-area: s; }
```

Good. Let me finalize.

Let me write the final CSS.

Actually, I realize I should double-check the delete button accessible name requirement: "Delete " followed by the todo text (e.g. "Delete Buy milk"). So for a todo with text "Buy milk", the delete button accessible name is "Delete Buy milk". My code does `"Delete " + todo.text`. Good.

And checkbox accessible name is exactly the todo text. My code does `aria-label = todo.text`. Good.

Let me also make sure the input has an accessible name via the label. label for="new-todo" and input id="new-todo". Good.

Now, let me reconsider: when I rebuild the list on every change, the checkboxes inside get rebuilt. But the `change` event listener is on listEl (delegated), so it still works after rebuild. Good.

Let me also handle the case where localStorage has items — on load, I call render() to display them. Let me call render() at the end of initialization.

Let me also think about initial state: currentFilter = "all", aria-pressed on "all" is true, others false. My HTML sets these initially, and updateFilters() will set them correctly on first render. Good.

Let me now also consider: should "Clear completed" be disabled when no completed items? I'll disable it. But then when all items are active, it's disabled. When user completes something, it becomes enabled. My updateClear handles this. But wait — when I disable the button, and the button has no accessible name issue... it has text "Clear completed". Good.

Actually, let me reconsider disabling. If disabled, it's not focusable and screen readers announce disabled. That's fine. But some testers might not like it. The requirement says "removes all completed items." If there are no completed items, removing does nothing. Disabling prevents pointless clicks. I'll disable it when no completed items. This is good UX and a11y. Let me keep it.

Hmm, but there's a subtle issue: if I disable clear-completed and then remove all completed items, it stays disabled. Fine.

Let me write everything out now.

Let me reconsider the escapeHTML function. I use textContent for the text and aria-label, which handles escaping automatically. But for the checkbox aria-label and button textContent, I pass raw strings to textContent/setAttribute, which the browser escapes. So I don't need escapeHTML. Let me remove it to keep things clean. Actually, I'll just use textContent and setAttribute which handle escaping. Good.

Wait, but for aria-label, I pass the raw text. The browser stores it as-is (unescaped in the attribute, but the value is the raw string). That's correct — the accessible name is the raw string. Good.

Let me finalize the JS.

Actually, let me reconsider the event handling for toggle. I use the `change` event on the checkbox. When checked, todo.done = true, li gets completed class. When unchecked, done = false. The requirement: "Checking the checkbox marks the item done: the `<li>` gets the class `completed`. Unchecking removes it." My render adds completed class when done. Good.

Now, one more consideration: the order of listeners. If both `change` and `click` are on listEl, and clicking a checkbox fires both click and change, my click handler only acts on `.delete` buttons, so it ignores checkboxes. And change handler acts on `.toggle`. So no conflict. Good.

Let me also make sure clicking the label or text toggles the checkbox. Since the checkbox is a sibling of the span (not wrapped in a label), clicking the text won't toggle the checkbox automatically. That's fine functionally — the checkbox is clickable. But for better UX, I could wrap them in a label. However, the requirement specifies the structure: li contains checkbox, span.text, button.delete. It doesn't say to wrap in label. So clicking text won't toggle. That's acceptable. But let me consider adding a click handler on the li (excluding the delete button and checkbox) to toggle. That would improve UX. But it might complicate. Let me add it: clicking on the li (but not on the checkbox or delete button) toggles the checkbox.

Actually, let me keep it simpler and just rely on the checkbox. But adding text-click-to-toggle is a

Time is up. Stop thinking and write the final answer now.