# Responsive Accessible Header

Here are the complete contents of the three files.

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
        aria-expanded="false"
      >Menu</button>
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
    <p>Resize the browser window to see the responsive, accessible header in action.</p>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
/* Reset & base */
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
  background-color: #ffffff;
  overflow-x: hidden;
}

/* Header */
.site-header {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1.5rem;
  background-color: #1f2937; /* dark slate - high contrast with white text */
  color: #ffffff;
}

.site-name {
  color: #ffffff;
  font-weight: 700;
  font-size: 1.25rem;
  text-decoration: none;
}

.site-name:hover,
.site-name:focus-visible {
  text-decoration: underline;
}

nav {
  display: flex;
  align-items: center;
  gap: 1rem;
  position: relative;
}

/* Toggle button (visible on small screens) */
#menu-toggle {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.5rem 0.85rem;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background-color: #374151; /* high contrast with white text */
  border: 1px solid #ffffff;
  border-radius: 6px;
  cursor: pointer;
}

#menu-toggle:hover,
#menu-toggle:focus-visible {
  background-color: #4b5563;
}

/* Navigation list (hidden by default on small screens) */
#primary-nav {
  display: none;
  list-style: none;
  margin: 0;
  padding: 0.5rem 0;
  background-color: #1f2937;
}

#primary-nav a {
  display: block;
  padding: 0.6rem 1rem;
  color: #ffffff;
  text-decoration: none;
  border-radius: 6px;
  white-space: nowrap;
}

#primary-nav a:hover,
#primary-nav a:focus-visible {
  background-color: #374151;
}

/* Mobile: show the list, stacked vertically, when toggled open */
#primary-nav.is-open {
  display: flex;
  flex-direction: column;
  position: absolute;
  top: 100%;
  right: 0;
  min-width: 12rem;
  box-shadow: 0 6px 12px rgba(0, 0, 0, 0.25);
  z-index: 10;
}

/* Focus visibility for keyboard users */
:focus-visible {
  outline: 3px solid #fbbf24;
  outline-offset: 2px;
}

/* Large screens: 768px and wider -> hide toggle, show links in a row */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  #primary-nav {
    display: flex;
    flex-direction: row;
    position: static;
    min-width: auto;
    padding: 0;
    background-color: transparent;
    box-shadow: none;
  }

  #primary-nav a {
    padding: 0.5rem 0.75rem;
  }
}

/* Page content */
main {
  max-width: 48rem;
  margin: 0 auto;
  padding: 2rem 1.5rem;
}

h1 {
  margin-top: 0;
}
```

app.js
```js
(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  if (!toggle || !nav) {
    return;
  }

  function setOpen(isOpen) {
    toggle.setAttribute('aria-expanded', isOpen ? 'true' : 'false');
    nav.classList.toggle('is-open', isOpen);
  }

  // Toggle the menu open/closed.
  toggle.addEventListener('click', function () {
    var isOpen = toggle.getAttribute('aria-expanded') === 'true';
    setOpen(!isOpen);
  });

  // Escape closes the menu and returns focus to the toggle.
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' || event.key === 'Esc') {
      if (toggle.getAttribute('aria-expanded') === 'true') {
        setOpen(false);
        toggle.focus();
      }
    }
  });

  // On large screens the toggle is hidden, so reset any open state.
  window.addEventListener('resize', function () {
    if (window.innerWidth >= 768 &&
        toggle.getAttribute('aria-expanded') === 'true') {
      setOpen(false);
    }
  });
})();
```

## Notes on how the requirements are met

- **Structure:** `<header>` holds a site-name link and `<nav aria-label="Main">`. The nav contains a `<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">` whose text content "Menu" is its accessible name, plus a `<ul id="primary-nav">` with exactly the 4 required links in order.
- **Mobile (≤767px):** The list is `display: none` by default; clicking the toggle adds the `.is-open` class (stacked `flex-direction: column`) and flips `aria-expanded`. Escape closes it and calls `toggle.focus()`.
- **Desktop (≥768px):** A min-width media query hides the toggle and shows the list as a single-row `flex`.
- **Accessibility:** All text uses dark-slate/white or near-black/white pairings (contrast ratios well above 4.5:1), a visible `:focus-visible` outline is provided, `aria-expanded`/`aria-controls` communicate state, and `type="button"` prevents accidental form submission.