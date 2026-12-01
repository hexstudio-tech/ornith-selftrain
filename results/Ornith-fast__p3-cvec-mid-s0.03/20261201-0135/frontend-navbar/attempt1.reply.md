Here are the complete files implementing a responsive, accessible site header.

index.html
```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Site Header</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <header class="site-header">
    <a class="site-name" href="#home">Acme Co.</a>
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
    <h1>Welcome to Acme Co.</h1>
    <p>Resize the browser window to see the responsive, accessible header behaviour.</p>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --header-bg: #1f2937;
  --header-text: #f9fafb;
  --link-color: #e5e7eb;
  --link-hover: #ffffff;
  --focus: #fbbf24;
}

*,
*::before,
*::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
  color: #111827;
  background: #ffffff;
}

.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 1rem 1.5rem;
  background-color: var(--header-bg);
  color: var(--header-text);
}

.site-name {
  color: var(--header-text);
  font-size: 1.4rem;
  font-weight: 700;
  text-decoration: none;
}

.site-name:hover {
  color: var(--link-hover);
}

nav {
  display: flex;
  align-items: center;
}

#menu-toggle {
  display: none;
  align-items: center;
  gap: 0.5rem;
  background: transparent;
  color: var(--header-text);
  border: 2px solid var(--focus);
  border-radius: 6px;
  padding: 0.5rem 1rem;
  font-size: 1rem;
  font-weight: 600;
  cursor: pointer;
}

#menu-toggle:hover {
  background: rgba(255, 255, 255, 0.08);
}

#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  align-items: center;
  gap: 1.5rem;
}

#primary-nav a {
  color: var(--link-color);
  text-decoration: none;
  font-weight: 600;
  padding: 0.5rem 0.25rem;
  border-radius: 4px;
}

#primary-nav a:hover {
  color: var(--link-hover);
}

a:focus-visible,
button:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 3px;
}

/* Mobile: up to 767px — toggle visible, list hidden until opened */
@media (max-width: 767px) {
  .site-header {
    flex-direction: column;
    align-items: stretch;
    gap: 0.75rem;
  }

  #menu-toggle {
    display: flex;
    justify-content: center;
    align-self: flex-end;
  }

  #primary-nav {
    flex-direction: column;
    gap: 0;
    width: 100%;
    margin-top: 0.5rem;
    display: none;
  }

  #primary-nav.is-open {
    display: flex;
  }

  #primary-nav a {
    display: block;
    padding: 0.85rem 0.25rem;
    border-bottom: 1px solid rgba(255, 255, 255, 0.12);
  }

  #primary-nav li:last-child a {
    border-bottom: none;
  }
}

main {
  max-width: 72rem;
  margin: 0 auto;
  padding: 2.5rem 1.5rem;
}

main h1 {
  margin-top: 0;
}
```

app.js
```javascript
(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  function isOpen() {
    return toggle.getAttribute('aria-expanded') === 'true';
  }

  function openMenu() {
    toggle.setAttribute('aria-expanded', 'true');
    nav.classList.add('is-open');
  }

  function closeMenu() {
    toggle.setAttribute('aria-expanded', 'false');
    nav.classList.remove('is-open');
  }

  toggle.addEventListener('click', function () {
    if (isOpen()) {
      closeMenu();
    } else {
      openMenu();
    }
  });

  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' || e.key === 'Esc') {
      if (isOpen()) {
        closeMenu();
        toggle.focus();
      }
    }
  });
})();
```

Notes on accessibility:
- The `<button>` gets its accessible name "Menu" from its text content, and `aria-controls`/`aria-expanded` reflect its state.
- Contrast: header text (#f9fafb / #e5e7eb on #1f2937) is ~11–15:1 (well above the 4.5:1 AA requirement); the `:focus-visible` outline uses a high-contrast amber on the dark header.
- The toggle is `display: none` by default and shown only under `max-width: 767px`; the list is hidden until opened, then stacks vertically.
- Escape closes the menu and returns focus to the toggle.