Let me build a complete todo-list app meeting all requirements.

Let me think through each file carefully.

**index.html**

Need:
- `<main>` with `<h1>`
- `<form id="todo-form">` with `<label for="new-todo">`, `<input id="new-todo>`, submit button "Add"
- `<ul id="todo-list">`
- `<p id="count">`
- `<div id="filters">` with three filter buttons
- `<button id="clear-completed">`

Let me write it.

**style.css**

Need good color contrast. I'll pick a color scheme with dark text on light background.

Let me use:
- Background: #f5f5f5 (light)
- Container: white
- Text: #1a1a1a (dark, high contrast)
- Primary button: #2d6cdf or similar dark blue for good contrast
- Completed: line-through, gray text #6b6b6b (but need contrast against white - #6b6b6b has contrast ~4.5 against white? Let me check. #6b6b6b = rgb(107,107,107). Luminance... Actually let me use a darker gray for completed text to ensure contrast. #595959 maybe.

Actually for completed text, requirement says mark done. I'll use a medium-dark gray with line-through. Let me ensure contrast >= 4.5:1.

#595959: rgb(89,89,89). Relative luminance:
- R: 89/255 = 0.349 -> sRGB linear: ((0.349+0.055)/1.05)^2.4 = (0.404/1.05)^2.4 = (0.3848)^2.4
  ln(0.3848) = -0.955, *2.4 = -2.292, exp = 0.1011
- Same for G, B.
- L = 0.2126*0.1011 + 0.7152*0.1011 + 0.0722*0.1011 = 0.1011*(1.0) = 0.1011
Wait, since all channels equal, L = 0.1011.

Contrast against white (L=1.0):
- Contrast = (1.0 + 0.05) / (0.1011 + 0.05) = 1.05 / 0.1511 = 6.95. Good, > 4.5.

For headings #1a1a1a, contrast is very high.

For primary button #2d6cdf text white: 
#2d6cdf = rgb(45,108,223).
- R: 45/255 = 0.1765 -> ((0.1765+0.055)/1.05)^2.4 = (0.2315/1.05)^2.4 = (0.2205)^2.4
  ln(0.2205) = -1.512, *2.4 = -3.629, exp = 0.0266
- G: 108/255 = 0.4235 -> ((0.4235+0.055)/1.05)^2.4 = (0.4785/1.05)^2.4 = (0.4557)^2.4
  ln(0.4557) = -0.7859, *2.4 = -1.886, exp = 0.1520
- B: 223/255 = 0.8745 -> ((0.8745+0.055)/1.05)^2.4 = (0.9295/1.05)^2.4 = (0.8852)^2.4
  ln(0.8852) = -0.1219, *2.4 = -0.2926, exp = 0.7463
- L = 0.2126*0.0266 + 0.7152*0.1520 + 0.0722*0.7463
  = 0.005655 + 0.10871 + 0.05388 = 0.1682
White text L=1.0
Contrast = 1.05 / (0.1682+0.05) = 1.05 / 0.2182 = 4.81. Good, > 4.5.

For hover state, I'll darken slightly to #2560b8 to keep contrast.

For filter buttons: default unpressed state with border, text #1a1a1a. Selected state with background.

Let me make the selected filter button have a filled background matching primary, or a distinct style. I'll use a light background with dark text and a border for selected.

Let me design:

