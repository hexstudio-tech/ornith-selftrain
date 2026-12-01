Let me build a complete todo-list app following all the requirements.

Let me analyze the requirements carefully:

1. `<main>` with `<h1>`, `<form id="todo-form">` with `<label for="new-todo">`, `<input id="new-todo">`, submit button "Add".

2. Submitting the form adds trimmed text as new item at end of `<ul id="todo-list">` and clears input. Empty/whitespace adds nothing.

3. Each item is `<li>` containing:
   - checkbox `<input type="checkbox" class="toggle">` whose accessible name is exactly the todo text
   - `<span class="text">` with the todo text
   - `<button class="delete">` whose accessible name is "Delete " followed by the todo text
   Checking marks item done: `<li>` gets class `completed`. Unchecking removes it. Delete removes item.

4. `<p id="count">` shows number of NOT completed items: "0 items left", "1 item left", "2 items left"

5. Filter buttons inside `<div id="filters">`: `<button data-filter="all">All</button>`, `data-filter="active"`, `data-filter="completed"`. Exactly one has `aria-pressed="true"` (current filter; "all" at start), others `aria-pressed="false"`. Items not matching current filter are not visible.

6. `<button id="clear-completed">Clear completed</button>` removes all completed items.

7. Persistence: after every change, save list to localStorage under key "todos" as JSON array of `{"text": string, "done": boolean}` in display order. On page load, restore list.

8. No WCAG 2 A/AA accessibility violations (colour contrast included).

Let me write the files.

For index.html:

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

Now for the CSS. I need good color contrast (WCAG 2 AA requires at least 4.5:1 for normal text, 3:1 for large text).

Let me pick a color scheme. Dark text on light background is easiest for contrast.

Let me use:
- Background: #f5f5f5 or white
- Text: #1a1a1a (very dark, good contrast)
- Accent color for buttons: a dark blue #2563eb (good contrast on white)

Let me write clean CSS.

```css
:root {
  --bg: #f4f5f7;
  --card-bg: #ffffff;
  --text: #1a1a1a;
  --muted: #555555;
  --border: #cccccc;
  --accent: #2563eb;
  --accent-text: #ffffff;
  --danger: #b91c1c;
  --completed-text: #666666;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem 1rem;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
}

main {
  max-width: 480px;
  margin: 0 auto;
  background: var(--card-bg);
  padding: 1.5rem;
  border-radius: 8px;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.12);
}

h1 {
  margin: 0 0 1rem;
  text-align: center;
  color: var(--text);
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
  border: 1px solid var(--border);
  border-radius: 6px;
}

#new-todo:focus {
  outline: 2px solid var(--accent);
  outline-offset: 1px;
}

button {
  font: inherit;
  cursor: pointer;
}

#todo-form button[type="submit"] {
  padding: 0.6rem 1.2rem;
  font-size: 1rem;
  color: var(--accent-text);
  background: var(--accent);
  border: 1px solid var(--accent);
  border-radius: 6px;
}

#todo-form button[type="submit"]:hover {
  background: #1d4ed8;
}

#todo-form button[type="submit"]:focus {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}

#todo-list {
  list-style: none;
  margin: 0 0 1rem;
  padding: 0;
}

#todo-list li {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  padding: 0.6rem 0.25rem;
  border-bottom: 1px solid #eeeeee;
}

.toggle {
  width: 1.2rem;
  height: 1.2rem;
  flex: none;
  cursor: pointer;
}

.text {
  flex: 1;
  color: var(--text);
  word-break: break-word;
}

.delete {
  padding: 0.35rem 0.6rem;
  font-size: 0.9rem;
  color: var(--danger);
  background: #fff;
  border: 1px solid var(--danger);
  border-radius: 6px;
}

.delete:hover {
  background: #fef2f2;
}

.delete:focus {
  outline: 2px solid var(--danger);
  outline-offset: 2px;
}

li.completed .text {
  color: var(--completed-text);
  text-decoration: line-through;
}

#count {
  margin: 0 0 1rem;
  color: var(--muted);
  font-size: 0.95rem;
}

#filters {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

#filters button {
  padding: 0.45rem 0.9rem;
  font-size: 0.95rem;
  color: var(--text);
  background: #fff;
  border: 1px solid var(--border);
  border-radius: 6px;
}

#filters button:hover {
  background: #f0f0f0;
}

#filters button:focus {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}

#filters button[aria-pressed="true"] {
  color: var(--accent-text);
  background: var(--accent);
  border-color: var(--accent);
}

#clear-completed {
  width: 100%;
  padding: 0.6rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 1px solid var(--border);
  border-radius: 6px;
}

#clear-completed:hover {
  background: #f0f0f0;
}

#clear-completed:focus {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}

li[hidden] {
  display: none;
}
```

