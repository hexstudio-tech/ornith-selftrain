I'll build a mobile-first header that uses CSS media queries for the breakpoint behavior and toggles `aria-expanded` via JavaScript, with Escape-to-close and focus return.

index.html
```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Acme Co — Responsive Accessible Header</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <header class="site-header">
    <a class="site-name" href="#home">Acme Co</a>
    <nav aria-label="Main">
      <button id="menu-toggle" type="button" aria-controls="primary-nav" aria-expanded="false">Menu</button>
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
    <p>Resize the browser window to see the header switch between the
       mobile (hamburger) and desktop (row) layouts.</p>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
/* ===== Design tokens (accessible palette) ===== */
:root {
  --header-bg: #1f2933;   /* dark slate */
  --header-text: #ffffff; /* white  -> ~14.7:1 on header bg */
  --link-color: #8ab4f8;  /* light blue -> ~7:1 on header bg */
  --toggle-bg: #374151;   /* -> ~10:1 for white text */
  --toggle-hover: #4b5563;
  --border: #4b5563;
  --focus: #ffd54f;       /* high-contrast focus ring */
}

* { box-sizing: border-box; }

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
  color: #1a1a1a;
  background: #ffffff;
}

/* ===== Header (mobile-first) ===== */
.site-header {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1rem;
  background-color: var(--header-bg);
  color: var(--header-text);
}

.site-name {
  color: var(--header-text);
  font-weight: 700;
  font-size: 1.25rem;
  text-decoration: none;
}

.site-header nav {
  display: flex;
  align-items: center;
}

/* Toggle is visible on mobile (<= 767px) */
#menu-toggle {
  display: inline-flex;
  align-items: center;
  gap: 0.4rem;
  padding: 0.5rem 0.85rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--header-text);
  background-color: var(--toggle-bg);
  border: 2px solid var(--header-text);
  border-radius: 6px;
  cursor: pointer;
  line-height: 1.2;
}

#menu-toggle:hover { background-color: var(--toggle-hover); }

/* List is hidden by default; absolutely-positioned dropdown on mobile */
#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0.5rem;
  display: none;
  flex-direction: column;
  gap: 0.25rem;
  position: absolute;
  top: 100%;
  right: 1rem;
  min-width: 12rem;
  background-color: var(--header-bg);
  border: 1px solid var(--border);
  border-radius: 8px;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.35);
}

#primary-nav li a {
  display: block;
  padding: 0.6rem 0.75rem;
  color: var(--link-color);
  text-decoration: none;
  border-radius: 6px;
  white-space: nowrap;
}

#primary-nav li a:hover {
  background-color: var(--toggle-hover);
  color: var(--header-text);
}

/* Reveal the stacked list only when the toggle is expanded (mobile) */
#menu-toggle[aria-expanded="true"] ~ #primary-nav {
  display: flex;
}

/* Visible keyboard focus indicator */
a:focus-visible,
button:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

/* ===== Desktop: 768px and wider ===== */
@media (min-width: 768px) {
  #menu-toggle { display: none; }

  #primary-nav {
    position: static;
    display: flex;
    flex-direction: row;
    min-width: 0;
    padding: 0;
    gap: 0.25rem;
    background: none;
    border: none;
    box-shadow: none;
  }

  #primary-nav li a { padding: 0.5rem 0.75rem; }
}

/* ===== Main content ===== */
main {
  max-width: 48rem;
  margin: 0 auto;
  padding: 2rem 1rem;
}

h1 { margin-top: 0; }
```

app.js
```javascript
(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  if (!toggle || !nav) {
    return;
  }

  function isOpen() {
    return toggle.getAttribute('aria-expanded') === 'true';
  }

  function openMenu() {
    toggle.setAttribute('aria-expanded', 'true');
  }

  function closeMenu(returnFocus) {
    toggle.setAttribute('aria-expanded', 'false');
    if (returnFocus) {
      toggle.focus();
    }
  }

  function toggleMenu() {
    if (isOpen()) {
      closeMenu(false);
    } else {
      openMenu();
    }
  }

  // Click the toggle to open/close.
  toggle.addEventListener('click', toggleMenu);

  // Escape closes the menu and returns focus to the toggle.
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' || event.key === 'Esc') {
      if (isOpen()) {
        closeMenu(true);
      }
    }
  });

  // Closing when a link is chosen (useful for in-page anchors).
  nav.addEventListener('click', function (event) {
    if (event.target && event.target.closest('a')) {
      closeMenu(false);
    }
  });
})();
```

Notes on how this meets the requirements:

- **Structure:** `<header>` holds the site-name link and `<nav aria-label="Main">` containing the `#menu-toggle` button (accessible name "Menu" from its text) and the 4-link `<ul id="primary-nav">`.
- **Mobile (≤767px):** The toggle is visible; the list is `display: none` until the toggle sets `aria-expanded="true"`, at which point the CSS sibling rule shows it as a vertically stacked column. Clicking again closes it.
- **Escape:** A `keydown` listener closes the open menu and calls `toggle.focus()`.
- **Desktop (≥768px):** A media query hides `#menu-toggle` (`display: none`) and forces `#primary-nav` into a single horizontal row. The `flex-direction: row` is only set in the media query (specificity matches the base rule), so it wins regardless of `aria-expanded`.
- **Accessibility:** White text (~14.7:1), light-blue links (~7:1), and a high-contrast `#ffd54f` focus ring all exceed WCAG 2 AA 4.5:1; semantic landmarks, accessible button name, and visible focus are included.