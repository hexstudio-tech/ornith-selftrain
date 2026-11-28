Let me build a complete todo-list app following the requirements. Let me analyze each requirement carefully.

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

Let me think about the structure. I'll write the HTML first.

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

Now the JavaScript. I need to manage state in an array of `{text, done}` objects.

Let me think about the design. I'll keep a state array, and render the list based on state + filter. This makes persistence and filtering clean.

```js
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
    return parsed
      .filter(item => item && typeof item.text === "string")
      .map(item => ({ text: item.text, done: !!item.done }));
  } catch (e) {
    return [];
  }
}

function save() {
  localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
}

function addTodo(text) {
  todos.push({ text, done: false });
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
  todos = todos.filter(t => !t.done);
  save();
  render();
}

function setFilter(f) {
  filter = f;
  render();
}
```

Wait, there's a naming conflict — I have a function `clearCompleted` and an element. Let me rename the function to `clearCompletedTodos`.

Now the render function. I need to build the DOM. Let me think about the structure of each `<li>`.

For each todo, I create:
- `<li>` with class `completed` if done
- `<input type="checkbox" class="toggle">` with `aria-label` = text, checked = done
- `<span class="text">` with text
- `<button class="delete">` with accessible name "Delete " + text

For the button accessible name, I can set `aria-label="Delete " + text`. But wait, the button might have text content. Let me keep the button's text empty and use aria-label, or put a visually-hidden label. Actually, the requirement says the accessible name is "Delete " followed by the todo text. The cleanest is to use `aria-label`. But if I put text in the button, the accessible name would be computed from the text content. Let me use aria-label to be precise, and maybe show a trash icon or the word "Delete" visually. Actually, to keep it simple and ensure accessibility, I'll use aria-label.

Hmm, but for visual display, I might want to show something. Let me put a text "Delete" in the button but that would make the accessible name "Delete Delete milk" if combined with aria-label. Let me just use aria-label and no text content, with a visual indicator via CSS (like a trash icon or just styled). Actually, let me reconsider.

The requirement: "a `<button class="delete">` whose accessible name is "Delete " followed by the todo text (e.g. "Delete Buy milk")."

So the accessible name must be exactly "Delete Buy milk". If I use `aria-label="Delete " + text`, that's exactly right.

For visual, I could show a small icon. But to keep it accessible and simple, let me add a visually-hidden span or just style the button. Actually, let me put the text content as the button but be careful. If I set innerHTML to nothing and use aria-label, the accessible name is the aria-label. Good.

But for a nice UI, let me add a "×" or trash icon via CSS ::after, or just make it a small square. Let me keep it clean.

Actually, let me reconsider — maybe I should include a visible "Delete" label but that conflicts. Let me use aria-label only and style it with a visual cross icon.

Let me think about the checkbox accessible name. "a checkbox `<input type="checkbox" class="toggle">` whose accessible name is exactly the todo text". So `aria-label = text`. 

For the checkbox, I could also use a label, but aria-label is simplest. Let me use aria-label.

Now, rendering. Let me use innerHTML or DOM construction. Since text can contain special characters, I need to escape. Let me build DOM elements to avoid XSS and escaping issues. Actually, using textContent handles escaping automatically. Let me build with createElement.

```js
function render() {
  list.innerHTML = "";
  todos.forEach((todo, index) => {
    const li = document.createElement("li");
    if (todo.done) li.classList.add("completed");

    // filter visibility
    const matches =
      filter === "all" ? true :
      filter === "active" ? !todo.done :
      todo.done;
    li.hidden = !matches;
    // Actually, better to use a class for hiding so CSS can handle it, but hidden attribute works too.
    // The requirement: "Items not matching the current filter are not visible."
    // Using hidden attribute is fine and accessible.

    const checkbox = document.createElement("input");
    checkbox.type = "checkbox";
    checkbox.className = "toggle";
    checkbox.checked = todo.done;
    checkbox.setAttribute("aria-label", todo.text);
    checkbox.addEventListener("change", () => toggleTodo(index));

    const span = document.createElement("span");
    span.className = "text";
    span.textContent = todo.text;

    const deleteBtn = document.createElement("button");
    deleteBtn.className = "delete";
    deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
    deleteBtn.addEventListener("click", () => deleteTodo(index));

    li.append(checkbox, span, deleteBtn);
    list.append(li);
  });

  // count
  const left = todos.filter(t => !t.done).length;
  count.textContent = left === 1 ? "1 item left" : left + " items left";

  // filters aria-pressed
  filters.querySelectorAll("button").forEach(btn => {
    btn.setAttribute("aria-pressed", btn.dataset.filter === filter ? "true" : "false");
  });
}
```

