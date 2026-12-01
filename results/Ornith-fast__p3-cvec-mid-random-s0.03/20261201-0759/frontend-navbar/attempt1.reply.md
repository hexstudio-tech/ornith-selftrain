Here are the complete contents of all three files.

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
      <button
        id="menu-toggle"
        type="button"
        aria-controls="primary-nav"
        aria-expanded="false"
      >Menu</button>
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
/* ----- Tokens ----- */
:root {
  --header-bg: #1f2937;   /* dark slate — high contrast with white text */
  --header-fg: #ffffff;
  --accent: #93c5fd;      /* light blue: ~8:1 on the header bg */
  --accent-hover-bg: #374151;
  --nav-btn-border: #4b5563;
  --body-bg: #f9fafb;
  --body-fg: #111827;     /* near-black: high contrast on body bg */
}

*,
*::before,
*::after { box-sizing: border-box; }

html { -webkit-text-size-adjust: 100%; }

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
  color: var(--body-fg);
  background: var(--body-bg);
}

/* ----- Header ----- */
.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1.25rem;
  background: var(--header-bg);
  color: var(--header-fg);
}

.site-name {
  color: var(--header-fg);
  font-weight: 700;
  font-size: 1.25rem;
  text-decoration: none;
}

.site-name:hover,
.site-name:focus-visible { color: var(--accent); }

nav {
  position: relative;
  display: flex;
  align-items: center;
  gap: 1rem;
}

/* ----- Toggle button ----- */
#menu-toggle {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.5rem 0.75rem;
  background: var(--accent-hover-bg);
  color: var(--header-fg);
  border: 1px solid var(--nav-btn-border);
  border-radius: 0.375rem;
  font: inherit;
  cursor: pointer;
}

#menu-toggle:hover { background: #4b5563; }

/* ----- Nav list ----- */
#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  gap: 0.5rem;
}

#primary-nav a {
  display: block;
  padding: 0.5rem 0.75rem;
  color: var(--header-fg);
  text-decoration: none;
  border-radius: 0.375rem;
}

#primary-nav a:hover,
#primary-nav a:focus-visible {
  background: var(--accent-hover-bg);
  color: var(--accent);
}

/* ----- Main ----- */
main {
  max-width: 60rem;
  margin: 0 auto;
  padding: 2rem 1.25rem;
}

/* ----- Visible keyboard focus ----- */
:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

/* ----- Mobile: up to 767px ----- */
@media (max-width: 767px) {
  #menu-toggle { display: inline-flex; }

  #primary-nav {
    position: absolute;
    right: 0;
    top: 100%;
    flex-direction: column;
    min-width: 12rem;
    padding: 0.5rem;
    background: var(--header-bg);
    border: 1px solid var(--nav-btn-border);
    border-radius: 0.375rem;
    margin-top: 0.5rem;
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.25);
    /* Hidden until the toggle reports it as expanded */
    display: none;
  }

  #menu-toggle[aria-expanded="true"] ~ #primary-nav {
    display: flex;
  }
}

/* ----- Desktop: 768px and wider ----- */
@media (min-width: 768px) {
  #menu-toggle { display: none; }

  #primary-nav { display: flex; }
}
```

app.js
```javascript
(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  var navList = document.getElementById('primary-nav');

  if (!toggle || !navList) {
    return;
  }

  function isOpen() {
    return toggle.getAttribute('aria-expanded') === 'true';
  }

  function openMenu() {
    toggle.setAttribute('aria-expanded', 'true');
  }

  function closeMenu(focusToggle) {
    toggle.setAttribute('aria-expanded', 'false');
    if (focusToggle) {
      toggle.focus();
    }
  }

  // Click toggles the menu open/closed.
  toggle.addEventListener('click', function () {
    if (isOpen()) {
      closeMenu(false);
    } else {
      openMenu();
    }
  });

  // Escape closes the menu and returns keyboard focus to the toggle.
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' && isOpen()) {
      closeMenu(true);
    }
  });
})();
```

Notes on how the requirements are met:
- **Structure:** `<header>` holds a site-name link and `<nav aria-label="Main">` containing the `#menu-toggle` button (accessible name "Menu" from its text, with `aria-controls`/`aria-expanded`) and a 4-item `#primary-nav` in the required order.
- **Mobile (≤767px):** the toggle is shown and the list is `display:none`; clicking sets `aria-expanded="true"` which flips the list to `display:flex` in a vertical stack. Escape closes it and calls `toggle.focus()`.
- **Desktop (≥768px):** the toggle is `display:none` and the list is a single horizontal row via flexbox.
- **Accessibility:** white/accent text on dark slate and near-black text on light body all exceed 4.5:1 contrast; `:focus-visible` outlines are provided; semantic landmarks and a single `<h1>` are present.