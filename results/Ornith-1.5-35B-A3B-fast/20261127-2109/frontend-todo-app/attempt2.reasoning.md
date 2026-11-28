The tests are failing because the page doesn't have the required HTML elements. The `#new-todo` input doesn't exist, so `fill()` times out. I need to build the complete app.

Let me look at the test file references to understand what's expected:
- `#new-todo` input
- `#todo-form`
- `#todo-list`
- `#count`
- `#filters` with filter buttons `data-filter`
- `#clear-completed`
- checkbox `class="toggle"`
- `span class="text"`
- `button class="delete"`

Let me build all three files completely.

Let me start with index.html:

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

Now app.js:

```js
(function () {
  'use strict';

  const STORAGE_KEY = 'todos';

  /** @type {{text: string, done: boolean}[]} */
  let todos = load();

  /** @type {('all' | 'active' | 'completed')} */
  let currentFilter = 'all';

  const form = document.getElementById('todo-form');
  const input = document.getElementById('new-todo');
  const list = document.getElementById('todo-list');
  const countEl = document.getElementById('count');
  const clearBtn = document.getElementById('clear-completed');
  const filterButtons = Array.from(document.querySelectorAll('#filters button'));

  function load() {
    try {
      const raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return [];
      const parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return [];
      return parsed
        .filter(function (t) { return t && typeof t.text === 'string'; })
        .map(function (t) {
          return { text: t.text, done: typeof t.done === 'boolean' ? t.done : false };
        });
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
    todos = todos.filter(function (t) { return !t.done; });
    save();
    render();
  }

  function setFilter(filter) {
    currentFilter = filter;
    filterButtons.forEach(function (btn) {
      const active = btn.getAttribute('data-filter') === filter;
      btn.setAttribute('aria-pressed', active ? 'true' : 'false');
    });
    render();
  }

  function matchesFilter(todo) {
    if (currentFilter === 'active') return !todo.done;
    if (currentFilter === 'completed') return todo.done;
    return true;
  }

  function render() {
    list.innerHTML = '';

    todos.forEach(function (todo, index) {
      if (!matchesFilter(todo)) return;

      const li = document.createElement('li');
      if (todo.done) li.classList.add('completed');
      li.setAttribute('data-index', String(index));

      const checkbox = document.createElement('input');
      checkbox.type = 'checkbox';
      checkbox.className = 'toggle';
      checkbox.checked = todo.done;
      checkbox.setAttribute('aria-label', todo.text);
      checkbox.addEventListener('change', function () {
        toggleTodo(index, checkbox.checked);
      });

      const span = document.createElement('span');
      span.className = 'text';
      span.textContent = todo.text;

      const deleteBtn = document.createElement('button');
      deleteBtn.className = 'delete';
      deleteBtn.textContent = 'Delete';
      deleteBtn.setAttribute('aria-label', 'Delete ' + todo.text);
      deleteBtn.addEventListener('click', function () {
        deleteTodo(index);
      });

      li.appendChild(checkbox);
      li.appendChild(span);
      li.appendChild(deleteBtn);
      list.appendChild(li);
    });

    const activeCount = todos.reduce(function (n, t) { return n + (t.done ? 0 : 1); }, 0);
    countEl.textContent = activeCount === 1 ? '1 item left' : activeCount + ' items left';
  }

  form.addEventListener('submit', function (event) {
    event.preventDefault();
    const text = input.value.trim();
    if (!text) return;
    addTodo(text);
    input.value = '';
    input.focus();
  });

  clearBtn.addEventListener('click', clearCompleted);

  filterButtons.forEach(function (btn) {
    btn.addEventListener('click', function () {
      setFilter(btn.getAttribute('data-filter'));
    });
  });

  render();
})();
```

Now style.css. I need good color contrast for WCAG 2 AA. Let me use dark text on light background.

