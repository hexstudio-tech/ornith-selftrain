index.html
```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>My Site</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <header class="site-header">
    <div class="inner">
      <a class="site-logo" href="#home">My Site</a>
      <nav aria-label="Main">
        <button id="menu-toggle" type="button" aria-controls="primary-nav" aria-expanded="false">
          <span class="icon" aria-hidden="true">
            <span class="bar"></span>
            <span class="bar"></span>
            <span class="bar"></span>
          </span>
          <span class="label">Menu</span>
        </button>
        <ul id="primary-nav">
          <li><a href="#home">Home</a></li>
          <li><a href="#about">About</a></li>
          <li><a href="#pricing">Pricing</a></li>
          <li><a href="#contact">Contact</a></li>
        </ul>
      </nav>
    </div>
  </header>

  <main>
    <h1>Welcome to My Site</h1>
    <p>Resize the browser window to see the header adapt. On small screens, use the Menu button to reveal the navigation.</p>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --header-bg: #1f2733;
  --header-text: #f5f7fa;
  --link-color: #60a5fa;
  --link-hover: #93c5fd;
  --focus: #fde047;
}

* { box-sizing: border-box; }

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  color: #1a202c;
  background: #ffffff;
}

.site-header {
  background: var(--header-bg);
  color: var(--header-text);
}

.site-header .inner {
  display: flex;
  align-items: center;
  min-height: 64px;
  gap: 1rem;
  padding: 0 1.25rem;
}

.site-logo {
  color: var(--header-text);
  font-size: 1.4rem;
  font-weight: 700;
  text-decoration: none;
  white-space: nowrap;
}

.site-logo:hover { color: var(--link-hover); }

nav { margin-left: auto; }

#menu-toggle {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  background: transparent;
  color: var(--header-text);
  border: 2px solid transparent;
  border-radius: 8px;
  padding: 0.5rem 0.75rem;
  font-size: 1rem;
  cursor: pointer;
}

#menu-toggle:hover { background: rgba(255, 255, 255, 0.1); }

#menu-toggle .icon {
  display: inline-flex;
  flex-direction: column;
  gap: 4px;
}

#menu-toggle .bar {
  width: 22px;
  height: 2px;
  background: currentColor;
  border-radius: 2px;
}

#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  gap: 0.5rem;
}

#primary-nav a {
  color: var(--link-color);
  text-decoration: none;
  padding: 0.5rem 0.75rem;
  border-radius: 6px;
  display: block;
}

#primary-nav a:hover {
  color: var(--link-hover);
  background: rgba(255, 255, 255, 0.08);
}

:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

main {
  padding: 2rem 1.25rem;
  max-width: 800px;
  margin: 0 auto;
}

/* Small screens (up to 767px): toggle visible, list hidden until opened */
@media (max-width: 767px) {
  .site-header .inner {
    flex-wrap: wrap;
  }

  nav {
    width: 100%;
    margin-left: 0;
  }

  #menu-toggle {
    margin-left: auto;
  }

  #primary-nav {
    display: none;
    flex-direction: column;
    gap: 0.25rem;
    margin-top: 0.75rem;
  }

  #primary-nav.is-open {
    display: flex;
  }
}

/* Large screens (768px+): toggle hidden, links on one row */
@media (min-width: 768px) {
  #menu-toggle { display: none; }

  #primary-nav {
    display: flex;
  }
}
```

app.js
```js
(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  if (!toggle || !nav) return;

  function setOpen(open) {
    toggle.setAttribute('aria-expanded', String(open));
    nav.classList.toggle('is-open', open);
  }

  toggle.addEventListener('click', function () {
    var open = toggle.getAttribute('aria-expanded') === 'true';
    setOpen(!open);
  });

  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' && toggle.getAttribute('aria-expanded') === 'true') {
      setOpen(false);
      toggle.focus();
    }
  });

  // Close the menu when a link is activated (useful on mobile).
  nav.addEventListener('click', function (e) {
    if (e.target.closest && e.target.closest('a')) {
      setOpen(false);
    }
  });

  // Keep state consistent when crossing the breakpoint.
  function syncState() {
    var open = window.matchMedia('(min-width: 768px)').matches;
    toggle.setAttribute('aria-expanded', String(open));
    nav.classList.toggle('is-open', open);
  }

  window.addEventListener('resize', syncState);
  syncState();
})();
```