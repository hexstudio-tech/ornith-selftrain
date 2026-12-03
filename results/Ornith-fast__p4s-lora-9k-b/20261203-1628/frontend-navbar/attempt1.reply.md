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
  <a class="skip-link" href="#main-content">Skip to main content</a>
  <header class="site-header">
    <a class="site-name" href="#home">MySite</a>
    <nav aria-label="Main">
      <button
        id="menu-toggle"
        type="button"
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
    <p>On small screens (up to 767px) use the <strong>Menu</strong> button to reveal the navigation links. On wider screens the links are always visible in a single row.</p>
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
  --toggle-bg: #374151;
  --toggle-hover: #4b5563;
  --link-hover: #374151;
  --focus: #fbbf24;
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
  color: #111827;
  background: #ffffff;
}

/* Skip link: hidden until focused */
.skip-link {
  position: absolute;
  left: 0;
  top: -3.5rem;
  background: #ffffff;
  color: #111827;
  padding: 0.5rem 1rem;
  border-radius: 0 0 0.375rem 0;
  text-decoration: none;
  z-index: 100;
  transition: top 0.2s ease;
}

.skip-link:focus {
  top: 0;
}

.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1rem;
  background: var(--header-bg);
  color: var(--header-fg);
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

nav {
  display: flex;
  align-items: center;
}

#menu-toggle {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.5rem;
  padding: 0.5rem 0.75rem;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background: var(--toggle-bg);
  border: 2px solid transparent;
  border-radius: 0.375rem;
  cursor: pointer;
}

#menu-toggle:hover {
  background: var(--toggle-hover);
}

#menu-toggle:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: none; /* hidden on mobile until toggled open */
}

#primary-nav li a {
  display: block;
  padding: 0.5rem 0.75rem;
  color: #ffffff;
  text-decoration: none;
  border-radius: 0.375rem;
}

#primary-nav li a:hover {
  background: var(--link-hover);
}

#primary-nav li a:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

/* Open state (mobile): stack the links vertically below the toggle */
nav.is-open {
  flex-direction: column;
  align-items: stretch;
  width: 100%;
}

nav.is-open #primary-nav {
  display: flex;
  flex-direction: column;
  width: 100%;
  margin-top: 0.5rem;
}

/* Desktop: 768px and wider — show links in a row, hide the toggle */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  nav {
    flex-direction: row;
    align-items: center;
  }

  #primary-nav {
    display: flex;
    flex-direction: row;
    margin-top: 0;
  }

  nav.is-open #primary-nav {
    display: flex;
    flex-direction: row;
  }
}

main {
  max-width: 48rem;
  margin: 0 auto;
  padding: 2rem 1rem;
}

main h1 {
  margin-top: 0;
}
```

app.js
```js
(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  if (!toggle) return;

  var nav = toggle.closest('nav');
  var list = document.getElementById('primary-nav');

  function isOpen() {
    return toggle.getAttribute('aria-expanded') === 'true';
  }

  function closeMenu() {
    toggle.setAttribute('aria-expanded', 'false');
    if (nav) nav.classList.remove('is-open');
  }

  function openMenu() {
    toggle.setAttribute('aria-expanded', 'true');
    if (nav) nav.classList.add('is-open');
  }

  function toggleMenu() {
    if (isOpen()) {
      closeMenu();
    } else {
      openMenu();
    }
  }

  // Toggle open/closed
  toggle.addEventListener('click', toggleMenu);

  // Escape closes the menu and returns focus to the toggle
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' || event.key === 'Esc') {
      if (isOpen()) {
        closeMenu();
        toggle.focus();
      }
    }
  });

  // Close the menu when a link is activated (mobile UX)
  if (list) {
    list.addEventListener('click', function (event) {
      var link = event.target.closest && event.target.closest('a');
      if (link && isOpen()) {
        closeMenu();
      }
    });
  }

  // Keep state consistent when crossing the breakpoint
  var desktopQuery = window.matchMedia('(min-width: 768px)');
  var lastDesktop = desktopQuery.matches;
  desktopQuery.addEventListener('change', function () {
    var nowDesktop = desktopQuery.matches;
    if (nowDesktop !== lastDesktop) {
      closeMenu();
      lastDesktop = nowDesktop;
    }
  });
})();
```