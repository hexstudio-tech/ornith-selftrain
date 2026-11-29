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

  <main id="main-content">
    <h1>Welcome to MySite</h1>

    <section id="home">
      <h2>Home</h2>
      <p>This is the home section. Use the Menu button to reveal the navigation on small screens.</p>
    </section>

    <section id="about">
      <h2>About</h2>
      <p>Learn more about who we are and what we do.</p>
    </section>

    <section id="pricing">
      <h2>Pricing</h2>
      <p>Simple, transparent pricing for every team.</p>
    </section>

    <section id="contact">
      <h2>Contact</h2>
      <p>We would love to hear from you. Get in touch anytime.</p>
    </section>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
/* ---- Base / reset ---- */
*, *::before, *::after {
  box-sizing: border-box;
}

html {
  -webkit-text-size-adjust: 100%;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
  color: #16161a;
  background-color: #ffffff;
}

/* ---- Header ---- */
.site-header {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1.5rem;
  background-color: #12284f; /* dark navy — white text ratio ~14.5:1 */
  color: #ffffff;
}

.site-name {
  font-size: clamp(1.1rem, 0.9rem + 1vw, 1.5rem);
  font-weight: 700;
  color: #ffffff;
  text-decoration: none;
  white-space: nowrap;
}

.site-name:hover,
.site-name:focus-visible {
  text-decoration: underline;
}

nav {
  display: flex;
  align-items: center;
}

/* ---- Toggle button (mobile) ---- */
#menu-toggle {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 44px;
  padding: 0.45rem 0.9rem;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background-color: #2b4c7a; /* white text ratio ~8.7:1 */
  border: 2px solid #ffffff;
  border-radius: 6px;
  cursor: pointer;
}

#menu-toggle:hover,
#menu-toggle:focus-visible {
  background-color: #345a91;
  outline: 3px solid #ffe08a; /* high-contrast focus ring */
  outline-offset: 2px;
}

/* ---- Primary nav list (mobile: hidden until open) ---- */
#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0.5rem 1.5rem;
  display: none;
  flex-direction: column;
  gap: 0.25rem;
  position: absolute;
  top: 100%;
  left: 0;
  width: 100%;
  background-color: #12284f;
  border-top: 2px solid #2b4c7a;
}

#primary-nav[aria-expanded="true"] {
  display: flex;
}

#primary-nav a {
  display: block;
  min-height: 44px;
  padding: 0.55rem 0.6rem;
  color: #ffffff;
  text-decoration: none;
  border-radius: 6px;
}

#primary-nav a:hover,
#primary-nav a:focus-visible {
  background-color: #2b4c7a;
  outline: 3px solid #ffe08a;
  outline-offset: -3px;
}

/* ---- Desktop: toggle hidden, links on one row ---- */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  #primary-nav {
    position: static;
    display: flex;
    flex-direction: row;
    width: auto;
    padding: 0;
    background-color: transparent;
    border-top: 0;
  }
}

/* ---- Main content ---- */
main {
  max-width: 70rem;
  margin: 0 auto;
  padding: 2rem 1.5rem;
}

h1 {
  font-size: clamp(1.6rem, 1.2rem + 2vw, 2.5rem);
  margin: 0 0 1rem;
}

section {
  margin-top: 2rem;
}

section h2 {
  font-size: 1.3rem;
}

/* ---- Skip link ---- */
.skip-link {
  position: absolute;
  left: 0.5rem;
  top: -3rem;
  padding: 0.5rem 0.75rem;
  background-color: #ffd54a; /* dark text ratio ~12:1 */
  color: #16161a;
  border-radius: 6px;
  text-decoration: none;
  font-weight: 600;
  z-index: 100;
  transition: top 0.15s ease-out;
}

.skip-link:focus {
  top: 0.5rem;
}
```

app.js
```javascript
(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');
  var DESKTOP_QUERY = window.matchMedia('(min-width: 768px)');

  function isOpen() {
    return toggle.getAttribute('aria-expanded') === 'true';
  }

  function isDesktop() {
    return DESKTOP_QUERY.matches;
  }

  // Keep aria-hidden in sync with the visual state so assistive
  // technology does not expose the hidden list on mobile.
  function updateAriaHidden() {
    if (isDesktop() || isOpen()) {
      nav.setAttribute('aria-hidden', 'false');
    } else {
      nav.setAttribute('aria-hidden', 'true');
    }
  }

  function openMenu() {
    toggle.setAttribute('aria-expanded', 'true');
    updateAriaHidden();
  }

  function closeMenu(restoreFocus) {
    toggle.setAttribute('aria-expanded', 'false');
    updateAriaHidden();
    if (restoreFocus && restoreFocus !== true) {
      restoreFocus.focus();
    }
  }

  toggle.addEventListener('click', function () {
    if (isOpen()) {
      closeMenu(false);
    } else {
      openMenu();
    }
  });

  // Escape closes the menu and returns focus to the toggle.
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' || event.key === 'Esc') {
      if (isOpen() && !isDesktop()) {
        closeMenu(toggle);
      }
    }
  });

  // Clicking outside the menu (mobile) closes it.
  document.addEventListener('click', function (event) {
    if (isOpen() && !isDesktop() &&
        !nav.contains(event.target) &&
        !toggle.contains(event.target)) {
      closeMenu(false);
    }
  });

  // Reset toggle state when resized into desktop layout.
  function onBreakpointChange() {
    if (isDesktop()) {
      toggle.setAttribute('aria-expanded', 'false');
      nav.setAttribute('aria-hidden', 'false');
    }
  }

  if (typeof DESKTOP_QUERY.addEventListener === 'function') {
    DESKTOP_QUERY.addEventListener('change', onBreakpointChange);
  } else if (typeof DESKTOP_QUERY.addListener === 'function') {
    DESKTOP_QUERY.addListener(onBreakpointChange);
  }
  window.addEventListener('resize', onBreakpointChange);

  updateAriaHidden();
})();
```