Looking at this task, I need to build a responsive, accessible mobile header. Let me plan the approach:

- **Mobile-first CSS**: nav hidden by default, toggle visible
- **Media query at 768px**: toggle hidden, links in a horizontal row
- **JS**: toggle `aria-expanded` + `.is-open` class, Escape key handling, focus management, and overlap spacing
- **Contrast**: white text on dark slate (`#1f2430`) gives >12:1 ratio; focus-visible outlines for keyboard users

Here are the complete files:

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
    <a class="site-name" href="#home">Acme Co</a>
    <nav aria-label="Main">
      <button
        id="menu-toggle"
        type="button"
        aria-controls="primary-nav"
        aria-expanded="false"
      >Menu</button>
      <ul id="primary-nav" class="primary-nav">
        <li><a href="#home">Home</a></li>
        <li><a href="#about">About</a></li>
        <li><a href="#pricing">Pricing</a></li>
        <li><a href="#contact">Contact</a></li>
      </ul>
    </nav>
  </header>

  <main>
    <h1>Welcome to Acme Co</h1>
    <p>Resize the browser window to see the header switch between the
       collapsible mobile menu (below 768px) and the horizontal navigation
       row (768px and wider). Focus the menu button with the Tab key and
       press Escape to close and return focus to the button.</p>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --header-bg: #1f2430;
  --header-text: #ffffff;
  --accent: #ffd166;
  --focus: #ffd166;
}

*, *::before, *::after {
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
  position: relative;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1.25rem;
  background: var(--header-bg);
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

/* Menu toggle button */
#menu-toggle {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.4rem;
  padding: 0.5rem 0.85rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--header-text);
  background: transparent;
  border: 2px solid var(--accent);
  border-radius: 6px;
  cursor: pointer;
}
#menu-toggle:hover,
#menu-toggle:focus-visible {
  background: var(--accent);
  color: #1f2430;
}

/* Navigation list */
.primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
}

/* Mobile: hidden until toggled, full-width drop-down */
.primary-nav {
  position: absolute;
  inset-inline: 0;
  top: 100%;
  display: none;
  flex-direction: column;
  background: var(--header-bg);
  border-top: 1px solid rgba(255, 255, 255, 0.15);
  z-index: 10;
}
.primary-nav.is-open {
  display: flex;
}
.primary-nav li {
  border-bottom: 1px solid rgba(255, 255, 255, 0.12);
}
.primary-nav li:last-child {
  border-bottom: none;
}
.primary-nav a {
  display: block;
  padding: 0.85rem 1.25rem;
  color: var(--header-text);
  text-decoration: none;
}
.primary-nav a:hover,
.primary-nav a:focus-visible {
  color: var(--accent);
  background: rgba(255, 255, 255, 0.08);
}

/* Visible focus for keyboard users */
:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

/* Push page content down when the mobile menu is open so it is not hidden */
body.menu-open main {
  margin-top: 11rem;
}

/* Desktop (768px and wider) */
@media (min-width: 768px) {
  body.menu-open main {
    margin-top: 0;
  }

  #menu-toggle {
    display: none;
  }

  .primary-nav {
    position: static;
    inset: auto;
    display: flex;
    flex-direction: row;
    background: transparent;
    border-top: none;
    gap: 0.25rem;
  }
  .primary-nav li {
    border-bottom: none;
  }
  .primary-nav a {
    padding: 0.5rem 0.75rem;
    border-radius: 6px;
  }
}

main {
  padding: 2rem 1.25rem;
}
```

app.js
```js
(function () {
  "use strict";

  var toggle = document.getElementById("menu-toggle");
  var nav = document.getElementById("primary-nav");
  var body = document.body;

  function isMenuOpen() {
    return toggle.getAttribute("aria-expanded") === "true";
  }

  function openMenu() {
    if (isMenuOpen()) {
      return;
    }
    toggle.setAttribute("aria-expanded", "true");
    nav.classList.add("is-open");
    body.classList.add("menu-open");
  }

  function closeMenu(returnFocus) {
    if (!isMenuOpen()) {
      return;
    }
    toggle.setAttribute("aria-expanded", "false");
    nav.classList.remove("is-open");
    body.classList.remove("menu-open");
    if (returnFocus !== false) {
      toggle.focus();
    }
  }

  toggle.addEventListener("click", function () {
    if (isMenuOpen()) {
      closeMenu();
    } else {
      openMenu();
    }
  });

  // Close on Escape and return focus to the toggle.
  document.addEventListener("keydown", function (event) {
    if (event.key === "Escape" && isMenuOpen()) {
      event.preventDefault();
      closeMenu(true);
    }
  });

  // Reset to the desktop state (always-open row) when the viewport grows.
  window.addEventListener("resize", function () {
    if (window.innerWidth >= 768) {
      closeMenu(false);
    }
  });
})();
```