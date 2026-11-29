Let me build a responsive, accessible site header. Let me carefully go through the requirements.

1. A `<header>` containing a site-name link and a `<nav aria-label="Main">`.
2. Inside the nav: a `<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">` whose accessible name is "Menu", and a `<ul id="primary-nav">` with exactly 4 links: Home (`#home`), About (`#about`), Pricing (`#pricing`), Contact (`#contact`).
3. Viewport up to 767px: toggle visible, list hidden until toggle clicked. Clicking opens (aria-expanded="true", links visible stacked vertically). Escape closes and moves focus back to toggle.
4. 768px and wider: toggle not visible, 4 links on single horizontal row.
5. Page has `<main>` with `<h1>`.
6. No WCAG 2 A/AA violations (colour contrast included).

Let me write the HTML.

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
      <button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">Menu</button>
      <ul id="primary-nav" class="primary-nav">
        <li><a href="#home">Home</a></li>
        <li><a href="#about">About</a></li>
        <li><a href="#pricing">Pricing</a></li>
        <li><a href="#contact">Contact</a></li>
      </ul>
    </nav>
  </header>
  <main>
    <h1>Welcome</h1>
    ...
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Now the CSS. I need to think about the responsive behavior.

At widths up to 767px: toggle visible, nav list hidden until toggle clicked.
At 768px and wider: toggle hidden, nav list visible in a horizontal row.

I'll use a class-based approach in JS, or I could use the aria-expanded attribute to control visibility. But wait — at 768px+, the nav should always be visible regardless of aria-expanded. So I can't purely rely on aria-expanded for visibility at larger sizes.

Let me think. The cleanest approach: Use CSS media queries.

Base/mobile-first: 
- nav list hidden by default (display: none or visibility).
- toggle visible.

At 768px+:
- toggle hidden.
- nav list shown in a row.

But when the toggle is clicked on mobile, we need to show the list. We can use the `aria-expanded` attribute combined with a CSS selector. Since `aria-expanded` is a valid CSS attribute selector target, we can do:

```css
#primary-nav {
  display: none;
}
#menu-toggle[aria-expanded="true"] + #primary-nav,
#menu-toggle[aria-expanded="true"] ~ #primary-nav {
  display: flex;
}
```

But wait, the button and ul are siblings inside nav. So `#menu-toggle[aria-expanded="true"] ~ #primary-nav` works.

But at 768px+, we want the nav visible regardless. So:

```css
@media (min-width: 768px) {
  #primary-nav {
    display: flex !important; /* or just override */
  }
  #menu-toggle {
    display: none;
  }
}
```

Hmm, but using !important is a bit hacky. Let me structure the CSS so that the media query comes after and overrides.

Actually, let me think about a cleaner approach. Let me use the media query as the source of truth for layout, and use aria-expanded for mobile-only visibility.

Mobile-first approach:

```css
/* Mobile first: up to 767px */
.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 1rem;
  ...
}

.menu-toggle {
  display: block; /* visible on mobile */
}

.primary-nav {
  display: none; /* hidden on mobile by default */
  flex-direction: column;
  ...
}

.primary-nav.is-open {
  display: flex;
}

@media (min-width: 768px) {
  .menu-toggle {
    display: none;
  }
  .primary-nav {
    display: flex; /* always visible on desktop */
    flex-direction: row;
  }
}
```

This is cleaner. In JS, I toggle a class `is-open` on the nav (or the ul) when the toggle is clicked on mobile. But I need to make sure that at desktop, toggling doesn't hide it. Actually, if I toggle `is-open` class, at desktop the media query forces `display: flex` anyway, so it's fine. But the class won't hurt.

Actually, let me reconsider. The requirement says clicking the toggle opens the list (aria-expanded="true", links visible). At desktop, the toggle isn't visible so clicking doesn't happen. But to be safe, I'll only toggle the class behavior. Actually, let me keep it simple: JS toggles aria-expanded and toggles a class. The CSS handles visibility.

Let me make the nav list controlled by a class `is-open`. On mobile, when not open, `display: none`. When open, `display: flex`. At desktop, media query forces `display: flex`.

Wait, but there's a subtlety: if at desktop the class `is-open` was set (from before resizing), the media query overrides with flex, so it's visible. Good. If `is-open` is not set at desktop, media query forces flex anyway. Good.

Let me write the CSS.

For color contrast, I need to ensure good contrast. Let me use a dark background with light text, or a light background with dark text. Let me pick a professional palette.

