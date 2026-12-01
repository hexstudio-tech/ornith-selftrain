Let me build a responsive, accessible site header.

Let me think through the requirements:

1. A `<header>` containing a site-name link and a `<nav aria-label="Main">`.
2. Inside the nav: a `<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">` whose accessible name is "Menu", and a `<ul id="primary-nav">` with exactly 4 links, in this order: Home (`#home`), About (`#about`), Pricing (`#pricing`), Contact (`#contact`).
3. Viewport width up to 767px: the toggle is visible and the list is hidden until the toggle is clicked. Clicking the toggle opens the list (`aria-expanded="true"`, links visible and stacked vertically); clicking again closes it. Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle.
4. Viewport width 768px and wider: the toggle is not visible and the 4 links are visible on a single horizontal row.
5. The page has a `<main>` with an `<h1>`.
6. No WCAG 2 A/AA accessibility violations (colour contrast included).

Let me write the files.

For HTML:
- site-name link
- nav with aria-label="Main"
- button with id="menu-toggle", aria-controls="primary-nav", aria-expanded="false", accessible name "Menu"
- ul with id="primary-nav" with 4 links

For CSS:
- Mobile-first approach
- Toggle visible up to 767px, hidden at 768px+
- List hidden until toggled on mobile, horizontal row on desktop
- Good color contrast

For JS:
- Toggle behavior
- Escape key handling
- Focus management

Let me think about color contrast. I'll use dark text on light background or light text on dark background. Let me use a dark header with light text, and ensure the links have good contrast.

Let me use:
- Header background: #1a1a1a (very dark gray)
- Header text: #ffffff (white) - contrast ratio ~19:1
- Links: #ffffff on dark - good contrast
- Button: same

Actually, let me make sure the button has clear focus styles.

Let me write it.

HTML:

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
    <a class="site-name" href="#home">MySite</a>
    <nav aria-label="Main">
      <button id="menu-toggle" type="button" aria-controls="primary-nav" aria-expanded="false">
        <span class="menu-label">Menu</span>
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
    <h1>Welcome to MySite</h1>
    <p>Responsive, accessible header.</p>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

CSS:

```css
:root {
  --header-bg: #1a1a2e;
  --header-text: #ffffff;
  --link-color: #ffffff;
  --link-hover: #ffd166;
  --focus-ring: #ffd166;
}

*, *::before, *::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  color: #1a1a2e;
  background: #ffffff;
}

.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1.25rem;
  background: var(--header-bg);
  color: var(--header-text);
  position: relative;
}

.site-name {
  color: var(--header-text);
  font-weight: 700;
  font-size: 1.35rem;
  text-decoration: none;
}

.site-name:focus-visible {
  outline: 3px solid var(--focus-ring);
  outline-offset: 4px;
}

nav {
  display: flex;
  align-items: center;
}

/* Toggle button - hidden on desktop */
#menu-toggle {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.5rem;
  padding: 0.5rem 0.9rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--header-text);
  background: transparent;
  border: 2px solid var(--header-text);
  border-radius: 6px;
  cursor: pointer;
}

#menu-toggle:hover {
  background: rgba(255, 255, 255, 0.12);
}

#menu-toggle:focus-visible {
  outline: 3px solid var(--focus-ring);
  outline-offset: 3px;
}

/* Nav list */
#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  gap: 1.25rem;
}

#primary-nav a {
  color: var(--link-color);
  text-decoration: none;
  font-weight: 600;
  padding: 0.35rem 0.25rem;
}

#primary-nav a:hover {
  color: var(--link-hover);
  text-decoration: underline;
}

#primary-nav a:focus-visible {
  outline: 3px solid var(--focus-ring);
  outline-offset: 4px;
}

/* Mobile: hide list by default */
@media (max-width: 767px) {
  #menu-toggle {
    display: inline-flex;
  }

  #primary-nav {
    position: absolute;
    top: 100%;
    right: 0;
    left: 0;
    flex-direction: column;
    gap: 0;
    background: var(--header-bg);
    padding: 0.5rem 1.25rem 1rem;
    border-top: 1px solid rgba(255, 255, 255, 0.15);
    /* hidden */
    display: none;
  }

  #primary-nav.is-open {
    display: flex;
  }

  #primary-nav li {
    border-bottom: 1px solid rgba(255, 255, 255, 0.12);
  }

  #primary-nav li:last-child {
    border-bottom: none;
  }

  #primary-nav a {
    display: block;
    padding: 0.85rem 0.25rem;
    font-size: 1.1rem;
  }
}

/* Desktop: hide toggle, show row */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  #primary-nav {
    display: flex;
    position: static;
  }
}

main {
  max-width: 720px;
  margin: 0 auto;
  padding: 2rem 1.25rem;
}

h1 {
  margin-top: 0;
}

/* Skip link / focus */
:focus-visible {
  outline: 3px solid var(--focus-ring);
  outline-offset: 2px;
}
```

Wait, I have a general `:focus-visible` at the bottom that might override. Let me be careful. Actually the specific ones are fine, but the general one is a catch-all. Let me keep specific ones and also have the general. Actually the general `:focus-visible` would apply to any focused element. That's fine.

