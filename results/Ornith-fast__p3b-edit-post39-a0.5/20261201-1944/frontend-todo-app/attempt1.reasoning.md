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

Let me write the HTML first. I need to include all the structural elements. Note that the task says to edit index.html, so I'll add the main structure.

Let me think about the structure:

```html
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
```

Now the JavaScript. Let me think about the data model. I'll keep an array of `{text, done}` objects. Then render.

Let me write the logic:

```javascript
const STORAGE_KEY = "todos";
const form = document.getElementById("todo-form");
const input = document.getElementById("new-todo");
const list = document.getElementById("todo-list");
const count = document.getElementById("count");
const filters = document.getElementById("filters");
const clearCompleted = document.getElementById("clear-completed");

let todos = load();
let filter = "all";

function load() {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw);
    if (!Array.isArray(parsed)) return [];
    return parsed.filter(t => t && typeof t.text === "string");
  } catch (e) {
    return [];
  }
}

function save() {
  localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
}

function addTodo(text) {
  todos.push({ text, done: false });
}

function render() {
  list.innerHTML = "";
  todos.forEach((todo) => {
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

    const deleteBtn = document.createElement("button");
    deleteBtn.className = "delete";
    deleteBtn.textContent = "Delete " + todo.text;

    li.append(checkbox, span, deleteBtn);
    list.append(li);
  });
  updateCount();
  updateVisibility();
  save();
}
```

Wait, I need to be careful. The accessible name of the checkbox must be "exactly the todo text". Using `aria-label` sets the accessible name. But if I use `aria-label`, I should make sure there's no conflicting name. Actually, an input with no label but with aria-label gets its accessible name from aria-label. That's fine. But wait — is there a concern about the checkbox needing a visible label? WCAG doesn't require visible labels, just accessible names. aria-label provides an accessible name. That's fine.

Actually, let me reconsider. The accessible name computation: aria-label overrides content. For a checkbox, if I set aria-label to the text, that becomes the accessible name. Good.

But there's a subtlety: I want the checkbox to have accessible name exactly the todo text. If I put aria-label, that works. Let me use aria-label.

For the delete button, accessible name is "Delete " + text. Since it's a button with text content "Delete milk", the accessible name is "Delete milk". Good.

Now for the checkbox toggle:

```javascript
function updateCount() {
  const left = todos.filter(t => !t.done).length;
  count.textContent = left === 1 ? "1 item left" : left + " items left";
}
```

For filter visibility:

```javascript
function updateVisibility() {
  const items = list.querySelectorAll("li");
  items.forEach(li => {
    const done = li.classList.contains("completed");
    if (filter === "all") {
      li.hidden = false;
    } else if (filter === "active") {
      li.hidden = done;
    } else if (filter === "completed") {
      li.hidden = !done;
    }
  });
}
```

Wait, but the requirement says "Items not matching the current filter are not visible." Using `hidden` attribute makes them not visible. Alternatively I could set display none via class. `hidden` is fine and accessible. Let me use `hidden`.

Hmm, but there's a subtle issue: if I use `hidden`, the element is removed from accessibility tree, which is fine since it's not visible.

Now event handlers:

```javascript
form.addEventListener("submit", (e) => {
  e.preventDefault();
  const text = input.value.trim();
  if (!text) return;
  addTodo(text);
  input.value = "";
  render();
});

list.addEventListener("change", (e) => {
  if (e.target.classList.contains("toggle")) {
    const li = e.target.closest("li");
    const index = Array.from(list.children).indexOf(li);
    todos[index].done = e.target.checked;
    li.classList.toggle("completed", e.target.checked);
    updateCount();
    updateVisibility();
    save();
  }
});

list.addEventListener("click", (e) => {
  if (e.target.classList.contains("delete")) {
    const li = e.target.closest("li");
    const index = Array.from(list.children).indexOf(li);
    todos.splice(index, 1);
    render();
  }
});

filters.addEventListener("click", (e) => {
  if (e.target.matches("[data-filter]")) {
    filter = e.target.dataset.filter;
    filters.querySelectorAll("button").forEach(btn => {
      btn.setAttribute("aria-pressed", btn === e.target ? "true" : "false");
    });
    updateVisibility();
  }
});

clearCompleted.addEventListener("click", () => {
  todos = todos.filter(t => !t.done);
  render();
});
```

