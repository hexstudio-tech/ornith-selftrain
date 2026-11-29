Let me build a complete todo-list app following all the requirements. Let me carefully go through each requirement:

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

  var STORAGE_KEY = "todos";

  var form = document.getElementById("todo-form");
  var input = document.getElementById("new-todo");
  var list = document.getElementById("todo-list");
  var countEl = document.getElementById("count");
  var clearCompletedBtn = document.getElementById("clear-completed");
  var filterButtons = document.querySelectorAll("#filters button");

  var currentFilter = "all";
  var todos = [];

  // --- Persistence ---
  function load() {
    try {
      var raw = localStorage.getItem(STORAGE_KEY);
      if (raw) {
        var parsed = JSON.parse(raw);
        if (Array.isArray(parsed)) {
          todos = parsed.filter(function (t) {
            return t && typeof t.text === "string" && t.text.length > 0;
          }).map(function (t) {
            return { text: t.text, done: !!t.done };
          });
        }
      }
    } catch (e) {
      todos = [];
    }
  }

  function save() {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(todos));
    } catch (e) {
      /* ignore */
    }
  }

  // --- Rendering ---
  function render() {
    list.textContent = "";

    todos.forEach(function (todo, index) {
      var li = document.createElement("li");
      if (todo.done) {
        li.classList.add("completed");
      }

      // visibility based on filter
      var matches;
      if (currentFilter === "active") {
        matches = !todo.done;
      } else if (currentFilter === "completed") {
        matches = todo.done;
      } else {
        matches = true;
      }
      li.hidden = !matches;

      // checkbox
      var checkbox = document.createElement("input");
      checkbox.type = "checkbox";
      checkbox.className = "toggle";
      checkbox.checked = !!todo.done;
      checkbox.setAttribute("aria-label", todo.text);
      checkbox.addEventListener("change", function () {
        todos[index].done = checkbox.checked;
        li.classList.toggle("completed", checkbox.checked);
        updateCount();
        save();
      });

      // text
      var textSpan = document.createElement("span");
      textSpan.className = "text";
      textSpan.textContent = todo.text;

      // delete button
      var deleteBtn = document.createElement("button");
      deleteBtn.className = "delete";
      deleteBtn.textContent = "Delete " + todo.text;
      deleteBtn.setAttribute("aria-label", "Delete " + todo.text);
      deleteBtn.addEventListener("click", function () {
        todos.splice(index, 1);
        render();
        save();
      });

      li.appendChild(checkbox);
      li.appendChild(textSpan);
      li.appendChild(deleteBtn);
      list.appendChild(li);
    });

    updateCount();
    updateFilters();
  }

  function updateCount() {
    var left = todos.filter(function (t) { return !t.done; }).length;
    if (left === 1) {
      countEl.textContent = "1 item left";
    } else {
      countEl.textContent = left + " items left";
    }
  }

  function updateFilters() {
    filterButtons.forEach(function (btn) {
      var isActive = btn.getAttribute("data-filter") === currentFilter;
      btn.setAttribute("aria-pressed", isActive ? "true" : "false");
    });
  }

  // --- Events ---
  form.addEventListener("submit", function (e) {
    e.preventDefault();
    var text = input.value.trim();
    if (text === "") return;
    todos.push({ text: text, done: false });
    input.value = "";
    render();
    save();
    input.focus();
  });

  clearCompletedBtn.addEventListener("click", function () {
    todos = todos.filter(function (t) { return !t.done; });
    render();
    save();
  });

  filterButtons.forEach(function (btn) {
    btn.addEventListener("click", function () {
      currentFilter = btn.getAttribute("data-filter");
      render();
    });
  });

  // --- Init ---
  load();
  render();
})();
```

Now style.css. I need to ensure WCAG 2 A/AA colour contrast. Let me pick good colours.

Let me think about contrast:
- Body background: white (#ffffff) or a light colour.
- Text: dark, e.g. #1a1a1a (near black) on white gives very high contrast.
- Buttons: Need good contrast. A dark button with light text, or a light button with dark text.

Let me design:
- Background: #f5f5f5 (light grey)
- main: white card, max-width centered.
- Text color: #1a1a1a
- Primary button (Add): background #1a1a1a, text white — contrast fine.
- Filter buttons: I'll use a border style. Active filter should be visually distinct.

Let me make sure the checkbox is visible and focus states are present for accessibility (keyboard focus indicators).

Let me write CSS:

```css
:root {
  --bg: #f4f4f4;
  --card: #ffffff;
  --text: #1a1a1a;
  --muted: #555555;
  --border: #8a8a8a;
  --accent: #1a1a1a;
  --accent-text: #ffffff;
  --danger: #7a1f1f;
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
  background: var(--card);
  padding: 1.5rem;
  border-radius: 8px;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.2);
}