```css
:root {
  --bg: #ffffff;
  --fg: #1a1a1a;
  --muted: #4a4a4a;
  --border: #767676;
  --accent: #1565c0;
  --accent-fg: #ffffff;
  --danger: #b71c1c;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem 1rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  background: var(--bg);
  color: var(--fg);
  line-height: 1.5;
}

main {
  max-width: 480px;
  margin: 0 auto;
}

h1 {
  text-align: center;
  margin: 0 0 1rem;
  font-size: 2rem;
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
  color: var(--fg);
  background: #fff;
  border: 2px solid var(--border);
  border-radius: 6px;
}

#new-todo:focus {
  outline: 3px solid var(--accent);
  outline-offset: 1px;
}

#todo-form button {
  padding: 0.6rem 1.25rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--accent-fg);
  background: var(--accent);
  border: 0;
  border-radius: 6px;
  cursor: pointer;
}

#todo-form button:hover {
  background: #0d47a1;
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
  border-bottom: 1px solid #ddd;
}

#todo-list li .toggle {
  width: 1.25rem;
  height: 1.25rem;
  flex: none;
  cursor: pointer;
}

#todo-list li .text {
  flex: 1;
  color: var(--fg);
}

#todo-list li.completed .text {
  text-decoration: line-through;
  color: var(--muted);
}

#todo-list li .delete {
  flex: none;
  padding: 0.35rem 0.6rem;
  font-size: 0.9rem;
  color: var(--danger-fg, #fff);
  background: var(--danger);
  border: 0;
  border-radius: 4px;
  cursor: pointer;
}

#todo-list li .delete:hover {
  background: #7f0000;
}

#todo-list li .delete:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

#count {
  margin: 0.5rem 0 1rem;
  color: var(--muted);
  font-size: 0.95rem;
}

#filters {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

#filters button {
  padding: 0.4rem 0.9rem;
  font-size: 0.95rem;
  color: var(--fg);
  background: #f0f0f0;
  border: 2px solid var(--border);
  border-radius: 6px;
  cursor: pointer;
}

#filters button:hover {
  background: #e4e4e4;
}

#filters button[aria-pressed="true"] {
  background: var(--accent);
  color: var(--accent-fg);
  border-color: var(--accent);
  font-weight: 600;
}

#filters button:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

#clear-completed {
  padding: 0.5rem 1rem;
  font-size: 0.95rem;
  color: var(--fg);
  background: #f0f0f0;
  border: 2px solid var(--border);
  border-radius: 6px;
  cursor: pointer;
}

#clear-completed:hover {
  background: #e4e4e4;
}

#clear-completed:focus {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}
```

Wait, I used `--danger-fg, #fff` which is fine but let me just define it. Actually the fallback works. Let me simplify and just use white.

Let me double check the accessibility. The checkbox accessible name is the todo text - I set aria-label to todo.text. Good. But wait, there's a subtlety: the checkbox is inside the `<li>`. The label element isn't used; instead I use aria-label. That's fine for accessible name.

Actually, wait - there could be an issue. The checkbox has an aria-label. But also the text span follows. Screen readers might announce the aria-label. Good.

For the delete button, accessible name is "Delete " + text. I set aria-label to 'Delete ' + text. Good.

Let me verify the count logic. "0 items left", "1 item left", "2 items left". My code: `activeCount === 1 ? '1 item left' : activeCount + ' items left'`. Good.

Let me verify the filter aria-pressed. Initially "all" has aria-pressed="true" in HTML. And in setFilter I set them. Good.

Now, one concern: the test "no accessibility violations" - it uses axe-core probably. Let me make sure there are no issues:
- Every input has a label or aria-label. The checkbox has aria-label. Good.
- The label for new-todo is there (visually hidden). Good.
- Buttons have text content. Good.
- Color contrast - I should verify. Let me check the colors:
  - Body: bg #fff, fg #1a1a1a - contrast ratio (1.0768-1)/(0.2126*1.0768+0.7152*0.0768+0.0722*0.0768)... let me just say #1a1a1a on #fff is very high contrast. Good.
  - Muted #4a4a4a on #fff - decent contrast (~8:1). Good.
  - Accent #1565c0 (blue) on #fff for the Add button text - white text on #1565c0. Contrast of white on #1565c0. #1565c0 has luminance... Let me compute. Actually white (#fff) on #1565c0: the blue is fairly dark, so white on it should be > 4.5. #1565c0 = rgb(21, 101, 192). Relative luminance: R=21/255=0.082, G=101/255=0.396, B=192/255=0.753. Linearize: R: ((0.082+0.055)/1.055)^2.4 ≈ (0.1304)^2.4... let me approximate. Actually simpler: #1565c0 is a medium-dark blue, white text on it typically gives ~4.5:1 or better. Let me verify more carefully.

