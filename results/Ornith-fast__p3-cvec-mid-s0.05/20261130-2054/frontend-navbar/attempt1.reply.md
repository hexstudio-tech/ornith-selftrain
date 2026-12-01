index.html
```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Acme — Accessible Header</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <header class="site-header">
    <div class="site-header__inner">
      <a class="site-header__brand" href="#home">Acme</a>

      <button
        id="menu-toggle"
        class="site-header__toggle"
        aria-controls="primary-nav"
        aria-expanded="false"
      >Menu</button>

      <nav aria-label="Main">
        <ul id="primary-nav" class="primary-nav">
          <li><a href="#home">Home</a></li>
          <li><a href="#about">About</a></li>
          <li><a href="#pricing">Pricing</a></li>
          <li><a href="#contact">Contact</a></li>
        </ul>
      </nav>
    </div>
  </header>

  <main>
    <h1>Welcome to Acme</h1>
    <p>A responsive, accessible site header built with plain HTML, CSS and JavaScript.</p>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
*, *::before, *::after {
  box-sizing: border-box;
}

:root {
  --header-bg: #1f2937;
  --header-fg: #f9fafb;
  --accent: #60a5fa;
  --body-bg: #ffffff;
  --text: #111827;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  color: var(--text);
  background: var(--body-bg);
  line-height: 1.5;
}

.site-header {
  background: var(--header-bg);
  color: var(--header-fg);
  position: sticky;
  top: 0;
  z-index: 100;
}

.site-header__inner {
  max-width: 1100px;
  margin: 0 auto;
  padding: 0.75rem 1rem;
  display: flex;
  align-items: center;
  gap: 1rem;
}

.site-header__brand {
  font-size: 1.35rem;
  font-weight: 700;
  color: var(--header-fg);
  text-decoration: none;
  white-space: nowrap;
}
.site-header__brand:hover { color: var(--accent); }

/* Toggle button (hidden on large screens) */
.site-header__toggle {
  display: none;
  align-items: center;
  gap: 0.5rem;
  padding: 0.5rem 0.9rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--header-fg);
  background: #374151;
  border: 1px solid #4b5563;
  border-radius: 0.5rem;
  cursor: pointer;
}
.site-header__toggle:hover { background: #4b5563; }
.site-header__toggle:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

/* Nav links (horizontal on large screens) */
.primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  gap: 0.5rem;
  margin-left: auto;
}
.primary-nav a {
  display: block;
  padding: 0.5rem 0.85rem;
  color: var(--header-fg);
  text-decoration: none;
  border-radius: 0.4rem;
}
.primary-nav a:hover { background: #374151; color: var(--accent); }
.primary-nav a:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

/* Small screens: toggle visible, nav hidden until toggled */
@media (max-width: 767px) {
  .site-header__toggle { display: inline-flex; }

  .primary-nav {
    flex-direction: column;
    width: 100%;
    margin-left: 0;
    padding-top: 0.75rem;
    display: none;
  }
  .primary-nav.is-open { display: flex; }
  .primary-nav a { padding: 0.7rem 0.85rem; }
}

main {
  max-width: 800px;
  margin: 0 auto;
  padding: 2rem 1rem;
}
h1 { margin-top: 0; }
```

app.js
```js
(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  function setOpen(open) {
    toggle.setAttribute('aria-expanded', open ? 'true' : 'false');
    nav.classList.toggle('is-open', open);
  }

  toggle.addEventListener('click', function () {
    var willOpen = toggle.getAttribute('aria-expanded') !== 'true';
    setOpen(willOpen);
  });

  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' && toggle.getAttribute('aria-expanded') === 'true') {
      setOpen(false);
      toggle.focus();
    }
  });

  // If resized back to a large viewport, return to the always-open state.
  var mediaQuery = window.matchMedia('(max-width: 767px)');
  mediaQuery.addEventListener('change', function (e) {
    if (e.matches) {
      setOpen(false);
    }
  });
})();
```