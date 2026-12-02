Here are the complete contents of the three files.

index.html
```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Acme Co</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <header class="site-header">
    <a class="site-name" href="#home">Acme</a>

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
    <p>Resize the window to see the responsive, accessible header. At 767px or narrower, use the <strong>Menu</strong> button to reveal the links; press <kbd>Escape</kbd> to close them.</p>

    <section id="home" aria-label="Home">
      <h2>Home</h2>
      <p>Your starting point. This section demonstrates that the anchor links scroll to the right place.</p>
    </section>

    <section id="about" aria-label="About">
      <h2>About</h2>
      <p>A short description of who we are and what we do.</p>
    </section>

    <section id="pricing" aria-label="Pricing">
      <h2>Pricing</h2>
      <p>Clear, transparent pricing that fits every team size.</p>
    </section>

    <section id="contact" aria-label="Contact">
      <h2>Contact</h2>
      <p>Get in touch — we would love to hear from you.</p>
    </section>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --header-bg: #16202e;
  --header-fg: #ffffff;
  --toggle-bg: #243447;
  --link-hover: #ffd166;
  --focus-ring: #ffd166;
  --page-bg: #ffffff;
  --page-fg: #1a1a1a;
  --divider: rgba(255, 255, 255, 0.15);
}

*, *::before, *::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
  color: var(--page-fg);
  background: var(--page-bg);
}

.site-header {
  position: relative;
  display: flex;
  align-items: center;
  gap: 1rem;
  padding: 0.75rem 1rem;
  background: var(--header-bg);
  color: var(--header-fg);
}

.site-name {
  font-weight: 700;
  font-size: 1.25rem;
  color: var(--header-fg);
  text-decoration: none;
  white-space: nowrap;
}

.site-header nav {
  display: flex;
  align-items: center;
  margin-left: auto;
  gap: 1rem;
}

#menu-toggle {
  margin-left: auto;
  padding: 0.5rem 0.85rem;
  font-size: 1rem;
  font-family: inherit;
  line-height: 1;
  color: var(--header-fg);
  background: var(--toggle-bg);
  border: 1px solid var(--header-fg);
  border-radius: 4px;
  cursor: pointer;
}

#menu-toggle:hover {
  background: #2f435a;
}

#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  gap: 1rem;
}

#primary-nav a {
  color: var(--header-fg);
  text-decoration: none;
  padding: 0.5rem 0.25rem;
  display: block;
  border-radius: 4px;
}

#primary-nav a:hover {
  color: var(--link-hover);
}

/* Visible keyboard focus ring for every interactive control */
a:focus-visible,
#menu-toggle:focus-visible {
  outline: 3px solid var(--focus-ring);
  outline-offset: 2px;
}

/* ---- Mobile (up to 767px): toggle visible, list hidden ---- */
@media (max-width: 767px) {
  #menu-toggle {
    display: block;
  }

  #primary-nav {
    position: absolute;
    top: 100%;
    left: 0;
    right: 0;
    display: none;
    flex-direction: column;
    width: 100%;
    background: var(--header-bg);
    border-top: 1px solid var(--divider);
  }

  #primary-nav.is-open {
    display: flex;
  }

  #primary-nav li {
    width: 100%;
  }

  #primary-nav a {
    padding: 0.75rem 1rem;
  }

  #primary-nav a:hover {
    background: var(--toggle-bg);
  }
}

/* ---- Desktop (768px and wider): toggle hidden, links in a row ---- */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  #primary-nav {
    position: static;
    display: flex !important;
  }
}

main {
  padding: 2rem 1rem;
  max-width: 60rem;
  margin: 0 auto;
}

section {
  margin-top: 2rem;
}

h1 {
  margin: 0 0 1rem;
}

h2 {
  margin: 0 0 0.5rem;
}

kbd {
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  background: #eee;
  border: 1px solid #ccc;
  border-radius: 4px;
  padding: 0 0.25rem;
}
```

app.js
```javascript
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

  // Click toggles the menu open/closed.
  toggle.addEventListener('click', function () {
    if (nav.classList.contains('is-open')) {
      closeMenu();
    } else {
      openMenu();
    }
  });

  // Escape closes the menu and returns focus to the toggle.
  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' && nav.classList.contains('is-open')) {
      closeMenu();
      toggle.focus();
    }
  });

  // When the viewport is wide enough that the toggle is hidden, the links are
  // always shown as a horizontal row, so reset the mobile menu state.
  var wide = window.matchMedia('(min-width: 768px)');

  function handleViewportChange() {
    if (wide.matches) {
      closeMenu();
    }
  }

  if (typeof wide.addEventListener === 'function') {
    wide.addEventListener('change', handleViewportChange);
  } else if (typeof wide.addListener === 'function') {
    wide.addListener(handleViewportChange); // legacy Safari
  }

  // Handle the case where the page first loads already in the wide viewport.
  if (wide.matches) {
    closeMenu();
  }
})();
```

Key design decisions:

- **Structure** matches the spec exactly: `<header>` with a site-name link and `<nav aria-label="Main">` containing the `#menu-toggle` button (accessible name "Menu" from its text) and `#primary-nav` with the 4 links in the required order.
- **Breakpoints**: base CSS targets narrow viewports (toggle visible, list `display:none`); a `min-width: 768px` query hides the toggle and forces the list to a horizontal row. The `.is-open` class (toggled by JS) reveals the stacked list on mobile.
- **Escape key**: a global keydown handler closes the menu and moves focus back to the toggle.
- **Resize handling**: `matchMedia` resets the mobile menu state when crossing into the wide viewport so the toggle is never in a confusing state.
- **Accessibility**: high-contrast palette (white/gold on dark blue, well above WCAG AA), visible `:focus-visible` rings, proper `aria-expanded`/`aria-controls` relationship, and semantic landmarks.