```css
:root {
  --bg: #f0f2f5;
  --card: #ffffff;
  --text: #1a1a1a;
  --muted: #595959;
  --border: #c7ccd1;
  --primary: #2d6cdf;
  --primary-hover: #2560b8;
  --danger: #b3261e;
  --danger-hover: #911d17;
}

* { box-sizing: border-box; }

body {
  margin: 0;
  min-height: 100vh;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  display: flex;
  justify-content: center;
  padding: 32px 16px;
}

main {
  width: 100%;
  max-width: 480px;
  background: var(--card);
  border-radius: 12px;
  box-shadow: 0 4px 20px rgba(0,0,0,0.12);
  padding: 24px;
}

h1 {
  text-align: center;
  margin: 0 0 20px;
  font-size: 1.75rem;
  letter-spacing: 0.5px;
}

form {
  display: flex;
  gap: 8px;
  margin-bottom: 16px;
}

label {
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

input#new-todo {
  flex: 1;
  padding: 10px 12px;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 8px;
}

input#new-todo:focus {
  outline: none;
  border-color: var(--primary);
  box-shadow: 0 0 0 3px rgba(45,108,223,0.25);
}

button {
  cursor: pointer;
  font: inherit;
}

form button[type=submit] {
  padding: 10px 18px;
  font-size: 1rem;
  font-weight: 600;
  color: #fff;
  background: var(--primary);
  border: none;
  border-radius: 8px;
}

form button[type=submit]:hover { background: var(--primary-hover); }

ul#todo-list {
  list-style: none;
  margin: 0 0 16px;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

li {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 12px;
  border: 2px solid var(--border);
  border-radius: 8px;
}

li .toggle {
  width: 20px;
  height: 20px;
  flex: none;
  accent-color: var(--primary);
  cursor: pointer;
}

li .text {
  flex: 1;
  word-break: break-word;
}

li.completed .text {
  color: var(--muted);
  text-decoration: line-through;
}

li.delete {
  padding: 6px 10px;
  font-weight: 600;
  color: var(--danger);
  background: transparent;
  border: 2px solid var(--danger);
  border-radius: 8px;
}

li.delete:hover { background: var(--danger-hover); color: #fff; }

li.hidden { display: none; }

#count {
  font-size: 0.95rem;
  color: var(--text);
  margin: 0 0 16px;
}

.filters-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 8px;
}

#filters {
  display: flex;
  gap: 8px;
}

#filters button {
  padding: 8px 14px;
  font-size: 0.95rem;
  font-weight: 600;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 8px;
}

#filters button[aria-pressed="true"] {
  color: #fff;
  background: var(--primary);
  border-color: var(--primary);
}

#filters button:hover { border-color: var(--primary); }
#filters button[aria-pressed="true"]:hover { background: var(--primary-hover); border-color: var(--primary-hover); }

#clear-completed {
  padding: 8px 14px;
  font-size: 0.95rem;
  font-weight: 600;
  color: var(--text);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 8px;
}

#clear-completed:hover { border-color: var(--danger); color: var(--danger); }
#clear-completed:disabled { opacity: 0.5; cursor: not-allowed; }
```

Wait, I need to structure the filters row. Let me put filters on left, clear completed on right.

Actually let me restructure the HTML for filters.

```html
<div id="filters">
  <button data-filter="all" aria-pressed="true">All</button>
  <button data-filter="active" aria-pressed="false">Active</button>
  <button data-filter="completed" aria-pressed="false">Completed</button>
</div>
<button id="clear-completed">Clear completed</button>
```

And wrap them in a row div.

**app.js**

Need to:
- Load from localStorage
- Render list
- Handle add, toggle, delete, filter, clear completed
- Persist

Let me write it.

```js
const STORAGE_KEY = "todos";

const form = document.getElementById("todo-form");
const input = document.getElementById("new-todo");
const list = document.getElementById("todo-list");
const countEl = document.getElementById("count");
const filtersEl = document.getElementById("filters");
const clearBtn = document.getElementById("clear-completed");

let todos = load();
let filter = "all";

function load() {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return [];
    const data = JSON.parse(raw);
    if (!Array.isArray(data)) return [];
    return data
      .filter((t) => t && typeof t.text === "string")
      .map((t) => ({ text: t.text, done: !!t.done }));
  } catch (e) {
    return [];
  }
}

function save() {
  localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
}

function escapeHtml(text) {
  return text
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;");
}

function addItem(text) {
  todos.push({ text, done: false });
}

function render() {
  list.innerHTML = "";
  todos.forEach((todo, index) => {
    const li = document.createElement("li");
    if (todo.done) li.classList.add("completed");

    const toggle = document.createElement("input");
    toggle.type = "checkbox";
    toggle.className = "toggle";
    toggle.checked = todo.done;
    toggle.setAttribute("aria-label", todo.text);
    toggle.addEventListener("change", () => {
      todo.done = toggle.checked;
      li.classList.toggle("completed", todo.done);
      update();
    });

    const span = document.createElement("span");
    span.className = "text";
    span.textContent = todo.text;

    const del = document.createElement("button");
    del.className = "delete";
    del.textContent = "Delete " + todo.text;
    del.setAttribute("aria-label", "Delete " + todo.text);
    del.addEventListener("click", () => {
      todos.splice(index, 1);
      render();
      update();
    });

    li.append(toggle, span, del);
    list.appendChild(li);
  });

  applyFilter();
  updateCount();
}
```

Wait, I need to be careful: the checkbox accessible name must be exactly the todo text. Using aria-label with the text. Good.

The delete button accessible name is "Delete " + text. Good.

For the count: number of NOT completed items.

```js
function updateCount() {
  const left = todos.filter((t) => !t.done).length;
  countEl.textContent =
    left === 0
      ? "0 items left"
      : left === 1
      ? "1 item left"
      : left + " items left";
}
```

For filter:

```js
function applyFilter() {
  list.querySelectorAll("li").forEach((li) => {
    const done = li.classList.contains("completed");
    let show;
    if (filter === "all") show = true;
    else if (filter === "active") show = !done;
    else show = done;
    li.classList.toggle("hidden", !show);
  });
}
```

Filter buttons:

```js
filtersEl.addEventListener("click", (e) => {
  const btn = e.target.closest("button");
  if (!btn || !btn.dataset.filter) return;
  filter = btn.dataset.filter;
  filtersEl.querySelectorAll("button").forEach((b) => {
    b.setAttribute("aria-pressed", b === btn ? "true" : "false");
  });
  applyFilter();
});
```

Clear completed:

```js
clearBtn.addEventListener("click", () => {
  todos = todos.filter((t) => !t.done);
  render();
  update();
});
```

Form submit:

```js
form.addEventListener("submit", (e) => {
  e.preventDefault();
  const text = input.value.trim();
  if (!text) return;
  addItem(text);
  input.value = "";
  render();
  update();
});
```

update() = save + updateCount.

Wait, I have updateCount separately. Let me define update() to save and count.

Actually let me structure:

```js
function update() {
  save();
  updateCount();
}
```

And render() calls applyFilter() and updateCount().

Let me also handle initial state: render() then update().

Let me also make sure the checkbox change doesn't re-render whole list (to avoid losing focus). I update li class and count. Good.

One concern: the toggle change handler uses `index` from forEach. Good.

Let me also add a placeholder to input maybe. Not required but nice.

Let me also ensure the accessible name is exactly text. For toggle: aria-label = todo.text. But note: when text has special chars, aria-label should be the raw text (not escaped). Since todo.text is raw. Good.

For delete button: textContent = "Delete " + todo.text, aria-label same. Good.

Now, about the label for form - it's visually hidden but accessible. Good.

Let me also add `<p id="count">0 items left</p>`.

Let me finalize HTML.

Actually, I want to double check contrast of danger color #b3261e on white.
#b3261e = rgb(179,38,30).
- R: 179/255 = 0.702 -> linear: ((0.702+0.055)/1.05)^2.4 = (0.757/1.05)^2.4 = (0.721)^2.4
  ln(0.721) = -0.327, *2.4 = -0.785, exp = 0.456
- G: 38/255 = 0.149 -> ((0.149+0.055)/1.05)^2.4 = (0.204/1.05)^2.4 = (0.1943)^2.4
  ln(0.1943) = -1.639, *2.4 = -3.934, exp = 0.0196
- B: 30/255 = 0.1176 -> ((0.1176+0.055)/1.05)^2.4 = (0.1726/1.05)^2.4 = (0.1644)^2.4
  ln(0.1644) = -1.805, *2.4 = -4.332, exp = 0.0131
- L = 0.2126*0.456 + 0.7152*0.0196 + 0.0722*0.0131
  = 0.09695 + 0.01402 + 0.000946 = 0.1119
White L=1.0
Contrast = 1.05/(0.1119+0.05) = 1.05/0.1619 = 6.49. Good.

Hover danger #911d17:
rgb(145,29,23).
- R: 145/255 = 0.5686 -> ((0.5686+0.055)/1.05)^2.4 = (0.6236/1.05)^2.4 = (0.5939)^2.4
  ln(0.5939) = -0.5208, *2.4 = -1.25, exp = 0.2865
- G: 29/255 = 0.1137 -> ((0.1137+0.055)/1.05)^2.4 = (0.1687/1.05)^2.4 = (0.1607)^2.4
  ln(0.1607) = -1.828, *2.4 = -4.387, exp = 0.0124
- B: 23/255 = 0.0902 -> ((0.0902+0.055)/1.05)^2.4 = (0.1452/1.05)^2.4 = (0.1383)^2.4
  ln(0.1383) = -1.978, *2.4 = -4.748, exp = 0.00866
- L = 0.2126*0.2865 + 0.7152*0.0124 + 0.0722*0.00866
  = 0.06091 + 0.008869 + 0.000625 = 0.0704
White contrast = 1.05/(0.0704+0.05) = 1.05/0.1204 = 8.72. Good.

All good. Let me write final files.

For the border color #c7ccd1 - that's for borders only, not text, so contrast not critical.

Let me also make sure focus styles for buttons for accessibility.

Add focus-visible outlines.

Let me write everything.

I'll add a small note that everything is inline.

Let me reconsider the layout structure for filters + clear completed in a flex row.

Final HTML:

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
      <input id="new-todo" type="text" autocomplete="off" placeholder="What needs to be done?" required>
      <button type="submit">Add</button>
    </form>
    <ul id="todo-list"></ul>
    <p id="count">0 items left</p>
    <div class="controls">
      <div id="filters">
        <button data-filter="all" aria-pressed="true">All</button>
        <button data-filter="active" aria-pressed="false">Active</button>
        <button data-filter="completed" aria-pressed="false">Completed</button>
      </div>
      <button id="clear-completed">Clear completed</button>
    </div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Now add focus styles to buttons.

Let me finalize.