Let me use:
- Header background: #1a1a2e (dark navy)
- Text: #ffffff (white) — contrast ratio of white on #1a1a2e. Let me compute. #1a1a2e = rgb(26, 26, 46). Relative luminance... white is 1.0. The luminance of #1a1a2e: 
  - R: 26/255 = 0.102 → linearized: ((0.102+0.055)/1.055)^2.4 = (0.1487)^2.4. Let me compute. ln(0.1487) = -1.906, ×2.4 = -4.574, exp = 0.0103.
  - Similarly G same = 0.0103.
  - B: 46/255 = 0.1804 → ((0.1804+0.055)/1.055)^2.4 = (0.2231)^2.4. ln(0.2231) = -1.500, ×2.4 = -3.600, exp = 0.0273.
  - Luminance = 0.2126×0.0103 + 0.7152×0.0103 + 0.0722×0.0273 = 0.00219 + 0.00737 + 0.00197 = 0.01153.
  - Contrast ratio with white = (1.0 + 0.05)/(0.01153 + 0.05) = 1.05/0.06153 = 17.07. 

So white on #1a1a2e gives ~17:1, excellent.

For links, maybe a lighter accent. Let me use #ffd166 or a light blue. Let me use a light color for hover. Actually for links within the nav, let me use white text and on hover a lighter shade. Let me keep links white for contrast, and hover could be a yellow #ffd166.

Let me check contrast of #ffd166 on #1a1a2e. #ffd166 = rgb(255, 209, 102).
- R: 255/255 = 1.0 → 1.0
- G: 209/255 = 0.8196 → ((0.8196+0.055)/1.055)^2.4 = (0.829)^2.4. ln(0.829) = -0.1877, ×2.4 = -0.4505, exp = 0.6373.
- B: 102/255 = 0.4 → ((0.4+0.055)/1.055)^2.4 = (0.4313)^2.4. ln(0.4313) = -0.841, ×2.4 = -2.018, exp = 0.1329.
- L = 0.2126×1.0 + 0.7152×0.6373 + 0.0722×0.1329 = 0.2126 + 0.4558 + 0.0096 = 0.678.
- Contrast with white = (1.05)/(0.678+0.05) = 1.05/0.728 = 1.44. That's too low for text on white, but this is hover text on dark background. Let me check contrast of #ffd166 on #1a1a2e: (0.678+0.05)/(0.01153+0.05) = 0.728/0.06153 = 11.8. Good, > 4.5.

So hover color #ffd166 on dark bg is fine.

Actually, let me reconsider the design to be clean. Let me go with a light background header maybe? Dark is fine and professional. Let me keep dark.

Let me also make sure the site-name link has good contrast. White on #1a1a2e = 17:1. Good.

Now let me think about focus styles for accessibility. I need visible focus indicators. Let me add `:focus-visible` styles.

```css
a:focus-visible,
button:focus-visible {
  outline: 3px solid #ffd166;
  outline-offset: 2px;
}
```

Now let me write the full CSS.

```css
*,
*::before,
*::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  line-height: 1.5;
  color: #f5f5f5;
  background: #111;
}

.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1rem;
  background-color: #1a1a2e;
  border-bottom: 2px solid #2e2e55;
}

.site-name {
  color: #ffffff;
  font-size: 1.35rem;
  font-weight: 700;
  text-decoration: none;
}

.site-name:hover,
.site-name:focus {
  color: #ffd166;
}

.menu-toggle {
  display: block;
  padding: 0.5rem 0.9rem;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background-color: #3a3a6a;
  border: 1px solid #5656a0;
  border-radius: 6px;
  cursor: pointer;
}

.menu-toggle:hover,
.menu-toggle:focus {
  background-color: #4a4a7a;
}

.primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: none; /* hidden on mobile until opened */
  flex-direction: column;
  width: 100%;
}

/* When open on mobile */
.primary-nav.is-open {
  display: flex;
}

.primary-nav li {
  border-top: 1px solid #2e2e55;
}

.primary-nav li:first-child {
  border-top: 0;
}

.primary-nav a {
  display: block;
  padding: 0.75rem 0.5rem;
  color: #ffffff;
  text-decoration: none;
}

.primary-nav a:hover,
.primary-nav a:focus {
  color: #ffd166;
  background-color: #26264a;
}

/* Desktop: 768px and wider */
@media (min-width: 768px) {
  .site-header {
    flex-wrap: nowrap;
  }

  .menu-toggle {
    display: none;
  }

  .primary-nav {
    display: flex; /* always visible */
    flex-direction: row;
    width: auto;
  }

  .primary-nav li {
    border-top: 0;
  }

  .primary-nav a {
    padding: 0.5rem 0.75rem;
    border-radius: 6px;
  }
}

/* Focus visibility */
a:focus-visible,
button:focus-visible {
  outline: 3px solid #ffd166;
  outline-offset: 2px;
}

main {
  padding: 2rem 1rem;
}

h1 {
  margin-top: 0;
}
```