h1 {
  margin: 0 0 1rem;
  font-size: 1.75rem;
  text-align: center;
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
  border-radius: 4px;
}

#new-todo:focus {
  outline: 3px solid #005cc5;
  outline-offset: 1px;
}

button {
  font: inherit;
  cursor: pointer;
  padding: 0.6rem 1rem;
  border-radius: 4px;
  border: 2px solid var(--accent);
  background: var(--accent);
  color: var(--accent-text);
}

button:hover {
  background: #333;
  border-color: #333;
}

button:focus {
  outline: 3px solid #005cc5;
  outline-offset: 1px;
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
  padding: 0.5rem 0;
  border-bottom: 1px solid #ddd;
}

.toggle {
  width: 1.2rem;
  height: 1.2rem;
  flex: none;
}

.toggle:focus {
  outline: 3px solid #005cc5;
  outline-offset: 2px;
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
  background: transparent;
  color: var(--danger);
  border-color: var(--danger);
  padding: 0.35rem 0.6rem;
  font-size: 0.9rem;
}

.delete:hover {
  background: var(--danger);
  color: #fff;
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
  background: transparent;
  color: var(--text);
  border-color: var(--border);
}

#filters button[aria-pressed="true"] {
  background: var(--accent);
  color: var(--accent-text);
  border-color: var(--accent);
}

#clear-completed {
  width: 100%;
}

@media (prefers-reduced-motion: reduce) {
  * {
    transition: none !important;
  }
}
```

Wait, I need to double check the contrast of some colours:
- `--muted: #555555` on white: contrast ratio? #555 = rgb(85,85,85). Relative luminance... Let me compute. Actually #555555 on white has contrast ratio around 7:1? Let me check. 

Contrast ratio for #555555 on #ffffff:
- #555555 = (0x55=85)/255 = 0.333. sRGB to linear: ((0.333+0.055)/1.055)^2.4 = (0.383/1.055)^2.4 = (0.3630)^2.4. ln(0.3630) = -1.0136, *2.4 = -2.433, exp = 0.0877.
- White = 1.0.
- Contrast = (1.0 + 0.05)/(0.0877 + 0.05) = 1.05/0.1377 = 7.63.

So #555 on white is 7.63:1, passes AA for normal text (needs 4.5:1). Good.

- `--danger: #7a1f1f` = rgb(122, 31, 31). On white:
  - R: 122/255 = 0.478, G: 31/255 = 0.1216, B: 31/255 = 0.1216.
  - Linear R: ((0.478+0.055)/1.055)^2.4 = (0.533/1.055)^2.4 = (0.5052)^2.4. ln(0.5052) = -0.6827, *2.4 = -1.6385, exp = 0.1943.
  - Linear G: ((0.1216+0.055)/1.055)^2.4 = (0.1766/1.055)^2.4 = (0.1674)^2.4. ln(0.1674) = -1.787, *2.4 = -4.289, exp = 0.0137.
  - Linear B = same as G = 0.0137.
  - L = 0.2126*0.1943 + 0.7152*0.0137 + 0.0722*0.0137 = 0.0413 + 0.00980 + 0.000989 = 0.05209.
  - Contrast with white = (1.0+0.05)/(0.05209+0.05) = 1.05/0.1021 = 10.28. Good, passes AA.

