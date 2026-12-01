The failure is because I set `form { display: flex }` in the CSS. The UA stylesheet's `[hidden] { display: none }` rule has lower specificity than my `form { display: flex }` rule, so the `hidden` attribute no longer hides the form. The `hidden=""` attribute is present, but the computed `display` is still `flex`, so `toBeHidden()` sees it as visible.

The fix is to add an explicit `[hidden]` rule with `!important` so the attribute always wins.

style.css
```css
:root {
  --bg: #ffffff;
  --text: #1a1a1a;
  --muted: #444444;
  --border: #595959;
  --error: #b71c1c;
  --focus: #0b57d0;
  --focus-dark: #0947a8;
}

*, *::before, *::after { box-sizing: border-box; }

/* Ensure the global `hidden` attribute always hides an element,
   even when other CSS rules (e.g. `form { display: flex }`) set a display. */
[hidden] {
  display: none !important;
}

body {
  margin: 0 auto;
  padding: 2rem 1rem;
  max-width: 44rem;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  font-size: 1rem;
  line-height: 1.5;
}

h1 {
  margin: 0 0 1.5rem;
  font-size: 1.75rem;
}

form {
  display: flex;
  flex-direction: column;
  gap: 1.25rem;
}

.field {
  display: flex;
  flex-direction: column;
  gap: 0.375rem;
}

label {
  font-weight: 600;
}

input {
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  color: var(--text);
  background: var(--bg);
  border: 2px solid var(--border);
  border-radius: 6px;
}

input[aria-invalid="true"] {
  border-color: var(--error);
}

input:focus,
button:focus {
  outline: 3px solid var(--focus);
  outline-offset: 1px;
}

.requirements {
  margin: 0;
  padding-left: 1.25rem;
  color: var(--muted);
  font-size: 0.9rem;
}

.error {
  margin: 0;
  color: var(--error);
  font-size: 0.95rem;
  min-height: 1.2em;
}

.error:empty {
  min-height: 0;
}

button {
  padding: 0.75rem 1.25rem;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background: var(--focus);
  border: 2px solid transparent;
  border-radius: 6px;
  cursor: pointer;
  align-self: flex-start;
}

button:hover {
  background: var(--focus-dark);
}

.success {
  padding: 1rem 1.25rem;
  background: #e8f0fe;
  color: var(--text);
  border: 1px solid var(--focus);
  border-radius: 6px;
}

.success.hidden {
  display: none;
}
```