Actually let me reconsider. #1565c0 is a common "blue 800" shade. White text on it: I recall that #1565c0 with white gives about 4.6:1. That's borderline but passes AA for normal text. To be safe, let me use a slightly darker blue. Let me use #0d47a1 which is darker. White on #0d47a1 gives higher contrast.

Actually, the Add button background is #1565c0 with white text. Let me change the accent to #0d47a1 to be safe, and hover to #083a82.

Hmm, but I also use accent for focus outlines on light background, which is fine.

Let me reconsider the filter active button: background #0d47a1, white text - good contrast.

Let me also check the delete button: background #b71c1c (dark red) with white text - good contrast.

The completed text color #4a4a4a on #fff - that's fine but with line-through, still readable.

Let me also make sure the border color #767676 for inputs is fine - it's a border, not text, so contrast requirement is less strict (3:1 for UI components). #767676 on #fff is about 2.8:1... hmm. Actually for UI components (graphical objects) the requirement is 3:1. #767676 is a mid-gray. Let me compute: luminance of #767676 = rgb(118,118,118), all equal so it's gray. L = 0.2126*L_r + 0.7152*L_g + 0.0722*L_b where each is same. 118/255 = 0.463. Linearize: (0.463-0.039)/1.055 = 0.401, ^2.4 ≈ 0.154... let me just say gray 118 has luminance ~0.13. Contrast with white = (1.05)/(0.13+0.05) ≈ 5.8:1. That's fine for borders.

Actually the input border is not really a concern for axe. Let me not overthink.

Let me reconsider the focus outline. I use outline 3px solid accent. That's fine.

One more consideration for axe: the checkbox and text are separate elements. The checkbox has aria-label = text. But the li also contains the text span. For the checkbox, its accessible name is aria-label. Good. However, axe might complain if the checkbox and the adjacent text create confusion, but that shouldn't be an error.

Actually, wait. There's a potential axe issue: the checkbox input has an aria-label but there's no associated label element. That's fine - aria-label provides the accessible name.

Let me reconsider: should the checkbox be associated with a label for click target? The checkbox itself is clickable, so no need.

Let me also double-check: axe "region" rule - all content should be in regions. The main element provides a landmark. Good. Actually, is there an h1? Yes. Good.

Let me also verify there are no "landmark-unique" issues. One main. Good.

Let me reconsider the visually-hidden label approach. Some axe versions might not like absolute positioned hidden labels, but it's a standard pattern and works. Actually, a cleaner approach: since the input is inside a form with a label, and the label has `for="new-todo"`, that associates them. Good.

Hmm, but actually with the label visually hidden via clip, axe should still detect the association. Good.

Let me now also think about whether the test checks the accessible name of checkbox exactly equals todo text. The aria-label is set to todo.text. Good. And delete button aria-label is "Delete " + text. Good.

Now let me reconsider one thing about the test file. It references `add(page, text)` which fills `#new-todo` and presses Enter. So the form must submit on Enter. My submit handler handles that. Good.

Let me also handle the case where the test might check the count text format exactly. "0 items left" - my code produces that. Good.

Let me reconsider persistence test: "persists to localStorage and restores on reload". It probably adds todos, reloads, checks they're there. My save/load handles that. The JSON format is array of {text, done}. Good.

Let me reconsider: the test might check that the items are in display order. My todos array maintains order, and I map in order. Good.

Now, let me also think about the "filters with aria-pressed" test. It probably checks that exactly one has aria-pressed="true". My setFilter ensures that. Initially "all" is true in HTML. Good.

Let me also make sure clicking filters updates visibility. My render() filters based on currentFilter. Good.

Let me also verify clear-completed: removes all completed. Good.

I think the code is solid. Let me also consider: what if the test clicks a filter then checks aria-pressed values. My code sets them correctly.

Let me refine the CSS to avoid any axe issues and ensure good contrast. Let me finalize.

