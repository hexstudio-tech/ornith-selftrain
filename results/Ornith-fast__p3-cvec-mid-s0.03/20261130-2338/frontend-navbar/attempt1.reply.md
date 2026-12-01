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
    <a class="site-name" href="#home">MySite</a>
    <nav aria-label="Main">
      <button
        id="menu-toggle"
        type="button"
        aria-controls="primary-nav"
        aria-expanded="false"
        aria-label="Menu">
        <span class="menu-label">Menu</span>
      </button>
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
    <p>A responsive, accessible site header built with plain HTML, CSS and JavaScript.</p>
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
  --link-color: #ffffff;
  --link-hover: #ffd166;
  --focus-ring: #ffd166;
}

*, *::before, *::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  color: #1a1a2e;
  background: #ffffff;
}

.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1.25rem;
  background: var(--header-bg);
  color: var(--header-text);
  position: relative;
}

.site-name {
  color: var(--header-text);
  font-weight: 700;
  font-size: 1.35rem;
  text-decoration: none;
}

nav {
  display: flex;
  align-items: center;
}

/* Toggle button (visible only on mobile) */
#menu-toggle {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.5rem;
  padding: 0.5rem 0.9rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--header-text);
  background: transparent;
  border: 2px solid var(--header-text);
  border-radius: 6px;
  cursor: pointer;
}

#menu-toggle:hover {
  background: rgba(255, 255, 255, 0.12);
}

#menu-toggle:focus-visible {
  outline: 3px solid var(--focus-ring);
  outline-offset: 3px;
}

/* Nav list */
#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  gap: 1.25rem;
}

#primary-nav a {
  color: var(--link-color);
  text-decoration: none;
  font-weight: 600;
  padding: 0.35rem 0.25rem;
}

#primary-nav a:hover {
  color: var(--link-hover);
  text-decoration: underline;
}

#primary-nav a:focus-visible {
  outline: 3px solid var(--focus-ring);
  outline-offset: 4px;
}

/* Mobile: up to 767px — toggle visible, list hidden until opened */
@media (max-width: 767px) {
  #menu-toggle {
    display: inline-flex;
  }

  #primary-nav {
    position: absolute;
    top: 100%;
    left: 0;
    right: 0;
    flex-direction: column;
    gap: 0;
    background: var(--header-bg);
    padding: 0.5rem 1.25rem 1rem;
    border-top: 1px solid rgba(255, 255, 255, 0.15);
    /* hidden by default */
    display: none;
  }

  #primary-nav.is-open {
    display: flex;
  }

  #primary-nav li {
    border-bottom: 1px solid rgba(255, 255, 255, 0.12);
  }

  #primary-nav li:last-child {
    border-bottom: none;
  }

  #primary-nav a {
    display: block;
    padding: 0.85rem 0.25rem;
    font-size: 1.1rem;
  }
}

/* Desktop: 768px and wider — toggle hidden, links in a single row */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  #primary-nav {
    display: flex;
    position: static;
  }
}

main {
  max-width: 720px;
  margin: 0 auto;
  padding: 2rem 1.25rem;
}

h1 {
  margin-top: 0;
}

/* Visible keyboard focus for all interactive elements */
:focus-visible {
  outline: 3px solid var(--focus-ring);
  outline-offset: 2px;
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

  function closeMenu(restoreFocus) {
    toggle.setAttribute('aria-expanded', 'false');
    nav.classList.remove('is-open');
    if (restoreFocus !== false) {
      toggle.focus();
    }
  }

  function toggleMenu() {
    if (isOpen()) {
      closeMenu();
    } else {
      openMenu();
    }
  }

  toggle.addEventListener('click', toggleMenu);

  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' && isOpen()) {
      closeMenu();
    }
  });
})();
```