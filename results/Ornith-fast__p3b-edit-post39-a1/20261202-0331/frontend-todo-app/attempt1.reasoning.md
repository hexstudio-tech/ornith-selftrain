Let me build a complete todo-list app following all the requirements. Let me carefully go through each requirement.

Requirements:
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

Let me plan the HTML structure.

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

Now for the accessibility of the checkbox: "whose accessible name is exactly the todo text". So I need to give the checkbox an accessible name equal to the todo text. I can use `<label>` associated with the checkbox, or `aria-label`. Using a `<label for="...">` with matching id is the cleanest, but the checkbox id would need to be unique per todo. Actually, let me use aria-label on the checkbox, or wrap. But the requirement says the checkbox's accessible name is exactly the todo text. If I use aria-label="Buy milk", the accessible name is "Buy milk". That works.

But wait, there's a subtlety. If I put a `<label>` inside the `<li>` that wraps the checkbox, the accessible name would be the label text. Let me think about the structure.

The `<li>` contains:
- checkbox
- span.text with todo text
- delete button

If I use aria-label on the checkbox, the accessible name is the todo text. That's clean and avoids extra DOM. Let me use aria-label.

Actually, let me reconsider. Using aria-label is fine for accessibility. The accessible name computation for an input with aria-label uses the aria-label value. So `aria-label="Buy milk"` gives accessible name "Buy milk". Good.

For the delete button: accessible name "Delete " followed by the todo text. So `<button class="delete">Delete <span class="sr-only">Buy milk</span></button>` or use aria-label="Delete Buy milk". Using aria-label is simplest and reliable. But wait, if I put text inside the button like "Delete Buy milk", the accessible name would be "Delete Buy milk" too. But the requirement example is "Delete Buy milk". Let me just use aria-label to be safe and explicit. Actually, having visible text could be nice, but the requirement just says the accessible name. Let me think about what's cleanest.

Actually, for a delete button, it's common to have an icon (like ✕) with an accessible name. But to be safe and simple, I'll use aria-label="Delete " + text. Hmm, but that means the button has no visible text, which might look weird. Let me add visible "Delete" text and use aria-label for the full name. Actually, let me just put the visible text as the todo text and use aria-label. 

Let me think. The cleanest: `<button class="delete" aria-label="Delete Buy milk">✕</button>`. This gives accessible name "Delete Buy milk". But an icon-only button... Let me make it have a visible label. Actually, I'll show "Delete" visible and rely on aria-label for full accessible name. Hmm, but then there might be redundancy issues. Let me just do:

```html
<button class="delete" aria-label="Delete Buy milk">Delete</button>
```

Accessible name = "Delete Delete"? No. When a button has both text content and aria-label, the aria-label takes precedence. So accessible name = "Delete Buy milk". Visible text shown = "Delete". That's fine.

Actually, let me reconsider - maybe simpler to just have the button text be the todo text with aria-label. Let me do:

```html
<button class="delete" aria-label="Delete Buy milk">Delete</button>
```

Good enough. Or I could show the text. Let me keep it simple with "Delete" visible text and aria-label.

Now, the checkbox accessible name. Let me use aria-label on the checkbox. But there's a concern: if the todo text contains special characters, aria-label handles it fine as it's just a string. Good.

Now let me think about the data model. I'll keep an array of `{text, done}` in memory, plus a current filter. Actually, I can derive everything from the DOM, but it's cleaner to keep a data array.

Let me use a data array `todos` = array of `{text, done}`. On each change, re-render or update. Actually, let me keep the DOM as source of truth for rendering but maintain a data array for persistence. Hmm.

Let me think about the cleanest approach. I'll maintain `todos` array. Functions:
- `load()`: read from localStorage, parse, set todos.
- `save()`: write todos to localStorage.
- `render()`: rebuild the list DOM from todos, apply filter, update count, update filter buttons.

Rebuilding the whole list on each change is simplest and avoids bugs. Let me do that.

But rebuilding loses focus... that's fine for a todo app. Actually, when typing and adding, we clear the input. Rebuilding the list is fine.

Let me write render():