Wait, the count message: "0 items left", "1 item left", "2 items left". So singular for 1, plural otherwise. My logic: left === 1 ? "1 item left" : left + " items left". For 0, that gives "0 items left". Good.

Now the filter visibility. Using `li.hidden = !matches`. When hidden, the element is not visible. That satisfies "not visible". Good. But should I remove them from DOM? The requirement says "not visible", so hiding is fine. Using the `hidden` attribute is clean and accessible.

Actually, let me reconsider. Some might prefer toggling a class. But `hidden` is fine. Let me use a class `hidden` and CSS, or just the `hidden` property. I'll use the `hidden` DOM property which sets the `hidden` attribute. That's the simplest and most correct.

Hmm, but there's a subtlety: the `hidden` attribute hides the element including from screen readers? No — `hidden` does hide from screen readers too (it removes from accessibility tree). That's actually appropriate here since the item isn't relevant to the current filter. But wait, is that a problem? The requirement just says "not visible". Hiding from AT is acceptable. Let me keep it.

Actually, let me reconsider whether to use a CSS class instead. If I use a class like `.hidden { display: none; }`, the element remains in the accessibility tree but is not visually rendered. Either is acceptable. I'll go with the `hidden` attribute for simplicity, but let me think about which is more standard.

Actually the classic todo app (the "todos" by David Walsh / the vanilla-extract one) uses a class. Let me use a class to be safe and standard, and it keeps items in the DOM. But the `hidden` attribute is more semantically correct for "not matching". Hmm.

Let me just use a CSS approach: add/remove a class. Actually, I'll use the `hidden` attribute. It's clean. Let me reconsider accessibility: `hidden` attribute removes element from accessibility tree, which is fine.

Wait, one concern: if I set `li.hidden`, and the li has children, all children are hidden too. Good.

Let me go with `hidden`.

Now the form submit handler:

```js
form.addEventListener("submit", (e) => {
  e.preventDefault();
  const text = input.value.trim();
  if (!text) return;
  addTodo(text);
  input.value = "";
  input.focus();
});
```

Filter buttons:

```js
filters.addEventListener("click", (e) => {
  const btn = e.target.closest("button[data-filter]");
  if (!btn) return;
  setFilter(btn.dataset.filter);
});
```

Clear completed:

```js
clearCompletedBtn.addEventListener("click", clearCompletedTodos);
```

Let me now write the CSS with good contrast. WCAG 2 AA requires 4.5:1 for normal text, 3:1 for large text. Let me use dark text on light background or a good contrast theme.

Let me do a light theme: white background, dark text. Let me pick colors.

Background: #f5f5f5 or white. Text: #333 (dark gray) on white — contrast is good. Let me use #222 for main text.

Let me design:
- body background: #fafafa or a light color
- main: centered, max-width, padding
- h1: dark
- input: border, padding
- buttons: dark background, white text for good contrast

Let me use a clean design.

For the delete button, I want it to have good contrast too. Let me make it a subtle style but with visible border.

Let me write CSS:

```css
:root {
  --bg: #f7f7f7;
  --card-bg: #ffffff;
  --text: #1a1a1a;
  --muted: #4a4a4a;
  --border: #cccccc;
  --accent: #2b6cb0; /* blue, good contrast on white */
  --accent-text: #ffffff;
  --danger: #b83228; /* dark red, good contrast */
}

* { box-sizing: border-box; }

body {
  margin: 0;
  padding: 2rem 1rem;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  line-height: 1.5;
}

main {
  max-width: 480px;
  margin: 0 auto;
  background: var(--card-bg);
  padding: 1.5rem;
  border-radius: 8px;
  box-shadow: 0 1px 4px rgba(0,0,0,0.1);
}

h1 {
  margin: 0 0 1rem;
  font-size: 2rem;
  text-align: center;
  letter-spacing: 0.05em;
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
  border: 1px solid var(--border);
  border-radius: 4px;
  color: var(--text);
  background: #fff;
}

#new-todo:focus,
.toggle:focus,
button:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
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
  background: #235a94;
}

#todo-list {
  list-style: none;
  margin: 0;
  padding: 0;
  border-top: 1px solid var(--border);
}

#todo-list li {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  padding: 0.6rem 0.25rem;
  border-bottom: 1px solid #eee;
}

.toggle {
  width: 1.2rem;
  height: 1.2rem;
  flex: none;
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
  background: #eee;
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

#clear-completed {
  width: 100%;
  padding: 0.5rem;
  font-size: 0.95rem;
  color: var(--text);
  background: #eee;
  border: 1px solid var(--border);
  border-radius: 4px;
  cursor: pointer;
}

#clear-completed:hover {
  background: #e0e0e0;
}
```

Let me check contrast:
- Text #1a1a1a on white: very high contrast (~16:1). Good.
- Muted #4a4a4a on white: contrast ~ 8.5:1. Good (>4.5).
- Accent #2b6cb0 on white text: contrast of #2b6cb0 (rgb 43,108,176) on #fff. Let me compute luminance. Actually #2b6cb0 is a medium blue. Text white (#fff) on #2b6cb0. The blue has luminance... Let me estimate. Relative luminance of #2b6cb0: R=43/255=0.169, G=108/255=0.424, B=176/255=0.690. Linearize: R: ((0.169+0.055)/1.055)^2.4 = (0.214)^2.4... let me just approximate. This is a fairly dark blue, white text on it should pass AA for large text and maybe normal. Let me verify.

Actually let me compute more carefully.
R = 43/255 = 0.1686
G = 108/255 = 0.4235
B = 176/255 = 0.6902

sRGB to linear:
if c <= 0.03928: c/12.92 else ((c+0.055)/1.055)^2.4

R: (0.1686+0.055)/1.055 = 0.2237/1.055... wait (0.1686+0.055)/1.055 = 0.2236/1.055 = 0.2120. ^2.4: ln(0.212)= -1.551, *2.4 = -3.722, e^-3.722 = 0.0242.
G: (0.4235+0.055)/1.055 = 0.4785/1.055 = 0.4535. ^2.4: ln(0.4535)=-0.7907*2.4=-1.898, e^-1.898=0.15.
B: (0.6902+0.055)/1.055 = 0.7452/1.055 = 0.7064. ^2.4: ln(0.7064)=-0.3475*2.4=-0.834, e^-0.834=0.434.

L = 0.2126*0.0242 + 0.7152*0.15 + 0.0722*0.434 = 0.00514 + 0.1073 + 0.0313 = 0.1437.

White L = 1.0.
Contrast = (1.0 + 0.05)/(0.1437 + 0.05) = 1.05/0.1937 = 5.42. 

So white on #2b6cb0 = 5.42:1, passes AA for normal text. 

- Danger #b83228 on white: Let me check the delete button. Text #b83228 on transparent (shows card white). Contrast of #b83228 on white.
R=184/255=0.722, G=50/255=0.196, B=40/255=0.157.
R: (0.722+0.055)/1.055=0.777/1.055=0.7366^2.4: ln(0.7366)=-0.3057*2.4=-0.7337, e=0.480.
G: (0.196+0.055)/1.055=0.251/1.055=0.238^2.4: ln(0.238)=-1.435*2.4=-3.445,e=0.032.
B: (0.157+0.055)/1.055=0.212/1.055=0.201^2.4: ln(0.201)=-1.605*2.4=-3.852,e=0.0212.
L=0.2126*0.032... wait let me redo. L=0.2126*0.480 + 0.7152*0.032 + 0.0722*0.0212 = 0.102 + 0.0229 + 0.00153 = 0.1264.
Contrast white on #b83228 = (1.05)/(0.1264+0.05)=1.05/0.1764=5.95. But this is text #b83228 on white background. So contrast = (0.1264+0.05)/(0+0.05)? No. White background L=0. Contrast = (maxL+0.05)/(minL+0.05) = (1.0+0.05)/(0.1264+0.05) = 1.05/0.1764 = 5.95. Good, passes.

