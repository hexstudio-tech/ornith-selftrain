Let me build a complete todo-list app according to the requirements. Let me carefully go through each requirement.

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

Let me think about the structure.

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

Wait, I need to think about the "Add" button. The requirement says "a submit button 'Add'". So the button text is "Add" and it's a submit button. Good.

Now for the accessible name of the checkbox. The checkbox needs accessible name exactly the todo text. I can use `aria-label` on the checkbox, or wrap it in a label. Using `aria-label` is simplest and gives exactly the text. But wait — if I use `aria-label`, it overrides any nested content. Since the input has no content, `aria-label` with the todo text works. Actually, let me think. The accessible name computation: if `aria-label` is present and non-empty, it's used. So `<input type="checkbox" class="toggle" aria-label="Buy milk">`. Good.

Actually, an alternative is to use a `<label>` wrapping. But then the label text would be the accessible name. But the requirement wants specific structure. Let me use `aria-label` for the checkbox and `aria-label` for the delete button. Actually, wait, for the delete button, the accessible name should be "Delete " followed by the todo text. If I put "Delete" as text content and add aria-label "Delete Buy milk", that works but is redundant. Alternatively, I could just put the text content "Delete Buy milk" directly. But the requirement says the accessible name is "Delete " followed by the todo text. Let me just put the button text as "Delete " + text. Actually, let me use aria-label to be explicit and match exactly. Hmm, but if I put text content in the button like "Delete", the visible text would be "Delete". That's fine. Let me think about what's cleanest.

Actually, for the delete button, I'll set visible text to "Delete" and use aria-label "Delete " + text. Wait, but then there might be a double announcement. No, aria-label overrides visible text for accessible name. But the visible text still shows "Delete". That's fine.

Hmm, but actually, let me reconsider. Maybe simpler to just have the button text be the full "Delete Buy milk". But then it's less clean. Let me use aria-label approach for both to be safe and match exactly.

Actually, let me reconsider the checkbox. Using aria-label:
```html
<input type="checkbox" class="toggle" aria-label="Buy milk">
```
This gives accessible name "Buy milk". 

For delete button:
```html
<button class="delete" aria-label="Delete Buy milk">Delete</button>
```
Accessible name "Delete Buy milk", visible text "Delete". 

Now, let me think about the JavaScript logic.

State: array of {text, done}.

Functions:
- `save()`: save state to localStorage.
- `render()`: rebuild the DOM based on state and current filter.
- `updateCount()`: update the count.
- `setFilter(filter)`: set current filter and update aria-pressed.

Let me think about whether to rebuild the whole list each time or manipulate DOM. Rebuilding is simpler and less error-prone. Let me rebuild.

```javascript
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
      .filter(item => item && typeof item.text === "string" && item.text.trim() !== "")
      .map(item => ({ text: item.text, done: !!item.done }));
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
  todos = todos.filter(t => !t.done);
  save();
  render();
}

function setFilter(filter) {
  currentFilter = filter;
  // update aria-pressed
  filtersEl.querySelectorAll("button").forEach(btn => {
    btn.setAttribute("aria-pressed", btn.getAttribute("data-filter") === filter ? "true" : "false");
  });
  render();
}

function render() {
  list.innerHTML = "";
  todos.forEach((todo, index) => {
    const li = document.createElement("li");
    if (todo.done) li.classList.add("completed");

    const matches =
      currentFilter === "all" ||
      (currentFilter === "active" && !todo.done) ||
      (currentFilter === "completed" && todo.done);
    if (!matches) li.style.display = "none";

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
    deleteBtn.type = "button";
    deleteBtn.className = "delete";
    deleteBtn.textContent = "Delete";
    deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
    deleteBtn.addEventListener("click", () => deleteTodo(index));

    li.append(checkbox, span, deleteBtn);
    list.appendChild(li);
  });
  updateCount();
}

function updateCount() {
  const left = todos.filter(t => !t.done).length;
  countEl.textContent = left === 1 ? "1 item left" : left + " items left";
}

form.addEventListener("submit", (e) => {
  e.preventDefault();
  const text = input.value.trim();
  if (!text) return;
  addTodo(text);
  input.value = "";
});

filtersEl.addEventListener("click", (e) => {
  const btn = e.target.closest("button");
  if (!btn) return;
  setFilter(btn.getAttribute("data-filter"));
});

clearBtn.addEventListener("click", clearCompleted);

render();
```

