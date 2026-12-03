Here are the complete files implementing the responsive, accessible header.

index.html
```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Example Site</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <header class="site-header">
    <a class="site-name" href="#home">Example Site</a>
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

  <main>
    <h1>Welcome to Example Site</h1>
    <p>Resize the browser window to see the header adapt. On narrow viewports,
       use the Menu button to reveal the navigation, then press Escape to close it.</p>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --header-bg: #1f2937;
  --text-color: #f9fafb;
  --link-color: #93c5fd;
  --link-hover: #bfdbfe;
  --focus-ring: #fbbf24;
  --body-text: #111827;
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
  color: var(--body-text);
  background: #ffffff;
}

/* Header layout */
.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  flex-wrap: wrap;
  background: var(--header-bg);
  color: var(--text-color);
  padding: 0.75rem 1rem;
}

.site-name {
  color: var(--text-color);
  font-weight: 700;
  font-size: 1.25rem;
  text-decoration: none;
}

.site-name:hover,
.site-name:focus-visible {
  color: var(--link-hover);
}

nav {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 0.5rem;
}

/* Mobile-first: toggle visible, list hidden until opened */
#menu-toggle {
  font: inherit;
  font-size: 1rem;
  color: var(--text-color);
  background: transparent;
  border: 2px solid var(--text-color);
  border-radius: 4px;
  padding: 0.4rem 0.75rem;
  cursor: pointer;
}

#menu-toggle:hover,
#menu-toggle:focus-visible {
  background: rgba(255, 255, 255, 0.12);
}

#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: none;
  flex-direction: column;
  gap: 0.25rem;
  width: 100%;
}

#primary-nav li a {
  display: block;
  color: var(--link-color);
  text-decoration: none;
  padding: 0.45rem 0.5rem;
  border-radius: 4px;
}

#primary-nav li a:hover,
#primary-nav li a:focus-visible {
  color: var(--link-hover);
  background: rgba(255, 255, 255, 0.12);
}

/* Open state (mobile) */
.site-header.is-open #primary-nav {
  display: flex;
}

/* Visible focus indicator for keyboard users */
:focus-visible {
  outline: 3px solid var(--focus-ring);
  outline-offset: 2px;
}

main {
  padding: 2rem 1rem;
  max-width: 60rem;
  margin: 0 auto;
}

/* Desktop: toggle hidden, links on a single horizontal row */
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
    width: auto;
  }

  #primary-nav li a {
    padding: 0.4rem 0.65rem;
  }
}
```

app.js
```javascript
(function () {
  "use strict";

  var toggle = document.getElementById("menu-toggle");
  var nav = document.getElementById("primary-nav");
  var header = document.querySelector(".site-header");

  // Guard in case the elements are missing.
  if (!toggle || !header) {
    return;
  }

  function isOpen() {
    return toggle.getAttribute("aria-expanded") === "true";
  }

  function openMenu() {
    toggle.setAttribute("aria-expanded", "true");
    header.classList.add("is-open");
  }

  function closeMenu() {
    toggle.setAttribute("aria-expanded", "false");
    header.classList.remove("is-open");
  }

  // Toggle open/closed on click.
  toggle.addEventListener("click", function () {
    if (isOpen()) {
      closeMenu();
    } else {
      openMenu();
    }
  });

  // Close the menu and refocus the toggle when Escape is pressed.
  document.addEventListener("keydown", function (event) {
    if (event.key === "Escape" && isOpen()) {
      closeMenu();
      toggle.focus();
    }
  });
})();
```

Notes on how this meets the requirements:

- **Structure:** `<header>` holds a site-name `<a>` and a `<nav aria-label="Main">` containing the `#menu-toggle` button (accessible name "Menu" from its text) and the 4-link `#primary-nav` (`#home`, `#about`, `#pricing`, `#contact`).
- **Mobile (≤767px):** The list is `display: none` by default and revealed only when the toggle adds the `.is-open` class; `aria-expanded` flips to `true`. Links stack vertically (`flex-direction: column`).
- **Escape key:** Closes the menu (restores `aria-expanded="false"`, removes `.is-open`) and moves focus back to the toggle.
- **Desktop (≥768px):** The toggle is `display: none`; the list becomes a single horizontal row (`flex-direction: row`).
- **Accessibility:** Dark header (`#1f2937`) with light text and blue links (`#93c5fd`) yields a contrast ratio of ~8:1 (exceeds WCAG AA's 4.5:1). Visible `:focus-visible` outlines are provided for keyboard navigation.