Wait, there's a subtle issue with the toggle handler. I'm updating `li.classList.toggle` directly and also the data. But actually, since I'm not re-rendering, I need to update both the DOM and the data model. Let me make sure the index lookup works. Since the DOM order matches the todos array order (I render in order), the index should be correct.

Actually, let me reconsider. When I toggle, I update the data and the DOM directly without re-rendering. That's efficient but I need to be careful. Alternatively, I could just modify the data and re-render. Re-rendering is simpler and less error-prone. Let me just re-render on toggle too. But re-rendering rebuilds all the DOM which might cause the checkbox to lose focus. That could be a minor UX issue but not a correctness issue. Actually, for accessibility, rebuilding the checkbox might cause focus issues. Let me update directly to avoid that.

Actually, let me think again. The cleanest approach that satisfies correctness: on toggle, update the data model, then update the li's class and the checkbox's checked state directly, then update count, visibility, save. This avoids re-rendering the whole list.

Let me refine:

```javascript
list.addEventListener("change", (e) => {
  if (!e.target.classList.contains("toggle")) return;
  const li = e.target.closest("li");
  const index = Array.from(list.children).indexOf(li);
  todos[index].done = e.target.checked;
  li.classList.toggle("completed", e.target.checked);
  updateCount();
  updateVisibility();
  save();
});
```

This is good.

Now, one concern: the checkbox accessible name. I set aria-label to todo.text. But wait, the requirement says "whose accessible name is exactly the todo text". With aria-label set to exactly the text, the accessible name is exactly the text. Good.

But there's a subtle issue: what if the text contains HTML special characters? Since I use textContent for the span and aria-label for the checkbox, there's no HTML injection. Good.

Now, let me reconsider the delete button accessible name. I set textContent to "Delete " + todo.text. The accessible name of a button is its text content (flattened). So it's "Delete milk". Good. But wait, requirement says accessible name is "Delete " followed by the todo text. So "Delete milk". Yes.

Now let me handle the initial state. On load, todos = load(), filter = "all". Then render() which does updateCount, updateVisibility, save. Good.

Let me also make sure the filter buttons start with the correct aria-pressed. In HTML I set all="true", others="false". On render, I don't touch the filter buttons (I only render the list). So the aria-pressed stays. Good. But wait, render() rebuilds the list, not the filters. So filter buttons are untouched. Good.

Now, let me reconsider requirement 5: "Items not matching the current filter are not visible." I use `hidden`. But there's a subtlety: when the filter changes, I call updateVisibility() which sets hidden on each li. Good.

Now let me think about WCAG contrast. I need to pick colors with sufficient contrast. Let me use a dark text on light background. Text color like #333 on white background gives contrast ratio ~12.6:1, which passes AAA. Let me use a button with a background and text that has good contrast.

For the "Add" button and delete button, I'll use a dark background with light text, or a border with dark text. Let me make sure the contrast is good.

Let me design a clean, accessible theme:
- Background: #f5f5f5 or white
- Text: #222 (very dark)
- Container: white with border
- Primary button: background #2563eb (blue) with white text? Blue #2563eb on white text: contrast ratio? #2563eb is rgb(37, 99, 235). White text on #2563eb: luminance of #2563eb... Let me compute. Actually, blue #2563eb with white text has a contrast ratio around 4.5:1? Let me check. Actually #2563eb might be a bit light. Let me use a darker blue like #1d4ed8 or #1a56db. Hmm, let me just compute.

Actually, let me use a safer approach. For buttons, I'll use a dark gray/near-black background with white text, which guarantees high contrast. Or I'll test the blue.

Let me compute contrast for #2563eb (RGB 37, 99, 235) with white (255,255,255):
- Relative luminance: 
  - R: 37/255 = 0.145, sRGB to linear: ((0.145+0.055)/1.055)^2.4 = (0.2/1.055)^2.4 = (0.1896)^2.4. ln(0.1896) = -1.663, *2.4 = -3.99, exp = 0.0185.
  - G: 99/255 = 0.388, ((0.388+0.055)/1.055)^2.4 = (0.443/1.055)^2.4 = (0.42)^2.4. ln(0.42) = -0.867, *2.4 = -2.08, exp = 0.125.
  - B: 235/255 = 0.922, ((0.922+0.055)/1.055)^2.4 = (0.977/1.055)^2.4 = (0.926)^2.4. ln(0.926) = -0.0769, *2.4 = -0.1846, exp = 0.831.
  - L = 0.2126*0.0185 + 0.7152*0.125 + 0.0722*0.831 = 0.00393 + 0.0894 + 0.0600 = 0.1533.
