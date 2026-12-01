Let me build a complete todo-list app following all the requirements.

Let me think through the requirements carefully:

1. `<main>` with `<h1>`, and `<form id="todo-form">` containing `<label for="new-todo">`, `<input id="new-todo">`, and submit button "Add".

2. Submitting adds trimmed text as new item at end of `<ul id="todo-list">`, clears input. Empty/whitespace adds nothing.

3. Each `<li>` contains:
   - checkbox `<input type="checkbox" class="toggle">` with accessible name exactly the todo text
   - `<span class="text">` with todo text
   - `<button class="delete">` with accessible name "Delete " + todo text
   Checking marks item done: `<li>` gets class `completed`. Unchecking removes it. Delete removes item.

4. `<p id="count">` shows number of NOT completed items.

5. Filter buttons in `<div id="filters">`: All, Active, Completed. Exactly one has `aria-pressed="true"`. Items not matching not visible.

6. `<button id="clear-completed">Clear completed</button>` removes all completed items.

7. Persistence: save to localStorage key "todos" as JSON array of `{"text": string, "done": boolean}` in display order. On load, restore.

8. No WCAG 2 A/AA accessibility violations (colour contrast).

Let me write the files.

First, index.html:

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

Now app.js:

```javascript
(function () {
  "use strict";

  const STORAGE_KEY = "todos";

  const form = document.getElementById("todo-form");
  const input = document.getElementById("new-todo");
  const list = document.getElementById("todo-list");
  const countEl = document.getElementById("count");
  const filtersEl = document.getElementById("filters");
  const clearBtn = document.getElementById("clear-completed");

  // Filter buttons
  const filterButtons = {
    all: filtersEl.querySelector('[data-filter="all"]'),
    active: filtersEl.querySelector('[data-filter="active"]'),
    completed: filtersEl.querySelector('[data-filter="completed"]'),
  };

  let todos = load();
  let currentFilter = "all";

  function load() {
    try {
      const raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return [];
      const parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return [];
      return parsed
        .filter((t) => t && typeof t.text === "string" && t.text.trim() !== "")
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
    for (const key of Object.keys(filterButtons)) {
      filterButtons[key].setAttribute("aria-pressed", key === filter ? "true" : "false");
    }
    render();
  }

  function escapeHtml(text) {
    const div = document.createElement("div");
    div.textContent = text;
    return div.innerHTML;
  }

  function render() {
    // Build list items
    list.textContent = "";

    todos.forEach((todo, index) => {
      const li = document.createElement("li");
      if (todo.done) li.classList.add("completed");

      // Filter visibility
      let visible = true;
      if (currentFilter === "active" && todo.done) visible = false;
      if (currentFilter === "completed" && !todo.done) visible = false;

      const checkbox = document.createElement("input");
      checkbox.type = "checkbox";
      checkbox.className = "toggle";
      checkbox.checked = todo.done;
      checkbox.setAttribute("aria-label", todo.text);
      checkbox.addEventListener("change", () => toggleTodo(index, checkbox.checked));

      const span = document.createElement("span");
      span.className = "text";
      span.textContent = todo.text;

      const deleteBtn = document.createElement("button");
      deleteBtn.className = "delete";
      deleteBtn.textContent = "Delete";
      deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
      deleteBtn.addEventListener("click", () => deleteTodo(index));

      li.append(checkbox, span, deleteBtn);

      if (visible) {
        list.appendChild(li);
      } else {
        // Append but hidden
        li.style.display = "none";
        list.appendChild(li);
      }
    });

    // Count
    const remaining = todos.filter((t) => !t.done).length;
    if (remaining === 1) {
      countEl.textContent = "1 item left";
    } else {
      countEl.textContent = remaining + " items left";
    }

    // Clear completed visibility
    const hasCompleted = todos.some((t) => t.done);
    clearBtn.style.display = hasCompleted ? "" : "none";
  }

  form.addEventListener("submit", (e) => {
    e.preventDefault();
    const text = input.value.trim();
    if (!text) return;
    addTodo(text);
    input.value = "";
    input.focus();
  });

  filtersEl.addEventListener("click", (e) => {
    const btn = e.target.closest("button");
    if (!btn) return;
    const filter = btn.getAttribute("data-filter");
    if (filter && filterButtons[filter]) {
      setFilter(filter);
    }
  });

  clearBtn.addEventListener("click", clearCompleted);

  render();
})();
```

