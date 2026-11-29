I'll build a mobile-first, accessible header. Key decisions:

- **Mobile-first CSS**: default styles handle the collapsed menu (≤767px); a `@media (min-width: 768px)` query shows the horizontal row and hides the toggle.
- **`display:none`** hides the list when closed (removes it from the a11y tree); `.is-open` reveals it. On desktop the media query forces `display:flex` regardless.
- **Contrast**: white text on dark navy header (~13:1), white on medium-grey button (~8:1), gold focus ring (~8.5:1 against header) — all exceed WCAG thresholds.
- **Escape** closes and returns focus to the toggle; clicking a link closes the menu only when the toggle is visible (so the desktop row is never hidden).

index.html
```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Acme Co — Home</title>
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
    <p>Use the Menu button on small screens to reveal the navigation links.</p>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --header-bg: #2b2d42;
  --header-fg: #ffffff;
  --link-color: #ffffff;
  --link-hover-bg: #3d4057;
  --button-bg: #495057;
  --button-hover-bg: #5c636a;
  --focus-color: #f9c74f;
}

*, *::before, *::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
  color: #1a1a2e;
  background: #ffffff;
}

.site-header {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 1rem 1.5rem;
  background-color: var(--header-bg);
  color: var(--header-fg);
}

.site-name {
  color: var(--header-fg);
  font-size: 1.35rem;
  font-weight: 700;
  text-decoration: none;
}
.site-name:hover,
.site-name:focus-visible {
  text-decoration: underline;
}

nav {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

#menu-toggle {
  display: block;
  padding: 0.5rem 0.9rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--header-fg);
  background-color: var(--button-bg);
  border: 2px solid transparent;
  border-radius: 6px;
  cursor: pointer;
}
#menu-toggle:hover {
  background-color: var(--button-hover-bg);
}
#menu-toggle[aria-expanded="true"] {
  background-color: var(--button-hover-bg);
}
#menu-toggle:focus-visible {
  outline: 3px solid var(--focus-color);
  outline-offset: 2px;
}

#primary-nav {
  position: absolute;
  top: 100%;
  right: 0;
  margin: 0.5rem 0;
  padding: 0.5rem;
  list-style: none;
  background-color: var(--header-bg);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.25);
  border-radius: 6px;
  display: none;
  flex-direction: column;
  min-width: 12rem;
}

#primary-nav a {
  display: block;
  padding: 0.55rem 0.75rem;
  color: var(--link-color);
  text-decoration: none;
  border-radius: 6px;
}
#primary-nav a:hover {
  background-color: var(--link-hover-bg);
}
#primary-nav a:focus-visible {
  outline: 3px solid var(--focus-color);
  outline-offset: 1px;
}

/* Open state (mobile) */
#primary-nav.is-open {
  display: flex;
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
    gap: 0.25rem;
    min-width: auto;
    margin: 0;
    padding: 0;
    background-color: transparent;
    box-shadow: none;
  }
  #primary-nav.is-open {
    flex-direction: row;
  }
  #primary-nav a {
    padding: 0.5rem 0.6rem;
  }
}

main {
  max-width: 52rem;
  margin: 0 auto;
  padding: 2rem 1.5rem;
}

h1 {
  margin: 0 0 0.75rem;
  font-size: 2rem;
}
```

app.js
```js
(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  function setMenu(open) {
    toggle.setAttribute('aria-expanded', open ? 'true' : 'false');
    if (open) {
      nav.classList.add('is-open');
    } else {
      nav.classList.remove('is-open');
    }
  }

  // Toggle the mobile menu.
  toggle.addEventListener('click', function () {
    var isOpen = toggle.getAttribute('aria-expanded') === 'true';
    setMenu(!isOpen);
  });

  // Escape closes the open menu and returns focus to the toggle.
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' || event.key === 'Esc') {
      if (toggle.getAttribute('aria-expanded') === 'true') {
        setMenu(false);
        toggle.focus();
      }
    }
  });

  // Closing a link (on mobile) also closes the menu. On desktop the toggle is
  // hidden, so we leave the always-visible row untouched.
  nav.addEventListener('click', function (event) {
    var link = event.target.closest && event.target.closest('a');
    if (!link) return;
    if (getComputedStyle(toggle).display !== 'none') {
      setMenu(false);
    }
  });
})();
```