# Responsive Accessible Header

I've implemented all three files. Here's a summary of the key decisions:

- **HTML**: Semantic `<header>` + `<nav aria-label="Main">`, toggle with `aria-controls`/`aria-expanded`, 4 links in the required order, `type="button"` to avoid accidental form submission, and a `<main>` with an `<h1>`.
- **CSS**: Mobile-first. The list is hidden by default and revealed via `aria-expanded="true"` (so the DOM state drives visibility). At ≥768px the toggle is hidden and links become a horizontal row. High-contrast palette (white on `#0b5cad` ≈ 6.7:1; dark text on white ≈ 19:1) and explicit `:focus-visible` outlines.
- **JS**: Toggles `aria-expanded` (and `aria-hidden` on the list, gated by viewport so desktop screen-reader content is never hidden), closes on `Escape`, and returns focus to the toggle.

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
      <button
        id="menu-toggle"
        type="button"
        aria-controls="primary-nav"
        aria-expanded="false">
        Menu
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
    <p>This page demonstrates a responsive, accessible site header. Resize the browser
      window (or view on a narrow screen) to see the menu toggle appear. With the menu
      open, press <kbd>Escape</kbd> to close it and return focus to the toggle.</p>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --header-bg: #0b5cad;   /* blue */
  --header-fg: #ffffff;   /* white text */
  --btn-bg: rgba(0, 0, 0, 0.18);
  --btn-bg-hover: rgba(0, 0, 0, 0.30);
  --focus: #ffffff;
  --divider: rgba(255, 255, 255, 0.22);
  --page-bg: #ffffff;
  --page-fg: #191919;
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
  color: var(--page-fg);
  background: var(--page-bg);
}

.site-header {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1rem;
  background: var(--header-bg);
  color: var(--header-fg);
}

.site-header nav {
  display: flex;
  align-items: center;
  gap: 1rem;
}

.site-name {
  color: var(--header-fg);
  font-weight: 700;
  font-size: 1.25rem;
  text-decoration: none;
}

.site-name:hover,
.site-name:focus-visible {
  text-decoration: underline;
}

#menu-toggle {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 2.5rem;
  padding: 0.5rem 0.9rem;
  font: inherit;
  font-weight: 600;
  color: var(--header-fg);
  background: var(--btn-bg);
  border: 2px solid transparent;
  border-radius: 6px;
  cursor: pointer;
}

#menu-toggle:hover {
  background: var(--btn-bg-hover);
}

#menu-toggle:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#primary-nav {
  display: none; /* hidden on mobile until toggled open */
  margin: 0;
  padding: 0;
  list-style: none;
}

#primary-nav a {
  color: var(--header-fg);
  font-weight: 600;
  text-decoration: none;
  display: block;
  padding: 0.6rem 0.35rem;
}

#primary-nav a:hover {
  text-decoration: underline;
}

#primary-nav a:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
  border-radius: 2px;
}

/* Mobile (up to 767px): reveal list only when toggle is expanded */
@media (max-width: 767px) {
  #primary-nav[aria-expanded="true"] {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    position: absolute;
    top: 100%;
    left: 0;
    right: 0;
    background: var(--header-bg);
    border-top: 1px solid var(--divider);
    padding: 0.25rem 0.5rem 0.75rem;
  }

  #primary-nav[aria-expanded="true"] a {
    padding: 0.8rem 0.35rem;
    border-bottom: 1px solid var(--divider);
  }

  #primary-nav[aria-expanded="true"] li:last-child a {
    border-bottom: 0;
  }
}

/* Desktop (768px and wider): toggle hidden, links in a row */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  #primary-nav {
    display: flex;
    flex-direction: row;
    align-items: center;
    gap: 1.25rem;
  }

  #primary-nav a {
    display: inline;
    padding: 0.25rem 0;
  }
}

main {
  max-width: 48rem;
  margin: 0 auto;
  padding: 2rem 1rem;
}

h1 {
  margin-top: 0;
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
    nav.setAttribute('aria-hidden', 'false');
  }

  function closeMenu() {
    toggle.setAttribute('aria-expanded', 'false');
    nav.setAttribute('aria-hidden', 'true');
  }

  // Initial state: closed on narrow viewports, but never hide the
  // (always-visible) desktop list from assistive technology.
  if (window.matchMedia && window.matchMedia('(max-width: 767px)').matches) {
    nav.setAttribute('aria-hidden', 'true');
  }

  toggle.addEventListener('click', function () {
    if (toggle.getAttribute('aria-expanded') === 'true') {
      closeMenu();
    } else {
      openMenu();
    }
  });

  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' || event.key === 'Esc') {
      if (toggle.getAttribute('aria-expanded') === 'true') {
        closeMenu();
        toggle.focus();
      }
    }
  });
})();
```