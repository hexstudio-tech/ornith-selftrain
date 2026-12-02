The failing test reveals the bug: `aria-expanded` lives on the `<button>` (as required), but my CSS selector targeted `#primary-nav[aria-expanded="true"]` — which never matches because the `<ul>` doesn't carry that attribute. The toggle's click did fire, but no CSS rule applied, so the list stayed `display: none`.

Fix: make the mobile reveal selector react to the toggle's `aria-expanded` via the sibling combinator, and simplify the JS by dropping the unnecessary `aria-hidden` bookkeeping (the `display: none` already hides the links).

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
  display: none; /* hidden on mobile until the toggle sets aria-expanded=true */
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

/* Mobile (up to 767px): reveal list only when the toggle is expanded.
   The aria-expanded attribute lives on the button, so target the sibling ul. */
@media (max-width: 767px) {
  #menu-toggle[aria-expanded="true"] + #primary-nav {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    position: absolute;
    top: 100%;
    left: 0;
    right: 0;
    background: var(--header-bg);
    border-top: 1px solid var(--divider);
    padding: 0.25rem 0.75rem;
  }

  #menu-toggle[aria-expanded="true"] + #primary-nav a {
    padding: 0.8rem 0.35rem;
    border-bottom: 1px solid var(--divider);
  }

  #menu-toggle[aria-expanded="true"] + #primary-nav li:last-child a {
    border-bottom: 0;
  }
}

/* Desktop (768px and wider): toggle hidden, links in a single row */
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
  }

  function closeMenu() {
    toggle.setAttribute('aria-expanded', 'false');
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