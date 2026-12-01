Let me build the three files according to the requirements.

Let me think through each file carefully.

### index.html

Need:
- `<header>` with site-name link and `<nav aria-label="Main">`
- Inside nav: button with id="menu-toggle", aria-controls="primary-nav", aria-expanded="false", accessible name "Menu"
- `<ul id="primary-nav">` with 4 links: Home (#home), About (#about), Pricing (#pricing), Contact (#contact)
- `<main>` with `<h1>`

Let me write it.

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
  <header class="site-header">
    <a class="site-logo" href="#home">My Site</a>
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
    <p>...</p>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Wait, the task says the toggle's accessible name is "Menu". I'll put "Menu" text. But I want it to be a good button. I could add an icon but keep the accessible name "Menu". Let me keep it simple but nice.

Actually, let me include a hamburger icon visually but keep the accessible name as "Menu". I'll use a span with class for the icon and the text "Menu". Actually, to be safe with accessible name, I'll keep the text "Menu" and add an icon via spans with aria-hidden.

Let me structure:
```html
<button id="menu-toggle" type="button" aria-controls="primary-nav" aria-expanded="false">
  <span class="icon" aria-hidden="true">
    <span class="bar"></span>
    <span class="bar"></span>
    <span class="bar"></span>
  </span>
  <span class="label">Menu</span>
</button>
```

### style.css

Requirements:
- Viewport up to 767px: toggle visible, list hidden until toggle clicked. When opened, links stacked vertically.
- 768px+: toggle hidden, 4 links in single horizontal row.
- Colour contrast WCAG 2 AA.

Let me choose colors:
- Header background: #1a202c (dark slate) — good contrast
- Text: white/near-white

Let me use:
- Background: #1f2733 (dark)
- Text: #f5f7fa (light)
- Accent for links: #60a5fa (light blue) on dark — contrast good.

Let me check contrast. #1f2733 background, text #f5f7fa. That's near white on near black — excellent contrast.

Links #60a5fa on #1f2733. Let me compute contrast.

#1f2733: R=31, G=39, B=51
#60a5fa: R=96, G=165, B=250

Relative luminance:
For #1f2733:
R: 31/255 = 0.1216 → linear: ((0.1216+0.055)/1.055)^2.4 = (0.1674)^2.4
Let me compute: 0.1674^2.4.
ln(0.1674) = -1.788
×2.4 = -4.291
e^-4.291 = 0.0137

G: 39/255 = 0.1529 → ((0.1529+0.055)/1.055)^2.4 = (0.1971)^2.4
ln(0.1971) = -1.624
×2.4 = -3.898
e^-3.898 = 0.0203

B: 51/255 = 0.2 → ((0.2+0.055)/1.055)^2.4 = (0.2417)^2.4
ln(0.2417) = -1.420
×2.4 = -3.408
e^-3.408 = 0.0331

L = 0.2126×0.0137 + 0.7152×0.0203 + 0.0722×0.0331
= 0.00291 + 0.01452 + 0.00239
= 0.01982

For #60a5fa:
R: 96/255 = 0.3765 → ((0.3765+0.055)/1.055)^2.4 = (0.4089)^2.4
ln(0.4089) = -0.894
×2.4 = -2.146
e^-2.146 = 0.1170

G: 165/255 = 0.6471 → ((0.6471+0.055)/1.055)^2.4 = (0.6655)^2.4
ln(0.6655) = -0.4071
×2.4 = -0.977
e^-0.977 = 0.3764

B: 250/255 = 0.9804 → ((0.9804+0.055)/1.055)^2.4 = (0.9814)^2.4
ln(0.9814) = -0.0188
×2.4 = -0.0451
e^-0.0451 = 0.9559

L = 0.2126×0.1170 + 0.7152×0.3764 + 0.0722×0.9559
= 0.02487 + 0.26922 + 0.06902
= 0.36311

Contrast = (0.36311 + 0.05) / (0.01982 + 0.05) = 0.41311 / 0.06982 = 5.92

That's ~5.9:1, passes AA for normal text (needs 4.5). Good.

For heading text white on dark, contrast is very high.

Let me also make sure the toggle button has good focus styles.

Now the CSS.

```css
:root {
  --header-bg: #1f2733;
  --header-text: #f5f7fa;
  --link-color: #60a5fa;
  --link-hover: #93c5fd;
  --focus: #fde047;
}

* { box-sizing: border-box; }

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  color: #1a202c;
  background: #ffffff;
}

.site-header {
  background: var(--header-bg);
  color: var(--header-text);
  padding: 0 1.25rem;
}

.site-header .inner {
  display: flex;
  align-items: center;
  min-height: 64px;
  gap: 1rem;
}

.site-logo {
  color: var(--header-text);
  font-size: 1.4rem;
  font-weight: 700;
  text-decoration: none;
  white-space: nowrap;
}

.site-logo:hover { color: var(--link-hover); }

nav { margin-left: auto; }

#menu-toggle {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  background: transparent;
  color: var(--header-text);
  border: 2px solid transparent;
  border-radius: 8px;
  padding: 0.5rem 0.75rem;
  font-size: 1rem;
  cursor: pointer;
}

#menu-toggle:hover { background: rgba(255,255,255,0.1); }

#menu-toggle .icon { display: inline-flex; flex-direction: column; gap: 4px; }
#menu-toggle .bar {
  width: 22px; height: 2px; background: currentColor; border-radius: 2px;
}

#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  gap: 0.5rem;
}

#primary-nav a {
  color: var(--link-color);
  text-decoration: none;
  padding: 0.5rem 0.75rem;
  border-radius: 6px;
  display: block;
}

#primary-nav a:hover { color: var(--link-hover); background: rgba(255,255,255,0.08); }

:focus-visible { outline: 3px solid var(--focus); outline-offset: 2px; }

main { padding: 2rem 1.25rem; max-width: 800px; margin: 0 auto; }

/* Mobile: hide nav list, show toggle */
@media (max-width: 767px) {
  .site-header .inner {
    flex-wrap: wrap;
    align-items: center;
  }
  nav {
    width: 100%;
    margin-left: 0;
    margin-top: 0.75rem;
  }
  #menu-toggle {
    margin-left: auto;
  }
  #primary-nav {
    display: none;
    flex-direction: column;
    gap: 0.25rem;
    margin-top: 0.75rem;
  }
  #primary-nav.is-open {
    display: flex;
  }
}

/* Desktop: show list, hide toggle */
@media (min-width: 768px) {
  #menu-toggle { display: none; }
  #primary-nav {
    display: flex;
  }
}
```

Wait, I need to handle the mobile nav layout. On mobile, the header should have the logo on left, toggle on right, and the nav list below (hidden initially). Let me reconsider the layout.

On mobile:
- Row 1: logo (left), toggle (right)
- Row 2: nav list (hidden until open)

The nav element contains both toggle and ul. I'll structure:

```html
<header class="site-header">
  <div class="inner">
    <a class="site-logo" href="#home">My Site</a>
    <nav aria-label="Main">
      <button ...>Menu</button>
      <ul id="primary-nav">...</ul>
    </nav>
  </div>
</header>
```

CSS for mobile: `.inner` is flex with wrap. logo takes natural width, nav takes remaining. Toggle at end of first row via margin-left auto on toggle. Nav list below.

Actually with flex-wrap, if I put `.inner { display:flex; flex-wrap:wrap; }` and logo first, then nav. The nav contains toggle + ul. On mobile, ul is display:none until open.

To put toggle at right end of first row: toggle `margin-left: auto`. Since it's the first child of nav and nav is flex, the toggle goes to the right.

The ul below as full width column.

Let me finalize.

For the mobile nav container, I want it full width below. Let me set nav to display block on mobile (not flex), toggle block with margin-left auto, ul block below.

Actually let me write the mobile media query:

```css
@media (max-width: 767px) {
  .site-header .inner {
    flex-wrap: wrap;
  }
  .site-logo {
    order: 0;
  }
  nav {
    width: 100%;
    order: 1;
  }
  #menu-toggle {
    margin-left: auto;
  }
  #menu-toggle .label { display: inline; }
  #primary-nav {
    display: none;
    flex-direction: column;
    margin-top: 0.5rem;
  }
  #primary-nav.is-open {
    display: flex;
  }
}
```

Hmm, but nav order and inner order. Let me just keep it clean.

Let me also add a subtle transition for the menu maybe. Keep simple.

### app.js

```js
(function () {
  const toggle = document.getElementById('menu-toggle');
  const nav = document.getElementById('primary-nav');

  if (!toggle || !nav) return;

  function setOpen(open) {
    toggle.setAttribute('aria-expanded', String(open));
    nav.classList.toggle('is-open', open);
  }

  toggle.addEventListener('click', function () {
    const open = toggle.getAttribute('aria-expanded') === 'true';
    setOpen(!open);
  });

  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' && toggle.getAttribute('aria-expanded') === 'true') {
      setOpen(false);
      toggle.focus();
    }
  });

  // Close when a link is clicked on mobile
  nav.addEventListener('click', function (e) {
    if (e.target.closest('a')) {
      setOpen(false);
    }
});
})();
```

Also handle resize to reset state when moving to desktop (so aria-expanded reflects reality). Actually on desktop the toggle is display:none; the aria-expanded can stay but it doesn't matter visually. But to be correct, when at desktop width, ensure nav is open and toggle aria-expanded true. Let me add a resize handler that syncs.

```js
function syncState() {
  const open = window.matchMedia('(min-width: 768px)').matches;
  toggle.setAttribute('aria-expanded', String(open));
  nav.classList.toggle('is-open', open);
}

window.addEventListener('resize', syncState);
syncState();
```

But careful: on desktop, nav should show. On mobile, nav shows only when open. The syncState sets is-open based on width. On desktop, is-open true (matches CSS which shows flex). On mobile, is-open false unless user opens.

But there's a subtlety: if user opens on mobile then resizes to desktop, syncState sets open=true, aria-expanded true. Good. If user opens on mobile and resizes to desktop, nav shows. Good.

Let me combine everything.

Let me also make the main content with an h1 and some placeholder paragraphs.

Let me finalize all files.

One more consideration: accessible name of button. The button has text "Menu" plus aria-hidden icon. Accessible name = "Menu". Good.

Let me also ensure the toggle is visible on mobile (it is) and hidden on desktop (display:none).

Let me write final files.

I'll double-check contrast for hover states too — hover uses rgba overlay on dark, still fine.

Let me also add a focus-visible style for links.

Now writing out.