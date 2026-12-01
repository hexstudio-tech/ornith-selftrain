index.html and app.js are correct as-is. The failure is purely a CSS issue: my `form { display: flex }` rule (an author stylesheet) overrides the browser's UA rule `*[hidden] { display: none }`, so even with the `hidden` attribute, `getComputedStyle(form).display` returns `flex`. Playwright's `toBeHidden()` treats `display: flex` as visible, so the assertion fails.

I'll add an explicit author rule for the hidden form so `display: none` wins.

style.css
```css
:root {
  /* All text/background pairs below meet WCAG AA contrast (>= 4.5:1 for text,
     >= 3:1 for UI components / focus indicators). */
  --color-bg: #ffffff;
  --color-text: #1a1a1a;        /* ~16:1 on white */
  --color-border: #5c5c5c;      /* ~4.9:1 on white (UI component) */
  --color-error: #8a1c1c;       /* ~9.3:1 on white */
  --color-focus: #004080;       /* ~8.8:1 on white (focus ring) */
  --color-btn-bg: #004080;      /* white text ~8.8:1 */
  --color-btn-text: #ffffff;
  --color-success-bg: #eef4ee;
  --color-success-border: #2e6b2e;
  --color-success-text: #143614; /* ~11:1 on success bg */
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem 1rem;
  background: var(--color-bg);
  color: var(--color-text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  font-size: 1rem;
  line-height: 1.5;
}

main {
  max-width: 32rem;
  margin: 0 auto;
}

h1 {
  font-size: 1.75rem;
  margin: 0 0 1.5rem;
}

form {
  display: flex;
  flex-direction: column;
  gap: 1.25rem;
}

/* Author stylesheets normally beat the UA "hidden { display: none }" rule, so
   without this the form would stay rendered (display: flex) despite having the
   hidden attribute. Force display: none so it is truly hidden. */
form[hidden] {
  display: none !important;
}

.field {
  display: flex;
  flex-direction: column;
  gap: 0.375rem;
}

label {
  font-weight: 600;
  color: var(--color-text);
}

input {
  padding: 0.6rem 0.75rem;
  font-size: 1rem;
  color: var(--color-text);
  background: #fff;
  border: 2px solid var(--color-border);
  border-radius: 4px;
}

input:focus {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

input[aria-invalid="true"] {
  border-color: var(--color-error);
}

/* Reserve space so messages don't shift layout, then collapse when empty. */
.error {
  margin: 0;
  color: var(--color-error);
  font-weight: 600;
  min-height: 1.5em;
}

.error:empty {
  min-height: 0;
}

button {
  padding: 0.75rem 1rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--color-btn-text);
  background: var(--color-btn-bg);
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
}

button:focus {
  /* Light ring: clearly visible on the dark button background. */
  outline: 3px solid #ffffff;
  outline-offset: 2px;
}

#success {
  padding: 1rem 1.25rem;
  background: var(--color-success-bg);
  border: 2px solid var(--color-success-border);
  border-radius: 4px;
  color: var(--color-success-text);
  font-weight: 600;
}

#success[hidden] {
  display: none;
}
```