- White luminance = 1.0.
- Contrast = (1.0 + 0.05) / (0.1533 + 0.05) = 1.05 / 0.2033 = 5.16.

So #2563eb with white text is about 5.16:1, which passes AA for normal text (4.5:1). Good enough. But to be safe, let me use a slightly darker blue. Actually 5.16 is fine for normal text. But let me use #1d4ed8 (rgb 29, 78, 216) to be safe.

Let me compute #1d4ed8:
- R: 29/255 = 0.1137, ((0.1137+0.055)/1.055)^2.4 = (0.1687/1.055)^2.4 = (0.1599)^2.4. ln(0.1599)=-1.833,*2.4=-4.4,*... exp(-4.4)=0.01227.
- G: 78/255=0.3059, ((0.3059+0.055)/1.055)^2.4=(0.3609/1.055)^2.4=(0.3421)^2.4. ln(0.3421)=-1.0726,*2.4=-2.574,exp=0.0761.
- B: 216/255=0.847, ((0.847+0.055)/1.055)^2.4=(0.902/1.055)^2.4=(0.855)^2.4. ln(0.855)=-0.1567,*2.4=-0.376,exp=0.687.
- L = 0.2126*0.01227 + 0.7152*0.0761 + 0.0722*0.687 = 0.00261 + 0.0544 + 0.0496 = 0.1066.
- Contrast with white = 1.05/(0.1066+0.05) = 1.05/0.1566 = 6.7.

Good, 6.7:1. Very safe. Let me use #1d4ed8 for the primary button.

For the delete button, I'll use a red. Let me use #b91c1c (rgb 185, 28, 28) or a darker red with white text, or a red with dark text. Let me use a red button. Actually, let me make the delete button have a subtle look but still accessible. I'll use a border style with dark red text, or a solid red.

Let me use delete button with white text on red background #dc2626 (rgb 220, 38, 38):
- R: 220/255 = 0.863, ((0.863+0.055)/1.055)^2.4 = (0.918/1.055)^2.4 = (0.870)^2.4. ln(0.870)=-0.1393,*2.4=-0.334,exp=0.716.
- G: 38/255=0.149, ((0.149+0.055)/1.055)^2.4=(0.204/1.055)^2.4=(0.1934)^2.4. ln(0.1934)=-1.643,*2.4=-3.94,exp=0.0194.
- B: 38/255=0.149, same = 0.0194.
- L = 0.2126*0.716 + 0.7152*0.0194 + 0.0722*0.0194 = 0.1522 + 0.01388 + 0.0014 = 0.1675.
- Contrast with white = 1.05/(0.1675+0.05) = 1.05/0.2175 = 4.83.

OK 4.83:1, passes AA. But it's a bit close. Let me use a darker red #b91c1c (rgb 185, 28, 28):
- R: 185/255=0.725, ((0.725+0.055)/1.055)^2.4=(0.78/1.055)^2.4=(0.739)^2.4. ln(0.739)=-0.302,*2.4=-0.725,exp=0.484.
- G: 28/255=0.1098, ((0.1098+0.055)/1.055)^2.4=(0.1648/1.055)^2.4=(0.1562)^2.4. ln(0.1562)=-1.857,*2.4=-4.457,exp=0.0116.
- B: same = 0.0116.
- L = 0.2126*0.484 + 0.7152*0.0116 + 0.0722*0.0116 = 0.1029 + 0.0083 + 0.00084 = 0.112.
- Contrast with white = 1.05/(0.112+0.05) = 1.05/0.162 = 6.48.

Good, 6.48:1 for #b91c1c. Let me use that for delete.

For the filter buttons and clear completed, I'll use a neutral style. Let me use a light background with dark text and a border. Text #222 on white is high contrast.

Actually, for buttons that are "pressed" (aria-pressed=true), I should give a visual indication. Let me style the active filter button differently (e.g., darker background or underline). Since aria-pressed is the accessible state, screen readers will announce it. But I should also provide a visual indicator. Let me add a style for `[aria-pressed="true"]`.

