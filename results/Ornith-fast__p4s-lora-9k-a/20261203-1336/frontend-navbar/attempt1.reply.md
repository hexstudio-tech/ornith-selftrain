Here are the complete files implementing the responsive, accessible header.

index.html
```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Acme Co</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <header class="site-header">
    <a class="site-name" href="#home">Acme Co</a>
    <nav aria-label="Main">
      <button type="button" id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">Menu</button>
      <ul id="primary-nav">
        <li><a href="#home">Home</a></li>
        <li><a href="#about">About</a></li>
        <li><a href="#pricing">Pricing</a></li>
        <li><a href="#contact">Contact</a></li>
      </ul>
    </nav>
  </header>
  <main>
    <h1>Welcome to Acme Co</h1>
    <p>Resize the browser window to see the responsive header behaviour.</p>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --bg: #ffffff;
  --text: #141414;        /* ~18:1 on white */
  --link: #0b4a8c;        /* ~8.8:1 on white */
  --link-hover: #08345f;  /* darker, higher contrast */
  --focus: #0056b0;       /* ~7.1:1 on white (focus indicator) */
  --border: #d0d0d0;
}

*, *::before, *::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  color: var(--text);
  background: #fff;
  line-height: 1.5;
}

.site-header {
  position: relative;            /* anchor for the mobile dropdown */
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1.25rem;
  background: var(--bg);
  border-bottom: 1px solid var(--border);
}

.site-name {
  font-weight: 700;
  font-size: 1.25rem;
  color: var(--text);
  text-decoration: none;
}

.site-name:hover {
  text-decoration: underline;
}

nav {
  display: flex;
  align-items: center;
  gap: 1rem;
}

#menu-toggle {
  font: inherit;
  font-size: 1rem;
  padding: 0.5rem 0.9rem;
  cursor: pointer;
  color: var(--text);
  background: #fff;
  border: 1px solid var(--text);
  border-radius: 4px;
}

#menu-toggle:hover {
  background: #f2f2f2;
}

#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  gap: 1.25rem;
}

#primary-nav a {
  color: var(--link);
  text-decoration: none;
  padding: 0.5rem 0.25rem;
  display: block;
}

#primary-nav a:hover {
  text-decoration: underline;
  color: var(--link-hover);
}

/* Visible focus indicator for keyboard users (WCAG 2.4.7 / 2.4.11) */
a:focus-visible,
button:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
  border-radius: 2px;
}

/* ---- Mobile: up to 767px ---- */
@media (max-width: 767px) {
  #menu-toggle {
    display: inline-block;
  }

  #primary-nav {
    display: none;                 /* hidden until toggled open */
    flex-direction: column;        /* stacked vertically */
    position: absolute;
    top: 100%;
    right: 0;
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: 4px;
    padding: 0.5rem 1rem;
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.12);
    min-width: 180px;
  }

  #primary-nav.is-open {
    display: flex;
  }

  #primary-nav li {
    padding: 0.125rem 0;
  }
}

/* ---- Desktop: 768px and wider ---- */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;                 /* toggle hidden */
  }

  #primary-nav {
    display: flex;
    flex-direction: row;           /* single horizontal row */
  }
}

main {
  padding: 2rem 1.25rem;
}
```

app.js
```js
(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  function isOpen() {
    return toggle.getAttribute('aria-expanded') === 'true';
  }

  function closeMenu() {
    toggle.setAttribute('aria-expanded', 'false');
    nav.classList.remove('is-open');
  }

  function openMenu() {
    toggle.setAttribute('aria-expanded', 'true');
    nav.classList.add('is-open');
  }

  toggle.addEventListener('click', function () {
    if (isOpen()) {
      closeMenu();
    } else {
      openMenu();
    }
  });

  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' && isOpen()) {
      closeMenu();
      toggle.focus();
    }
  });
})();
```

Notes on how the requirements are met:
- **Structure:** `<header>` holds the site-name link and `<nav aria-label="Main">` containing the `#menu-toggle` button (accessible name "Menu" from its text content) and the 4-link `#primary-nav` list in the required order.
- **Mobile (≤767px):** `#menu-toggle` is visible; `#primary-nav` is `display:none` until the button adds `.is-open`, then it stacks vertically. Clicking toggles `aria-expanded`; `Escape` closes it and refocuses the toggle.
- **Desktop (≥768px):** `#menu-toggle` is `display:none`; the list shows as a single horizontal row.
- **Accessibility:** Text/link/focus colours all exceed WCAG 2 AA contrast thresholds (≈18:1, ≈8.8:1, ≈7.1:1 respectively), and a visible `:focus-visible` outline is provided.