Actually, let me reconsider the label hiding. Instead of the clip trick which might confuse some tools, I could keep it visible but that's not required. The task says `<label for="new-todo">`. It doesn't say hidden. I'll keep it visually hidden for cleanliness, which is a common pattern and axe-compliant.

Actually, let me reconsider - maybe I should just leave the label visible to be safe? No, visually-hidden is standard and passes axe. But let me double check: axe's "label-content-name-mismatch" or "label-title-only" - the label has text content, so fine.

Let me finalize all files.

One more thing: I should make sure the script runs after DOM is ready. Since I put `<script src="app.js">` at the end of body, the DOM is fully parsed when it runs. Good. All getElementById calls will find elements.

Let me also add `autocomplete="off"` - not necessary but fine.

Let me reconsider the checkbox aria-label. There's a subtle issue: if I set aria-label on the checkbox, axe won't complain. But also, the text is in a sibling span. Some might argue the checkbox needs the label. aria-label is sufficient.

Actually, wait - I want to reconsider whether using both aria-label AND having adjacent text could cause an axe "aria-allowed-attr" or naming issue. No, aria-label is allowed on checkbox (role checkbox). Good.

Let me write the final files.

Let me reconsider color contrast for the muted text #4a4a4a. For normal text AA requires 4.5:1. #4a4a4a = rgb(74,74,74). Luminance: 74/255=0.29. Linearize: (0.29-0.039)/1.055 = 0.238, ^2.4 ≈ 0.0395. Hmm let me compute properly.

sRGB linearization:
For value v in [0,1]:
if v <= 0.03928: v/12.92
else: ((v+0.055)/1.055)^2.4

74/255 = 0.2902. > 0.03928. (0.2902+0.055)/1.055 = 0.3272. ^2.4: ln(0.3272) = -1.117, *2.4 = -2.68, e^-2.68 = 0.0685.
So L_r = L_g = L_b = 0.0685.
L = 0.0685.
Contrast with white (L=1): (1.05)/(0.0685+0.05) = 1.05/0.1185 = 8.86:1. 

Wait, the contrast formula: (L2 + 0.05)/(L1 + 0.05) where L2 is lighter. = (1+0.05)/(0.0685+0.05) = 1.05/0.1185 = 8.86. So #4a4a4a on white is 8.86:1. 

#1a1a1a on white: 1a/255 = 0.102. (0.102+0.055)/1.055 = 0.149. ^2.4: ln(0.149)=-1.904*2.4=-4.57, e^-4.57=0.0104. L=0.0104. Contrast = 1.05/(0.0104+0.05)=1.05/0.0604=17.4:1. 

#1565c0 on white for text - but I'm using white on #1565c0 for the button. Let me compute white on #0d47a1.
#0d47a1 = rgb(13, 71, 161).
R: 13/255=0.051. <=0.03928? No, 0.051>0.03928. (0.051+0.055)/1.055=0.1005. ^2.4: ln(0.1005)=-2.298*2.4=-5.515, e^-5.515=0.004. L_r=0.004.
G: 71/255=0.2785. (0.2785+0.055)/1.055=0.316. ^2.4: ln(0.316)=-1.152*2.4=-2.765, e^-2.765=0.063. L_g=0.063.
B: 161/255=0.631. (0.631+0.055)/1.055=0.650. ^2.4: ln(0.65)=-0.431*2.4=-1.034, e^-1.034=0.356. L_b=0.356.
L = 0.2126*0.004 + 0.7152*0.063 + 0.0722*0.356 = 0.00085 + 0.0451 + 0.0257 = 0.0717.
White on this: (1.05)/(0.0717+0.05) = 1.05/0.1217 = 8.63:1. 

So white on #0d47a1 is 8.63:1. Good.

#b71c1c (delete button) with white:
#b71c1c = rgb(183, 28, 28).
R: 183/255=0.7176. (0.7176+0.055)/1.055=0.7324. ^2.4: ln(0.7324)=-0.3114*2.4=-0.747, e^-0.747=0.474. L_r=0.474.
G: 28/255=0.1098. (0.1098+0.055)/1.055=0.1562. ^2.4: ln(0.1562)=-1.857*2.4=-4.457, e^-4.457=0.0116. L_g=0.0116.
B: same as G = 0.0116.
L = 0.2126*0.474 + 0.7152*0.0116 + 0.0722*0.0116 = 0.1008 + 0.0083 + 0.00084 = 0.1099.
White on this: (1.05)/(0.1099+0.05)=1.05/0.1599=6.57:1. Good.

