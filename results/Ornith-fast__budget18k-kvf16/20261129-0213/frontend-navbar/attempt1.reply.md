# Analysis

I'll build a mobile-first header. Key design decisions:

- **Structure**: `<header>` → site-name link + `<nav aria-label="Main">` → toggle button + `<ul id="primary-nav">` with 4 links.
- **Accessibility**: toggle uses `aria-controls`/`aria-expanded`, accessible name "Menu" (text content, icon marked `aria-hidden`), visible `:focus-visible` ring, and Escape closes + refocuses toggle.
- **Contrast**: dark navy `#1f2937` background with near-white `#f9fafb` text (~14:1) and light-blue `#93c5fd` links (~8:1) — both exceed WCAG AA.
- **Responsive**: base = mobile (toggle visible, list hidden), `min-width:768px` = desktop (toggle hidden, links in a row). Resize resets state so the two views never conflict.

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
      <button id="menu-toggle" type="button" aria-controls="primary-nav" aria-expanded="false">
        <span class="icon" aria-hidden="true"></span>
        <span>Menu</span>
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
    <h1>Welcome to Acme Co.</h1>
    <p>Resize the browser window to see the header adapt. On narrow viewports
       (up to 767px), use the Menu button to reveal the navigation links, which
       stack vertically. At 768px and wider, the links appear in a single
       horizontal row and the button is hidden.</p>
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
  --link-color: #93c5fd;
  --link-hover: #bfdbfe;
  --focus: #fbbf24;
}

*, *::before, *::after { box-sizing: border-box; }

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  color: #111827;
  line-height: 1.5;
}

header.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1.25rem;
  background-color: var(--header-bg);
  color: var(--header-text);
}

.site-name {
  color: var(--header-text);
  font-weight: 700;
  font-size: 1.25rem;
  text-decoration: none;
  padding: 0.25rem;
}
.site-name:hover,
.site-name:focus-visible { color: var(--link-hover); }

nav[aria-label="Main"] {
  display: flex;
  align-items: center;
  gap: 1rem;
}

#menu-toggle {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.5rem 0.75rem;
  font: inherit;
  font-weight: 600;
  color: var(--header-text);
  background-color: transparent;
  border: 2px solid currentColor;
  border-radius: 0.375rem;
  cursor: pointer;
}
#menu-toggle:hover { color: var(--link-hover); border-color: var(--link-hover); }

/* hamburger icon (decorative) */
#menu-toggle .icon,
#menu-toggle .icon::before,
#menu-toggle .icon::after {
  display: block;
  width: 1.25rem;
  height: 2px;
  background: currentColor;
  position: relative;
}
#menu-toggle .icon::before { content: ""; position: absolute; top: -6px; }
#menu-toggle .icon::after  { content: ""; position: absolute; top: 6px; }

ul#primary-nav {
  margin: 0;
  padding: 0;
  list-style: none;
  flex-direction: column;
  align-items: stretch;
  width: 100%;
  margin-top: 0.5rem;
  gap: 0.25rem;
}

ul#primary-nav a {
  color: var(--link-color);
  text-decoration: none;
  padding: 0.5rem 0.5rem;
  display: block;
  border-radius: 0.25rem;
}
ul#primary-nav a:hover,
ul#primary-nav a:focus-visible {
  color: var(--link-hover);
  text-decoration: underline;
}

/* Visible focus indicator for keyboard users */
:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

/* ---------- Mobile (up to 767px) ---------- */
@media (max-width: 767px) {
  #menu-toggle { display: inline-flex; }

  ul#primary-nav { display: none; }

  header.site-header { flex-wrap: wrap; }

  nav.is-open {
    flex: 1 1 100%;
    flex-direction: column;
    align-items: flex-start;
    gap: 0.5rem;
  }
  nav.is-open ul#primary-nav { display: flex; }
}

/* ---------- Desktop (768px and wider) ---------- */
@media (min-width: 768px) {
  #menu-toggle { display: none; }

  ul#primary-nav {
    display: flex !important;
    flex-direction: row !important;
    align-items: center;
    width: auto;
    margin-top: 0;
    gap: 0.5rem;
  }
}
```

app.js
```javascript
(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.querySelector('nav[aria-label="Main"]');
  var list = document.getElementById('primary-nav');

  function isDesktop() {
    return window.matchMedia('(min-width: 768px)').matches;
  }

  function openMenu() {
    toggle.setAttribute('aria-expanded', 'true');
    nav.classList.add('is-open');
  }

  function closeMenu(restoreFocus) {
    toggle.setAttribute('aria-expanded', 'false');
    nav.classList.remove('is-open');
    if (restoreFocus) {
      toggle.focus();
    }
  }

  // Toggle open/closed on click
  toggle.addEventListener('click', function () {
    if (toggle.getAttribute('aria-expanded') === 'true') {
      closeMenu(false);
    } else {
      openMenu();
    }
  });

  // Escape closes the menu and returns focus to the toggle
  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' && toggle.getAttribute('aria-expanded') === 'true') {
      e.preventDefault();
      closeMenu(true);
    }
  });

  // Keep state consistent when crossing the breakpoint:
  // on desktop the list is always visible and the button hidden.
  window.addEventListener('resize', function () {
    if (isDesktop()) {
      closeMenu(false);
    }
  });
})();
```