Wait, I need to think about the filter visibility. The requirement says "Items not matching the current filter are not visible." I'll use the `hidden` attribute on `<li>` elements. That's accessible because hidden elements are removed from the accessibility tree.

But wait, I should use `hidden` attribute rather than a class for hiding, so the elements are truly removed from accessibility tree. Let me use the `hidden` attribute.

Let me reconsider the color contrast:
- #1a1a1a on #ffffff: very high contrast. Good.
- #555555 on #ffffff: contrast ratio ~ 7:1. Good.
- #666666 on #ffffff: contrast ratio ~ 5.7:1. Good.
- #2563eb on #ffffff: contrast ratio ~ 5.9:1. Good (for white text on it, need to check: #ffffff on #2563eb). Let me check. #2563eb is a medium blue. White text on it... contrast ratio is about 3.9:1. Hmm, that might not meet 4.5:1 for normal text.

Let me compute. #2563eb = rgb(37, 99, 235). 
Relative luminance:
- R: 37/255 = 0.1451 -> ((0.1451+0.055)/1.055)^2.4 = (0.1906/1.055)^2.4 = (0.1807)^2.4. Let me compute: ln(0.1807) = -1.711, *2.4 = -4.106, exp = 0.0165.
- G: 99/255 = 0.3882 -> ((0.3882+0.055)/1.055)^2.4 = (0.4432/1.055)^2.4 = (0.4201)^2.4. ln(0.4201) = -0.8674, *2.4 = -2.082, exp = 0.1247.
- B: 235/255 = 0.9216 -> ((0.9216+0.055)/1.055)^2.4 = (0.9766/1.055)^2.4 = (0.9257)^2.4. ln(0.9257) = -0.0772, *2.4 = -0.1853, exp = 0.8309.
L = 0.2126*0.0165 + 0.7152*0.1247 + 0.0722*0.8309 = 0.0035 + 0.08918 + 0.05999 = 0.1527.

White luminance = 1.0.
Contrast = (1.0 + 0.05) / (0.1527 + 0.05) = 1.05 / 0.2027 = 5.18. 

So #ffffff on #2563eb is 5.18:1. Good, meets AA.

Now for the delete button: #b91c1c (dark red) on #ffffff. 
- R: 185/255 = 0.7255 -> ((0.7255+0.055)/1.055)^2.4 = (0.7805/1.055)^2.4 = (0.7398)^2.4. ln(0.7398) = -0.3014, *2.4 = -0.7234, exp = 0.4852.
- G: 28/255 = 0.1098 -> ((0.1098+0.055)/1.055)^2.4 = (0.1648/1.055)^2.4 = (0.1562)^2.4. ln(0.1562) = -1.857, *2.4 = -4.457, exp = 0.0116.
- B: 28/255 = 0.1098 -> same = 0.0116.
L = 0.2126*0.0116 + 0.7152*0.0116 + 0.0722*0.0116 = (0.2126+0.7152+0.0722)*0.0116 = 0.9999*0.0116 = 0.0116.
Contrast of white on #b91c1c = 1.05/(0.0116+0.05) = 1.05/0.0616 = 17.05. But I'm using #b91c1c text on white background, so contrast = (0.0616+0.05)/(0+0.05)... wait, background is white (L=1) and text is #b91c1c (L=0.0116).
Contrast = (1.0+0.05)/(0.0116+0.05) = 1.05/0.0616 = 17.05. 

Now the border colors: #cccccc. That's just a border, not text. But let me make sure text on it isn't an issue. Actually borders don't need contrast for text, but let me be careful.

Let me also double check #666666 for completed text on white:
- #666666 = rgb(102,102,102). 
- 102/255 = 0.4 -> ((0.4+0.055)/1.055)^2.4 = (0.455/1.055)^2.4 = (0.4313)^2.4. ln(0.4313) = -0.841, *2.4 = -2.018, exp = 0.1329.
- Same for all channels. L = 0.1329.
Contrast = (1.05)/(0.1329+0.05) = 1.05/0.1829 = 5.74. Good.

Now the muted #555555:
- 0.55... 85/255 = 0.3333 -> ((0.3333+0.055)/1.055)^2.4 = (0.3883/1.055)^2.4 = (0.3681)^2.4. ln(0.3681) = -0.9994, *2.4 = -2.398, exp = 0.0909.
L = 0.0909.
Contrast = 1.05/(0.0909+0.05) = 1.05/0.1409 = 7.45. Good.