Wait, I need to double-check the filter visibility logic. The requirement says "Items not matching the current filter are not visible." I could either not append them or append with display:none. Appending with display:none keeps them in DOM but hidden. That's fine. Actually, either approach works. Let me keep them in DOM but hidden with CSS.

Actually, let me reconsider — I'll handle visibility in CSS using a class or just set display. Let me use a data approach. Actually the simplest is to set `li.hidden = true` or use a class. Let me use a class `hidden` and style it.

Hmm, but there's a subtle issue: when I filter, I re-render the whole list. That means the checkboxes get recreated each time. That's fine functionally. But focus might be lost. That's acceptable.

Actually, let me reconsider the approach. Re-rendering everything on each change is simplest and correct. Let me make sure the checkbox state is set correctly.

Let me reconsider the count element. Requirement 4: `<p id="count">` always shows the number of NOT completed items: "0 items left", "1 item left", "2 items left". Good.

Requirement 5: filter buttons. Exactly one has aria-pressed="true". Start "all". Good.

Requirement 7: localStorage key "todos", JSON array of {"text", "done"}. Display order. Good.

Now let me think about accessibility and contrast.

Color contrast WCAG 2 AA requires:
- Normal text: 4.5:1
- Large text (18px bold or 24px): 3:1
- UI components / graphical objects: 3:1
- Non-text contrast: 3:1

Let me pick colors with good contrast.

Background: I'll use a light background. Let me use a clean, accessible palette.

Let me think:
- Body background: #f5f5f5 (light gray) — but text needs contrast against it.
- Container background: #ffffff white.
- Text color: #1a1a1a or #222 (very dark) for high contrast.
- Heading: dark.
- Button: dark background with light text.

Let me be careful. Let me use:
- Body bg: #eef1f4 (light)
- Card bg: #ffffff
- Primary text: #1b1b1b (contrast on white: very high)
- Accent/button: #0b5cad (blue) with white text. Contrast of #0b5cad on white: Let me estimate. #0b5cad = rgb(11, 92, 173). Relative luminance... 

Actually let me just pick safe dark colors.

For buttons, use a dark navy: #0a3d62 or darker. Let me compute contrast for #0a3d62 (rgb 10, 61, 98) on white.

Luminance: 
R: 10/255 = 0.0392 -> ((0.0392+0.055)/1.055)^2.4 = (0.0893)^2.4. Hmm let me just estimate contrast ratio.

Actually, a common accessible blue for buttons on white is #005a9c or #1565c0. Let me use #0b4f9c.

Hmm, let me just use a very safe dark color to guarantee contrast. I'll use:
- Button background: #0b3d58 (dark teal/blue) — rgb(11, 61, 88)
- Button text: #ffffff

Let me compute contrast of rgb(11, 61, 88) on white.

Convert to sRGB linear:
R: 11/255 = 0.04314; linear: ((0.04314+0.055)/1.055)^2.4 = (0.09287)^2.4
Let me compute: ln(0.09287) = -2.3768; *2.4 = -5.704; exp = 0.003336.
G: 61/255 = 0.23922; linear: ((0.23922+0.055)/1.055)^2.4 = (0.27888)^2.4
ln(0.27888) = -1.2768; *2.4 = -3.064; exp = 0.04666.
B: 88/255 = 0.34510; linear: ((0.34510+0.055)/1.055)^2.4 = (0.37924)^2.4
ln(0.37924) = -0.9696; *2.4 = -2.327; exp = 0.09760.

L = 0.2126*0.003336 + 0.7152*0.04666 + 0.0722*0.09760
= 0.000709 + 0.03337 + 0.007046
= 0.04113

White L = 1.0
Contrast = (1.0 + 0.05) / (0.04113 + 0.05) = 1.05 / 0.09113 = 11.5:1. 

So #0b3d58 gives ~11.5:1 on white. Great, that's AAA.

For text on white, use #1a1a1a:
R=G=B=26/255 = 0.10196; linear: ((0.10196+0.055)/1.055)^2.4 = (0.14878)^2.4
ln(0.14878) = -1.905; *2.4 = -4.572; exp = 0.01034.
L = 0.01034 (since equal).
Contrast on white = 1.05 / (0.01034 + 0.05) = 1.05/0.06034 = 17.4:1. 

Now for the checkbox and delete button text.