```js
function render() {
  const list = document.getElementById('todo-list');
  list.innerHTML = '';
  const filter = currentFilter;
  todos.forEach((todo, index) => {
    const matching = (filter === 'all') || (filter === 'active' && !todo.done) || (filter === 'completed' && todo.done);
    if (!matching) return;
    const li = document.createElement('li');
    if (todo.done) li.classList.add('completed');
    
    const checkbox = document.createElement('input');
    checkbox.type = 'checkbox';
    checkbox.className = 'toggle';
    checkbox.checked = todo.done;
    checkbox.setAttribute('aria-label', todo.text);
    checkbox.addEventListener('change', () => {
      todos[index].done = checkbox.checked;
      save();
      // re-render to update completed class and count
      render();
    });
    
    const span = document.createElement('span');
    span.className = 'text';
    span.textContent = todo.text;
    
    const deleteBtn = document.createElement('button');
    deleteBtn.type = 'button';
    deleteBtn.className = 'delete';
    deleteBtn.setAttribute('aria-label', 'Delete ' + todo.text);
    deleteBtn.textContent = 'Delete';
    deleteBtn.addEventListener('click', () => {
      todos.splice(index, 1);
      save();
      render();
    });
    
    li.appendChild(checkbox);
    li.appendChild(span);
    li.appendChild(deleteBtn);
    list.appendChild(li);
  });
  
  updateCount();
  updateFilters();
}
```

Wait, but there's an issue with re-rendering on checkbox change - it will reset focus. That's acceptable. But actually, re-rendering on every change might cause issues if the user is interacting. For a todo app it's fine.

Actually, let me reconsider. Re-rendering rebuilds all DOM nodes. When a user clicks a checkbox, the checkbox gets a change event, we update todos and re-render. The new checkbox will be checked (since todo.done is set). Good. Focus moves but that's acceptable.

Hmm, but actually there could be a subtle issue: re-rendering on checkbox change means the input field... no, input is separate. Fine.

Let me reconsider whether to re-render the whole thing or just update. Re-rendering whole thing is simpler and less error-prone. Let me go with it.

updateCount():
```js
function updateCount() {
  const left = todos.filter(t => !t.done).length;
  const count = document.getElementById('count');
  if (left === 1) {
    count.textContent = '1 item left';
  } else {
    count.textContent = left + ' items left';
  }
}
```

updateFilters():
```js
function updateFilters() {
  document.querySelectorAll('#filters button').forEach(btn => {
    btn.setAttribute('aria-pressed', btn.dataset.filter === currentFilter ? 'true' : 'false');
  });
}
```

Form submit:
```js
form.addEventListener('submit', (e) => {
  e.preventDefault();
  const text = input.value.trim();
  if (!text) return;
  todos.push({text, done: false});
  input.value = '';
  save();
  render();
});
```

Filter buttons:
```js
document.querySelectorAll('#filters button').forEach(btn => {
  btn.addEventListener('click', () => {
    currentFilter = btn.dataset.filter;
    render();
  });
});
```

Clear completed:
```js
clearBtn.addEventListener('click', () => {
  todos = todos.filter(t => !t.done);
  save();
  render();
});
```

Load:
```js
function load() {
  const raw = localStorage.getItem('todos');
  if (raw) {
    try {
      const parsed = JSON.parse(raw);
      if (Array.isArray(parsed)) {
        todos = parsed.filter(t => t && typeof t.text === 'string').map(t => ({text: t.text, done: !!t.done}));
      }
    } catch (e) {
      // ignore
    }
  }
}
```

save:
```js
function save() {
  localStorage.setItem('todos', JSON.stringify(todos));
}
```

Init:
```js
let todos = [];
let currentFilter = 'all';

document.addEventListener('DOMContentLoaded', () => {
  load();
  render();
  // attach form, filter, clear handlers
});
```

Let me attach event listeners inside DOMContentLoaded.

Now let me think about the "items not matching the current filter are not visible". Using display none or not rendering them? If I don't render them, they're not in DOM. But requirement says "not visible". Not rendering is a valid way to make them not visible. But wait, requirement 5 says "Items not matching the current filter are not visible." Not rendering them satisfies this. However, some might argue that we should keep them in DOM but hide with CSS. Either works for "not visible". But if I rebuild the list each render, I just skip non-matching items. That's fine.

