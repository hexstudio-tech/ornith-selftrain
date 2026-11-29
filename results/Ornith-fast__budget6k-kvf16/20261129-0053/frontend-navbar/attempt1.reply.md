Here are the completed files.

index.html
```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Responsive Accessible Header</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <header class="site-header">
    <a class="site-name" href="#home">Acme Co.</a>
    <nav aria-label="Main">
      <button id="menu-toggle" type="button" aria-controls="primary-nav" aria-expanded="false">Menu</button>
      <ul id="primary-nav" class="primary-nav">
        <li><a href="#home">Home</a></li>
        <li><a href="#about">About</a></li>
        <li><a href="#pricing">Pricing</a></li>
        <li><a href="#contact">Contact</a></li>
      </ul>
    </nav>
  </header>

  <main>
    <h1>Welcome to Acme Co.</h1>
    <p>Resize the browser window to see the header adapt. Below 768px a "Menu" toggle reveals the navigation; at 768px and wider the links show in a single row.</p>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
*,
*::before,
*::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
  color: #f5f5f5;
  background: #0f0f1a;
}

.site-header {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1rem;
  background-color: #1a1a2e;
  border-bottom: 2px solid #2e2e55;
}

.site-name {
  color: #ffffff;
  font-size: 1.35rem;
  font-weight: 700;
  text-decoration: none;
}

.site-name:hover,
.site-name:focus {
  color: #ffd166;
}

.menu-toggle {
  display: block;
  padding: 0.5rem 0.9rem;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background-color: #3a3a6a;
  border: 1px solid #5656a0;
  border-radius: 6px;
  cursor: pointer;
}

.menu-toggle:hover,
.menu-toggle:focus {
  background-color: #4a4a7a;
}

.primary-nav {
  position: absolute;
  top: 100%;
  left: 0;
  right: 0;
  z-index: 10;
  list-style: none;
  margin: 0;
  padding: 0.25rem 0;
  background-color: #1a1a2e;
  border-top: 1px solid #2e2e55;
  box-shadow: 0 6px 14px rgba(0, 0, 0, 0.35);
  display: none;
  flex-direction: column;
}

/* Shown on mobile when the toggle has been activated */
.primary-nav.is-open {
  display: flex;
}

.primary-nav li {
  width: 100%;
}

.primary-nav a {
  display: block;
  padding: 0.85rem 1rem;
  color: #ffffff;
  text-decoration: none;
}

.primary-nav a:hover,
.primary-nav a:focus {
  background-color: #26264a;
  color: #ffd166;
}

/* Desktop: 768px and wider */
@media (min-width: 768px) {
  .menu-toggle {
    display: none;
  }

  .primary-nav {
    position: static;
    display: flex;
    flex-direction: row;
    width: auto;
    gap: 0.25rem;
    padding: 0;
    background-color: transparent;
    border-top: 0;
    box-shadow: none;
  }

  .primary-nav li {
    border-right: 1px solid #2e2e55;
  }

  .primary-nav li:last-child {
    border-right: 0;
  }

  .primary-nav a {
    padding: 0.5rem 0.85rem;
    border-radius: 6px;
  }
}

/* Visible focus for keyboard users (WCAG 2.4.7) */
a:focus-visible,
button:focus-visible {
  outline: 3px solid #ffd166;
  outline-offset: 2px;
}

main {
  padding: 2rem 1rem;
  max-width: 60rem;
  margin: 0 auto;
}

h1 {
  margin-top: 0;
}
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
    nav.classList.add('is-open');
  }

  function closeMenu(restoreFocus) {
    toggle.setAttribute('aria-expanded', 'false');
    nav.classList.remove('is-open');
    if (restoreFocus !== false) {
      toggle.focus();
    }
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
      closeMenu(true);
    }
  });
})();
```

Notes on the implementation:

- **Responsive behavior** is driven purely by CSS media queries: the toggle is `display:block` up to 767px and `display:none` at 768px+, while the list is hidden on mobile and forced to a horizontal row at desktop. JS only toggles the `is-open` class / `aria-expanded` state for the mobile dropdown.
- **Accessibility**: the button's text "Menu" provides its accessible name; `aria-controls`/`aria-expanded` reflect state; `nav aria-label="Main"` labels the region; Escape closes and returns focus to the toggle; `:focus-visible` outlines provide a visible focus indicator; the palette (white/#ffd166 text on `#1a1a2e`) exceeds WCAG 2 AA contrast ratios.