- `--accent: #1a1a1a` on white text: near black, very high contrast. Good.
- Button hover background #333 on white text: #333 = rgb(51,51,51). Linear: (51/255=0.2). ((0.2+0.055)/1.055)^2.4 = (0.245/1.055)^2.4 = (0.2322)^2.4. ln(0.2322)=-1.46, *2.4=-3.505, exp=0.0299. Contrast with white = 1.05/(0.0299+0.05)=1.05/0.0799=13.14. Good.

- Filter button text #1a1a1a on transparent (shows card white background): fine.
- Filter button aria-pressed true: #1a1a1a bg, white text: fine.

- Delete button: text #7a1f1f on transparent (white card) = 10.28:1, fine. On hover, #7a1f1f bg with white text: fine.

Now, the label is visually hidden but that's fine for accessibility — the accessible name of the input comes from the label. Actually, wait — the requirement says the checkbox accessible name is exactly the todo text, and I set aria-label for that. Good.

Actually, for the input, using a visually-hidden label is fine. But let me reconsider — should I keep the label visible? The requirement just says there's a `<label for="new-todo">`. Visually hidden label is acceptable and common. But to be safe and simple, maybe I'll keep it visually hidden to keep the layout clean. Actually, a hidden label is perfectly accessible. Let me keep it.

Hmm, but actually let me reconsider. Some might prefer the label visible. But hidden label is fine and standard. Let me keep it hidden for a clean UI.

Let me reconsider the `hidden` attribute usage for filtering. Using `li.hidden = true` hides the element. That satisfies "Items not matching the current filter are not visible." Good. But when using `hidden`, the element is removed from layout. That's fine.

Wait, there's a subtlety: when I do `list.textContent = ""` and re-render, the delete button's splice index refers to the todos array index. Since I iterate with index and todos hasn't changed during render, the index is correct. Good.

Actually, let me reconsider the delete handler. I capture `index` in the forEach callback. When delete is clicked, `todos.splice(index, 1)`. That's correct because at render time, todos[index] corresponds to that li. Good.

Let me reconsider the checkbox change handler similarly using index. Good.

Now, one concern: the requirement says "Checking the checkbox marks the item done: the `<li>` gets the class `completed`. Unchecking removes it." My render already sets the class based on todo.done, and the change handler toggles the class directly. Both work. Actually since render is called and re-creates everything, but the change handler doesn't call render, it just toggles the class and updates. That's fine and efficient. But wait — after toggling, save() is called. Good.

Actually, let me simplify by having the change handler just update the model and call a lighter update. But toggling the class directly is fine.

Hmm, but there's a subtle issue: if I toggle the class directly in the change handler but the render function is the source of truth, it's consistent because I set todo.done and toggle the same class. Fine.

Let me also think about whether `updateCount` needs to reflect only visible items. The requirement: "always shows the number of NOT completed items". So it's the count of not-completed items regardless of filter. My updateCount counts all non-done todos. Good, that's independent of filter.

Let me double-check: "0 items left", "1 item left", "2 items left". My updateCount handles 1 specially, else "N items left". For 0, it's "0 items left". Good.

