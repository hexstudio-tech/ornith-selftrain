Below are the complete contents of the three editable files.

index.html
```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Acme Co — Accessible Responsive Header</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <header class="site-header">
    <div class="header-inner">
      <a class="site-name" href="#home">Acme Co</a>
      <nav aria-label="Main">
        <button id="menu-toggle" type="button" aria-controls="primary-nav" aria-expanded="false">Menu</button>
        <ul id="primary-nav" class="primary-nav" hidden>
          <li><a href="#home">Home</a></li>
          <li><a href="#about">About</a></li>
          <li><a href="#pricing">Pricing</a></li>
          <li><a href="#contact">Contact</a></li>
        </ul>
      </nav>
    </div>
  </header>

  <main>
    <h1>Welcome to Acme Co</h1>
    <p>Resize the browser window to see the header adapt. Below 768px the links collapse behind the "Menu" button, which toggles a vertical list. Press <kbd>Escape</kbd> to close and return focus to the button.</p>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --header-bg: #1b1b2f;
  --header-text: #f4f4f4;
  --accent: #6ea8fe;
  --container-max: 1200px;
  --gap: 1rem;
}

*,
::before,
::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
  color: var(--header-text);
  background: #12121f;
}

.site-header {
  position: sticky;
  top: 0;
  z-index: 100;
  background: var(--header-bg);
  border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}

.header-inner {
  display: flex;
  align-items: center;
  gap: var(--gap);
  max-width: var(--container-max);
  margin-inline: auto;
  padding: 0.75rem 1rem;
}

.site-name {
  color: var(--header-text);
  font-size: 1.25rem;
  font-weight: 700;
  text-decoration: none;
  white-space: nowrap;
}

.site-name:hover,
.site-name:focus-visible {
  text-decoration: underline;
}

nav {
  display: flex;
  align-items: center;
  flex: 1 1 auto;
}

/* Desktop default: links in a horizontal row, toggle hidden. */
.primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  gap: 1.5rem;
}

#menu-toggle {
  display: none;
  background: #ffffff;
  color: #1b1b2f;
  border: 0;
  border-radius: 6px;
  padding: 0.5rem 1rem;
  font: inherit;
  font-weight: 600;
  cursor: pointer;
}

#menu-toggle:hover,
#menu-toggle:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

.primary-nav a {
  color: var(--header-text);
  text-decoration: none;
  font-weight: 500;
  padding: 0.25rem 0;
  display: inline-block;
}

.primary-nav a:hover,
.primary-nav a:focus-visible {
  text-decoration: underline;
  outline: 0;
}

main {
  max-width: var(--container-max);
  margin-inline: auto;
  padding: 2rem 1rem;
}

/* Visible focus ring for keyboard users. */
a:focus-visible,
button:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

/* Mobile: up to 767px — toggle visible, list hidden until toggled. */
@media (max-width: 767px) {
  nav {
    flex-direction: column;
    align-items: stretch;
  }

  #menu-toggle {
    display: inline-block;
    align-self: flex-end;
    margin-top: 0.75rem;
  }

  .primary-nav {
    flex-direction: column;
    width: 100%;
    gap: 0.25rem;
    margin-top: 0.5rem;
  }

  .primary-nav[hidden] {
    display: none;
  }
}

/* Desktop (768px+): keep the row visible even with the hidden attribute present. */
@media (min-width: 768px) {
  .primary-nav[hidden] {
    display: flex;
  }
}
```

app.js
```js
(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  if (!toggle || !nav) {
    return;
  }

  var mobileQuery = window.matchMedia('(max-width: 767px)');

  function setOpen(isOpen) {
    toggle.setAttribute('aria-expanded', isOpen ? 'true' : 'false');
    if (isOpen) {
      nav.removeAttribute('hidden');
    } else {
      nav.setAttribute('hidden', '');
    }
  }

  function isMenuOpen() {
    return toggle.getAttribute('aria-expanded') === 'true';
  }

  // Toggle open/closed on button click.
  toggle.addEventListener('click', function () {
    setOpen(!isMenuOpen());
  });

  // Escape closes the menu and returns focus to the toggle.
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' && isMenuOpen()) {
      setOpen(false);
      toggle.focus();
    }
  });

  // On mobile, close the menu when a link is chosen.
  nav.addEventListener('click', function (event) {
    if (mobileQuery.matches && event.target.closest && event.target.closest('a')) {
      setOpen(false);
    }
  });

  // Keep the state consistent when crossing the breakpoint.
  function syncState() {
    if (!mobileQuery.matches) {
      // Desktop: the row is always shown; the toggle is hidden via CSS.
      nav.removeAttribute('hidden');
    }
    setOpen(!nav.hasAttribute('hidden'));
  }

  if (typeof mobileQuery.addEventListener === 'function') {
    mobileQuery.addEventListener('change', syncState);
  } else {
    window.addEventListener('resize', syncState);
  }

  syncState();
})();
```