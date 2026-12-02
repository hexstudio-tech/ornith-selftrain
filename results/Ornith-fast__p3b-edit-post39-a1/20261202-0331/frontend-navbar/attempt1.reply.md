index.html
```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Acme Co.</title>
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
    <p>Use the navigation above to move around this site. On narrow screens, tap
      <strong>Menu</strong> to reveal the links, then press <strong>Escape</strong> to close
      the menu and return focus to it.</p>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --header-bg: #1f2937;
  --header-fg: #ffffff;
  --page-bg: #ffffff;
  --page-fg: #1a1a1a;
  --focus: #2563eb;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
  color: var(--page-fg);
  background: var(--page-bg);
}

a {
  color: inherit;
}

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
  font-weight: 700;
  font-size: 1.25rem;
  text-decoration: none;
}

nav {
  display: flex;
  align-items: center;
  gap: 1rem;
}

#menu-toggle {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 3rem;
  padding: 0.5rem 1rem;
  font-size: 1rem;
  font-family: inherit;
  color: var(--header-fg);
  background: transparent;
  border: 1px solid var(--header-fg);
  border-radius: 4px;
  cursor: pointer;
}

#menu-toggle:hover {
  background: rgba(255, 255, 255, 0.15);
}

#primary-nav {
  display: flex;
  flex-direction: row;
  align-items: center;
  margin: 0;
  padding: 0;
  list-style: none;
  gap: 1.5rem;
}

#primary-nav a {
  font-size: 1rem;
  text-decoration: none;
  padding: 0.25rem 0;
}

#primary-nav a:hover {
  text-decoration: underline;
}

main {
  max-width: 48rem;
  margin: 0 auto;
  padding: 2rem 1.25rem;
}

:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

/* Narrow viewports: toggle visible, nav hidden until opened */
@media (max-width: 767px) {
  #menu-toggle {
    display: inline-flex;
  }

  #primary-nav {
    position: absolute;
    top: 100%;
    left: 0;
    right: 0;
    display: none;
    flex-direction: column;
    align-items: stretch;
    gap: 0.25rem;
    padding: 0.5rem 1.25rem 1rem;
    background: var(--header-bg);
    border-bottom: 1px solid rgba(255, 255, 255, 0.2);
  }

  #primary-nav.is-open {
    display: flex;
  }
}

/* Wide viewports: toggle hidden, links shown in a row */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }
}
```

app.js
```js
(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  if (!toggle || !nav) {
    return;
  }

  function openMenu() {
    toggle.setAttribute('aria-expanded', 'true');
    nav.classList.add('is-open');
  }

  function closeMenu() {
    toggle.setAttribute('aria-expanded', 'false');
    nav.classList.remove('is-open');
  }

  function handleToggle() {
    if (toggle.getAttribute('aria-expanded') === 'true') {
      closeMenu();
    } else {
      openMenu();
    }
  }

  function handleKeydown(event) {
    if (event.key === 'Escape' && toggle.getAttribute('aria-expanded') === 'true') {
      closeMenu();
      toggle.focus();
    }
  }

  function handleResize() {
    // On wide viewports the toggle is hidden and the row is always shown,
    // so reset any open state to keep things consistent.
    if (window.matchMedia('(min-width: 768px)').matches) {
      closeMenu();
    }
  }

  toggle.addEventListener('click', handleToggle);
  document.addEventListener('keydown', handleKeydown);
  window.addEventListener('resize', handleResize);
})();
```