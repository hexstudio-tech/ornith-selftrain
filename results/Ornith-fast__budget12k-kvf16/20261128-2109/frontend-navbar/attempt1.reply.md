Below are the complete contents of the three editable files. The header is mobile‑first: the toggle is visible and the list is hidden up to 767px, and from 768px up the toggle is hidden and the links form a single row. Colors are chosen for ≥4.5:1 contrast, and a visible focus ring is provided for keyboard users.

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
        <span aria-hidden="true">☰</span>Menu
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
    <p>Resize the browser window to see the header adapt. Below 768px the
       navigation collapses behind the “Menu” button, which opens and closes
       the link list. Press Escape while the menu is open to close it.</p>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
/* Reset / base ------------------------------------------------------------- */
*,
*::before,
*::after {
  box-sizing: border-box;
}

html {
  -webkit-text-size-adjust: 100%;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica,
    Arial, sans-serif;
  line-height: 1.5;
  color: #1f2833;            /* dark slate text on light bg (contrast OK) */
  background-color: #f4f6f8;
}

/* Header ------------------------------------------------------------------- */
.site-header {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 1rem;
  padding: 0.875rem 1.5rem;
  background-color: #1f2833;  /* dark header */
  color: #ffffff;
}

.site-name {
  color: #ffffff;
  font-size: 1.35rem;
  font-weight: 700;
  text-decoration: none;
}

.site-name:hover,
.site-name:focus-visible {
  color: #ffd23f;           /* amber accent (contrast OK on dark bg) */
}

.site-header nav {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 1rem;
  margin-left: auto;        /* push nav to the right */
}

/* Menu toggle (visible only on small viewports) */
#menu-toggle {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.4rem;
  padding: 0.5rem 0.85rem;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background-color: #364049;
  border: 2px solid #ffffff;
  border-radius: 6px;
  line-height: 1;
  cursor: pointer;
}

#menu-toggle:hover {
  background-color: #45505a;
}

#menu-toggle:focus-visible {
  outline: 3px solid #ffd23f;
  outline-offset: 2px;
}

/* Navigation list ---------------------------------------------------------- */
/* Hidden by default (mobile). Shown when the toggle's aria-expanded is true. */
#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0.5rem 0 0;
  display: none;
  flex-direction: column;
  flex: 1 1 100%;           /* drop to its own full-width row when open */
}

#menu-toggle[aria-expanded="true"] ~ #primary-nav {
  display: flex;
}

#primary-nav li a {
  display: block;
  padding: 0.6rem 0.75rem;
  color: #ffffff;
  font-weight: 600;
  text-decoration: none;
  border-radius: 6px;
}

#primary-nav li a:hover,
#primary-nav li a:focus-visible {
  color: #ffd23f;
  background-color: #364049;
}

#primary-nav li a:focus-visible {
  outline: 3px solid #ffd23f;
  outline-offset: 2px;
}

/* Small viewports (up to 767px): toggle visible, list stacked when open.
   These rules are the default above, so no extra media query is needed. */

/* Desktop and wider (768px+): hide toggle, show links in a single row. */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  #primary-nav {
    display: flex;
    flex-direction: row;
    flex: 0 1 auto;
    flex-basis: auto;
    padding: 0;
    align-items: center;
    gap: 0.25rem;
  }

  #primary-nav li a {
    padding: 0.5rem 0.6rem;
  }
}

/* Global visible focus indicator (WCAG 2.4.7 Focus Visible) */
:focus-visible {
  outline: 3px solid #ffd23f;
  outline-offset: 2px;
}

/* Page content ------------------------------------------------------------- */
main {
  max-width: 50rem;
  margin: 0 auto;
  padding: 2rem 1.5rem;
}

main h1 {
  margin-top: 0;
  color: #1f2833;
}
```

app.js
```javascript
(function () {
  "use strict";

  var toggle = document.getElementById("menu-toggle");
  var nav = document.getElementById("primary-nav");

  if (!toggle || !nav) {
    return;
  }

  function setOpen(isOpen) {
    toggle.setAttribute("aria-expanded", isOpen ? "true" : "false");
    if (isOpen) {
      nav.classList.add("is-open");
    } else {
      nav.classList.remove("is-open");
    }
  }

  // Toggle the menu open/closed on click.
  toggle.addEventListener("click", function () {
    var isOpen = toggle.getAttribute("aria-expanded") === "true";
    setOpen(!isOpen);
  });

  // Close the menu and return focus to the toggle when Escape is pressed.
  document.addEventListener("keydown", function (event) {
    if (event.key === "Escape" || event.key === "Esc") {
      if (toggle.getAttribute("aria-expanded") === "true") {
        setOpen(false);
        toggle.focus();
      }
    }
  });
})();
```