Now let me think about the focus outline colors. When a button has aria-pressed=true, it's blue with white text. The focus outline is #2563eb (same as background). That might make the focus outline invisible on the active button. Let me use a darker focus outline for that case, or use a different approach.

Actually, for focus visibility, I should ensure the outline is visible. For the active filter button (blue bg), a blue outline won't show. Let me make the focus outline white or a darker shade for that button. Actually, let me use a black/darker outline offset approach.

Hmm, let me simplify. Let me use outline-offset to create separation, and use a color that contrasts. For the active button, I could set a specific focus style.

Actually, a cleaner approach: use a dark outline (#1a1a1a) for focus, with offset. On the blue button, dark outline shows. On white buttons, dark outline shows. That works for all.

But wait, for the text input with white background, dark outline shows. Good.

Let me use outline color #1a1a1a for focus with offset. Actually, let me reconsider - a common accessible pattern is a 2px outline with offset. Let me use a consistent dark focus ring.

Actually, let me keep the accent focus but add offset so it's visible even on accent buttons. Hmm, but same color won't show. Let me just use a dark outline for everything to be safe.

Let me reconsider. I'll use:
```css
:focus-visible {
  outline: 2px solid #1a1a1a;
  outline-offset: 2px;
}
```

Wait but that would apply a dark outline to the checkbox too. That's fine, actually. Let me use :focus-visible for cleaner behavior. Actually, let me be explicit.

Let me use :focus-visible globally. That's cleaner and modern.

Actually, let me reconsider whether to use :focus-visible or :focus. :focus-visible is preferred because it only shows focus for keyboard users, not mouse. But some testing environments might want :focus. Let me use :focus-visible as it's the modern best practice.

Hmm, but the checkbox input with a dark outline - that's fine.

Let me finalize CSS with :focus-visible.

Now for app.js:

```js
(function () {
  "use strict";

  const STORAGE_KEY = "todos";

  const form = document.getElementById("todo-form");
  const input = document.getElementById("new-todo");
  const list = document.getElementById("todo-list");
  const countEl = document.getElementById("count");
  const filters = document.getElementById("filters");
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
        .filter((t) => t && typeof t.text === "string" && t.text.length > 0)
        .map((t) => ({ text: t.text, done: !!t.done }));
    } catch (e) {
      return [];
    }
  }

  function save() {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
  }

  function addItem(text) {
    const todo = { text: text, done: false };
    todos.push(todo);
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
    render();
  }

  function render() {
    // rebuild list
    list.innerHTML = "";
    todos.forEach((todo, index) => {
      const li = document.createElement("li");
      if (todo.done) li.classList.add("completed");

      const checkbox = document.createElement("input");
      checkbox.type = "checkbox";
      checkbox.className = "toggle";
      checkbox.checked = todo.done;
      checkbox.setAttribute("aria-label", todo.text);

      const span = document.createElement("span");
      span.className = "text";
      span.textContent = todo.text;

      const del = document.createElement("button");
      del.className = "delete";
      del.type = "button";
      del.textContent = "Delete ";
      // accessible name: "Delete " + text
      del.setAttribute("aria-label", "Delete " + todo.text);

      checkbox.addEventListener("change", function () {
        toggleTodo(index, checkbox.checked);
      });
      del.addEventListener("click", function () {
        deleteTodo(index);
      });

      li.append(checkbox, span, del);
      list.append(li);
    });

    // filter visibility
    list.querySelectorAll("li").forEach((li) => {
      const done = li.querySelector(".toggle").checked;
      const show =
        currentFilter === "all" ||
        (currentFilter === "active" && !done) ||
        (currentFilter === "completed" && done);
      li.hidden = !show;
    });

    // count
    const remaining = todos.filter((t) => !t.done).length;
    countEl.textContent =
      remaining === 1 ? "1 item left" : remaining + " items left";

    // filters aria-pressed
    filters.querySelectorAll("button").forEach((btn) => {
      const f = btn.getAttribute("data-filter");
      btn.setAttribute("aria-pressed", f === currentFilter ? "true" : "false");
    });
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    const text = input.value.trim();
    if (!text) return;
    addItem(text);
    input.value = "";
    input.focus();
  });

  filters.addEventListener("click", function (e) {
    const btn = e.target.closest("button");
    if (!btn) return;
    setFilter(btn.getAttribute("data-filter"));
  });

  clearBtn.addEventListener("click", clearCompleted);

  render();
})();
```

Wait, there's a subtlety. The requirement says "a `<span class="text">` with the todo text" and "a `<button class="delete">` whose accessible name is 'Delete ' followed by the todo text". 

For the button, I set textContent = "Delete " and aria-label = "Delete " + text. Actually, since I put "Delete " as textContent, the accessible name would already be "Delete " + text (from the text content). But to be explicit and safe, I'll set aria-label. Actually, having both textContent "Delete " and then the text... wait, if I set textContent to "Delete " only, then the visible text is "Delete ". The accessible name comes from the text content = "Delete ". But the requirement wants the accessible name to be "Delete " + todo text. 

Hmm, should the button also display the todo text visibly? The requirement says "whose accessible name is 'Delete ' followed by the todo text (e.g. 'Delete Buy milk')". It doesn't explicitly say the visible text must include the todo text, but the example "Delete Buy milk" suggests it's visible. Let me make the button textContent = "Delete " + text so both visible text and accessible name match. That's cleanest.

Actually, let me set textContent = "Delete " + todo.text. Then the accessible name is automatically "Delete " + text. I don't strictly need aria-label, but it doesn't hurt to be explicit. Actually, if I set textContent, the accessible name is derived from it, so it will be correct. Let me just use textContent and not add aria-label to avoid redundancy. But wait — what if there's trailing space issues? textContent = "Delete " + text. If text = "Buy milk", then "Delete Buy milk". Good.

Let me reconsider: the requirement says accessible name is "Delete " followed by todo text. With textContent "Delete " + text, accessible name = "Delete " + text. 

Let me use textContent only. Cleaner.

Actually, I realize I should double check: for the checkbox, accessible name must be "exactly the todo text". I use aria-label = todo.text. Good. But note: if the todo text contains special characters, aria-label handles it fine since it's set via attribute.

Now, one concern: I'm rebuilding the entire list on every change. This loses focus but that's fine for a todo app. Actually, rebuilding on toggle could move focus. But since we're not focusing on checkboxes specifically, it's okay. However, when clicking delete, focus moves to body. That's acceptable.

Actually, there's a subtle issue: when I rebuild the list after toggle, the checkbox that was just checked gets a new DOM element. That's fine.

Let me reconsider the "hidden" attribute approach for filtering. Using `li.hidden = true` removes it from the accessibility tree and visually. Good. This satisfies "Items not matching the current filter are not visible."

Now let me reconsider the count. "shows the number of NOT completed items". So remaining = todos not done. Good.

Let me also make sure the form label is properly associated. `<label for="new-todo">` and `<input id="new-todo">`. Good. I visually hid the label but it's still in the DOM and associated, providing an accessible name for the input. That's an acceptable pattern (visually hidden label). Alternatively, I could show it. Let me keep it visually hidden but accessible. Actually, to be safe and simple, maybe I'll show the label inline. But the form is a flex row with input and button. A visible label before the input would work. Let me make it visible to be safe and clear.

Actually, let me show the label. It's simpler and clearly accessible. Let me adjust the form layout:

```html
<form id="todo-form">
  <label for="new-todo">New todo</label>
  <input id="new-todo" type="text">
  <button type="submit">Add</button>
</form>
```

And CSS:
```css
#todo-form {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
  align-items: center;
}
#todo-form label {
  font-weight: 600;
  color: var(--text);
}
#new-todo {
  flex: 1 1 12rem;
  ...
}
```

Hmm, but with label visible, the layout is label, input, button. That's fine.

Actually, I worry about the label taking space. Let me keep it simple. Let me use the visually-hidden label approach actually, since it's a common, clean pattern and definitely accessible. Both work. Let me go with visible label for maximum clarity and simplicity. Actually, visually-hidden is more common for todo apps (like the classic todos.com). But visible is fine too.

Let me go with visible label to keep it simple and unambiguous.

Wait, but I want good contrast on the label text. #1a1a1a on white. Good.

Let me reconsider the whole CSS once more and finalize.

Let me also think about whether the checkbox needs a specific accessible name. The requirement: checkbox accessible name is exactly the todo text. I use aria-label. Good.

Now, one more thing: the `<h1>`. Requirement 1 says "A `<main>` with an `<h1>`". Content of h1 not specified. I'll use "TODO".

Let me also add a heading. Good.

Let me reconsider accessibility of filter buttons. They use aria-pressed which is appropriate for toggle buttons. Good. They have visible text All/Active/Completed. Good.

Now, the count paragraph: I should perhaps give it role or it's just a paragraph. It's fine as a paragraph. Actually, maybe add a label or it's fine. The requirement just says `<p id="count">`.

Let me also think: should the "items left" count be announced? It's a paragraph, it will be part of the page. Good enough.

Let me finalize all files.

Actually, let me reconsider the focus visibility on checkboxes. With global :focus-visible, checkboxes will get a dark outline. Good.

Let me reconsider: I used `el.append(...)` which is fine in modern browsers. And `el.closest` for filter buttons. Fine.

Let me also handle the case where localStorage has data but I want to preserve display order. I map in order. Good.

Let me reconsider the `render()` being called at the end after event listeners are set up. Good.

One concern: when I rebuild the list inside render(), and I have event listeners on the checkboxes. Since I rebuild fresh each time, listeners are attached to new elements. Good. No stale listeners.

Let me also double-check: after submit, I clear input and focus it. Good UX.

Now let me also reconsider: the requirement says "Submitting the form adds the trimmed text as a new item at the end of `<ul>`". Since I push to todos array and rebuild, new item is at end. Good.

Let me write the final files.

Actually, let me reconsider the CSS for the delete button hover background #fef2f2 - that's very light red, fine.

Let me also ensure the completed text line-through doesn't hurt contrast. #666666 with line-through on white. Contrast 5.74. Good.

Let me reconsider whether I need `min-width` on the delete button so it doesn't collapse. It has padding, so it'll be a reasonable width. Fine.

Let me also add `type="button"` to delete buttons to prevent any form submission issues (they're inside main but not inside the form, so no submit risk, but good practice).

Let me also reconsider: the clear-completed button - should it be disabled when no completed items? Not required. I'll leave it always enabled. Actually, it might be nice but not required. Leave as is.

Let me write final.

Actually, I realize there might be an issue with `el.append(checkbox, span, del)` - append is supported. Fine.

Let me also reconsider: I want the checkbox to be first in DOM order so keyboard tab order is checkbox, then delete. Good.

Let me finalize.

Let me reconsider the h1 - I'll keep "TODO".

Let me write out all three files cleanly.

For the CSS, let me make sure I include a reset for button font. I have `button { font: inherit; cursor: pointer; }`. Good.

Let me also make the body background and card. Done.

Let me reconsider: should I add `lang`? Already there.

Let me write final files.

Actually, let me reconsider the focus outline color choice. I'll use a single global :focus-visible rule with a dark color and offset. But for the active filter button (blue background), dark outline with offset shows well. For white buttons, dark outline shows. For the input, dark outline shows. Good.

But wait, there's a subtlety with :focus-visible and the offset creating a box. That's fine and accessible.

Let me finalize.

Let me reconsider one thing about the label being visually hidden vs visible. I'll go visible. Final form:

```html
<form id="todo-form">
  <label for="new-todo">New todo</label>
  <input id="new-todo" type="text" autocomplete="off">
  <button type="submit">Add</button>
</form>
```

CSS for form:
```css
#todo-form {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem 0.75rem;
  align-items: center;
  margin-bottom: 1rem;
}
#todo-form label {
  font-weight: 600;
  color: var(--text);
}
#new-todo {
  flex: 1 1 14rem;
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 1px solid var(--border);
  border-radius: 6px;
}
```

Good.

Now let me write everything out.

Let me double check the count text format: "0 items left", "1 item left", "2 items left". My code:
```js
countEl.textContent = remaining === 1 ? "1 item left" : remaining + " items left";
```
For 0: "0 items left". For 1: "1 item left". For 2: "2 items left". Good.

Now finalize.

Let me reconsider whether to use `aria-label` on delete button or rely on text. I'll set textContent = "Delete " + todo.text. The accessible name = text content = "Delete " + text. That matches requirement. I won't add redundant aria-label. Actually, wait, let me reconsider - is there any risk the accessible name includes extra whitespace? textContent "Delete " + "Buy milk" = "Delete Buy milk". Accessible name computed from text content collapses? Actually for buttons, the accessible name from text content is the concatenation. "Delete Buy milk". Good.

Hmm, but actually, let me reconsider: the requirement example is "Delete Buy milk" with single space. "Delete " + "Buy milk" = "Delete Buy milk". 

Let me finalize all files now.

Let me reconsider the JS structure once more and make it clean. I'll write it.

I think everything is good. Let me write the final answer.

Actually, one more accessibility consideration: the `<main>` should have the heading. I have h1 inside main. Good.

Also, I should make sure there's only one h1. Yes.

Let me also add a bit of padding/margin for the list items spacing. Done.

Let me write final.

For robustness in load(), I filter out invalid entries. Good.

Final answer below.