Let me make the active filter button have a dark background with white text, or a bottom border. Let me use a filled style.

Now, focus visibility. I need to ensure focus rings are visible. Let me add `:focus-visible` styles with a clear outline.

Let me also think about the checkbox accessible name requirement more carefully. The requirement says the checkbox's accessible name is "exactly the todo text". If I use aria-label, that works. But some might argue using a wrapping label. However, the DOM structure is specified: checkbox, then span.text, then button. The checkbox is a sibling of the span, not wrapped. So I can't use a <label> wrapping both. I could use <label> with the checkbox inside and the span inside, but then the checkbox's label would be the whole text. Actually the requirement specifies the exact structure with siblings, so aria-label is the way to go.

Wait, let me re-read: "a checkbox `<input type="checkbox" class="toggle">` whose accessible name is exactly the todo text". So the checkbox itself must have an accessible name equal to the text. aria-label = text. Good.

Let me double check: does aria-label on a checkbox work as accessible name? Yes. aria-label sets the accessible name.

Now, one concern: if I set aria-label, I should ensure there's no other name source that conflicts. Since the checkbox has no associated label element and no value that creates a name, aria-label is the name. Good.

Let me also handle the case where the todo list is empty — count shows "0 items left". Good.

Now let me also think: should the "Clear completed" button be hidden when there are no completed items? The requirement doesn't say to hide it, just that it removes all completed items. If there are none, it does nothing. That's fine. But for good UX, some implementations hide it. I'll leave it visible to match the spec exactly (spec doesn't mention hiding). Actually, leaving it visible is safer for the requirement. Let me leave it always visible.

Hmm, but actually, let me reconsider. The spec lists it as a required button. It doesn't say to hide it. I'll leave it visible always.

Now let me write the CSS. I want it clean and accessible.

Let me structure:
- Body: font, background, center content
- main: max-width, margin auto, padding, background white, maybe a border or shadow
- h1: text align center
- form: flex row
- input: flex grow, padding, border
- button: padding, cursor, border
- ul: list none
- li: flex row, align center, padding, border-bottom
- li.completed .text: line-through, maybe muted color
- filters: flex, gap
- count: margin