However, there's a consideration: the count should still show NOT completed items regardless of filter. Since count is computed from todos array, it's correct regardless of filter. Good.

Now, accessibility: color contrast. I need to ensure good contrast. Let me pick a color scheme with high contrast. Dark text on light background, etc.

Let me design a clean, accessible theme.

Colors:
- Background: #f5f5f5 (light)
- Container: white
- Text: #1a1a1a (very dark, good contrast on white)
- Primary button: #2563eb (blue) with white text — check contrast. #2563eb on white: contrast ratio ~ 3.5:1? Let me check. Actually for buttons, text on button needs 4.5:1 for normal text. #2563eb (RGB 37,99,235) on white... Let me compute. Hmm, blue might not have enough contrast. Let me use a darker blue like #1d4ed8 or #1a56db.

Let me compute contrast for #1d4ed8 on white. 
Luminance calculation:
For #1d4ed8 = RGB(29, 78, 216).
R = 29/255 = 0.1137, linearize: ((0.1137+0.055)/1.055)^2.4 = (0.1600)^2.4. Let me compute: 0.16^2.4. ln(0.16) = -1.833, *2.4 = -4.399, exp = 0.01227.
G = 78/255 = 0.3059, ((0.3059+0.055)/1.055)^2.4 = (0.3421)^2.4. ln(0.3421) = -1.0724, *2.4 = -2.574, exp = 0.0762.
B = 216/255 = 0.8471, ((0.8471+0.055)/1.055)^2.4 = (0.8551)^2.4. ln(0.8551) = -0.1566, *2.4 = -0.3758, exp = 0.6868.
L = 0.2126*0.01227 + 0.7152*0.0762 + 0.0722*0.6868 = 0.002608 + 0.054498 + 0.049587 = 0.106693.
White luminance = 1.0.
Contrast = (1.0 + 0.05) / (0.106693 + 0.05) = 1.05 / 0.156693 = 6.70. 

So #1d4ed8 on white gives ~6.7:1, which passes AA for normal text. Good.

Actually, let me reconsider. Let me just use a well-known accessible blue. #1d4ed8 works.

For the delete button, I want a red-ish but accessible. Let me use #b91c1c (dark red) or #991b1b. On white, #991b1b:
RGB(153, 27, 27).
R = 153/255 = 0.6, ((0.6+0.055)/1.055)^2.4 = (0.6209)^2.4. ln(0.6209) = -0.4767, *2.4 = -1.144, exp = 0.3185.
Same for G and B.
L = (0.2126+0.7152+0.0722)*0.3185 = 1.0*0.3185 = 0.3185.
Contrast with white = 1.05/(0.3185+0.05) = 1.05/0.3685 = 2.85. That's too low for white text.

So white text on #991b1b is 2.85:1, fails. Let me use darker red #7f1d1d:
RGB(127, 29, 29).
R = 127/255 = 0.498, ((0.498+0.055)/1.055)^2.4 = (0.5242)^2.4. ln(0.5242) = -0.646, *2.4 = -1.550, exp = 0.2122.
L = 0.2122. Contrast = 1.05/(0.2122+0.05) = 1.05/0.2622 = 4.0. OK that passes for normal text (4.5? no, 4.0 < 4.5). Hmm, just barely fails AA normal text. Let me use #7f1d1d with... actually let me reconsider.

Actually, for delete buttons, maybe use a red that's dark enough. #7f1d1d gives 4.0:1, fails AA (needs 4.5). Let me go darker: #5b1414? Or just use dark gray text.

Alternatively, I can make the delete button have dark red text on a light background, or outline style. Let me think of a clean approach.

Option: Delete button with text color #b91c1c (red) but that's light. Hmm.

Let me reconsider the whole design. Maybe use an outline/ghost style for delete. If delete button has transparent background with text color #b91c1c... #b91c1c on white:
RGB(185, 28, 28).
R = 185/255 = 0.7255, ((0.7255+0.055)/1.055)^2.4 = (0.7398)^2.4. ln(0.7398) = -0.3014, *2.4 = -0.7234, exp = 0.4852.
L = 0.4852. Contrast = 1.05/(0.4852+0.05) = 1.05/0.5352 = 1.96. Fails badly.