Wait, there's a subtlety with the checkbox change handler and index. Since I rebuild the DOM each render, the index captured in the closure is correct for the current state. But after a change, render() is called which rebuilds everything, so indices are fresh. Good.

One concern: when I rebuild the list on every change, focus is lost. That's acceptable for this task. But the input field is outside the list, so focus on input is preserved. Good.

Now accessibility: 
- The form has a label associated with the input via `for`/`id`. Good.
- The checkbox has aria-label. Good.
- The delete button has aria-label. Good.
- Filter buttons use aria-pressed (proper ARIA toggle button pattern). Good.
- The count is a paragraph. Could add aria-live region. Let me add `aria-live="polite"` to count. That's good for accessibility.

Let me think about contrast. I need good contrast colors. Let me use dark text on light background.

Let me design a clean, accessible style.

Colors:
- Background: #f5f5f5 or white.
- Text: #1a1a1a (very dark, high contrast).
- Main container: white with border.

Let me write CSS:

```css
:root {
  --bg: #e9ecef;
  --card: #ffffff;
  --text: #1b1b1b;
  --muted: #4a4a4a;
  --border: #a0a0a0;
  --accent: #0b5cad;
  --accent-hover: #094a8c;
  --danger: #8a1c1c;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem 1rem;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  line-height: 1.5;
}

main {
  max-width: 420px;
  margin: 0 auto;
  background: var(--card);
  padding: 1.5rem;
  border-radius: 8px;
  box-shadow: 0 1px 4px rgba(0, 0, 0, 0.15);
}

h1 {
  margin: 0 0 1rem;
  text-align: center;
  font-size: 1.75rem;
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
  clip: rect(0 0 0 0);
  white-space: nowrap;
  border: 0;
}

#new-todo {
  flex: 1;
  padding: 0.6rem 0.7rem;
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

#todo-form button {
  padding: 0.6rem 1.1rem;
  font-size: 1rem;
  font-weight: 600;
  color: #fff;
  background: var(--accent);
  border: 2px solid var(--accent);
  border-radius: 6px;
  cursor: pointer;
}

#todo-form button:hover {
  background: var(--accent-hover);
  border-color: var(--accent-hover);
}

#todo-form button:focus {
  outline: 3px solid var(--accent);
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
  padding: 0.5rem 0.25rem;
  border-bottom: 1px solid #dcdcdc;
}

.toggle {
  width: 1.2rem;
  height: 1.2rem;
  flex: 0 0 auto;
  cursor: pointer;
}

.text {
  flex: 1;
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
  color: var(--danger);
  background: transparent;
  border: 2px solid var(--danger);
  border-radius: 6px;
  cursor: pointer;
}

.delete:hover {
  background: var(--danger);
  color: #fff;
}

.delete:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

#count {
  margin: 0 0 1rem;
  font-size: 0.95rem;
  color: var(--muted);
}

#filters {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

#filters button {
  flex: 1;
  padding: 0.5rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 6px;
  cursor: pointer;
}

#filters button[aria-pressed="true"] {
  background: var(--accent);
  color: #fff;
  border-color: var(--accent);
  font-weight: 600;
}

#filters button:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

#clear-completed {
  width: 100%;
  padding: 0.6rem;
  font-size: 1rem;
  font-weight: 600;
  color: #fff;
  background: var(--danger);
  border: 2px solid var(--danger);
  border-radius: 6px;
  cursor: pointer;
}

#clear-completed:hover {
  background: #6d1414;
  border-color: #6d1414;
}

#clear-completed:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}
```