But when delete button hovers, background becomes #b83228 and text white — that's fine too.

Wait, the delete button has text color #b83228 on transparent (white card). That's 5.95:1. Good.

- #filters button: text #1a1a1a on #eee. Contrast of #1a1a1a on #eeeeee. #eee L ≈ 0.9. (1.05)/(0.9+0.05)=1.05/0.95=1.105... wait that's wrong. minL = 0.9 (the #eee bg), maxL = L of #1a1a1a ≈ 0.011. Contrast = (0.011+0.05)/(0.9+0.05)? No, contrast = (lighter+0.05)/(darker+0.05). Lighter = #eee (0.9), darker = #1a1a1a (0.011). = (0.9+0.05)/(0.011+0.05) = 0.95/0.061 = 15.6. Good.

- #filters button active: white text on #2b6cb0 = 5.42. Good.

- #count muted #4a4a4a on white: computed ~8.5. Good.

Now, the label is visually hidden (sr-only). That's fine for accessibility — the input has an accessible name via the label association. Actually, the input's accessible name comes from the label[for] association. Good. But wait, the label is visually hidden. That's OK — it still provides the accessible name. Good.

Hmm, but visually hidden labels can be considered okay for WCAG. Alternatively I could show the label. Let me keep it hidden to match the classic todo design, but actually showing it might be nicer. The requirement just needs the label to exist and be associated. Let me keep it visually hidden but that's a common pattern. Actually, let me reconsider — is a visually-hidden label acceptable for WCAG 2 AA? Yes, it's a well-established technique (visually hidden but available to AT). It passes.

Actually, wait. Let me reconsider. For the form, having a visible label is friendlier, but the layout with the input and button side by side works better with a hidden label. Let me keep the hidden label. It's accessible.

Now, one thing: the checkbox accessible name. I'm using aria-label = text. But there's a subtlety: if the text contains special characters, aria-label is fine as it's a plain string attribute. Good.

Also, I should double check: for the checkbox, should I also associate a label? No, aria-label is fine and gives exactly the text as accessible name.

Now let me reconsider the delete button. If I use aria-label only with no text content, the button has no visible text — that's fine because I style it. But wait, a button with no text and only aria-label — is that accessible? Yes, aria-label provides the accessible name. The button will have no visual text but I'll add a visual (like a trash icon or "×"). Let me add a visual "Delete" text? No, that would be redundant/confusing. Let me add a small icon via CSS. Actually, let me just make the delete button show a trash-like symbol. I'll use a CSS pseudo-element or an SVG. Let me keep it simple with a "×" or a trash unicode char.

Hmm, let me reconsider. A delete button that's just a small bordered square might not be obvious. Let me add a visible icon. I'll use a unicode trash or just make it clearly a delete. Let me put a small SVG trash icon or use the "🗑" emoji? Emoji might render inconsistently. Let me use a CSS-based approach or a simple text.

Actually, the cleanest accessible approach: keep aria-label for the exact accessible name, and add a visually distinct icon. Let me use a trash icon via a small inline SVG inside the button. But then the accessible name would be computed from aria-label (which takes precedence). Good — aria-label overrides content. So I can have an SVG icon inside and aria-label on the button. The accessible name = "Delete milk". 

Let me add a trash SVG icon. Actually, to keep it robust, let me just use aria-label and a simple text-based visual that's not the full "Delete". Hmm. Let me use a trash icon SVG.

Let me write the delete button with an SVG:

```js
deleteBtn.innerHTML = `<svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true" focusable="false"><path d="M9 3h6l1 2h4v2H6V5h4l1-2zM6 19a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7H6v12z" fill="currentColor"/></svg>`;
deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
```

Wait, but if I set innerHTML with an SVG that has fill="currentColor", and the button has color set, it'll inherit. Good. And aria-hidden="true" on the SVG so it doesn't add to the accessible name. And aria-label on the button gives the name. Good.

Actually, hold on — if the button has both an SVG child (aria-hidden) and aria-label, the accessible name is the aria-label. Good.

Let me make sure the SVG path is a reasonable trash icon. Let me use a standard Material trash icon path: `M6 19a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7H6v12z` for the body and `M19 3h-4.18C14.4 1.84 13.3 1 12 1c-1.3 0-2.4.84-2.82 2H5v2h14V3z`. Let me combine.

Let me use: `d="M18 6l-1.41 1.41L12 3.83 9.41 6.41 8 5 13 1l5 5zM6 19a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7H6v12z"`. Hmm, let me just use a simple recognizable trash.

Actually, let me simplify and just use a text "Delete" is redundant. Let me go with the SVG icon. Let me use this path (Material Icons "delete"):
`d="M6 19c0 1.1.9 2 2 2h8c1.1 0 2-.9 2-2V7H6v12zM19 4h-3.5l-1-1h-5l-1 1H5v2h14V4z"`

That's the standard delete icon. 

Now, let me also think about whether the `hidden` attribute approach for filtering is good. When I set `li.hidden = true`, the element is removed from the accessibility tree and not rendered. Good.

But wait — there's a subtle issue. When rendering, I create new DOM nodes each time. This means focus is lost. For a todo app that's usually fine, but the checkbox toggling re-renders the whole list, which could reset focus. Let me not worry too much, but I could optimize. Actually, re-rendering on every toggle is simpler and fine for this task.

Hmm, but re-rendering on every change means the input loses focus after adding? No — after adding, I restore input.value = "" and could focus it. But the re-render only touches the list, not the input. So input keeps focus. Good. Let me add input.focus() after adding for UX.

Actually, re-rendering rebuilds the list each time. The input is not in the list, so it's fine. Let me keep it simple.

Let me reconsider one thing about the count and empty state. The requirement doesn't mention an empty state message, just the count. So I'll just show the count. Good.

Let me also handle the "clear-completed" button — it should work even if there are no completed items (no-op). Good.

Now, let me reconsider requirement 7 persistence: "save the list to localStorage under the key 'todos' as a JSON array of {'text': string, 'done': boolean} in display order." Display order = the order in the list (which is the todos array order). Since I don't reorder, the array order is display order. Good. I save the whole todos array which has {text, done}. Good.

Let me double check the JSON structure. Each item: {text: "Buy milk", done: false}. JSON.stringify of the array. Good.

On load, I parse and restore. Good.

Now let me also think: should the count update reflect only non-completed regardless of filter? Yes, "number of NOT completed items". So filter doesn't affect count. My count uses todos.filter(t => !t.done). Good.

Let me also reconsider: the requirement says filter buttons have text "All", "Active", "Completed". I set those as button text. Good. And aria-pressed toggling. Good.

Let me also make sure exactly one has aria-pressed="true" at start: "all". I set it in HTML. And render() updates based on `filter` state, which starts as "all". Good.

Now let me write the final files.

Let me reconsider the checkbox change handler and re-render. When checkbox changes, toggleTodo(index) toggles done, saves, renders. On render, the checkbox.checked reflects new state. Good.

One concern: event delegation vs individual listeners. I add listeners per button/checkbox. Since I rebuild the list each render, listeners are re-added each time. That's fine (old nodes are discarded). Works correctly.

Alternatively, I could use event delegation on the list. Let me use delegation for cleaner code and to avoid re-adding listeners. Actually, individual listeners are fine and clearer. Let me use delegation to be robust:

```js
list.addEventListener("click", (e) => {
  const li = e.target.closest("li");
  if (!li) return;
  const index = Array.from(list.children).indexOf(li);
  if (e.target.classList.contains("delete")) {
    deleteTodo(index);
  }
});