So red text on white fails. I need darker red for text, or red background with light text.

Let me use red background with white text but ensure the red is dark enough. For white text (#ffffff, L=1.0) on background with luminance Lb, contrast = 1.05/(Lb+0.05) >= 4.5 means Lb <= 1.05/4.5 - 0.05 = 0.2333 - 0.05 = 0.1833.

So I need background luminance <= 0.1833 for white text.

For red #7f1d1d, L = 0.2122, which is > 0.1833. Fails.
For red #5b1414: RGB(91, 20, 20).
R = 91/255 = 0.3569, ((0.3569+0.055)/1.055)^2.4 = (0.3895)^2.4. ln(0.3895) = -0.943, *2.4 = -2.263, exp = 0.1040.
L = 0.1040. Contrast = 1.05/(0.1040+0.05) = 1.05/0.154 = 6.82. Passes.

So #5b1414 (very dark red) with white text gives 6.82:1. But that's quite dark/maroon. Hmm.

Alternatively, I could avoid the red button entirely and use a neutral style. But delete buttons are conventionally red. Let me use a dark red but maybe not pure white text — actually white text on #5b1414 is fine.

Actually, let me reconsider. Maybe I'll use a lighter red but with the button having a border and the text being dark. Let me just use a clean approach:

Delete button: background white, border #b91c1c (but border isn't text), text #7f1d1d. Text #7f1d1d on white = 4.0:1, fails AA normal text but passes for large text (18px+ bold or 24px). Hmm risky.

Let me just go with a safe scheme. I'll use:
- Primary actions (Add, filter active): blue #1d4ed8 with white text. 6.7:1. 
- Delete: dark red background #5b1414 with white text. 6.82:1. Or I could use a slightly lighter but let me keep it safe.

Actually, wait. Let me reconsider the delete. A common accessible pattern is to use a distinct color that isn't relied upon alone (there's also an icon/label). Since I have "Delete" text label, color isn't the sole indicator. But contrast still must meet AA for the text.

Let me use #b91c1c for hover/accent but #7f1d1d or darker for text. Actually, let me simplify: use a red that works. I'll go with background #fef2f2 (very light red) won't help text.

Decision: Delete button uses background #5b1414 (dark red) — actually this looks too dark. Let me reconsider using a medium red with dark text.

Hmm, let me just compute a nice red. I want a red that's aesthetically pleasing but has enough contrast. 

Let me reconsider: maybe use dark gray for delete to be safe and elegant. #374151 (gray-700) on white:
RGB(55, 65, 81).
R = 55/255 = 0.2157, ((0.2157+0.055)/1.055)^2.4 = (0.2566)^2.4. ln(0.2566) = -1.360, *2.4 = -3.264, exp = 0.0382.
G = 65/255 = 0.2549, ((0.2549+0.055)/1.055)^2.4 = (0.2937)^2.4. ln(0.2937) = -1.225, *2.4 = -2.940, exp = 0.0528.
B = 81/255 = 0.3176, ((0.3176+0.055)/1.055)^2.4 = (0.3532)^2.4. ln(0.3532) = -1.041, *2.4 = -2.498, exp = 0.0822.
L = 0.2126*0.0382 + 0.7152*0.0528 + 0.0722*0.0822 = 0.008121 + 0.037763 + 0.005935 = 0.051819.
Contrast = 1.05/(0.051819+0.05) = 1.05/0.101819 = 10.3. 

So dark gray #374151 on white is 10.3:1, excellent contrast. But it doesn't signal "delete". 

I think for a todo app, having delete in a reddish tone is nice but not required. However, to be safe and meet WCAG while keeping some color, let me use a dark red. Let me use #991b1b? We computed 2.85 with white — too low. 

Let me reconsider: I'll use a red background but make it dark enough: #7f1d1d gives 4.0 with white text (fails AA normal). #5b1414 gives 6.82. Let me use #7f1d1d but with... no.

Actually, you know what, let me just use a nice accessible red. Let me pick #b91c1c as background and use... no, white text fails.

OK here's my decision: I'll use a two-tone approach where the delete button is mostly neutral but has a red accent, OR I'll just use dark red #7f1d1d which is borderline. To be safe, let me use #5b1414. Actually, that's quite maroon. 

