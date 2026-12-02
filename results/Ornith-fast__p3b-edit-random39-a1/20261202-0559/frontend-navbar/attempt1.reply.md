Here are the complete contents of all three files.

index.html
```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>MySite — Accessible Responsive Header</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <header class="site-header">
    <a class="site-name" href="#home">MySite</a>
    <nav aria-label="Main">
      <button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">Menu</button>
      <ul id="primary-nav">
        <li><a href="#home">Home</a></li>
        <li><a href="#about">About</a></li>
        <li><a href="#pricing">Pricing</a></li>
        <li><a href="#contact">Contact</a></li>
      </ul>
    </nav>
  </header>
  <main>
    <h1>Welcome to MySite</h1>
    <p>Resize the browser window to see the header respond. Below 768&nbsp;px, use the <em>Menu</em> button to reveal the navigation; press Escape to close it.</p>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --header-bg: #1a1a2e;
  --header-text: #ffffff;
  --hover-text: #d7dbeb;
  --page-bg: #ffffff;
  --page-text: #1f2430;
  --focus: #ffbf47;
}

*, *::before, *::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  color: var(--page-text);
  background: var(--page-bg);
  line-height: 1.5;
}

a {
  color: inherit;
}

.site-header {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1.25rem;
  background: var(--header-bg);
  color: var(--header-text);
}

.site-name {
  font-weight: 700;
  font-size: 1.25rem;
  color: var(--header-text);
  text-decoration: none;
}

.site-name:hover,
.site-name:focus-visible {
  color: var(--hover-text);
}

nav {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

#menu-toggle {
  display: inline-flex;
  align-items: center;
  gap: 0.4rem;
  padding: 0.5rem 0.75rem;
  background: transparent;
  color: var(--header-text);
  border: 2px solid transparent;
  border-radius: 0.375rem;
  font: inherit;
  font-size: 1rem;
  line-height: 1;
  cursor: pointer;
}

#menu-toggle:hover,
#menu-toggle:focus-visible {
  color: var(--hover-text);
}

#menu-toggle:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#primary-nav {
  display: none;
  list-style: none;
  margin: 0;
  padding: 0.5rem;
  flex-direction: column;
  gap: 0.25rem;
  min-width: 180px;
}

#primary-nav a {
  display: block;
  padding: 0.55rem 0.75rem;
  color: var(--header-text);
  text-decoration: none;
  border-radius: 0.375rem;
}

#primary-nav a:hover,
#primary-nav a:focus-visible {
  color: var(--hover-text);
  background: rgba(255, 255, 255, 0.12);
}

#primary-nav a:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

/* Mobile dropdown positioning */
#primary-nav {
  position: absolute;
  top: calc(100% + 0.125rem);
  right: 0;
  background: var(--header-bg);
  border-top: 2px solid rgba(255, 255, 255, 0.15);
}

nav.is-open #primary-nav {
  display: flex;
}

main {
  padding: 2rem 1.25rem;
}

/* Desktop: 768px and wider */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  #primary-nav {
    position: static;
    display: flex;
    flex-direction: row;
    padding: 0;
    gap: 0.5rem;
    min-width: 0;
    border-top: none;
    background: transparent;
  }

  nav.is-open #primary-nav {
    display: flex;
  }
}
```

app.js
```javascript
(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  var nav = document.querySelector('header nav');
  var primaryNav = document.getElementById('primary-nav');
  var isOpen = false;

  function openMenu() {
    isOpen = true;
    toggle.setAttribute('aria-expanded', 'true');
    nav.classList.add('is-open');
  }

  function closeMenu() {
    isOpen = false;
    toggle.setAttribute('aria-expanded', 'false');
    nav.classList.remove('is-open');
  }

  function toggleMenu() {
    if (isOpen) {
      closeMenu();
    } else {
      openMenu();
    }
  }

  if (toggle) {
    toggle.addEventListener('click', toggleMenu);
  }

  // Close the menu after choosing a link (mobile UX).
  if (primaryNav) {
    primaryNav.addEventListener('click', function (event) {
      var link = event.target.closest && event.target.closest('a');
      if (link && isOpen) {
        closeMenu();
      }
    });
  }

  // Escape closes the open menu and returns keyboard focus to the toggle.
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' || event.key === 'Esc') {
      if (isOpen) {
        closeMenu();
        if (toggle) {
          toggle.focus();
        }
      }
    }
  });

  // Reset state when crossing the breakpoint so the menu can't stay "open"
  // on the desktop layout (where links are always visible).
  var desktopQuery = window.matchMedia('(min-width: 768px)');
  function handleResize(event) {
    if (event.matches && isOpen) {
      closeMenu();
    }
  }
  if (typeof desktopQuery.addEventListener === 'function') {
    desktopQuery.addEventListener('change', handleResize);
  } else if (typeof desktopQuery.addListener === 'function') {
    desktopQuery.addListener(handleResize);
  }
})();
```

Notes on how the requirements are met:

- **Structure**: `<header>` wraps a site-name `<a>` and a `<nav aria-label="Main">` containing the `#menu-toggle` button (accessible name "Menu" from its text content) and the `#primary-nav` `<ul>` with exactly the 4 required links in order.
- **Mobile (≤767px)**: `#primary-nav` is `display: none` by default and the toggle is shown. Clicking toggles `is-open` / `aria-expanded`, revealing the links stacked vertically (`flex-direction: column`). Escape closes it and refocuses the toggle.
- **Desktop (≥768px)**: the toggle is `display: none` and `#primary-nav` becomes a single horizontal row (`flex-direction: row`, always visible).
- **Accessibility**: high-contrast palette (e.g. white on `#1a1a2e` ≈ 17:1, dark text on white ≈ 15.5:1), visible `:focus-visible` outlines, synced `aria-expanded`, and focus restoration on Escape.