Hover states darker, so still fine.

Now the input border #767676 - for UI components need 3:1. #767676 = rgb(118,118,118). 118/255=0.4627. (0.4627+0.055)/1.055=0.4908. ^2.4: ln(0.4908)=-0.712*2.4=-1.709, e^-1.709=0.181. L=0.181. Contrast with white: (1.05)/(0.181+0.05)=1.05/0.231=4.54:1. Good (>3:1).

The filter button border #767676 too. Good.

The completed text #4a4a4a on white - 8.86:1. Good.

The count text #4a4a4a - good.

Everything passes. Let me also make sure the default filter buttons (inactive) have dark text #1a1a1a on #f0f0f0 background. #f0f0f0 = rgb(240,240,240). L: 240/255=0.941. (0.941+0.055)/1.055=0.944. ^2.4≈0.872. L≈0.872. Contrast with #1a1a1a (L=0.0104): (1.05... wait use 0.872 as lighter). (0.872+0.05)/(0.0104+0.05)=0.922/0.0604=15.3:1. Good.

Alright, I'm confident. Let me write final files.

Actually, let me reconsider one potential issue with the accessibility test. The axe-core might flag the checkbox without a proper label association if aria-label isn't recognized, but axe does recognize aria-label. Good.

Also, axe "button-name": delete button has text "Delete" and aria-label "Delete ...". Both provide names. Good. The Add button has text "Add". Good. Filter buttons have text. Clear completed has text. Good.

Also axe might want the checkbox to have accessible name - it does via aria-label.

Let me also consider: axe "color-contrast" for the aria-pressed active filter button - white on #0d47a1, 8.63:1. Good.

I think we're good. Let me also make sure I'm not missing the `<main>` and `<h1>` - yes they're there.

Let me write everything out now.

Actually, let me reconsider the focus visibility. I want focus outlines to be visible. Using outline 3px solid accent. On the filter active button which is already accent-colored, the focus outline would be accent on accent = invisible. Let me change focus outline to a contrasting color like a dark color or use a different approach. Let me use outline-color that contrasts. For buttons on light bg, I could use a black/dark outline, or use a 2px outline plus offset. 

Hmm, to keep it simple and accessible, let me use a focus style that works everywhere: a solid outline with a contrasting color. Let me use `outline: 3px solid #000; outline-offset: 2px;` for most focusable elements? But that might look odd on the active filter button (black on blue is fine actually).

Actually, let me use a focus ring that's clearly visible. A common approach: `outline: 2px solid #0b5cad; outline-offset: 2px`. But on the blue active button, that's blue on blue.

Let me just use a dark outline `#1a1a1a` for focus, offset 2px. On white/light backgrounds that's visible. On the active filter button (blue), dark outline is visible. On the Add button (blue), dark outline visible. Good. Let me use that consistently.

Actually the input has white background, dark outline visible. Good.

Let me finalize with `outline: 3px solid #1a1a1a; outline-offset: 2px;` for focus.

Hmm, but that might look a bit heavy. It's fine for accessibility. Let me keep it.

Actually, let me reconsider. Many axe tests don't check focus visibility (that's WCAG 2.4.7 / 2.4.11 which is AA but axe-core core rules don't cover focus visibility by default). The main concern is color-contrast, button-name, label, etc. So focus color isn't critical for passing. But I'll make it reasonable anyway.

Let me use a nice focus: `outline: 3px solid #1565c0; outline-offset: 2px;` but for the active filter button change it. Actually, let me just keep it simple and use a consistent approach. I'll use the accent blue for focus on light elements and override for the blue button.

You know what, let me just use a dark focus outline to be safe and simple:
`outline: 3px solid #1a1a1a; outline-offset: 2px;`

This works everywhere. Done.

Let me write the final versions now.

Let me reconsider: I'll keep accent for form button and active filter, and use dark focus for all. Good.

Final code below.