Let me check contrast:
- Text #1b1b1b on white: very high contrast. Good.
- Muted #4a4a4a on white: contrast ratio? #4a4a4a is RGB (74,74,74). Relative luminance: Let me compute. For each channel 74/255 = 0.2902. Linearize: ((0.2902+0.055)/1.055)^2.4 = (0.3272)^2.4. ln(0.3272) = -1.117, *2.4 = -2.68, exp = 0.0685. So luminance ~0.0685. White luminance = 1.0. Contrast = (1.0+0.05)/(0.0685+0.05) = 1.05/0.1185 = 8.86. That's AAA for normal text. Good.
- Danger text #8a1c1c on white (for delete button border text). #8a1c1c = RGB (138, 28, 28). R: 138/255=0.541, G:28/255=0.110, B:0.110. Linearize R: ((0.541+0.055)/1.055)^2.4 = (0.565)^2.4. ln(0.565)=-0.571,*2.4=-1.371,exp=0.254. G: 0.110 -> ((0.110+0.055)/1.055)^2.4=(0.1564)^2.4. ln(0.1564)=-1.855,*2.4=-4.45,exp=0.0117. L = 0.2126*0.254 + 0.7152*0.0117 + 0.0722*0.0117 = 0.0540 + 0.00837 + 0.000845 = 0.0632. Contrast with white = 1.05/(0.0632+0.05) = 1.05/0.1132 = 9.27. Good. But wait, when hovering, background becomes danger and text becomes white. White on #8a1c1c: (1.05)/(0.0632+0.05)=9.27. Good.

- Accent #0b5cad text on white button (Add button). #0b5cad = RGB (11, 92, 173). R:11/255=0.043, G:92/255=0.361, B:173/255=0.678. Linearize R: 0.043 -> ((0.043+0.055)/1.055)^2.4=(0.0929)^2.4. ln(0.0929)=-2.376,*2.4=-5.70,exp=0.00334. G: 0.361 -> ((0.361+0.055)/1.055)^2.4=(0.3943)^2.4. ln(0.3943)=-0.9307,*2.4=-2.234,exp=0.1072. B: 0.678 -> ((0.678+0.055)/1.055)^2.4=(0.6948)^2.4. ln(0.6948)=-0.3642,*2.4=-0.874,exp=0.417. L=0.2126*0.00334+0.7152*0.1072+0.0722*0.417=0.00071+0.07667+0.0301=0.1075. Contrast white on accent = 1.05/(0.1075+0.05)=1.05/0.1575=6.67. Good (AA for large, and this is normal text ~1rem bold, needs 4.5, so 6.67 passes). Good.

- Accent button text white: good.
- Filters button text #1b1b1b on white background, border #a0a0a0. Text on white high contrast. Good.
- Active filter: white text on accent, 6.67. Good.

- Count text #4a4a4a on white: 8.86. Good.

Now, the checkbox. Default checkbox styling. The checkbox border might be light. But checkboxes are standard controls; contrast requirements apply to the visible UI. The default browser checkbox should be fine. Actually WCAG 1.4.11 Non-text Contrast applies to graphical objects representing UI components. The checkbox is a UI component. Default browser checkboxes have adequate contrast (dark border). Should be fine.

Let me also make sure the focus outline is visible. I used 3px solid accent outline-offset. Good.