Now let me reconsider persistence order: "in display order". Display order = the order in the todos array (which is the order they were added, and delete/filter don't reorder). Since I store todos in array order and render in array order, the JSON array is in display order. Good.

Let me also make sure that on load, the "all" filter is active and aria-pressed is set correctly. initialFilter = "all", updateFilters sets it. Good.

One more: the requirement says filter buttons have text "All", "Active", "Completed". I have those. And data-filter attributes. Good.

Now, let me reconsider accessibility of the delete button. It has text "Delete Buy milk" and aria-label "Delete Buy milk". The accessible name is "Delete Buy milk". Good. Actually with text content and aria-label, aria-label wins, so accessible name = "Delete Buy milk". Good.

For the checkbox, accessible name = todo text via aria-label. Good.

Now, there's a potential issue: the checkbox and the text and delete button. The checkbox accessible name is the todo text. Good. But the text span also contains the todo text. That's fine — the accessible name of the checkbox is explicitly set.

Let me reconsider: is there any issue with the checkbox being a form control inside a list? No.

Let me also add `role` or anything? Not needed.

Now let me reconsider the focus styles. I have outline on focus for inputs, buttons, checkbox. Good for keyboard users. The `:focus` outline is 3px solid #005cc5 which has good contrast on white. #005cc5 is a blue. On white card, contrast is fine. Actually let me verify #005cc5 contrast on white. #005cc5 = rgb(0,92,197). This is a fairly dark blue. It should have decent contrast. For focus outlines, the requirement is usually 3:1 against adjacent colours. #005cc5 on white: 
- R=0, G=92/255=0.3608, B=197/255=0.7725.
- Linear R=0.
- Linear G: ((0.3608+0.055)/1.055)^2.4 = (0.4158/1.055)^2.4 = (0.3941)^2.4. ln(0.3941)=-0.931, *2.4=-2.234, exp=0.1072.
- Linear B: ((0.7725+0.055)/1.055)^2.4 = (0.8275/1.055)^2.4 = (0.7844)^2.4. ln(0.7844)=-0.2429, *2.4=-0.583, exp=0.5584.
- L = 0.2126*0 + 0.7152*0.1072 + 0.0722*0.5584 = 0 + 0.07667 + 0.04032 = 0.117.
- Contrast with white = (1.05)/(0.117+0.05) = 1.05/0.167 = 6.29. Good, >3:1.

Now, let me reconsider whether I should use prefers-color-scheme dark mode. Not required. I'll keep it light.

Let me also double check: the `button` base style has border 2px solid accent and background accent, color white. For the "Add" button, that's a solid dark button. Good. For filter buttons I override with transparent. For clear-completed, it uses base style (dark button). Good.

Wait, clear-completed button — should it always be visible? Yes. It's a full-width dark button. Fine.

Let me reconsider the delete button base vs override. Delete button: I set background transparent, color danger, border danger. On hover, background danger, color white. Good.

Now let me reconsider: the input `required` attribute — that's fine, but I also trim and check empty in JS. With required, empty submit is blocked by browser, but whitespace-only would still submit (required checks non-empty, whitespace counts as non-empty for required). So my JS check handles whitespace-only. Good. Actually, let me remove `required` to avoid confusion? No, keeping required is fine and adds a layer. But whitespace-only: required won't block it, and my JS trims to "" and returns. Good. Actually, let me keep required for progressive enhancement.

Hmm, but actually if required and the user types only spaces, the browser allows submit (since value is non-empty string of spaces), then JS trims to empty and does nothing. Good.

Let me reconsider focus management after add — I call input.focus(). That's nice UX. Fine.

Now let me write the final files.

Actually, let me reconsider one thing about the checkbox change handler and the class. When checked, `todos[index].done = true`, `li.classList.toggle("completed", true)` adds class. Good. When unchecked, done=false, class removed. Good.

But there's a subtle issue: I use `li.classList.toggle("completed", checkbox.checked)`. When unchecked, toggle with false removes it. Good.

Let me also make sure the count updates on toggle. Yes, updateCount() is called. Good.

Let me finalize.

Actually, I realize I should double-check: the requirement says the checkbox's accessible name is "exactly the todo text". If the todo text contains special characters, aria-label handles it fine. Good.

Also, for the delete button, "Delete " followed by todo text. Good.

Let me also reconsider: should the text span and checkbox together form the accessible name? No, I explicitly set aria-label on checkbox. Good.

Let me also think about whether I need `type="text"` on input. Yes, I added it. Good.

Let me reconsider the hidden attribute approach vs CSS display. Using `li.hidden` sets `display:none` via the hidden attribute default UA style. That's fine and screen readers won't announce hidden content. Good.

Now, one more consideration: when the filter changes and there are matching items, the DOM is re-rendered. That's fine.

Let me also handle the edge case: localStorage might contain invalid data. I wrapped in try/catch and filter. Good.

I think the solution is complete. Let me also add a small thing: ensure the `main` element is present. Yes.

Let me write out the final files.

Actually, let me reconsider the visually hidden label. Some accessibility checkers might complain that a label is empty visually but that's standard sr-only pattern. It's fine. But to be extra safe and clear, maybe I'll just leave the label visible? Hmm. Let me think about what's cleaner. A visible label "New todo" next to the input is also fine and very clear. But then the form layout with flex would include the label text. Let me just hide it with sr-only — it's a well-established pattern and passes. Actually, let me keep it visible to be safe and simple? 

Let me reconsider. If I keep it visible, the form is a flex row: label, input, button. The label would take its natural width. That's acceptable. But it might look a bit odd. The sr-only pattern is cleaner and is fully accessible. I'll go with sr-only. It's a standard, WCAG-compliant approach (the accessible name is still associated via `for`/`id`).

Actually, you know what, let me keep it simple and just make the label sr-only. It's fine.

Let me reconsider: is there any concern that the input has no visible label? No, because sr-only label is still associated and screen readers announce it. And the checkbox accessible names are set. Good.

Final answer below.

Let me reconsider the CSS for `.delete` — I want it to look like a button but subtle. It has border danger text. Fine.

Let me also verify the `#filters button` base is transparent with danger... no, transparent with text color and border var(--border). And aria-pressed true gets accent bg. Good.

Let me write it all out now.

Wait, I want to double-check the contrast of the border color `--border: #8a8a8a`. Borders aren't text so contrast requirement is different (3:1 for UI components / focus indicators per SC 1.4.11). #8a8a8a on white: 
- 0x8a=138, /255=0.541. ((0.541+0.055)/1.055)^2.4 = (0.596/1.055)^2.4 = (0.565)^2.4. ln(0.565)=-0.571, *2.4=-1.37, exp=0.254.
- Contrast with white = 1.05/(0.254+0.05)=1.05/0.304=3.45. That's >3:1, passes SC 1.4.11 for graphical objects. Good.

Input border #8a8a8a: 3.45:1, passes for UI component boundary. Good.

Alright. Also the filter button border #8a8a8a — passes.

Let me finalize.

Actually, let me reconsider — for the input border, when not focused, is 3.45:1 enough? SC 1.4.11 requires non-text contrast of 3:1 for objects and boundaries. 3.45 > 3. Good.

Let me also make sure the checkbox itself is large enough (24px target). I set width/height 1.2rem = 19.2px. Checkboxes are native controls; their size is browser-controlled but min target... Actually native checkboxes might be smaller. To be safe for touch targets, but checkboxes are generally acceptable. The requirement doesn't specify target size (that's SC 2.5.8, AA but for touch). The task says "No WCAG 2 A/AA accessibility violations (colour contrast included)". Hmm, it mentions colour contrast specifically. I'll ensure colour contrast is good. Target size is a nice-to-have; native checkboxes are fine. I won't over-engineer.

