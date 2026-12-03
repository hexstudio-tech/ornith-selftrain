Here are the completed files.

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
    <a href="#home" class="site-name">Example Site</a>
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
    <h1>Welcome to Example Site</h1>
    <p>Resize the browser window to see the responsive header behaviour.</p>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
*,
*::before,
*::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
  color: #1a1a2e;
  background-color: #ffffff;
}

.site-header {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1rem;
  background-color: #1f2933;
  color: #ffffff;
}

.site-name {
  color: #ffffff;
  font-weight: 700;
  font-size: 1.25rem;
  text-decoration: none;
}

.site-header nav {
  display: flex;
  align-items: center;
}

#menu-toggle {
  display: none;
  background-color: #3a4a5a;
  color: #ffffff;
  border: 1px solid #ffffff;
  border-radius: 4px;
  padding: 0.5rem 0.75rem;
  font-size: 1rem;
  line-height: 1;
  cursor: pointer;
}

#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: row;
  gap: 0.25rem;
}

#primary-nav a {
  color: #ffffff;
  text-decoration: none;
  padding: 0.5rem 0.75rem;
  border-radius: 4px;
  display: block;
}

#primary-nav a:hover,
#menu-toggle:hover {
  background-color: #455a6b;
}

#menu-toggle:focus-visible,
#primary-nav a:focus-visible,
.site-name:focus-visible {
  outline: 3px solid #ffffff;
  outline-offset: 2px;
}

@media (max-width: 767px) {
  #menu-toggle {
    display: inline-block;
  }

  #primary-nav {
    position: absolute;
    top: 100%;
    left: 0;
    right: 0;
    display: none;
    flex-direction: column;
    width: 100%;
    padding: 0.5rem;
    background-color: #1f2933;
    border-top: 1px solid #455a6b;
  }

  nav.is-open #primary-nav {
    display: flex;
  }

  #primary-nav a {
    width: 100%;
  }
}

main {
  padding: 2rem 1rem;
}
```

app.js
```js
(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.querySelector('nav[aria-label="Main"]');

  if (!toggle || !nav) {
    return;
  }

  function setOpen(isOpen) {
    toggle.setAttribute('aria-expanded', isOpen ? 'true' : 'false');
    nav.classList.toggle('is-open', isOpen);
  }

  toggle.addEventListener('click', function () {
    var isOpen = toggle.getAttribute('aria-expanded') === 'true';
    setOpen(!isOpen);
  });

  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' && toggle.getAttribute('aria-expanded') === 'true') {
      setOpen(false);
      toggle.focus();
    }
  });
})();
```

Notes on how the requirements are met:

- **Structure**: `<header>` holds the site-name link and `<nav aria-label="Main">` containing the `#menu-toggle` button (accessible name "Menu" from its text content) and the `#primary-nav` list with the four links in the required order.
- **Mobile (≤767px)**: `#menu-toggle` is shown; `#primary-nav` is `display: none` by default. Toggling adds the `.is-open` class on `<nav>`, revealing the links stacked vertically (`flex-direction: column`). Escape closes it and returns focus to the toggle.
- **Desktop (≥768px)**: `#menu-toggle` is `display: none`; the list stays a single horizontal row.
- **Accessibility**: white text on dark backgrounds gives contrast ratios well above 4.5:1, and `:focus-visible` outlines are applied to all interactive elements. `type="button"` prevents accidental form submission.