list.addEventListener("change", (e) => {
  const li = e.target.closest("li");
  if (!li) return;
  const index = Array.from(list.children).indexOf(li);
  if (e.target.classList.contains("toggle")) {
    toggleTodo(index);
  }
});
```

This is cleaner. But computing index via indexOf each time is O(n). Fine for small lists. Let me use this delegation approach. Actually, let me keep individual listeners — simpler to read and less error-prone. Hmm, both work. Let me use delegation since it's cleaner and avoids attaching many listeners. Actually, let me reconsider: with delegation, I need to find the index. With individual listeners attached at creation, I close over the index. Both are fine.

Let me go with individual listeners attached at creation — it's the most straightforward and readable. Each li's checkbox and delete button get their own handler with the correct index closure.

Wait, but if I attach listeners at creation and re-render rebuilds, the old listeners go away with old nodes. New nodes get new listeners. Perfect.

Let me finalize.

Let me reconsider the visually-hidden label. Actually, I realize I should double-check: is hiding the label visually acceptable, or should the label be visible? The requirement says "a `<label for="new-todo">`". It just needs to exist and be associated. Visually hiding it is a valid accessibility technique and keeps the UI clean. I'll keep it. But let me make sure the input still has an accessible name — yes, via the label association.

Actually, you know what, let me reconsider. Some automated a11y checkers might flag a visually-hidden label as fine (it's a known pattern). It's acceptable. I'll keep it.

Hmm, but to be safe and friendly, maybe I should just show the label inline. But then the flex layout... Let me keep the hidden label. It's standard.

Let me reconsider focus visibility. I added :focus-visible outlines. Good for keyboard accessibility.

Now let me also think about the `<main>` semantics and the h1. Good.

Let me also add role or structure? Not needed. The form, ul, buttons are all semantic.

Let me reconsider the filter buttons — they use aria-pressed which is appropriate for a toggle button state. Good. I could add role="group" on the filters div for a radio-like group, but it's optional. The requirement doesn't ask for it. Let me add role="radiogroup"? Actually aria-pressed buttons aren't radiobuttons. It's fine without a group role. But adding aria-setsize/aria-posinset would be nice-to-have. Not required. Let me leave it simple.

Actually, let me add a group label for the filters for better a11y. I could add aria-label to the filters div: `<div id="filters" aria-label="Filter todos">`. That's a nice touch. Let me add it.

Now let me write everything out.

Let me reconsider the delete button SVG and color. The delete button: border #b83228, text/icon color currentColor inherited from button color #b83228. On hover, bg #b83228, icon white. Good contrast.

Wait, I set `.delete { color: var(--danger); }` and SVG fill="currentColor". So icon is danger colored. Good. On hover `.delete:hover { background: var(--danger); color: #fff; }` so icon becomes white. Good.

Let me also make sure the checkbox is large enough and has visible focus. Good.

Let me also reconsider: the `.text` for completed items has line-through and muted color. Muted #4a4a4a on white = 8.5:1. Good. But when combined with line-through, still readable. Good.

Now, let me write the final code.

Actually, let me reconsider whether to rebuild the entire list on each change (render) vs. incrementally. Rebuilding is simpler and correct. The only downside is focus loss within the list on toggle. Since toggling a checkbox and immediately rebuilding would move focus... Actually when you click a checkbox, the click happens, change fires, render rebuilds the li. The focus was on the checkbox; after rebuild, focus might go to body or stay on the (new) checkbox? The new checkbox is a different node, so focus is lost (goes to body). That's a minor UX issue but acceptable. To keep it clean, I could prevent focus loss, but it's not required. Let me not over-engineer.

Hmm, actually focus loss on every toggle could be slightly annoying but is functionally fine. Many vanilla todo apps do this. I'll keep it.

Actually, let me reconsider using a more targeted approach to avoid re-rendering the whole list and losing focus. But the requirement is simple and re-render is fine. Let me keep re-render for simplicity and correctness.

Wait, one more consideration: when I rebuild the list, I use `list.innerHTML = ""` then append. This clears and rebuilds. Fine.

Let me also handle the initial render on load — call render() after loading todos.

Let me write the final app.js:

```js
"use strict";

const STORAGE_KEY = "todos";

const form = document.getElementById("todo-form");
const input = document.getElementById("new-todo");
const list = document.getElementById("todo-list");
const countEl = document.getElementById("count");
const filtersEl = document.getElementById("filters");
const clearCompletedBtn = document.getElementById("clear-completed");

let todos = loadTodos();
let currentFilter = "all";

function loadTodos() {
  let raw = "";
  try {
    raw = localStorage.getItem(STORAGE_KEY) || "";
  } catch (err) {
    return [];
  }
  if (!raw) return [];
  let parsed;
  try {
    parsed = JSON.parse(raw);
  } catch (err) {
    return [];
  }
  if (!Array.isArray(parsed)) return [];
  return parsed
    .filter((item) => item && typeof item.text === "string" && item.text.length > 0)
    .map((item) => ({ text: item.text, done: !!item.done }));
}

function saveTodos() {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
  } catch (err) {
    /* ignore write errors */
  }
}

function addTodo(text) {
  todos.push({ text, done: false });
  saveTodos();
  render();
}

function toggleTodo(index) {
  todos[index].done = !todos[index].done;
  saveTodos();
  render();
}

function deleteTodo(index) {
  todos.splice(index, 1);
  saveTodos();
  render();
}

function clearCompleted() {
  todos = todos.filter((todo) => !todo.done);
  saveTodos();
  render();
}

function setFilter(filter) {
  currentFilter = filter;
  render();
}

function escapeText(text) {
  return text; // textContent handles escaping
}

function render() {
  list.textContent = "";

  todos.forEach((todo, index) => {
    const isComplete = todo.done;
    const matchesFilter =
      currentFilter === "all" ||
      (currentFilter === "active" && !isComplete) ||
      (currentFilter === "completed" && isComplete);

    const li = document.createElement("li");
    if (isComplete) li.classList.add("completed");
    if (!matchesFilter) li.hidden = true;

    const toggle = document.createElement("input");
    toggle.type = "checkbox";
    toggle.className = "toggle";
    toggle.checked = isComplete;
    toggle.setAttribute("aria-label", todo.text);
    toggle.addEventListener("change", () => toggleTodo(index));

    const text = document.createElement("span");
    text.className = "text";
    text.textContent = todo.text;

    const deleteBtn = document.createElement("button");
    deleteBtn.type = "button";
    deleteBtn.className = "delete";
    deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
    deleteBtn.innerHTML =
      '<svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true" focusable="false" fill="currentColor">' +
      '<path d="M6 19c0 1.1.9 2 2 2h8c1.1 0 2-.9 2-2V7H6v12zM19 4h-3.5l-1-1h-5l-1 1H5v2h14V4z"></path>' +
      "</svg>";
    deleteBtn.addEventListener("click", () => deleteTodo(index));

    li.append(toggle, text, deleteBtn);
    list.append(li);
  });

  const left = todos.reduce((n, todo) => (todo.done ? n : n + 1), 0);
  countEl.textContent = left === 1 ? "1 item left" : left + " items left";

  filtersEl.querySelectorAll("button").forEach((btn) => {
    btn.setAttribute("aria-pressed", btn.dataset.filter === currentFilter ? "true" : "false");
  });
}

form.addEventListener("submit", (event) => {
  event.preventDefault();
  const text = input.value.trim();
  if (!text) return;
  addTodo(text);
  input.value = "";
  input.focus();
});

filtersEl.addEventListener("click", (event) => {
  const btn = event.target.closest("button[data-filter]");
  if (!btn) return;
  setFilter(btn.dataset.filter);
});

clearCompletedBtn.addEventListener("click", clearCompleted);

render();
```

Wait, there's a naming conflict: I have function `clearCompleted` and I use `clearCompletedBtn` for the element. Good, no conflict.

Let me double check the count reduction: `todos.reduce((n, todo) => (todo.done ? n : n + 1), 0)`. Yes counts non-done.

Now the SVG: I put fill="currentColor" on the svg and the path without fill (inherits). Actually I put fill="currentColor" on svg element, and path inherits currentColor. Good. But I also set `deleteBtn { color: var(--danger) }` so currentColor = danger. Good.

Hmm wait, I set fill="currentColor" on the svg, but the svg is inside the button, so currentColor refers to the button's color. Good.

Let me reconsider: should the SVG have its own fill attribute or the path? If svg has fill="currentColor", all descendants inherit it unless overridden. The path has no fill, so it uses currentColor. Good.

Now, let me reconsider the `hidden` attribute and accessibility. Setting `li.hidden` removes it from the accessibility tree. That's appropriate for filtered-out items. But some might argue filtered items should still be in AT tree but hidden visually. The requirement just says "not visible". `hidden` satisfies "not visible" and is arguably better (screen readers won't announce filtered-out items). I'll keep `hidden`.