Delete button: white background with dark red text? Let me use red text #b3261e on white. But need contrast 4.5:1.
#b3261e = rgb(179, 38, 30).
R: 179/255 = 0.70196; linear: ((0.70196+0.055)/1.055)^2.4 = (0.7175)^2.4
ln(0.7175) = -0.3319; *2.4 = -0.7966; exp = 0.4509.
G: 38/255 = 0.14902; linear: ((0.14902+0.055)/1.055)^2.4 = (0.19338)^2.4
ln(0.19338) = -1.6438; *2.4 = -3.945; exp = 0.01936.
B: 30/255 = 0.11765; linear: ((0.11765+0.055)/1.055)^2.4 = (0.16460)^2.4
ln(0.16460) = -1.804; *2.4 = -4.330; exp = 0.01317.
L = 0.2126*0.4509 + 0.7152*0.01936 + 0.0722*0.01317
= 0.09586 + 0.01385 + 0.000951
= 0.11066
Contrast on white = 1.05/(0.11066+0.05) = 1.05/0.16066 = 6.53:1. 

So #b3261e works for delete text on white (4.5:1). But let me make it a bit darker for safety, maybe #a01810 or keep #b3261e. Let me use #b3261e, it's fine.

Actually, for the delete button, I want it to look like a button. Let me give it a border and padding. White bg, #b3261e text, border #b3261e.

For hover states, need to keep contrast. Hover darker red.

For the filter buttons: active state with aria-pressed. Let me make filter buttons with a border, and active one filled.

Let me design filter buttons:
- Default: white bg, dark text #1a1a1a, border #0b3d58.
- Active (aria-pressed=true): bg #0b3d58, text white, border #0b3d58.

For the count text: #1a1a1a on white. Good.

For placeholder text: needs 4.5:1 too. Use #4a4a4a or so. Let me use #555.

Let me compute #555 = rgb(85). 
85/255 = 0.33333; linear: ((0.33333+0.055)/1.055)^2.4 = (0.3681)^2.4
ln(0.3681) = -0.9994; *2.4 = -2.3986; exp = 0.09086.
L = 0.09086.
Contrast on white = 1.05/(0.09086+0.05) = 1.05/0.14086 = 7.46:1. Good for placeholder.

Now, the checkbox: default border. When checked, fill. The checkbox needs a visible focus outline for accessibility (focus-visible).

Let me add :focus-visible styles.

Let me also make sure the label is associated correctly (for="new-todo" and id="new-todo").

Let me also add an accessible name for the checkbox. The requirement says accessible name is exactly the todo text. I'll use aria-label. But wait — there's a subtlety. If I use aria-label on the checkbox, that's the accessible name. Good.

Actually, for checkboxes, a common accessible pattern is to have aria-label. Let me use that.