Now, one thing: the label is visually hidden but accessible. That satisfies "a `<label for="new-todo">`". Good. Actually, the requirement says "a `<label for="new-todo">`" — it just needs to exist and be associated. Visually hiding it is fine for accessibility (it's still associated and announced). But some might argue the label should be visible. Hmm. The requirement doesn't specify it must be visible. A visually-hidden label is a common accessible pattern. But to be safe and clear, maybe I should make the label visible? Let me reconsider.

Actually, having a visible label "New todo" before the input is clearer and definitely satisfies requirements. But it takes space in the flex form. Let me make it visible but styled. Actually, let me reconsider the layout. I could put the label visible.

Let me make the label visible:
```css
label[for="new-todo"] {
  font-weight: 600;
  display: flex;
  align-items: center;
}
```

Hmm, but then in the flex form it'll be a flex item. Let me give it a fixed width or just let it be. Actually a visible label is safer for the requirement. Let me do visible.

Wait, but there's a concern: is a visually hidden label an accessibility violation? No, it's actually a recommended pattern (sr-only). But since the requirement explicitly lists `<label for="new-todo">`, and doesn't say hidden, I'll make it visible to be unambiguous. Let me make it visible.

Actually, let me reconsider — a visible label is more clearly correct. Let me go with visible.

Let me revise the form CSS:
```css
#todo-form {
  display: flex;
  gap: 0.5rem;
  align-items: center;
  margin-bottom: 1rem;
}

label[for="new-todo"] {
  font-weight: 600;
  white-space: nowrap;
}
```

Now let me double check the "Add" button is a submit button. `<button type="submit">Add</button>`. Good.

Let me reconsider requirement 3: "Checking the checkbox marks the item done: the `<li>` gets the class `completed`. Unchecking removes it." My render adds `completed` class when done. Good.

"Delete removes the item." Good.

Requirement 2: "Submitting the form adds the trimmed text as a new item at the end of `<ul id="todo-list">` and clears the input." Good. "Empty or whitespace-only text adds nothing." I check `if (!text) return;`. Good.

Requirement 4: count of NOT completed. Good.

Requirement 5: filters. Good.

Requirement 6: clear-completed. Good.

Requirement 7: persistence. Save after every change. Good. On load, restore. Good.

Let me think about whether render should be called once at load. Yes, I call render() at the end.

Now, let me also consider: when toggling, I capture index. But after I call toggleTodo which calls render, the DOM is rebuilt. Fine.

Edge: The checkbox `change` event fires when toggled. Good. I use `checkbox.checked` in the handler.

Let me also handle the case where todos array is empty initially — render shows empty list, count "0 items left". Good.

Let me reconsider the accessible name for checkbox. Using aria-label. But there's a subtle issue: if a checkbox also has a `<label>` wrapping it, aria-label takes precedence. I'm not wrapping, just aria-label. Good. Accessible name = the aria-label value = todo text. 

But wait, what about the delete button having both visible text "Delete" and aria-label "Delete Buy milk"? Accessible name = aria-label = "Delete Buy milk". Visible = "Delete". Good.

Now, let me reconsider: should I add role to filter buttons? Buttons with aria-pressed are natively toggle buttons (role=button with aria-pressed). Native button element supports aria-pressed. Good, no need for explicit role.

Let me also add `aria-live="polite"` to the count paragraph so screen readers announce changes. Good.

Let me also think about the h1. Requirement 1: "A `<main>` with an `<h1>`". I'll put h1 as "TODO". Good.

Let me also double-check: the requirement says input `id="new-todo"`. Good.

Now let me also reconsider the order of elements in li: checkbox, span.text, button.delete. Requirement 3 lists them in that order. Good.

Let me also make sure I don't break when localStorage has invalid data. I have try/catch and validation.

Let me also consider: JSON array of {"text": string, "done": boolean} in display order. My todos array is in display order (I preserve order, and on delete I splice). Good.

Now let me write the final files.

Actually, let me reconsider one thing about the filter buttons and aria-pressed. Initially "all" has aria-pressed="true", others false. I set that in HTML. And setFilter updates. Good.

Let me also ensure that when filter changes, hidden items are "not visible" — I set display:none. Good. Alternatively I could remove them from DOM, but display:none keeps the DOM and just hides. The requirement says "not visible", display:none satisfies. But some accessibility checks prefer removing. display:none is fine for "not visible". I'll keep display:none.

Hmm, actually, let me reconsider. There might be a concern that hidden items still exist in DOM and could be announced. But display:none removes them from accessibility tree. Good.

Let me finalize.

Actually, let me reconsider the checkbox contrast more carefully. Default checkboxes in browsers: the border is typically a dark gray (#767676 or similar) and box white. The unmarked checkbox is a square with border — this is a UI component per WCAG 1.4.11, needs 3:1 contrast against adjacent colors. The border #767676 on white: luminance of #767676 (118,118,118): 118/255=0.463, linearize ((0.463+0.055)/1.055)^2.4=(0.491)^2.4. ln(0.491)=-0.711,*2.4=-1.707,exp=0.181. Contrast white/(0.181+0.05)=1.05/0.231=4.54. That's >3. Good. So default checkbox passes 1.4.11.

But to be safe and consistent, I might style the checkbox. But styling checkboxes to be accessible is tricky. I'll leave default but maybe add a border. Actually default is fine.

Let me also make sure focus visible on checkbox. Default has focus ring. I could add outline. Let me add:
```css
.toggle:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}
```

Now let me write everything out.

Let me reconsider the title. The original title is "TODO". I'll keep it.

Let me reconsider: should the h1 match the title? Not required. I'll use "TODO".

Let me write final code.

Actually, I realize I should double check: the requirement says the button should be "Add" and be a submit button. In the form, clicking it submits. Good. Also pressing Enter in the input submits the form. Good.

Let me also make the input have `required` attribute? That's optional. It doesn't hurt but my JS also checks empty. I'll leave it without required to keep control in JS (since required only blocks empty, which I also handle). Actually required is fine and adds native validation. But it doesn't affect the accessible name. I'll omit to keep it simple, or include. Let me include `autocomplete="off"`. I'll skip required.

Let me finalize the files.

One more: I want to make sure the count updates correctly. `updateCount` computes todos not done. Good.

Let me also think about whether to hide clear-completed when no completed items. Not required. I'll leave it always visible. Could disable it when no completed, but not required. Actually, disabling it when nothing to clear is nicer but let me keep it simple and always enabled. Hmm, but a disabled button is fine for accessibility. I'll leave enabled.

Let me write it all.

Let me reconsider the CSS for the label being visible and the flex layout. The form is flex with gap 0.5rem, align-items center. Label, input, button. Good.

Final index.html:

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
      <input id="new-todo" type="text" autocomplete="off" placeholder="What needs doing?">
      <button type="submit">Add</button>
    </form>

    <ul id="todo-list"></ul>

    <p id="count" aria-live="polite">0 items left</p>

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

Wait — placeholder doesn't substitute for a label. The label is present, so that's fine. The placeholder is just a hint.

Now app.js and style.css as above.

Let me refine app.js a bit for clarity and add comments.

Let me reconsider: I use `e.target.closest("button")` for filter clicks. Good.

Let me finalize.

Actually, I want to double-check the accessible name of the checkbox once more. `aria-label="Buy milk"`. The input has no children, so accessible name = "Buy milk". Screen readers announce "Buy milk, checkbox, checked/unchecked". Good.

For delete: `aria-label="Delete Buy milk"`, visible text "Delete". Accessible name "Delete Buy milk". Good.

Now, is there any issue with the checkbox being checked initially reflecting done state? Yes, `checkbox.checked = todo.done`. Good.

I think this is complete. Let me write the final answer.

Let me reconsider the CSS once more for any contrast issues:
- Border color #a0a0a0 for input — that's a border, not text. For input border, 1.4.11 needs 3:1 against adjacent. #a0a0a0 = (160,160,160): 160/255=0.627, linearize ((0.627+0.055)/1.055)^2.4=(0.6466)^2.4. ln(0.6466)=-0.436,*2.4=-1.047,exp=0.351. Contrast white/(0.351+0.05)=1.05/0.401=2.62. Hmm, that's below 3:1! The input border #a0a0a0 on white gives 2.62:1.

Wait, is the input border considered a "graphical object"? Input borders are part of a UI component. WCAG 1.4.11 applies to graphical objects or images of UI components. The border of an input field... this is a gray area. Many auditors consider form field borders should have 3:1. Let me darken the border to ensure 3:1.

For 3:1 contrast against white: need luminance L such that 1.05/(L+0.05) >= 3 => L+0.05 <= 0.35 => L <= 0.30. 

#a0a0a0 gives 0.351, too light. Let me use #767676 which gives 0.181 (contrast 4.54). That's a common accessible gray for borders. Let me use #666 or #767676.

Actually, let me reconsider. The focus outline uses accent which is fine. The input border should be darker. Let me use #666666 for borders. #666666 = (102,102,102): 102/255=0.4, linearize ((0.4+0.055)/1.055)^2.4=(0.4313)^2.4. ln(0.4313)=-0.841,*2.4=-2.018,exp=0.133. Contrast white/(0.133+0.05)=1.05/0.183=5.74. Good, >3.

Let me use #666666 for borders (input, filters, delete button). Actually for the delete button, the border is #8a1c1c (danger) which has high contrast, fine.

Let me update border colors:
- `--border: #666666;`

Also the list divider #dcdcdc is just a separator line, not a UI component per se, but let me darken slightly to be safe? Dividers between list items — WCAG 1.4.11 says separators need 3:1 against adjacent colors. #dcdcdc = (220,220,220): 220/255=0.863, linearize ((0.863+0.055)/1.055)^2.4=(0.870)^2.4. ln(0.870)=-0.139,*2.4=-0.334,exp=0.716. Contrast (1.0-0.716)/(0.716+0.05)... wait for light-on-light: (0.716+0.05)/(0.716+0.05)? No. Contrast = (L1+0.05)/(L2+0.05) where L1 is lighter. White L=1.0. (1.0+0.05)/(0.716+0.05)=1.05/0.766=1.37. That's below 3:1! The divider #dcdcdc on white is too faint.

Let me darken the divider to #b0b0b0 or use the border color #666 at low opacity. Actually a cleaner approach: use a subtle border. Let me use #999999 for dividers. #999 = (153,153,153): 153/255=0.6, linearize ((0.6+0.055)/1.055)^2.4=(0.621)^2.4. ln(0.621)=-0.476,*2.4=-1.143,exp=0.319. Contrast 1.05/(0.319+0.05)=1.05/0.369=2.84. Still below 3. Hmm.

Let me use #888888: (136,136,136): 136/255=0.533, linearize ((0.533+0.055)/1.055)^2.4=(0.557)^2.4. ln(0.557)=-0.585,*2.4=-1.405,exp=0.245. Contrast 1.05/(0.245+0.05)=1.05/0.295=3.56. Good, >3.

So divider #888888. Or I could just use the border color for dividers too. Let me use #888888 for list dividers.

Actually, to keep it clean, let me reconsider the whole palette:
- `--bg: #e9ecef` (page background)
- `--card: #ffffff`
- `--text: #1b1b1b`
- `--muted: #4a4a4a`
- `--border: #666666`
- `--accent: #0b5cad`
- `--accent-hover: #094a8c`
- `--danger: #8a1c1c`
- `--danger-hover: #6d1414`

Dividers: use `--border` (#666666) but that might be too strong visually. Let me use a lighter shade for dividers but still >=3:1. #888888 works (3.56). Let me use #888888 for li borders.

Hmm, actually #666 for li bottom border is fine and clean. Let me just use #666666 for li borders too but maybe that's a bit heavy. Let me use a medium gray #909090? #909090=(144,144,144): 144/255=0.565, linearize ((0.565+0.055)/1.055)^2.4=(0.588)^2.4. ln(0.588)=-0.531,*2.4=-1.274,exp=0.280. Contrast 1.05/(0.280+0.05)=1.05/0.330=3.18. Good. Let me use #909090 for li dividers.

Actually let me just keep it simple and consistent. I'll use #666666 for input/filter borders and a slightly lighter #909090 for li dividers. Both pass 3:1.

Let me also double check filter button border #666666 on white: passes 3:1 (5.74). Good. And the filter button text #1b1b1b on white: passes. Active filter white on accent: 6.67. Good.

Now the input text color #1b1b1b on white: passes AAA.

Let me also verify the placeholder color. Placeholder default is often #767676 gray. Placeholder isn't subject to contrast requirements strictly (it's not user-entered text), but for good measure I'll set it to #4a4a4a or leave default. Actually placeholder contrast isn't required by WCAG. I'll set it to #666666 for consistency. Fine.

Let me finalize.

Let me write out the three files cleanly.

I'll also add a small note: the `type="text"` on input. Good.

Let me reconsider whether to include `autocomplete="off"`. It's fine.

Final answer below.

Let me reconsider the JS `load` function filtering. I filter out items with empty text. Good defensive coding. Also map done to boolean.

Let me also make sure that on load, currentFilter defaults to "all" and HTML already sets aria-pressed correctly. render() doesn't touch aria-pressed (only setFilter does). Good.

I think we're done. Let me write it.

Actually, let me reconsider: should I re-apply aria-pressed on initial render? The HTML already has correct initial state. Good. But what if I want to be safe — I could call an init that sets them. It's already correct in HTML. Fine.

Let me write the final files.

For app.js, let me add a clear structure with comments.

Let me finalize.