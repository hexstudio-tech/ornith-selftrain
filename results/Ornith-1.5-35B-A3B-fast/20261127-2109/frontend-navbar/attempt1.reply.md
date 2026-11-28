Below are the complete contents of the three editable files. I implemented a mobile-first responsive header with a toggle-controlled nav, Escape-to-close + focus-return behavior, and accessible color contrast (all text/hover states exceed WCAG 2 AA ratios) plus visible `:focus-visible` outlines.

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
    <a href="#home" class="site-name">Acme Co</a>
    <nav aria-label="Main">
      <button
        id="menu-toggle"
        aria-controls="primary-nav"
        aria-expanded="false"
        aria-label="Menu">Menu</button>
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
    <p>Resize the browser window to see the header switch between the
       collapsible mobile menu (up to 767px) and the horizontal desktop
       navigation (768px and wider).</p>
    <p>Open the menu on a narrow viewport and press <kbd>Esc</kbd> to close
       it and return focus to the toggle button.</p>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
/* ---- Base / mobile-first ---- */
*,
*::before,
*::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica,
    Arial, sans-serif;
  color: #1a1a1a;
  background: #ffffff;
  line-height: 1.5;
}

/* ---- Header ---- */
.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1rem;
  background: #1f1f1f; /* contrast ratio vs white text ~15.9:1 */
}

.site-name {
  color: #ffffff;
  font-weight: 700;
  font-size: 1.25rem;
  text-decoration: none;
}

nav {
  display: flex;
  align-items: center;
  position: relative;
}

/* ---- Toggle button ---- */
#menu-toggle {
  display: inline-flex;
  align-items: center;
  gap: 0.35rem;
  font: inherit;
  line-height: 1;
  color: #ffffff;
  background: #3a3a3a; /* contrast ratio vs white text ~11.4:1 */
  border: 1px solid #5a5a5a;
  border-radius: 4px;
  padding: 0.5rem 0.75rem;
  cursor: pointer;
}

#menu-toggle:hover {
  background: #4a4a4a;
}

/* ---- Navigation list (mobile: hidden until opened) ---- */
#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: none;
  flex-direction: column;
  position: absolute;
  top: 100%;
  right: 0;
  background: #1f1f1f;
  border-top: 1px solid #4a4a4a;
  min-width: 180px;
  z-index: 10;
}

#primary-nav.is-open {
  display: flex;
}

#primary-nav a {
  display: block;
  padding: 0.6rem 0.75rem;
  color: #93c5fd; /* contrast ratio vs #1f1f1f ~7.5:1 */
  text-decoration: none;
  border-radius: 0;
}

#primary-nav a:hover,
#primary-nav a:active {
  background: #3a3a3a;
  color: #ffffff;
}

/* ---- Visible focus indicator (keyboard users) ---- */
:focus-visible {
  outline: 3px solid #ffd54f; /* high-contrast focus color */
  outline-offset: 2px;
}

.site-name:focus-visible,
#menu-toggle:focus-visible,
#primary-nav a:focus-visible {
  outline-color: #ffd54f;
}

/* ---- Content ---- */
main {
  max-width: 60rem;
  margin: 0 auto;
  padding: 2rem 1rem;
}

kbd {
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  background: #f0f0f0;
  border: 1px solid #cccccc;
  border-radius: 4px;
  padding: 0.1rem 0.35rem;
}

/* ---- Desktop: 768px and wider ---- */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  #primary-nav {
    position: static;
    display: flex;
    flex-direction: row;
    gap: 0.25rem;
    background: transparent;
    border-top: none;
    min-width: 0;
  }

  #primary-nav.is-open {
    display: flex; /* harmless on desktop; list is always visible */
  }

  #primary-nav a {
    display: inline;
    padding: 0.5rem 0.75rem;
    border-radius: 4px;
  }
}
```

app.js
```js
(function () {
  "use strict";

  var toggle = document.getElementById("menu-toggle");
  var nav = document.getElementById("primary-nav");

  function isOpen() {
    return toggle.getAttribute("aria-expanded") === "true";
  }

  function openMenu() {
    toggle.setAttribute("aria-expanded", "true");
    if (nav) {
      nav.classList.add("is-open");
    }
  }

  function closeMenu() {
    toggle.setAttribute("aria-expanded", "false");
    if (nav) {
      nav.classList.remove("is-open");
    }
  }

  // Toggle open/closed on click.
  if (toggle) {
    toggle.addEventListener("click", function () {
      if (isOpen()) {
        closeMenu();
      } else {
        openMenu();
      }
    });
  }

  // Escape closes the menu and returns focus to the toggle.
  document.addEventListener("keydown", function (event) {
    if (event.key === "Escape" || event.key === "Esc") {
      if (isOpen()) {
        closeMenu();
        if (toggle) {
          toggle.focus();
        }
      }
    }
  });
})();
```