Alternatively — cleanest accessible choice: Make the whole app use a consistent dark text and use blue for primary, and for delete use a red that's dark enough. Let me go with #b91c1c for the *hover* state and a darker shade for normal. Actually let me not overthink.

Let me reconsider using red-700 = #b91c1c. White text on #b91c1c:
RGB(185, 28, 28). L = 0.4852 (computed earlier). Contrast = 1.05/(0.4852+0.05) = 1.96. Fails.

Red-800 = #991b1b: L = 0.3185, contrast 2.85. Fails.
Red-900 = #7f1d1d: L = 0.2122, contrast 4.0. Fails AA (4.5).
Red-950 = #5b1414: L = 0.1040, contrast 6.82. Passes.

So the only Tailwind red that works with white text is red-950 which is very dark. 

Alternative: use red text on a light red background won't work either (low contrast).

I think the safest and still attractive: delete button with white text on #5b1414 background. It's a dark maroon-red. Acceptable. Or I could use a different hue.

Actually, let me reconsider the entire palette to be more elegant. Let me use:
- App background: #eef2f6 or #f3f4f6
- Card: #ffffff
- Primary text: #111827 (gray-900), contrast on white ~ 17:1. 
- Accent blue: #1d4ed8 (blue-700) for Add button and active filter.
- Delete: I'll use a red but dark. Let me use #b91c1c but... no.

Hmm, let me just make delete a subtle but accessible red. I'll go with background #fef2f2 (light red-50) and text #991b1b (red-800)? #991b1b on #fef2f2:
#fef2f2 = RGB(254, 242, 242). Very light.
R = 254/255 = 0.996, linearize ~ (0.996+0.055)/1.055 = 0.9962, ^2.4 ≈ 0.9856. Actually for high values, (v)^2.4 where v~0.996: ln(0.996)=-0.004, *2.4=-0.0096, exp=0.9904.
G = 242/255 = 0.949, (0.949+0.055)/1.055 = 0.9526, ^2.4: ln(0.9526)=-0.0485,*2.4=-0.1165,exp=0.8899.
B = 242/255 = 0.949, same = 0.8899.
L = 0.2126*0.9904 + 0.7152*0.8899 + 0.0722*0.8899 = 0.2106 + 0.6365 + 0.06425 = 0.91135.
#991b1b L = 0.3185.
Contrast = (0.91135+0.05)/(0.3185+0.05) = 0.96135/0.3685 = 2.61. Fails.

OK light backgrounds with red text just don't work. 

Final decision: Delete button = white text on #7f1d1d is 4.0 (fails). Let me use #7f1d1d but... no.

Ugh. Let me just use #5b1414 for delete. It's fine, it's a dark red. Actually, wait — maybe I'm overcomplicating. Let me reconsider: what if the delete button uses a red that's not too dark but I pair it differently?

Actually, the simplest robust solution: make delete buttons use the same accessible dark color scheme but indicate deletion via the "Delete" label and an ✕ icon, with a red that has decent contrast. Let me use #b91c1c for the ✕/label but ensure... no.

You know what, I'll just use #7f1d1d and accept 4.0:1 — no, that fails AA. 

Let me use #5b1414. Final. Dark red, white text, 6.82:1. 

Hmm, actually, let me reconsider once more. I could make the delete button have NO background (transparent) with text in a dark red that has good contrast. What dark red has >= 4.5 contrast on white? We need Lb <= 0.1833. 

#7f1d1d gives L=0.2122 (contrast 4.0). Too light.
#5b1414 gives L=0.1040 (contrast 6.82). Works.
#450a0a (red-950 darker): even darker.

So #5b1414 is the lightest red with white-ish... wait that's for text on white. For text on white I need the red dark. #5b1414 text on white = 6.82:1. 

So a transparent-background delete button with #5b1414 text works. But #5b1414 is quite dark/maroon. 

Alternatively, use a medium red background with dark text? For dark text on red bg, need red bg L such that (1.05)/(L+0.05)... no wait. For dark text (near black, L~0) on background Lb: contrast = (Lb+0.05)/(0+0.05) = (Lb+0.05)/0.05 >= 4.5 → Lb >= 0.175. So background L between 0.175 and ... well up to white. For red bg with dark text, need red L >= 0.175. #7f1d1d L=0.2122 >= 0.175. So dark text on #7f1d1d: contrast = (0.2122+0.05)/0.05 = 5.25. Passes!