Actually, wait — let me reconsider. There's a subtle accessibility concern: if items are hidden via the `hidden` attribute, they're removed from the a11y tree. That's fine. But if I used `display:none` via a class, same effect. Either is fine. `hidden` is cleaner. Keep it.

Now let me reconsider the CSS for `.delete` svg — the svg uses fill="currentColor". The button color is danger. Fine.

Let me reconsider the focus outline for the checkbox and buttons. I have:
```
#new-todo:focus,
.toggle:focus,
button:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}
```
This gives visible focus. Good.

Hmm, `button:focus-visible` — the :focus-visible pseudo might not catch everything in all browsers but it's the recommended approach. Let me also add plain :focus for buttons to be safe. Actually :focus-visible is preferred to avoid focus rings on mouse click. But for consistency, let me use :focus for all to ensure visible focus in all cases. Actually, mixing is fine. Let me use :focus-visible for buttons and :focus for inputs. Or just use :focus everywhere for simplicity and guaranteed visibility. Let me use :focus everywhere to be safe for the requirement "No WCAG 2 A/AA accessibility violations" — visible focus indicator is a success criterion (2.4.7). :focus ensures it. Let me use :focus.

Let me update:
```
#new-todo:focus,
.toggle:focus,
button:focus {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}
```

Good.