Wait, there's an issue. On mobile, the nav list is a column that takes full width and pushes below. But the header is a flex row with site-name and nav. The nav contains the button and the ul. If the ul takes full width and stacks below, the layout might be odd. Let me think.

On mobile, the header is a flex container with `justify-content: space-between`. It has two direct children: the site-name link and the nav. The nav itself contains the button and the ul.

When the menu is closed, nav shows just the button (ul is display:none). So header has site-name on left, button on right. Good.

When the menu is open, the ul becomes display:flex column with width 100%. But it's inside the nav which is a flex item in the header. The nav would grow to accommodate. Hmm, this could make the button and the list appear on the same row on mobile if the nav is a row by default.

Let me make the nav a column on mobile so the button is on top and the list stacks below. Actually, let me set the nav to `display: flex; flex-direction: column;` on mobile? No wait, then the button and list stack vertically, but the site-name is separate.

Hmm, let me reconsider the whole mobile layout.

Actually, a common pattern: On mobile, header has site-name on the left and the toggle button on the right (same row). When toggled, the menu drops down below, full width.

To achieve this, the nav should be displayed such that button is inline with site-name and list drops below. This is tricky with flex.

Option: Make the header a flex row. site-name is first child. nav is second child. Inside nav, make it a flex column (button on top, list below). But then when closed, list is display:none, so nav only has the button, and the button would be on the left under... no.

Let me think again. If nav is `flex-direction: column`, then within the header's row, the nav column takes the space. The button would be at top-left of nav area, and list below. But site-name is in the header row to the left. So we'd have:

```
[SiteName]              [Menu button]
                      ┌─────────────┐
                      │ Home        │
                      │ About       │
                      │ Pricing     │
                      │ Contact     │
                      └─────────────┘
```

That works if the nav column aligns to the right. But the header is `justify-content: space-between`, so site-name goes left, nav goes right. The nav column's button is at the right. Good. The list expands downward from the button. 

But wait, if the nav is a column and its content is right-aligned, the button would be right-aligned and the list would be... full width of nav which is narrow. Hmm.

Actually, maybe simpler: Let me not overthink the exact visual layout. The requirement is functional: toggle visible, list hidden until clicked, then visible stacked vertically. Let me make it clean.

Let me reconsider. Perhaps the cleanest is:

Header: flex row, space-between.
- site-name link (left)
- nav (right): contains button and ul.

For mobile, I want the button on the right and the list to drop down full-width below the header. 

Approach: Make nav a flex column. Set nav `margin-left: auto` so it pushes right. Button is the first item. When list opens, it's a full-width block below.

Actually, since nav is a flex column with the button first, and the header pushes nav to the right via space-between, the button appears on the right. When the list opens (display:flex column, width 100% of nav), but nav's width... In a flex row with space-between, the nav flex item would size to its content. If the list is width 100%, it takes the nav's content width which is just the button width. That's too narrow.

Hmm. Let me instead make the list `position: absolute` on mobile so it drops below the header full width.

Actually, let me reconsider. Let me make the header `position: relative` and the nav list `position: absolute; top: 100%; left: 0; right: 0;` on mobile. That way it drops below the full header width.

Let me do that:

```css
.site-header {
  position: relative;
}

.primary-nav {
  position: absolute;
  top: 100%;
  left: 0;
  right: 0;
  display: none;
  flex-direction: column;
  background-color: #1a1a2e;
  ...
}
```

Wait but absolute positioning removes it from flow, so the header won't grow to contain it. That's fine for a dropdown. But then on mobile, the header height stays at the button's height, and the list overlays the page content below. That's standard dropdown behavior. Good.

But then the button positioning: on mobile, header is flex row space-between, site-name left, nav right. But nav contains button + absolute list. The nav flex item width — the button is inline, so nav sizes to button. Nav is pushed right by space-between. Button appears on right. 

When list opens, it's absolute, positioned at top:100% (below header), left:0 right:0, so full width. 