So: delete button with background #7f1d1d and dark text? But dark text on dark red is hard to read. Let me use near-white text actually. White text on #7f1d1d = 4.0, fails.

Hmm. Let me reconsider. The issue is #7f1d1d is right at the boundary.

Let me just go with a clean, safe design:
- Delete: background #5b1414, white text. 6.82:1. This is safe.

Actually, I realize I keep going back and forth. Let me just commit:

Palette:
- `--bg: #e5e9f0` (page background) — wait, need to check text contrast on it. Main text should be on the card (white). 
- `--card: #ffffff`
- `--text: #1b1f23` (near black) — on white, excellent.
- `--muted: #4b5563` (gray-600) — on white, contrast ~7:1. Let me verify: gray-600 = #4b5563 = RGB(75,85,99).
  R=75/255=0.294, ((0.294+0.055)/1.055)^2.4=(0.3308)^2.4. ln(0.3308)=-1.106,*2.4=-2.655,exp=0.0702.
  G=85/255=0.333, ((0.333+0.055)/1.055)^2.4=(0.3678)^2.4. ln(0.3678)=-0.999,*2.4=-2.398,exp=0.0909.
  B=99/255=0.388, ((0.388+0.055)/1.055)^2.4=(0.4199)^2.4. ln(0.4199)=-0.868,*2.4=-2.083,exp=0.1245.
  L=0.2126*0.0702+0.7152*0.0909+0.0722*0.1245=0.01492+0.06501+0.008989=0.08892.
  Contrast with white = 1.05/(0.08892+0.05)=1.05/0.13892=7.56. Passes AA. Good for muted text.
- `--accent: #1d4ed8` (blue-700) — white text 6.7:1. Good for Add button and active filter.
- `--delete: #5b1414` (dark red) — white text 6.82:1.
- `--border: #cbd5e1` (gray-300) — for input borders.
- completed text: maybe gray #6b7280 with line-through. gray-500 = #6b7280 = RGB(107,114,128). Contrast on white:
  R=107/255=0.42, ((0.42+0.055)/1.055)^2.4=(0.4502)^2.4. ln(0.4502)=-0.798,*2.4=-1.915,exp=0.1473.
  G=114/255=0.447, ((0.447+0.055)/1.055)^2.4=(0.4758)^2.4. ln(0.4758)=-0.742,*2.4=-1.782,exp=0.1682.
  B=128/255=0.502, ((0.502+0.055)/1.055)^2.4=(0.528)^2.4. ln(0.528)=-0.638,*2.4=-1.532,exp=0.216.
  L=0.2126*0.1473+0.7152*0.1682+0.0722*0.216=0.03132+0.12030+0.015595=0.16722.
  Contrast = 1.05/(0.16722+0.05)=1.05/0.21722=4.83. Passes AA (4.5). Good for completed text. Actually let me use #6b7280 for completed — 4.83:1, passes.

Now, the toggle checkbox: needs to be visible. Default checkbox is fine but let me style it. The checkmark color... For accessibility, the checkbox itself should be clearly visible. I'll keep a reasonable size.

Focus indicators: I must provide visible focus outlines (WCAG 2.4.7 Focus Visible). I'll add `:focus-visible` outlines with high contrast, e.g., 3px solid #1d4ed8 or a dark outline.

Let me also ensure the page has sufficient contrast. Background #e5e9f0 with the card white. Text on card is #1b1f23. Good.

Wait, actually if the page background is #e5e9f0 and card is white, there's a slight difference, that's fine.

Let me reconsider the h1 color: #1b1f23 on white, excellent.