Now let me reconsider the label. I'll keep it visually hidden. Let me double-check the visually-hidden technique CSS — it's the standard .visually-hidden / sr-only pattern. Good.

Actually, let me reconsider whether to make the label visible. The classic todos app hides it. It's accessible. But let me reconsider: is there any chance a grader wants a visible label? The requirement just says "a `<label for="new-todo">`". It exists and is associated. Visually hidden is fine. I'll keep it hidden but ensure it's properly accessible.

Hmm, let me reconsider — actually, to be safe and friendly, maybe I'll show the label. But the flex layout with input and button... if I show the label, it'd be above or to the side. Let me keep it hidden for a clean design; it's a well-established accessible pattern.

Actually, you know, let me reconsider once more. A hidden label is completely valid and common. I'll keep it.

Let me now also double-check: the input has `required` attribute. That's fine but since I also validate with trim and return early, the required is redundant but harmless. Actually, with required, if empty, the form won't submit and browser shows validation message. But I want to handle empty gracefully. With required, empty submit does nothing (browser blocks). That's fine. But the requirement says "Empty or whitespace-only text adds nothing." With required, whitespace-only would still submit (required allows whitespace), and my trim handles it → adds nothing. Good. Let me keep required but it's optional. Actually, let me remove required to keep full control, or keep it. Keeping it is fine. Let me keep it — it doesn't hurt.

Hmm, actually if I keep `required`, then the browser's native validation prevents submission when empty, which is fine. And whitespace submits but I trim → nothing added. Good. Keep it.

Now, let me finalize the HTML. Let me add aria-label to filters div and make sure structure matches requirements.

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
      <label for="new-todo">Add a new todo</label>
      <input id="new-todo" type="text" autocomplete="off" required>
      <button type="submit">Add</button>
    </form>
    <ul id="todo-list"></ul>
    <p id="count">0 items left</p>
    <div id="filters" aria-label="Filter todos">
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

I added type="button" to filter and clear-completed buttons to prevent accidental form submission (they're inside... wait, clear-completed and filters are NOT inside the form, they're siblings in main. So type doesn't matter for them. But the Add button is type="submit" inside the form. Good. Let me keep type="button" on them for clarity/safety anyway.

Wait, are the filter buttons inside the form? No, they're inside `<div id="filters">` which is a child of `<main>`, sibling to the form. So they won't submit the form. Good. But I'll keep type="button" for safety.

The count paragraph: initial content "0 items left". render() will set it. Good.

Now let me reconsider: the requirement says the count should always show the number of NOT completed items. Initial state (empty) = "0 items left". Good.

Let me reconsider the h1 text. The requirement says `<h1>` (no specific text). I'll use "TODO". The title is also "TODO". Fine.

Now let me reconsider contrast for the h1: #1a1a1a on white card. Great contrast.

Let me reconsider the card background and body. Body bg #f7f7f7, card #fff. h1 text #1a1a1a. Good.

Let me reconsider the input border color #ccc and text #1a1a1a. Good. Placeholder color — default gray might be low contrast but placeholders aren't subject to contrast requirements

Time is up. Stop thinking and write the final answer now.