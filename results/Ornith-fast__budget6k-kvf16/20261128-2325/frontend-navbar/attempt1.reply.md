index.html
```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>My Site</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <header>
    <a class="site-name" href="#home">My Site</a>
    <nav aria-label="Main">
      <button id="menu-toggle" type="button" aria-controls="primary-nav" aria-expanded="false">Menu</button>
      <ul id="primary-nav">
        <li><a href="#home">Home</a></li>
        <li><a href="#about">About</a></li>
        <li><a href="#pricing">Pricing</a></li>
        <li><a href="#contact">Contact</a></li>
      </ul>
    </nav>
  </header>
  <main>
    <h1>Welcome to My Site</h1>
    <p>Resize the browser window to see the responsive behaviour of this header.</p>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
* {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  color: #1a1a2e;
  background: #ffffff;
  line-height: 1.5;
}

header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 1rem 1.5rem;
  background-color: #1a1a2e;
  color: #ffffff;
}

.site-name {
  font-size: 1.25rem;
  font-weight: 700;
  color: #ffffff;
  text-decoration: none;
}

.site-name:hover,
.site-name:focus {
  text-decoration: underline;
}

nav {
  display: flex;
  align-items: center;
  gap: 1rem;
}

/* Toggle button: visible on mobile, hidden on desktop via media query */
#menu-toggle {
  display: block;
  padding: 0.5rem 0.9rem;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background-color: #4c516a;
  border: 2px solid #ffffff;
  border-radius: 4px;
  cursor: pointer;
}

#menu-toggle:hover {
  background-color: #5a6080;
}

#menu-toggle:focus {
  outline: 3px solid #ffd54f;
  outline-offset: 2px;
}

/* Navigation list: hidden on mobile until toggled open */
#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: none;
  flex-direction: column;
  min-width: 160px;
}

#primary-nav.is-open {
  display: flex;
}

#primary-nav a {
  display: block;
  padding: 0.6rem 0.75rem;
  color: #ffffff;
  text-decoration: none;
  border-radius: 4px;
}

#primary-nav a:hover {
  background-color: #4c516a;
}

#primary-nav a:focus {
  outline: 3px solid #ffd54f;
  outline-offset: -3px;
}

/* Mobile: stack the toggle and list vertically */
@media (max-width: 767px) {
  nav {
    flex-direction: column;
    align-items: flex-start;
    width: 100%;
  }
}

/* Desktop: hide toggle, show links in a single row */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  #primary-nav {
    display: flex;
    flex-direction: row;
    gap: 0.5rem;
  }
}

main {
  padding: 2rem 1.5rem;
}
```

app.js
```javascript
(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  function openMenu() {
    nav.classList.add('is-open');
    toggle.setAttribute('aria-expanded', 'true');
  }

  function closeMenu() {
    nav.classList.remove('is-open');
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
    if (event.key === 'Escape' && toggle.getAttribute('aria-expanded') === 'true') {
      closeMenu();
      toggle.focus();
    }
  });

  // Keep state consistent when the breakpoint changes.
  window.addEventListener('resize', function () {
    if (window.matchMedia('(min-width: 768px)').matches) {
      // Desktop: links are always visible regardless of toggle state.
      toggle.setAttribute('aria-expanded', 'true');
    } else {
      // Mobile: the list must be hidden until the toggle is used.
      closeMenu();
    }
  });
})();
```