Now let me also think: requirement 8 says "No WCAG 2 A/AA accessibility violations (colour contrast included)." So I need to be thorough. Let me make sure:
- Language attribute: html lang="en" ✓
- Title: "TODO" ✓
- Labels: form has label for new-todo ✓
- Checkbox accessible name = todo text via aria-label ✓
- Delete button accessible name "Delete " + text via aria-label ✓
- Filter buttons use aria-pressed (they're toggle-like buttons) ✓
- Headings: single h1 ✓
- Focus visible ✓
- Contrast ✓
- Color not sole means of communication: I use aria-pressed and text, not just color ✓

Let me also make sure the checkbox has a good accessible name. Using aria-label on checkbox. But note: if I also have the span.text as sibling, the checkbox's accessible name via aria-label overrides. Good. Actually, wait — there's a subtlety. When a checkbox is inside an <li> with a <span> sibling, and the checkbox has aria-label, the accessible name is the aria-label. Good. But could the checkbox accidentally get its name from surrounding text? No, aria-label takes precedence and there's no wrapping label. Good.

Actually, let me reconsider: should I use a <label> instead? The requirement says "a checkbox input type=checkbox class=toggle whose accessible name is exactly the todo text". aria-label="Buy milk" → accessible name "Buy milk". 

Now, one concern: aria-label with the todo text. If todo text is "Buy milk", aria-label="Buy milk". Accessible name = "Buy milk". 

Let me now also handle the count display order. The todos array maintains display order (insertion order, and splice preserves order). JSON.stringify preserves array order. Good.

Let me also handle the case where localStorage has items but we should preserve order. Yes.

Now let me write the actual code.

Let me reconsider the re-render approach vs. targeted updates. Re-rendering the entire list on each change is simplest. But there's a subtle issue: when the user checks a checkbox, we re-render which rebuilds all checkboxes. The checked state is preserved via `checkbox.checked = todo.done`. Good. Focus is lost but acceptable.

However, there's a potential concern: re-rendering clears the input? No, input is separate from the list. But when we add a todo, we clear the input manually. When checking/deleting, we don't touch input. Good.

Let me write it.

Actually, let me reconsider: instead of re-rendering everything, I could update just the affected li and the count. But re-rendering is cleaner and less bug-prone. Given the app is small, re-render is fine. But re-rendering on checkbox change causes the checkbox to lose focus, which might be slightly jarring but acceptable. Actually, for keyboard users, after checking, focus moving is fine.

Hmm, but wait: if I re-render on every change, and the user is tabbing through checkboxes... they check one (re-render, focus lost to body), that's a minor UX issue but acceptable. Let me keep re-render for simplicity and correctness.

Actually, let me do targeted updates to be nicer. Let me think... 

Option A: Full re-render. Simple, correct, minor focus jump.
Option B: Targeted. More code, more bug surface.

For robustness and correctness (which matters for the grading), full re-render is safer. Let me go with full re-render but minimize focus issues by... actually it's fine. Let me just do full re-render.

Wait, but there's a real concern with full re-render: the count and filters update. Fine.

Let me reconsider — actually there IS a subtle issue with full re-render on checkbox change. When you click a checkbox, the browser registers the click. We handle change event, set todo.done, save, re-render. During re-render, we create a new checkbox with checked=todo.done=true. The user sees it checked. Good. No infinite loop because we don't dispatch synthetic change events; we just set .checked programmatically which does NOT fire change events. Good.

Alright, let me write the code.

Let me reconsider the structure of app.js to attach listeners properly. I'll use DOMContentLoaded or just put script at end of body (it is). Since script is at end of body, DOM is parsed. But to be safe, wrap in DOMContentLoaded or just run immediately (elements exist since script is after them). Actually the script tag is at the end of body, after main, so all elements exist. I can run immediately. But using DOMContentLoaded is safer. Let me use DOMContentLoaded.

Actually, since the script is the last element in body, all DOM elements are available. But DOMContentLoaded is still good practice. Let me just directly reference since script is at end. Hmm, but if I add DOMContentLoaded it's fine too. Let me use it.

Let me write the files now.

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
  <main class="app">
    <h1>TODO</h1>

    <form id="todo-form" class="todo-form">
      <label for="new-todo">New todo</label>
      <input id="new-todo" type="text" placeholder="What needs to be done?" autocomplete="off">
      <button type="submit">Add</button>
    </form>

    <ul id="todo-list" class="todo-list"></ul>

    <p id="count" class="count">0 items left</p>

    <div id="filters" class="filters" role="group" aria-label="Filter todos">
      <button type="button" data-filter="all" aria-pressed="true">All</button>
      <button type="button" data-filter="active" aria-pressed="false">Active</button>
      <button type="button" data-filter="completed" aria-pressed="false">Completed</button>
    </div>

    <button type="button" id="clear-completed" class="clear-completed">Clear completed</button>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

Wait, requirement 5 says filter buttons inside `<div id="filters">`. It lists the exact buttons. I added role="group" and aria-label which is good for accessibility (grouping toggle buttons). That's fine and encouraged. But let me double check the requirement: "Filter buttons inside `<div id="filters">`: `<button data-filter="all">All</button>`, `data-filter="active"` (Active), `data-filter="completed"` (Completed)." So the div should have id="filters" and contain three buttons with the data-filter attributes and specific text. I have that. Adding role/aria-label is extra but allowed. Good.

Now style.css. Let me write a clean accessible stylesheet.

```css
:root {
  --bg: #e8ecf1;
  --card: #ffffff;
  --text: #1b1f23;
  --muted: #4b5563;
  --completed: #6b7280;
  --accent: #1d4ed8;
  --accent-text: #ffffff;
  --delete: #5b1414;
  --border: #cbd5e1;
  --focus: #1d4ed8;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  min-height: 100vh;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
  display: flex;
  justify-content: center;
  padding: 2rem 1rem;
}

.app {
  width: 100%;
  max-width: 520px;
  background: var(--card);
  border-radius: 12px;
  box-shadow: 0 4px 24px rgba(0, 0, 0, 0.08);
  padding: 1.75rem 1.75rem 2rem;
}

h1 {
  margin: 0 0 1.25rem;
  font-size: 2rem;
  font-weight: 700;
  letter-spacing: 0.02em;
  color: var(--text);
}

.todo-form {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

.todo-form label {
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

/* Actually, let me not visually hide the label since it might be nicer to show. But requirement just says there's a label. Let me show it for clarity? Hmm. Let me show it as a visible label. Actually a visible label is more accessible and clearer. Let me keep it visible. */
```

Hmm, let me reconsider. Should the label be visible or hidden? The requirement says "a `<label for="new-todo">`". It doesn't specify visible. A visible label is generally better UX and accessibility. But the classic todo app hides it. Let me make it visible to be safe and clear — actually, a visible label "New todo" is fine. But it takes horizontal space in the flex form. Let me restructure: put label outside or make it a visible but compact label.

Let me reconsider the form layout. If label is visible, the flex row has label + input + button. That works but label might be wide. Let me make label shrink to content and input grow.

```css
.todo-form label {
  flex: 0 0 auto;
  font-weight: 600;
}
.todo-form input {
  flex: 1 1 auto;
}
.todo-form button {
  flex: 0 0 auto;
}
```

That works. Let me keep the label visible. Actually, hidden label is also common and accessible. But visible is safer for the "accessible name" — well, the label provides the accessible name to the input, which is good. Let me keep it visible.

Actually, wait — if the label is visible AND the input has an associated label via `for`, that's the standard accessible pattern. Good. Let me keep visible.

Let me continue the CSS:

```css
.todo-form input {
  flex: 1 1 auto;
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  color: var(--text);
  background: #ffffff;
  border: 2px solid var(--border);
  border-radius: 8px;
}

.todo-form input:focus-visible,
.toggle:focus-visible,
.filters button:focus-visible,
.clear-completed:focus-visible,
.delete:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

.todo-form button {
  padding: 0.6rem 1.25rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--accent-text);
  background: var(--accent);
  border: 0;
  border-radius: 8px;
  cursor: pointer;
}

.todo-form button:hover {
  background: #1e40af;
}
```

Wait, #1e40af is blue-800. White text on it: 
RGB(30, 64, 175). 
R=30/255=0.1176, ((0.1176+0.055)/1.055)^2.4=(0.1646)^2.4. ln(0.1646)=-1.804,*2.4=-4.33,exp=0.01316.
G=64/255=0.251, ((0.251+0.055)/1.055)^2.4=(0.2909)^2.4. ln(0.2909)=-1.234,*2.4=-2.962,exp=0.0517.
B=175/255=0.686, ((0.686+0.055)/1.055)^2.4=(0.7024)^2.4

Time is up. Stop thinking and write the final answer now.