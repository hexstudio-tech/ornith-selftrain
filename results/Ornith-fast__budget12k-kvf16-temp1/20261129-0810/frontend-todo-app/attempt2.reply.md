The problem is a CSS specificity conflict: my rule `#todo-list li { display: flex }` overrides the default behavior of the `hidden` attribute (which is `display: none` via the UA stylesheet). So even though I set `li.hidden = true`, Playwright's `:visible` still sees the element because it has a flex box. I need a rule that hides items with the `hidden` attribute and wins the specificity battle.

I only need to change `style.css`.

style.css
```css
:root {
  --bg: #f4f6f8;
  --card-bg: #ffffff;
  --text: #1a1a1a;
  --muted: #595959;
  --accent: #005a9c;
  --accent-hover: #004a80;
  --border: #767676;
  --divider: #e0e0e0;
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
  max-width: 520px;
  margin: 0 auto;
  background: var(--card-bg);
  padding: 1.5rem;
  border-radius: 10px;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.15);
}

h1 {
  margin: 0 0 1rem;
  font-size: 1.9rem;
  text-align: center;
  letter-spacing: 0.08em;
}

#todo-form {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1rem;
  align-items: flex-end;
}

#todo-form label {
  font-weight: 600;
  margin-right: 0.35rem;
}

#new-todo {
  flex: 1 1 auto;
  padding: 0.55rem 0.6rem;
  font-size: 1rem;
  color: var(--text);
  background: #fff;
  border: 1px solid var(--border);
  border-radius: 6px;
}

#new-todo::placeholder {
  color: var(--muted);
}

button {
  font: inherit;
  cursor: pointer;
}

#todo-form button,
#clear-completed {
  padding: 0.55rem 1rem;
  font-weight: 600;
  color: #fff;
  background: var(--accent);
  border: 1px solid var(--accent);
  border-radius: 6px;
}

#todo-form button:hover,
#clear-completed:hover {
  background: var(--accent-hover);
}

#todo-list {
  list-style: none;
  margin: 0 0 1rem;
  padding: 0;
  border-top: 1px solid var(--divider);
}

#todo-list li {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  padding: 0.6rem 0.25rem;
  border-bottom: 1px solid var(--divider);
}

/* Ensure filtered-out items have no box at all. This rule has higher
   specificity than the `#todo-list li { display: flex }` rule above, so the
   UA stylesheet's `hidden { display: none }` does not need to win. */
#todo-list li[hidden] {
  display: none;
}

.toggle {
  width: 1.15rem;
  height: 1.15rem;
  flex: 0 0 auto;
  cursor: pointer;
}

.text {
  flex: 1 1 auto;
  word-break: break-word;
}

li.completed .text {
  color: var(--muted);
  text-decoration: line-through;
}

.delete {
  flex: 0 0 auto;
  padding: 0.3rem 0.6rem;
  font-size: 0.9rem;
  color: var(--text);
  background: #fff;
  border: 1px solid var(--border);
  border-radius: 6px;
}

.delete:hover {
  background: #f0f0f0;
}

#count {
  margin: 0 0 0.75rem;
  font-size: 0.95rem;
  color: var(--muted);
}

#filters {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 0.75rem;
  flex-wrap: wrap;
}

#filters button {
  padding: 0.4rem 0.85rem;
  font-size: 0.95rem;
  color: var(--text);
  background: #fff;
  border: 1px solid var(--border);
  border-radius: 6px;
}

#filters button[aria-pressed="true"] {
  color: #fff;
  background: var(--accent);
  border-color: var(--accent);
  font-weight: 600;
}

#clear-completed {
  width: 100%;
}

/* High-visibility focus indicator that works on light and accent backgrounds */
:focus-visible {
  outline: 3px solid #000;
  outline-offset: 2px;
}

@media (prefers-reduced-motion: reduce) {
  * {
    animation-duration: 0.01ms !important;
  }
}
```

The only functional change is the new `#todo-list li[hidden]` rule. Since `#todo-list li[hidden]` (specificity `0,2,1`) is more specific than `#todo-list li` (specificity `0,1,1`), it correctly forces filtered-out items to `display: none`, giving them no box so Playwright's `:visible` locator excludes them. `app.js` and `index.html` were already correct — they just relied on the `hidden` attribute, which this CSS rule now makes effective.