But there's a concern: if two todos have the same text, the aria-labels would be identical. That's fine for accessibility (accessible names don't need to be unique).

Now, let me also think about the delete button accessible name: "Delete " + text. Using aria-label.

Let me also consider: the checkbox and delete button need focus styles.

Let me also handle the case where the todo text might contain characters that need escaping. I use textContent which handles it.

Now let me also think about whether to keep hidden items in DOM. I'll set a class and CSS display:none.

Let me refine the render to add class "hidden" for non-matching.

Actually, I realize there might be an issue with re-rendering and focus. When filtering, focus is lost but that's acceptable. When toggling/deleting, the list re-renders. The input focus isn't in the list so no issue.

One concern: when I re-render on every change, the checkboxes are recreated. The event listeners are attached fresh. Good.

Let me also make sure the "items left" uses remaining count.

Let me also add `aria-live` maybe for count? Not required but nice. I'll add aria-live="polite" to count. Actually, let me add it for better UX but it's optional. The requirement doesn't ask for it but it doesn't hurt. Let me add `aria-live="polite"`.

Hmm, but I should be careful not to over-engineer. Let me keep it clean.

Let me also reconsider: requirement says "A `<main>` with an `<h1>`". I have that.

Let me write the final CSS.

```css
:root {
  --bg: #eef1f4;
  --card: #ffffff;
  --text: #1a1a1a;
  --muted: #555555;
  --accent: #0b3d58;
  --accent-text: #ffffff;
  --danger: #b3261e;
  --danger-hover: #8f1d16;
  --border: #c7ced4;
  --focus: #0b5cad;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  min-height: 100vh;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
  display: flex;
  justify-content: center;
  padding: 2rem 1rem;
}

main {
  width: 100%;
  max-width: 480px;
  background: var(--card);
  border-radius: 12px;
  box-shadow: 0 4px 20px rgba(0, 0, 0, 0.12);
  padding: 1.75rem;
}

h1 {
  margin: 0 0 1.25rem;
  font-size: 2rem;
  text-align: center;
  letter-spacing: 0.08em;
}

#todo-form {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1.25rem;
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
  padding: 0.7rem 0.8rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 8px;
}

#new-todo::placeholder {
  color: var(--muted);
}

#new-todo:focus {
  outline: none;
  border-color: var(--focus);
  box-shadow: 0 0 0 3px rgba(11, 92, 172, 0.35);
}

#todo-form button {
  padding: 0.7rem 1.2rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--accent-text);
  background: var(--accent);
  border: 2px solid transparent;
  border-radius: 8px;
  cursor: pointer;
}

#todo-form button:hover {
  background: #083147;
}

#todo-form button:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#todo-list {
  list-style: none;
  margin: 0 0 1rem;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 0.4rem;
}

#todo-list li {
  display: flex;
  align-items: center;
  gap: 0.7rem;
  padding: 0.5rem 0.4rem;
  border-bottom: 1px solid var(--border);
}

#todo-list li.hidden {
  display: none;
}

.toggle {
  width: 1.25rem;
  height: 1.25rem;
  flex: 0 0 auto;
  cursor: pointer;
  accent-color: var(--accent);
}

.toggle:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

.text {
  flex: 1;
  min-width: 0;
  word-break: break-word;
}

li.completed .text {
  text-decoration: line-through;
  color: var(--muted);
}

.delete {
  flex: 0 0 auto;
  padding: 0.35rem 0.6rem;
  font-size: 0.9rem;
  font-weight: 600;
  color: var(--danger);
  background: #fff;
  border: 2px solid var(--danger);
  border-radius: 6px;
  cursor: pointer;
}

.delete:hover {
  background: var(--danger);
  color: #fff;
}

.delete:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#count {
  margin: 0 0 1rem;
  font-size: 0.95rem;
  color: var(--text);
}

#filters {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

#filters button {
  flex: 1;
  padding: 0.6rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--accent);
  border-radius: 8px;
  cursor: pointer;
}

#filters button[aria-pressed="true"] {
  background: var(--accent);
  color: var(--accent-text);
}

#filters button:hover {
  background: #e8f0f5;
}

#filters button[aria-pressed="true"]:hover {
  background: #083147;
}

#filters button:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#clear-completed {
  width: 100%;
  padding: 0.65rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--accent);
  background: #fff;
  border: 2px solid var(--accent);
  border-radius: 8px;
  cursor: pointer;
}

#clear-completed:hover {
  background: #e8f0f5;
}

#clear-completed:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}
```

Wait, I need to double check the filter button hover contrast. Default filter button: white bg, #1a1a1a text. #1a1a1a on white = 17.4:1. Good. Hover bg #e8f0f5 with #1a1a1a text. Let me check contrast of #e8f0f5.
#e8f0f5 = rgb(232, 240, 245).
R: 232/255 = 0.90980; linear: ((0.90980+0.055)/1.055)^2.4 = (0.9145)^2.4
ln(0.9145) = -0.0894; *2.4 = -0.2146; exp = 0.8069.
G: 240/255 = 0.94118; linear: ((0.94118+0.055)/1.055)^2.4 = (0.94427)^2.4
ln(0.94427) = -0.05734; *2.4 = -0.1376; exp = 0.8715.
B: 245/255 = 0.96078; linear: ((0.96078+0.055)/1.055)^2.4 = (0.96283)^2.4
ln(0.96283) = -0.03792; *2.4 = -0.0910; exp = 0.9130.
L = 0.2126*0.8069 + 0.7152*0.8715 + 0.0722*0.9130
= 0.17155 + 0.62330 + 0.06592
= 0.86077
Contrast with #1a1a1a (L=0.01034): (0.86077+0.05)/(0.01034+0.05) = 0.91077/0.06034 = 15.09:1. Good.

Active filter button: #0b3d58 bg, white text = 11.5:1. Good.

Delete button: white bg, #b3261e text = 6.53:1. Good. Hover: #b3261e bg, white text = 11.5:1. Good.

Clear completed button: white bg, #0b3d58 text = 11.5:1. Hover #e8f0f5 bg, #0b3d58 text. Contrast of #0b3d58 on #e8f0f5:
(0.86077+0.05)/(0.04113+0.05) = 0.91077/0.09113 = 9.99:1. Good.

Input border #c7ced4. Focus ring uses accent. The input text #1a1a1a on white. Good.

Now, one concern: the label is visually hidden (sr-only). That's a standard accessible pattern. The input has an associated label via for/id. Good. But visually hidden labels are fine for accessibility.

Actually, let me reconsider — should I visually hide the label? It's a common pattern and fully accessible. Yes.

Now the checkbox accessible name: aria-label = todo text. Good.

Let me double check requirement 3 again:
- checkbox input type checkbox class toggle, accessible name = todo text. ✓
- span class text with todo text. ✓
- button class delete, accessible name "Delete " + text. ✓
- Checking marks done: li gets class completed. ✓ (I add "completed" class when todo.done)
- Unchecking removes it (removes completed class). ✓
- Delete removes item. ✓

Requirement 2: submit adds trimmed text at end, clears input, empty adds nothing. ✓

Requirement 4: count. ✓

Requirement 5: filters. ✓

Requirement 6: clear completed. ✓

Requirement 7: persistence. ✓

Requirement 8: contrast. ✓

Let me reconsider the render function's handling of hidden items. I'll add class "hidden".

Let me also make sure that when I create the li, I set the completed class based on todo.done, and hidden class based on filter.

Let me finalize.

Actually, I realize I should double check: when filter is applied and I re-render, the completed class persists on li. Good.

Also, I want to make sure the "items left" logic. remaining = todos.filter(!done).length. Good.

Let me also handle the initial aria-pressed: all=true, others=false. Done in HTML.

Now let me also think about whether the count should update reactively. Yes, render() updates it.

Let me also add `aria-live="polite"` to count for screen readers. And maybe role on filters? Not required.

Let me finalize the files.

Actually, let me reconsider one thing about the checkbox and re-rendering. Each time toggling, I re-render the entire list, which destroys and recreates all checkboxes. This is fine. But there's a subtle thing: when a checkbox is checked and I re-render, the new checkbox has checked=true. Good.

Let me also think about focus management after toggle. After toggling, focus would be on... well, the list re-renders so the checkbox that was focused is destroyed. Focus goes to body. That's a minor UX thing. To be nice, I could focus the input after operations. But it's optional. Let me focus the input after add, and maybe after other operations focus the first item's checkbox or the input. Actually, let me keep it simple and just focus input after add. For toggle/delete/filter, I'll leave focus as is. Actually to avoid focus loss jarring, let me not overthink.

Hmm, actually re-rendering and losing focus on toggle might be slightly jarring but acceptable. Let me at least keep the input focused after adding.

Let me write final files.

Wait, I want to reconsider the structure of the list rendering to avoid bugs. Let me write it cleanly.

Also I should double-check: the delete button text content is "Delete" and aria-label is "Delete " + text. The requirement says accessible name is "Delete " followed by text. So aria-label = "Delete " + todo.text. Note the space. Good.

For the checkbox, accessible name exactly the todo text. aria-label = todo.text. Good.

Let me also make sure there are no contrast issues with the heading. Heading #1a1a1a on white card. Good.

Let me also verify the body text contrast. Body bg #eef1f4, text #1a1a1a.
#eef1f4 = rgb(238, 241, 244).
R: 238/255=0.93333; linear: ((0.93333+0.055)/1.055)^2.4 = (0.9368)^2.4
ln(0.9368)=-0.0653; *2.4=-0.1567; exp=0.8549.
G: 241/255=0.94510; linear: (0.94816)^2.4
ln(0.94816)=-0.05325; *2.4=-0.1278; exp=0.8800.
B: 244/255=0.95686; linear: (0.96029)^2.4
ln(0.96029)=-0.04052; *2.4=-0.09725; exp=0.9073.
L=0.2126*0.8549+0.7152*0.8800+0.0722*0.9073
=0.18175+0.62938+0.06551
=0.87664
Contrast with #1a1a1a: (0.87664+0.05)/(0.01034+0.05)=0.92664/0.06034=15.36:1. Good.

Great. All contrasts pass.

Let me write the final answer.

Actually, let me reconsider whether to use sr-only label or a visible label. A visible label is more discoverable. But it might look less clean. The requirement just says a `<label for="new-todo">`. I'll make it sr-only to keep the clean design, which is fully accessible. Actually, let me make it visible for better UX and discoverability — it's more user-friendly. Hmm, but then the form layout changes. Let me make a visible label above or before the input.

Actually, let me put the label before the input inline with some styling. Let me do:

```
#todo-form {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}
```

And label visible. That's cleaner and more accessible (visible label).

Let me redo the form styling:

```css
#todo-form {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  margin-bottom: 1.25rem;
}

#todo-form > label {
  font-weight: 600;
  font-size: 0.95rem;
  color: var(--text);
}

#new-todo {
  padding: 0.7rem 0.8rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 8px;
}
```

The input and button in a row:
```css
.input-row {
  display: flex;
  gap: 0.5rem;
}
```

Hmm, but that requires wrapping. Let me just do column layout with label on top, then input+button row.

```html
<form id="todo-form">
  <label for="new-todo">Add a new task</label>
  <div class="input-row">
    <input id="new-todo" type="text" ...>
    <button type="submit">Add</button>
  </div>
</form>
```

That's clean. Let me use this.

Let me finalize.

Actually, I'll keep it simpler without the wrapper div and just use flex column, label, then a flex row for input+button. Let me write it.

Let me reconsider the final app.js once more for correctness.

```javascript
(function () {
  "use strict";

  const STORAGE_KEY = "todos";

  const form = document.getElementById("todo-form");
  const input = document.getElementById("new-todo");
  const list = document.getElementById("todo-list");
  const countEl = document.getElementById("count");
  const filtersEl = document.getElementById("filters");
  const clearBtn = document.getElementById("clear-completed");

  const filterButtons = {
    all: filtersEl.querySelector('button[data-filter="all"]'),
    active: filtersEl.querySelector('button[data-filter="active"]'),
    completed: filtersEl.querySelector('button[data-filter="completed"]'),
  };

  let todos = load();
  let currentFilter = "all";

  function load() {
    try {
      const raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return [];
      const parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return [];
      return parsed
        .filter(function (t) {
          return t && typeof t.text === "string" && t.text.trim() !== "";
        })
        .map(function (t) {
          return { text: t.text, done: !!t.done };
        });
    } catch (e) {
      return [];
    }
  }

  function save() {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
    } catch (e) {}
  }

  function render() {
    list.textContent = "";

    todos.forEach(function (todo, index) {
      const li = document.createElement("li");
      if (todo.done) li.classList.add("completed");

      let visible = true;
      if (currentFilter === "active" && todo.done) visible = false;
      if (currentFilter === "completed" && !todo.done) visible = false;
      if (!visible) li.classList.add("hidden");

      const checkbox = document.createElement("input");
      checkbox.type = "checkbox";
      checkbox.className = "toggle";
      checkbox.checked = todo.done;
      checkbox.setAttribute("aria-label", todo.text);
      checkbox.addEventListener("change", function () {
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
      deleteBtn.textContent = "Delete";
      deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
      deleteBtn.addEventListener("click", function () {
        todos.splice(index, 1);
        save();
        render();
      });

      li.append(checkbox, span, deleteBtn);
      list.appendChild(li);
    });

    const remaining = todos.filter(function (t) {
      return !t.done;
    }).length;
    countEl.textContent = remaining === 1 ? "1 item left" : remaining + " items left";

    const hasCompleted = todos.some(function (t) {
      return t.done;
    });
    clearBtn.style.display = hasCompleted ? "" : "none";
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    const text = input.value.trim();
    if (!text) return;
    todos.push({ text: text, done: false });
    save();
    render();
    input.value = "";
    input.focus();
  });

  filtersEl.addEventListener("click", function (e) {
    const btn = e.target.closest("button");
    if (!btn) return;
    const filter = btn.getAttribute("data-filter");
    if (filter && filterButtons[filter]) {
      currentFilter = filter;
      for (const key of Object.keys(filterButtons)) {
        filterButtons[key].setAttribute("aria-pressed", key === filter ? "true" : "false");
      }
      render();
    }
  });

  clearBtn.addEventListener("click", function () {
    todos = todos.filter(function (t) {
      return !t.done;
    });
    save();
    render();
  });

  render();
})();
```

This looks good. Let me finalize.

One more check: requirement 5 says "Items not matching the current filter are not visible." My hidden class does display:none. Good. And the count only counts not-completed regardless of filter. Good.

Let me also verify the HTML has all required elements:
- main ✓
- h1 ✓
- form#todo-form ✓
- label#new-todo (for) ✓
- input#new-todo ✓
- submit button "Add" ✓
- ul#todo-list ✓
- p#count ✓
- div#filters with 3 buttons ✓
- button#clear-completed ✓

Let me write final files.

For the count, I'll add aria-live="polite".

Let me write everything out.