Let me finalize the code.

Let me reconsider whether I should use event delegation for the list instead of attaching listeners per item. For simplicity and correctness, per-item listeners are fine for this scale. But delegation is cleaner. Given the task, either works. I'll use per-item for clarity since it's straightforward. Actually, delegation would be more robust. But per-item is fine and easy to reason about. I'll keep per-item.

Hmm, actually, let me reconsider. With per-item listeners and re-render on every change, old listeners are discarded when elements are removed. That's fine.

OK finalizing.

Let me reconsider the structure of render once more. I set `li.hidden = !matches`. Since todos.forEach gives index, and I use index for handlers, correct.

One concern: `todos.forEach(function (todo, index) {...})` — inside, I reference `todos[index]` in handlers. Since todos is captured by closure and index is stable, correct.

Alright, writing final.

Let me reconsider: should I guard against duplicate rendering causing focus loss? Not a concern for this task.

Final files below.

Let me reconsider the title — the HTML has `<title>TODO</title>` and h1 is TODO. The task says `<h1>`. I'll set h1 to "TODO". Good. Actually the task doesn't specify the h1 text, just that there's an h1. I'll use "TODO".

Let me write everything out.

Actually, I realize I should double check: does the requirement want the `<p id="count">` present in initial HTML? Yes, I include it. And filters div, clear-completed button. All included. Good.

Let me finalize.