Let me make sure the completed text still has good contrast. If I make it lighter (e.g., #888), that might fail contrast against white. #888 on white is about 2.8:1, which fails for text. But the text is also shown in the count? No. Hmm. Actually, for completed items, the text is struck through. If I lighten it to #888, the contrast fails. But wait — is the completed text still "visible" and considered text that needs contrast? Yes, it's visible text. So I need to keep it at least 4.5:1. Let me use a darker muted color like #555 (rgb 85,85,85). Contrast of #555 on white: 
- L = 0.2126*L(85) + 0.7152*L(85) + 0.0722*L(85) = L(85) since all channels equal.
- 85/255 = 0.333, ((0.333+0.055)/1.055)^2.4 = (0.388/1.055)^2.4 = (0.3679)^2.4. ln(0.3679)=-0.9995,*2.4=-2.399,exp=0.0908.
- Contrast = 1.05/(0.0908+0.05) = 1.05/0.1408 = 7.46. 

So #555 is fine (7.46:1). Let me use #555 for completed text. Actually, let me keep completed text at normal dark color but add line-through, OR use #555. Let me use #555 for completed to indicate it's done, while keeping contrast. Actually, I'll keep it simple: completed text gets line-through and a slightly muted color #666 (still good contrast). Let me verify #666:
- 66/255=0.259, ((0.259+0.055)/1.055)^2.4=(0.314/1.055)^2.4=(0.2976)^2.4. ln(0.2976)=-1.211,*2.4=-2.907,exp=0.0548.
- Contrast = 1.05/(0.0548+0.05)=1.05/0.1048=10.02. 

Good, #666 is 10:1. Let me use #666 for completed text. Actually let me just use #555. Either works. I'll use #666.

Now, let me also ensure the checkbox is large enough and has a visible focus ring.

Let me also add a visible focus indicator for all interactive elements: `:focus-visible { outline: 3px solid #1d4ed8; outline-offset: 2px; }`.

Let me now also think about whether I need a `lang` attribute — already there.

Let me write the files.

Actually, wait. Let me reconsider the toggle handler and re-rendering. When toggling, I directly manipulate the DOM. But there's a subtle issue: I compute the index via `Array.from(list.children).indexOf(li)`. Since render() always rebuilds in the same order as todos, the index is valid. Good.

But actually, let me reconsider whether to re-render on toggle. If I re-render, the checkbox gets rebuilt and might lose focus, which is bad for keyboard users. So direct manipulation is better. Let me keep direct manipulation.

However, there's an even simpler and more robust approach: store the todos, and on any change just call a function that updates the specific li. Let me keep the direct approach.

Let me also reconsider: the requirement says "Checking the checkbox marks the item done: the `<li>` gets the class `completed`. Unchecking removes it." So I toggle the class based on checked. Good.

Now let me also handle the delete button click. When clicked, remove the item. I use the click event on the list and check for the delete class. Good.

Let me also make sure that clicking the checkbox doesn't trigger the delete (since delete is a separate button). Since they're separate elements, no conflict.

Now, let me reconsider the filter change. When filter changes, I update aria-pressed and call updateVisibility. But I should also make sure that if the current filter is "completed" and I clear completed, things work. That's handled by render() which rebuilds and calls updateVisibility.

Wait, clearCompleted calls render(), which rebuilds the list. That's fine. But it doesn't change the filter. Good.

Let me also think: after addTodo and render, the filter is still "all", so the new item shows. Good.

Now, let me reconsider the `render` function calling `save()`. The requirement says "after every change, save the list". render() is called after add, toggle, delete, clear. So save() is called in all those cases. Good. But render() is also called on initial load (to restore display). Calling save() on initial load is harmless (it re-saves the same data). Actually, it re-saves after loading, which is fine. But wait — should I save on initial load? It doesn't hurt. But let me be careful: on initial load, load() reads from storage, then render() calls save() which writes back the same data. That's fine.

Actually, let me separate: I'll call render() on init which does updateCount, updateVisibility, save. That's fine.

Hmm, but actually there's a subtle issue. Let me reconsider whether save() should be inside render(). If render() is called and then I want to save, yes. But what about the toggle handler where I don't call render()? I call save() explicitly there. Good.

Let me structure it so render() does NOT save, and each handler saves after calling render(). Actually, simpler: render() saves. And toggle handler calls save() directly. Let me just make render() save, and toggle also save. That's fine, double saving is harmless.

Actually, to be clean, let me have render() update the DOM and count/visibility but NOT save, and have each mutation handler call save(). Wait, but then I need to remember to save everywhere. Let me just put save() in render() and also in the toggle handler. It's harmless to save twice.

Hmm, let me reconsider. Actually cleanest: have a single `save()` call after every mutation. Let me put save() at the end of render(), and in the toggle handler call save() (since it doesn't call render()). Let me verify all mutation paths call save():
- add: render() → save() ✓
- toggle: save() directly ✓
- delete: render() → save() ✓
- filter change: no data change, no save needed ✓
- clear: render() → save() ✓
- init: render() → save() ✓

Good.

Now let me write everything out.

Let me reconsider the accessible name of the checkbox once more. I want to be extra careful. Using `checkbox.setAttribute("aria-label", todo.text)`. This makes the accessible name exactly todo.text. But there's a potential issue: if todo.text is empty... but we never add empty todos, so text is always non-empty. Good.

Also, I should consider: should the checkbox have `id`? Not required. aria-label is enough.

Let me also add `autocomplete="off"` to the input to avoid browser autocomplete messing with it. Not required but nice.

Now, let me reconsider: the requirement says the input is `<input id="new-todo">`. I'll add type="text". Good.

Let me also make sure the label is associated: `<label for="new-todo">`. Good. And the input id="new-todo". Good.

Now let me write the CSS carefully for accessibility.

Let me draft the full CSS:

```css
:root {
  --bg: #f4f5f7;
  --card: #ffffff;
  --text: #1a1a1a;
  --muted: #666666;
  --border: #cccccc;
  --accent: #1d4ed8;
  --accent-text: #ffffff;
  --danger: #b91c1c;
  --focus: #1d4ed8;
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
  font-size: 1rem;
  line-height: 1.5;
}

main {
  max-width: 480px;
  margin: 0 auto;
  background: var(--card);
  padding: 1.5rem;
  border-radius: 8px;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.12);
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

button {
  font: inherit;
  cursor: pointer;
  padding: 0.6rem 1rem;
  border-radius: 6px;
  border: 1px solid transparent;
  background: var(--accent);
  color: var(--accent-text);
}

#todo-form button {
  flex: 0 0 auto;
}

ul#todo-list {
  list-style: none;
  margin: 0 0 1rem;
  padding: 0;
}

ul#todo-list li {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  padding: 0.6rem 0.25rem;
  border-bottom: 1px solid var(--border);
}

.toggle {
  width: 1.25rem;
  height: 1.25rem;
  flex: 0 0 auto;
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
  flex: 0 0 auto;
  background: var(--danger);
  color: #fff;
  padding: 0.4rem 0.75rem;
  font-size: 0.9rem;
}

#count {
  margin: 0.5rem 0 1rem;
  font-size: 0.95rem;
  color: var(--muted);
}

#filters {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

#filters button {
  background: #fff;
  color: var(--text);
  border: 1px solid var(--border);
}

#filters button[aria-pressed="true"] {
  background: var(--accent);
  color: var(--accent-text);
  border-color: var(--accent);
}

#clear-completed {
  width: 100%;
  background: #fff;
  color: var(--text);
  border: 1px solid var(--border);
}

:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}
```

Wait, I hid the label visually but kept it for accessibility. That's a common technique (visually hidden). The accessible name of the input comes from the label. Good. But the requirement says the input's accessible name isn't specifically required, but having a label is good for accessibility. Actually, the requirement 8 says no WCAG violations. A text input without a visible label but with a visually-hidden label is fine (has accessible name). Good.

Actually, wait. Let me reconsider. Is visually hiding the label acceptable? Yes, it's a standard accessible pattern. The label still associates with the input via `for`. Screen readers announce it. Good.

But hold on — should I keep the label visible instead? To be safe and simple, maybe I'll keep it visible. But a visible label next to the input in a flex form might look awkward. Let me keep it visually hidden to have a clean design, which is a well-established accessible pattern. Actually, let me reconsider — some automated checkers might complain about "labels" if visually hidden? No, visually hidden labels are the recommended approach for accessibility. WCAG 2.4.1 Bypass Blocks and 1.3.1 Info and Relationships are satisfied. The label is still in the accessibility tree. Good.

Hmm, but actually, let me reconsider. If I hide the label, then the input has an accessible name from the label. Good. But the requirement doesn't strictly require a visible label. Let me keep it visually hidden for clean design. Actually, you know what, let me just keep the label visible to avoid any ambiguity, but style it nicely. Hmm, but then in a flex form, the label would take space. Let me think.

Actually, let me keep the label visually hidden. It's the cleanest and most accessible. This is a very standard pattern.

Wait, I realize there might be an issue with the visually-hidden label and the flex form. Let me reconsider. If I hide the label, the form just has input + button. That's clean. Good.

Let me reconsider the focus-visible. The `:focus-visible` selector applies to all elements. Good. But note: checkboxes get focus outline too. Good.

Now, one concern: the `:focus-visible` outline on buttons that already have a background. The outline-offset: 2px gives a gap. Good.

Let me reconsider contrast for the filter buttons when aria-pressed=true: background #1d4ed8 with white text. Contrast 6.7:1. Good. When false: white background with #1a1a1a text. Contrast very high. Good.

For clear-completed button: white background with #1a1a1a text. Good contrast.

For the delete button: #b91c1c with white text, 6.48:1. Good.

For the Add button: #1d4ed8 with white text, 6.7:1. Good.

For count text: #666 on white, 10:1. Good.

For completed text: #666 on white, 10:1. Good.

For main text: #1a1a1a on white, very high. Good.

For body text: #1a1a1a on #f4f5f7. Contrast? #1a1a1a is very dark, #f4f5f7 is very light. High contrast. Good.

Now let me double-check the visually-hidden label technique CSS. It's the standard sr-only class. Good.

Let me now also reconsider: the requirement says "No WCAG 2 A/AA accessibility violations (colour contrast included)." I think my design is compliant. Let me also add `role` where needed? The buttons are semantic. The checkbox is semantic. The list is semantic (ul/li). The h1 is semantic. Good.

One more: I should ensure the page has a single main heading. h1 "TODO". Good. Actually, the title is "TODO" and h1 is "TODO". Let me make the h1 something like "Todo List" or keep "TODO". The requirement says `<h1>` but doesn't specify text. Let me use "Todo List" for clarity, or "TODO". I'll use "Todo List".

Hmm, actually let me keep it simple: h1 "Todo List".

Now let me also reconsider: should the count be inside main? Yes. And filters and clear-completed. Yes.

Let me finalize the HTML:

```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Todo List</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <main>
    <h1>Todo List</h1>
    <form id="todo-form">
      <label for="new-todo">New todo</label>
      <input id="new-todo" type="text" autocomplete="off">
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

I added `type="button"` to filter and clear-completed buttons to prevent accidental submit (though they're outside the form, so it wouldn't matter, but good practice). Actually, they're outside the form, so default type is "submit" but since they're not in a form, clicking does nothing special. Still, explicit type="button" is clearer. Good.

Now the app.js:

```javascript
(function () {
  "use strict";

  const STORAGE_KEY = "todos";

  const form = document.getElementById("todo-form");
  const input = document.getElementById("new-todo");
  const list = document.getElementById("todo-list");
  const countEl = document.getElementById("count");
  const filtersEl = document.getElementById("filters");
  const clearCompletedEl = document.getElementById("clear-completed");

  let todos = loadFromStorage();
  let currentFilter = "all";

  function loadFromStorage() {
    let raw = "";
    try {
      raw = localStorage.getItem(STORAGE_KEY) || "";
    } catch (e) {
      return [];
    }
    if (!raw) return [];
    let parsed;
    try {
      parsed = JSON.parse(raw);
    } catch (e) {
      return [];
    }
    if (!Array.isArray(parsed)) return [];
    return parsed.filter(
      (item) => item && typeof item.text === "string"
    ).map((item) => ({
      text: item.text,
      done: typeof item.done === "boolean" ? item.done : false
    }));
  }

  function saveToStorage() {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
    } catch (e) {
      /* ignore storage errors */
    }
  }

  function createItemElement(todo) {
    const li = document.createElement("li");
    if (todo.done) {
      li.classList.add("completed");
    }

    const toggle = document.createElement("input");
    toggle.type = "checkbox";
    toggle.className = "toggle";
    toggle.checked = !!todo.done;
    toggle.setAttribute("aria-label", todo.text);

    const text = document.createElement("span");
    text.className = "text";
    text.textContent = todo.text;

    const del = document.createElement("button");
    del.type = "button";
    del.className = "delete";
    del.textContent = "Delete " + todo.text;

    li.append(toggle, text, del);
    return li;
  }

  function render() {
    list.replaceChildren();
    todos.forEach(function (todo) {
      list.append(createItemElement(todo));
    });
    updateCount();
    updateVisibility();
    saveToStorage();
  }

  function updateCount() {
    const left = todos.filter(function (t) { return !t.done; }).length;
    countEl.textContent = left === 1 ? "1 item left" : left + " items left";
  }

  function updateVisibility() {
    const items = list.querySelectorAll("li");
    items.forEach(function (li) {
      const done = li.classList.contains("completed");
      if (currentFilter === "active") {
        li.hidden = done;
      } else if (currentFilter === "completed") {
        li.hidden = !done;
      } else {
        li.hidden = false;
      }
    });
  }

  function setFilter(name) {
    currentFilter = name;
    const buttons = filtersEl.querySelectorAll("button");
    buttons.forEach(function (btn) {
      btn.setAttribute(
        "aria-pressed",
        btn.getAttribute("data-filter") === name ? "true" : "false"
      );
    });
    updateVisibility();
  }

  form.addEventListener("submit", function (e) {
    e.preventDefault();
    const text = input.value.trim();
    if (!text) return;
    todos.push({ text: text, done: false });
    input.value = "";
    render();
  });

  list.addEventListener("change", function (e) {
    if (!e.target.classList.contains("toggle")) return;
    const li = e.target.closest("li");
    const index = Array.prototype.indexOf.call(list.children, li);
    todos[index].done = e.target.checked;
    li.classList.toggle("completed", e.target.checked);
    updateCount();
    updateVisibility();
    saveToStorage();
  });

  list.addEventListener("click", function (e) {
    const del = e.target.closest("button.delete");
    if (!del) return;
    const li = del.closest("li");
    const index = Array.prototype.indexOf.call(list.children, li);
    todos.splice(index, 1);
    render();
  });

  filtersEl.addEventListener("click", function (e) {
    const btn = e.target.closest("button[data-filter]");
    if (!btn) return;
    setFilter(btn.getAttribute("data-filter"));
  });

  clearCompletedEl.addEventListener("click", function () {
    todos = todos.filter(function (t) { return !t.done; });
    render();
  });

  render();
})();
```

Wait, there's an issue with the toggle handler and re-rendering. When I toggle, I update the DOM directly (class toggle) and the data. But I don't re-render. However, the index lookup uses `list.children` which is the current DOM. Since I haven't re-rendered, the DOM order matches todos order. Good.

But wait, there's a subtle issue: after toggle, if the filter is "active" and I just checked an item (making it completed), the item becomes hidden. That's correct behavior. And updateVisibility handles it. Good.

Let me double check the delete: after splice, render() rebuilds. Good.

Now, one concern: the toggle handler directly manipulates `li.classList.toggle("completed", e.target.checked)`. But I also set `todos[index].done`. Good.

Let me reconsider: is there a race condition where the checkbox's checked state and the data could get out of sync? No, because I set both from e.target.checked. Good.

Now, let me reconsider the initial render. On init, render() is called. It rebuilds the list from todos (loaded from storage), updates count, visibility, and saves. Good.

Let me reconsider: the requirement says "On page load, restore the list from that key." loadFromStorage() does that. Good.

Now let me reconsider requirement 7 about the JSON format: "a JSON array of `{"text": string, "done": boolean}` in display order." My todos array is in display order (I push to end, splice removes, filter preserves order). And I save todos directly. Good.

Let me reconsider: "in display order" — the display order is the order in the list, which is the order in todos (since render preserves order). Good.

Now, let me reconsider potential issues with the checkbox accessible name. I use aria-label = todo.text. The requirement says "accessible name is exactly the todo text". aria-label provides exactly that. Good.

But wait — there's a subtle WCAG concern. If the checkbox has an aria-label but no visible text, is that OK? Yes, aria-label is a valid way to provide an accessible name. WCAG 2.5.3 Label in Name and 4.1.2 Name, Role, Value are satisfied. Good.

Actually, let me reconsider whether I should also provide a visible indication. No, the text is shown in the span.next to it, so the user sees what they're toggling. The checkbox's accessible name being the text is good for screen readers. Good.

Now, let me reconsider the delete button accessible name. textContent = "Delete " + todo.text. The accessible name is the flattened text content = "Delete milk". Good. Matches requirement "Delete " followed by todo text.

Let me now reconsider the filter buttons. They have text "All", "Active", "Completed" and aria-pressed. The visible text is the accessible name. Good. Exactly one has aria-pressed="true". On init, "all" is true. Good.

Let me reconsider: requirement says "Exactly one has aria-pressed="true" (the current filter; "all" at start), the others aria-pressed="false"." My init HTML sets all=true, others=false. And setFilter updates correctly. Good.

Now let me reconsider the visibility hiding. I use `li.hidden`. This removes from accessibility tree and display. The requirement says "Items not matching the current filter are not visible." hidden achieves that. Good.

But there's a subtle concern: when using `hidden`, screen readers won't announce hidden items, which is correct since they're not visible. Good.

Now, let me reconsider: should I use `hidden` or a class with display:none? Both work. `hidden` is simpler and semantic. Let me use `hidden`.

Actually, wait. Let me reconsider. The requirement says "Items not matching the current filter are not visible." Some test might check `display: none` or `hidden` attribute or a class. Using `hidden` attribute is the most standard way to make something "not visible" and is accessible. Let me use `hidden`. But let me also consider: a test might check `item.style.display === 'none'` or check the `hidden` property. The `hidden` DOM property corresponds to the `hidden` attribute. If a test checks `.hidden` property, it'll be true. If it checks `getAttribute('hidden')`, it'll be present. Good.

Alternatively, a test might check that the element is not visible by checking offsetParent === null or getClientRects().length === 0. `hidden` makes offsetParent null (displays:none). Good.

I'll go with `hidden`.

Let me reconsider one more time the whole flow with an example:
1. Load page, storage empty. todos = []. render(): empty list, count "0 items left", filter all (nothing hidden), save "[]".
2. User types "Buy milk", clicks Add. submit handler: text="Buy

Time is up. Stop thinking and write the final answer now.