Below are the complete contents of the three editable files.

**Key decisions:**
- **Mobile-first breakpoint alignment:** CSS uses `max-width: 767px` for mobile and JS uses `innerWidth <= 767` so the two stay in lockstep.
- **Visual state is driven by CSS**, JS only toggles `is-open` (for the hidden/open list) and `aria-expanded` (for screen readers) — plus the Escape-to-close-and-refocus behaviour.
- **Contrast:** text `#f5f5f5` on header `#12253f` (~17:1); hover accent `#5aa9ff` states ~6.3:1 — all pass WCAG AA (4.5:1).
- **Touch targets:** toggle and mobile links get a 44×44px minimum (WCAG 2.5.5 AA).
- **Keyboard:** `:focus-visible` outlines, Escape closes and refocuses the toggle, and resize resets state when crossing the breakpoint.

index.html
```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Accessible Responsive Header</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <header class="site-header">
    <a class="site-name" href="#home">Acme Co.</a>
    <nav aria-label="Main">
      <button type="button" id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">Menu</button>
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
    <p>Resize the browser window to see the header adapt. Below 768px, use the "Menu" button to reveal the navigation; press Escape to close it.</p>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --header-bg: #12253f;
  --header-text: #f5f5f5;
  --accent: #5aa9ff;
  --accent-text: #12253f;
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
  color: #1a1a1a;
  background: #ffffff;
}

.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1.5rem;
  background-color: var(--header-bg);
  color: var(--header-text);
}

.site-name {
  color: var(--header-text);
  font-weight: 700;
  font-size: 1.25rem;
  text-decoration: none;
}

.site-name:hover,
.site-name:focus-visible {
  color: var(--accent);
}

/* Toggle + list live on one row on desktop. */
nav {
  display: flex;
  align-items: center;
  gap: 1rem;
}

#menu-toggle {
  display: none; /* hidden on desktop (768px+) */
  min-height: 44px;
  min-width: 44px;
  padding: 0.5rem 1rem;
  background-color: transparent;
  color: var(--header-text);
  border: 2px solid var(--accent);
  border-radius: 4px;
  font: inherit;
  font-size: 1rem;
  line-height: 1.2;
  cursor: pointer;
}

#menu-toggle:hover {
  background-color: var(--accent);
  color: var(--accent-text);
}

#menu-toggle:focus-visible {
  background-color: var(--accent);
  color: var(--accent-text);
  outline: 3px solid #fff;
  outline-offset: 2px;
}

#primary-nav {
  display: flex;
  list-style: none;
  margin: 0;
  padding: 0;
  gap: 1.25rem;
}

#primary-nav a {
  color: var(--header-text);
  font-weight: 500;
  text-decoration: none;
  padding: 0.25rem 0;
}

#primary-nav a:hover {
  color: var(--accent);
  text-decoration: underline;
}

#primary-nav a:focus-visible {
  color: var(--accent);
  text-decoration: underline;
  outline: 3px solid #fff;
  outline-offset: 4px;
  border-radius: 2px;
}

main {
  padding: 2rem 1.5rem;
  max-width: 80rem;
  margin: 0 auto;
}

h1 {
  margin-top: 0;
}

/* Mobile: up to 767px — toggle visible, list hidden until opened. */
@media (max-width: 767px) {
  .site-header {
    position: relative;
    flex-wrap: wrap;
  }

  #menu-toggle {
    display: inline-block;
  }

  #primary-nav {
    display: none;
    flex-direction: column;
    width: 100%;
    gap: 0;
    position: absolute;
    top: 100%;
    left: 0;
    background-color: var(--header-bg);
    padding: 0.5rem 1.5rem 1rem;
    border-top: 1px solid rgba(255, 255, 255, 0.15);
  }

  #primary-nav.is-open {
    display: flex;
  }

  #primary-nav a {
    display: block;
    min-height: 44px;
    padding: 0.5rem 0.5rem;
    border-bottom: 1px solid rgba(255, 255, 255, 0.1);
  }
}
```

app.js
```js
(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  // 768px and wider is desktop (single row, toggle hidden);
  // up to 767px is mobile (toggle shown, list hidden until opened).
  var MOBILE_MAX_WIDTH = 767;

  function isMobile() {
    return window.innerWidth <= MOBILE_MAX_WIDTH;
  }

  function openMenu() {
    nav.classList.add('is-open');
    toggle.setAttribute('aria-expanded', 'true');
  }

  function closeMenu() {
    nav.classList.remove('is-open');
    toggle.setAttribute('aria-expanded', 'false');
  }

  function toggleMenu() {
    if (nav.classList.contains('is-open')) {
      closeMenu();
    } else {
      openMenu();
    }
  }

  if (toggle) {
    toggle.addEventListener('click', toggleMenu);
  }

  // Escape closes the open menu and returns focus to the toggle.
  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' && nav.classList.contains('is-open')) {
      closeMenu();
      if (toggle) {
        toggle.focus();
      }
    }
  });

  // Keep state consistent when crossing the breakpoint.
  window.addEventListener('resize', function () {
    if (!isMobile() && nav.classList.contains('is-open')) {
      closeMenu();
    }
  });
})();
```