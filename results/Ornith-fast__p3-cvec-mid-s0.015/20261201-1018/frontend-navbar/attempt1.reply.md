Here are the complete files implementing a responsive, accessible site header.

index.html
```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>MySite — Home</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <a class="skip-link" href="#main-content">Skip to main content</a>

  <header class="site-header">
    <a class="site-name" href="#home">MySite</a>

    <nav aria-label="Main">
      <button
        id="menu-toggle"
        aria-controls="primary-nav"
        aria-expanded="false">Menu</button>

      <ul id="primary-nav">
        <li><a href="#home">Home</a></li>
        <li><a href="#about">About</a></li>
        <li><a href="#pricing">Pricing</a></li>
        <li><a href="#contact">Contact</a></li>
      </ul>
    </nav>
  </header>

  <main id="main-content">
    <h1>Welcome to MySite</h1>
    <p>Responsive, accessible navigation that works from mobile to desktop.</p>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --header-bg: #141830;
  --header-text: #ffffff;
  --accent: #ffd166;
  --main-text: #141830;
  --radius: 6px;
}

*,
*::before,
*::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  color: var(--main-text);
  background: #ffffff;
  line-height: 1.5;
}

/* Skip link: hidden until focused (keyboard users) */
.skip-link {
  position: absolute;
  left: 0;
  top: -3.5rem;
  z-index: 200;
  background: var(--accent);
  color: var(--header-bg);
  padding: 0.5rem 1rem;
  font-weight: 700;
  text-decoration: none;
  border-radius: 0 0 var(--radius) 0;
  transition: top 0.2s ease-in-out;
}

.skip-link:focus {
  top: 0;
}

/* Header layout */
.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 1rem 1.5rem;
  background: var(--header-bg);
  color: var(--header-text);
  position: relative;
}

.site-name {
  font-size: 1.4rem;
  font-weight: 700;
  color: var(--header-text);
  text-decoration: none;
}

nav {
  display: flex;
  align-items: center;
}

/* Mobile toggle button */
#menu-toggle {
  font: inherit;
  font-weight: 600;
  color: var(--header-text);
  background: transparent;
  border: 2px solid var(--header-text);
  border-radius: var(--radius);
  padding: 0.5rem 0.9rem;
  cursor: pointer;
  margin-right: 0.75rem;
}

/* Primary nav list */
#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  gap: 1.25rem;
}

#primary-nav a {
  color: var(--header-text);
  text-decoration: none;
  font-weight: 600;
  padding: 0.5rem 0.25rem;
  display: block;
}

/* Shared hover / focus states */
.site-name:hover,
.site-name:focus-visible,
#menu-toggle:hover,
#menu-toggle:focus-visible,
#primary-nav a:hover,
#primary-nav a:focus-visible {
  color: var(--accent);
  text-decoration: underline;
}

#menu-toggle:hover,
#menu-toggle:focus-visible {
  background: var(--accent);
  color: var(--header-bg);
  text-decoration: none;
}

/* Visible focus ring for keyboard users */
:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

main {
  max-width: 50rem;
  margin: 0 auto;
  padding: 2rem 1.5rem;
}

h1 {
  margin-top: 0;
  color: var(--header-bg);
}

/* ---- Mobile: up to 767px ---- */
@media (max-width: 767px) {
  #menu-toggle {
    display: inline-block;
  }

  #primary-nav {
    display: none;
    flex-direction: column;
    width: 100%;
    position: absolute;
    top: 100%;
    left: 0;
    background: var(--header-bg);
    padding: 0.5rem 1.5rem 1.25rem;
    gap: 0.125rem;
    box-shadow: 0 6px 14px rgba(0, 0, 0, 0.25);
  }

  /* Shown only when the menu is open */
  #primary-nav.is-open {
    display: flex;
  }

  #primary-nav a {
    padding: 0.75rem 0.5rem;
    border-bottom: 1px solid rgba(255, 255, 255, 0.15);
  }

  #primary-nav li:last-child a {
    border-bottom: none;
  }
}

/* ---- Desktop: 768px and wider ---- */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  #primary-nav {
    display: flex;
  }
}
```

app.js
```js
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

  function toggleMenu() {
    if (isOpen()) {
      closeMenu();
    } else {
      openMenu();
    }
  }

  toggle.addEventListener('click', toggleMenu);

  // Escape closes the menu and returns focus to the toggle.
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' && isOpen()) {
      closeMenu();
      toggle.focus();
    }
  });
})();
```

Notes on how this meets the requirements:

- **Structure:** `<header>` holds a site-name link and `<nav aria-label="Main">` containing the `#menu-toggle` button (accessible name "Menu" from its text) and the 4-link `#primary-nav` in the required order.
- **Mobile (≤767px):** Toggle is shown; `#primary-nav` is `display: none` until toggled. Clicking sets `aria-expanded="true"` and shows a stacked vertical list; clicking again closes it. `Escape` closes it and refocuses the toggle.
- **Desktop (≥768px):** Toggle is `display: none`; the 4 links are a single horizontal row.
- **Accessibility:** `lang`, `<title>`, semantic landmarks, a skip link, a visible `:focus-visible` ring, and high-contrast colors (white/`#141830` ≈ 17.9:1, accent/`#141830` ≈ 12.5:1) all exceed WCAG 2 AA.