But wait, there's a concern: the `.is-open` class toggling. I'll use JS to toggle.

Actually, let me reconsider the mobile list. When hidden, I use `display: none`. When open, `display: flex`. This is clean.

But there's a subtle issue: on mobile, when closed, the list is not in the flow (display:none), so header height is just the row. When open, it drops down absolutely. Good.

Now JS:

```js
(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  function isOpen() {
    return toggle.getAttribute('aria-expanded') === 'true';
  }

  function openMenu() {
    toggle.setAttribute('aria-expanded', 'true');
    nav.classList.add('is-open');
  }

  function closeMenu(restoreFocus) {
    toggle.setAttribute('aria-expanded', 'false');
    nav.classList.remove('is-open');
    if (restoreFocus !== false) {
      toggle.focus();
    }
  }

  function toggleMenu() {
    if (isOpen()) {
      closeMenu();
    } else {
      openMenu();
    }
  }

  toggle.addEventListener('click', toggleMenu);

  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' && isOpen()) {
      closeMenu();
    }
  });
})();
```

This is good. Let me double check the accessibility:
- Button accessible name "Menu" - it has text content "Menu". Good.
- aria-controls points to primary-nav. Good.
- aria-expanded toggles. Good.
- Escape closes and focuses toggle. Good.

Color contrast:
- Header background #1a1a2e (dark navy), text white. Ratio is very high.
- Links white on dark - high contrast.
- Hover #ffd166 (gold) on #1a1a2e - let me check contrast. #ffd166 is light gold. Contrast with dark navy should be good (above 4.5). Let me estimate: #ffd166 is fairly light. Actually let me verify it's at least 4.5:1.

#ffd166:
R = 255, G = 209, B = 102

Relative luminance:
R: 255/255 = 1.0 -> ((1.0+0.055)/1.055)^2.4 = (1.055/1.055)^2.4 = 1.0
G: 209/255 = 0.8196 -> ((0.8196+0.055)/1.055)^2.4 = (0.8746/1.055)^2.4 = (0.8291)^2.4
B: 102/255 = 0.4 -> ((0.4+0.055)/1.055)^2.4 = (0.455/1.055)^2.4 = (0.4313)^2.4

Let me compute:
0.8291^2.4: ln(0.8291) = -0.1875, *2.4 = -0.45, e^-0.45 = 0.6376
0.4313^2.4: ln(0.4313) = -0.841, *2.4 = -2.018, e^-2.018 = 0.1329

L = 0.2126*1.0 + 0.7152*0.6376 + 0.0722*0.1329
= 0.2126 + 0.4559 + 0.0096
= 0.6781

Background #1a1a2e:
R = 26, G = 26, B = 46
R: 26/255 = 0.102 -> ((0.102+0.055)/1.055)^2.4 = (0.157/1.055)^2.4 = (0.1488)^2.4
G: same = 0.1488^2.4
B: 46/255 = 0.1804 -> ((0.1804+0.055)/1.055)^2.4 = (0.2354/1.055)^2.4 = (0.2231)^2.4

0.1488^2.4: ln(0.1488) = -1.905, *2.4 = -4.572, e^-4.572 = 0.01034
0.2231^2.4: ln(0.2231) = -1.500, *2.4 = -3.600, e^-3.600 = 0.0273

L = 0.2126*0.01034 + 0.7152*0.01034 + 0.0722*0.0273
= 0.002198 + 0.007394 + 0.001971
= 0.01156

Contrast ratio = (0.6781 + 0.05) / (0.01156 + 0.05) = 0.7281 / 0.06156 = 11.8:1

Great, well above 4.5:1.

White on dark: essentially 17:1+. 

The page text is #1a1a2e on white - high contrast.

Everything looks good. Let me finalize.

Actually, let me reconsider the menu button - I want a nice hamburger look maybe, but the requirement just says accessible name "Menu". I'll keep text "Menu" with maybe a simple icon. Actually let me keep it simple with just text "Menu" to ensure accessible name is clean. I could add an aria-label too for safety, but text content provides the accessible name.

Actually, to be safe and explicit, I'll add `aria-label="Menu"` as well. But having text content is the accessible name. Let me keep text and it's fine. I'll add aria-label for clarity/robustness.

Let me also make sure the button has `type="button"` to avoid form submission issues.

One more consideration: when closing via Escape, focus moves to toggle. Good. Also, should I close on click outside? Not required, but Escape and toggle click are required. I'll keep it focused on requirements but the click-outside could be a nice addition. Let me keep it minimal to match requirements exactly, but I could add outside click. Actually, I'll keep it clean with just required behaviors.

Let me also ensure the mobile menu doesn't get cut off - it's positioned absolute within the relatively-positioned header. Good.

Let me also handle the case where JS might need to reset state based on viewport. Since on desktop the toggle is hidden via CSS and the nav is always visible, the JS state doesn't matter much on desktop. On mobile, it starts closed. Good.

Let me finalize all three files.

I'll double-check the CSS media query breakpoints:
- Up to 767px: `@media (max-width: 767px)`
- 768px and wider: `@media (min-width: 768px)`

These are clean, no overlap.

Final files below.