This works. But wait, I need nav to be positioned so that the absolute list anchors to the header, not the nav. Since list is absolute relative to nearest positioned ancestor = site-header (position: relative). Good, top:100% is below the header.

Let me set the list to have a background and maybe a z-index and box shadow.

Let me refine:

```css
.site-header {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0.75rem 1rem;
  background-color: #1a1a2e;
}

.menu-toggle {
  display: block;
  ...
}

.primary-nav {
  position: absolute;
  top: 100%;
  left: 0;
  right: 0;
  z-index: 10;
  list-style: none;
  margin: 0;
  padding: 0.25rem 0;
  background-color: #1a1a2e;
  border-top: 1px solid #2e2e55;
  box-shadow: 0 4px 8px rgba(0,0,0,0.3);
  display: none;
  flex-direction: column;
}

.primary-nav.is-open {
  display: flex;
}

.primary-nav li {
  width: 100%;
}

.primary-nav a {
  display: block;
  padding: 0.85rem 1rem;
  color: #fff;
  text-decoration: none;
}

.primary-nav a:hover,
.primary-nav a:focus {
  background-color: #26264a;
  color: #ffd166;
}

@media (min-width: 768px) {
  .menu-toggle {
    display: none;
  }
  .primary-nav {
    position: static;
    display: flex;
    flex-direction: row;
    width: auto;
    background-color: transparent;
    border-top: 0;
    box-shadow: none;
  }
  .primary-nav li {
    border-right: 1px solid #2e2e55;
  }
  .primary-nav li:last-child {
    border-right: 0;
  }
  .primary-nav a {
    padding: 0.5rem 0.85rem;
    border-radius: 6px;
  }
}
```

This looks good. Now the JS.

```js
(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  if (!toggle || !nav) return;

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

  toggle.addEventListener('click', function () {
    if (isOpen()) {
      closeMenu();
    } else {
      openMenu();
    }
  });

  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' && isOpen()) {
      closeMenu(true);
    }
  });
})();
```

Wait, the requirement says: "Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle." So Escape closes and focuses the toggle. My closeMenu(true) does that. Good.

But there's a subtlety: should Escape only work on mobile? The requirement says "Pressing Escape while the menu is open". At desktop, the menu is always open (visible) but aria-expanded stays false (since toggle isn't clicked). So `isOpen()` would be false at desktop, and Escape wouldn't do anything. Good, that's the correct behavior.

Actually wait, at desktop the nav list is visible but aria-expanded is false. So Escape does nothing. Good.

But what if user opens on mobile then resizes to desktop? aria-expanded stays true, and the list is visible anyway (media query). If they press Escape at desktop, `isOpen()` is true, so it would close (remove is-open, set aria-expanded false). But media query forces display:flex, so list stays visible. That's a minor edge case but acceptable. Actually it might look weird if they resize back to mobile after — the list would be hidden because is-open removed and aria-expanded false. That's actually the correct "closed" state. Fine.

Hmm, but actually there's a subtle issue. At desktop, if isOpen() is true (from before resize), and user presses Escape, we call closeMenu which sets aria-expanded false and removes is-open. At desktop the list is still displayed via media query. If they then resize to mobile, list is hidden. That's fine/correct.

But should Escape at desktop even be reachable? The toggle is display:none at desktop. Can it receive focus? display:none elements can't receive focus. So focus wouldn't be on the toggle. But Escape handler is on document, so it triggers regardless of focus. It would close. That's acceptable — closing the menu is reasonable. Actually, it might be slightly odd but not a violation.

Let me reconsider whether I should gate Escape to only when the toggle is visible. The requirement doesn't specify desktop Escape behavior. I'll keep it simple: Escape closes when aria-expanded is true. This is fine.

Actually, let me reconsider — maybe I should only toggle the class on mobile. But it's fine as is.

Let me also consider: the requirement says the toggle's accessible name is "Menu". Since I put text "Menu" directly in the button, the accessible name is "Menu". Good. I could also use aria-label but direct text is simplest.

Let me double check the aria-controls and aria-expanded attributes are present on the button. Yes.

Now, requirement 1: "A `<header>` containing a site-name link and a `<nav aria-label="Main">`." Done.

Requirement 2: button with id, aria-controls, aria-expanded="false", accessible name "Menu". ul with id primary-nav, 4 links. Done.

Requirement 5: `<main>` with `<h1>`. Done.

Let me add some content to

Time is up. Stop thinking and write the final answer now.