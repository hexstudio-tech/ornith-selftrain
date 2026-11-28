Let me build a responsive, accessible site header using plain HTML, CSS, and JavaScript.

Let me plan out each file.

## index.html

I need:
- A `<header>` containing a site-name link and a `<nav aria-label="Main">`
- Inside the nav: a `<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">` with accessible name "Menu", and a `<ul id="primary-nav">` with exactly 4 links: Home (`#home`), About (`#about`), Pricing (`#pricing`), Contact (`#contact`)
- A `<main>` with an `<h1>`

## style.css

- Viewport up to 767px: toggle visible, list hidden until toggle clicked. When open, links visible and stacked vertically.
- Viewport 768px and wider: toggle not visible, 4 links on single horizontal row.
- WCAG 2 A/AA colour contrast.

## app.js

- Toggle click opens/closes list (aria-expanded true/false, links visible/hidden)
- Escape while open closes it and moves focus back to toggle.

Let me write these files.

For accessibility, I'll use a visually-hidden but accessible approach. Actually, for the nav list hiding, I can use CSS to hide it when closed. Let me think about the best approach.

Let me use CSS to control visibility based on the `aria-expanded` attribute or a class.

Approach: In CSS, the nav list is hidden by default (mobile-first). When `aria-expanded="true"`, show it.

For the desktop view (768px+), the list is always visible regardless of aria-expanded, and the toggle is hidden.

Let me write the CSS:

```css
:root {
  --header-bg: #1f2937; /* dark slate - good contrast */
  --header-text: #f9fafb;
  --accent: #60a5fa;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  color: #111827;
  background: #ffffff;
}

.site-header {
  background: var(--header-bg);
  color: var(--header-text);
  padding: 0 1rem;
  display: flex;
  align-items: center;
  gap: 1rem;
  position: relative;
}

.site-header a {
  color: var(--header-text);
  text-decoration: none;
}

.site-name {
  font-weight: 700;
  font-size: 1.25rem;
}

.site-header a:hover,
.site-header a:focus-visible {
  text-decoration: underline;
}

.menu-toggle {
  margin-left: auto;
  background: var(--accent);
  color: #111827;
  border: none;
  padding: 0.5rem 0.75rem;
  border-radius: 0.375rem;
  cursor: pointer;
  font-size: 1rem;
}

.menu-toggle:hover,
.menu-toggle:focus-visible {
  filter: brightness(1.1);
}

.primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
}

.primary-nav a {
  display: block;
  padding: 0.5rem 0.75rem;
}

/* Mobile: hide nav list */
.primary-nav {
  display: none;
  position: absolute;
  top: 100%;
  left: 0;
  right: 0;
  background: var(--header-bg);
  flex-direction: column;
}

.primary-nav[aria-hidden="true"] {
  display: none;
}

.primary-nav[aria-hidden="false"] {
  display: flex;
}
```

Hmm, let me reconsider. The requirement says the toggle controls the list with `aria-controls`. I can use `aria-expanded` on the button, and control visibility with CSS based on `aria-expanded`. But some may prefer a class. Let me use `aria-expanded` attribute selector for the CSS since the button has it.

Actually, let me combine: use a class on the nav for hiding, OR use `aria-hidden`. Let me keep it clean with the button's `aria-expanded` attribute.

Let me reconsider the layout. The nav list when open should be stacked vertically. On mobile, I'll make it an absolute-positioned dropdown that stacks vertically.

Wait, but the header is a flex container. If the nav list is absolutely positioned, it won't affect the flex layout, which is good.

Let me structure:

```html
<header class="site-header">
  <a href="#home" class="site-name">MySite</a>
  <nav aria-label="Main">
    <button id="menu-toggle" class="menu-toggle" aria-controls="primary-nav" aria-expanded="false">Menu</button>
    <ul id="primary-nav" class="primary-nav">
      <li><a href="#home">Home</a></li>
      <li><a href="#about">About</a></li>
      <li><a href="#pricing">Pricing</a></li>
      <li><a href="#contact">Contact</a></li>
    </ul>
  </nav>
</header>
```

Now CSS. Let me use `aria-expanded` on the button to control the nav visibility.

```css
/* Mobile first: nav hidden */
.primary-nav {
  display: none;
  position: absolute;
  top: 100%;
  left: 0;
  right: 0;
  background: var(--header-bg);
  flex-direction: column;
  z-index: 10;
}

/* When expanded, show */
#primary-nav {
  display: none;
}

#primary-nav[aria-expanded="true"] {
  display: flex;
}
```

Wait, but the button has `aria-expanded`, not the nav. So I select `#menu-toggle[aria-expanded="true"] ~ #primary-nav`? That's a sibling combinator. The button and ul are siblings inside nav. So:

```css
#menu-toggle[aria-expanded="true"] ~ #primary-nav {
  display: flex;
}
```

That works. But it's a bit fragile. Alternatively, I toggle a class on the nav in JS. Let me use the class approach for robustness and clarity, but also keep aria-expanded for accessibility. Actually, mixing could cause confusion. Let me use the attribute selector approach since it directly reflects the accessibility state. Actually let me use a class on the nav element for display, and manage aria-expanded separately. Hmm.

Let me think about what's cleanest and most robust. I'll toggle a class `is-open` on the `<ul>` in JS, and use that for display. The `aria-expanded` is managed for accessibility. This decouples visual from ARIA, which is fine.

Actually, using CSS attribute selectors tied to aria-expanded is elegant and means the CSS reflects the actual state. But if JS fails, the CSS won't reflect... no, JS sets both. Let me just use the attribute selector approach. It's clean.

Hmm, but there's a subtlety. Let me use a class on the nav for display, and manage aria-expanded separately.

Let me reconsider the contrast. Header background #1f2937 (dark slate), text #f9fafb (near white). Contrast ratio is very high, good. Button accent #60a5fa (light blue) with text #111827 (dark). Let me check contrast of #60a5fa on... wait, the button background is #60a5fa and text is #111827. Contrast between #111827 and #60a5fa.

#60a5fa = rgb(96, 165, 250). Relative luminance:
R: 96/255 = 0.3765 -> sRGB linear: ((0.3765+0.055)/1.055)^2.4 = (0.4081)^2.4. Let me compute. 0.4081^2.4. ln(0.4081) = -0.8963, *2.4 = -2.151, exp = 0.1164.
Actually let me use the standard sRGB formula.

For sRGB channel c in [0,1]:
if c <= 0.03928: c/12.92
else: ((c+0.055)/1.055)^2.4

R = 96/255 = 0.37647 -> ((0.37647+0.055)/1.055)^2.4 = (0.40830)^2.4
G = 165/255 = 0.64706 -> ((0.64706+0.055)/1.055)^2.4 = (0.66546)^2.4
B = 250/255 = 0.98039 -> ((0.98039+0.055)/1.055)^2.4 = (0.98142)^2.4

Compute each:
0.40830^2.4: ln(0.40830) = -0.89597, ×2.4 = -2.15033, e^-2.15033 = 0.11649
0.66546^2.4: ln(0.66546) = -0.40720, ×2.4 = -0.97728, e^-0.97728 = 0.37633
0.98142^2.4: ln(0.98142) = -0.01876, ×2.4 = -0.04502, e^-0.04502 = 0.95599

L = 0.2126×0.11649 + 0.7152×0.37633 + 0.0722×0.95599
= 0.024766 + 0.269130 + 0.069023
= 0.362919

For text #111827 = rgb(17, 24, 39):
R = 17/255 = 0.06667 -> ((0.06667+0.055)/1.055)^2.4 = (0.11533)^2.4
0.11533^2.4: ln(0.11533) = -2.16007, ×2.4 = -5.18417, e^-5.18417 = 0.005593
G = 24/255 = 0.09412 -> ((0.09412+0.055)/1.055)^2.4 = (0.14135)^2.4
0.14135^2.4: ln(0.14135) = -1.95683, ×2.4 = -4.69639, e^-4.69639 = 0.009129
B = 39/255 = 0.15294 -> ((0.15294+0.055)/1.055)^2.4 = (0.19710)^2.4
0.19710^2.4: ln(0.19710) = -1.62428, ×2.4 = -3.89827, e^-3.89827 = 0.020285

L = 0.2126×0.005593 + 0.7152×0.009129 + 0.0722×0.020285
= 0.001190 + 0.006529 + 0.001465
= 0.009184

Contrast ratio = (0.362919 + 0.05) / (0.009184 + 0.05) = 0.412919 / 0.059184 = 6.977

That's about 7:1, which passes AAA. Good.

Header text #f9fafb on #1f2937:
#f9fafb is near white, very high contrast on dark. Fine.

Links in nav: #f9fafb on #1f2937. Fine.

Main content: I'll add some padding and a reasonable font.

Let me also make sure focus-visible outlines are present for keyboard navigation.

Now for Escape key handling and focus management.

app.js:

```javascript
(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  function isOpen() {
    return toggle.getAttribute('aria-expanded') === 'true';
  }

  function openMenu() {
    toggle.setAttribute('aria-expanded', 'true');
  }

  function closeMenu(focusToggle) {
    toggle.setAttribute('aria-expanded', 'false');
    if (focusToggle && toggle.matches(':focus')) {
      toggle.focus();
    }
  }

  toggle.addEventListener('click', function () {
    if (isOpen()) {
      closeMenu(true);
    } else {
      openMenu();
    }
  });

  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' && isOpen()) {
      closeMenu(true);
      event.preventDefault();
    }
  });
})();
```

Wait, the requirement says "Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle." So focus should move back to toggle. But should it only move focus if the toggle currently has focus? The requirement says "moves keyboard focus back to the toggle". I think it's safest to always move focus to the toggle when Escape is pressed while open, since the toggle is the controlling element. But if focus is somewhere else (e.g., a link inside the menu), pressing Escape should close and move focus to toggle. Let me always move focus to the toggle.

Actually, let me reconsider. If focus is on a link inside the open menu, and user presses Escape, closing the menu would leave focus on a detached DOM element, which is bad. So moving focus back to the toggle is correct. Let me always focus the toggle on Escape.

But wait — there's a subtlety with the mobile menu. When the menu is open, the links are visible and focusable. If a user Tab's into the menu and presses Escape, we should close and move focus to toggle. Good.

Let me always move focus to toggle on Escape:

```javascript
document.addEventListener('keydown', function (event) {
  if (event.key === 'Escape' && isOpen()) {
    closeMenu();
    toggle.focus();
    event.preventDefault();
  }
});
```

And closeMenu just sets aria-expanded false.

Now, one consideration: when the viewport is resized to desktop (768px+), the nav is always visible. The aria-expanded state might be stuck at "true" from a mobile interaction. Should I reset it? The requirement doesn't explicitly say, but for good UX, when resizing to desktop, the toggle is hidden and nav always visible, so aria-expanded state doesn't matter visually. But to be safe, I could reset it on resize. Actually, let me add a resize handler that resets aria-expanded to false when at desktop width, so there's no inconsistency. Actually, since the desktop CSS always shows the nav regardless of aria-expanded, it doesn't affect display. But if user then resizes back to mobile, the nav should start closed. Hmm, but the aria-expanded would still be "true" from before. Let me handle this with a resize listener.

Actually, let me think. On mobile, nav visibility is controlled by aria-expanded (hidden when false). If user is on desktop with nav always visible, then resizes to mobile — if aria-expanded is still "true", the nav would show open. If it's "false", nav shows closed. Ideally it should show closed (initial state) when resized to mobile. So I should reset aria-expanded to false when entering desktop viewport. Let me add that.

```javascript
var MIN_DESKTOP = 768;

function handleResize() {
  if (window.matchMedia('(min-width: 768px)').matches) {
    toggle.setAttribute('aria-expanded', 'false');
  }
}

window.addEventListener('resize', handleResize);
```

Hmm, but this might cause a flash. It's fine. Actually, this is a nice touch. But let me be careful — the requirement doesn't demand it, but it prevents inconsistency. I'll include it but keep it simple.

Actually, let me reconsider whether to use matchMedia in JS or just a width check. matchMedia is cleaner. But the requirement says viewport 768px and wider. Let me use matchMedia('(min-width: 768px)').

Let me also reconsider: should the toggle be hidden at desktop via CSS `display: none`? Yes. And the nav list shown via CSS (always). Let me make sure the CSS handles this.

CSS structure:

```css
/* Base (mobile): nav hidden, toggle visible */
.menu-toggle {
  display: inline-block;
}

.primary-nav {
  display: none;
  ...
}

#menu-toggle[aria-expanded="true"] ~ #primary-nav {
  display: flex;
}

/* Desktop 768px+ */
@media (min-width: 768px) {
  .menu-toggle {
    display: none;
  }
  .primary-nav {
    display: flex !important; /* always visible */
  }
}
```

Wait, but `#menu-toggle[aria-expanded="true"] ~ #primary-nav { display: flex }` has higher specificity than `.primary-nav { display: none }`? Let me check. `#menu-toggle[aria-expanded="true"] ~ #primary-nav` — id selector = 100, attribute = 1, plus the ~ and #primary-nav = 100. Total specificity: (1,0,2) roughly — two ids and one attribute. Actually specificity counts: #menu-toggle = 100, [aria-expanded="true"] = 1, #primary-nav = 100. So (100+100+1) = 201. `.primary-nav` = 10. So the attribute selector wins. Good, so when expanded, it's flex. When not expanded, `.primary-nav` (display:none) applies. Good.

For desktop, `@media (min-width: 768px) { .primary-nav { display: flex !important; } }` — !important ensures it overrides the attribute selector too. Actually, at desktop, we want nav always visible. But the attribute selector `#menu-toggle[aria-expanded="true"] ~ #primary-nav { display: flex }` only applies when expanded. When not expanded at desktop, `.primary-nav { display: none }` (mobile base) would apply. So I need the media query to force display:flex. Using !important ensures media query wins over the attribute selector. But specificity of media query rule `.primary-nav` is just 10, same as base. With !important it beats the non-important attribute selector rule (201). Yes, !important beats normal specificity. Good.

Alternatively, I could scope the attribute selector to mobile only:

```css
@media (max-width: 767px) {
  #menu-toggle[aria-expanded="true"] ~ #primary-nav {
    display: flex;
  }
  .primary-nav {
    display: none;
  }
}
```

Hmm, but then base (mobile) needs the display:none and the toggle for expanded. Let me restructure cleanly:

Mobile-first:
```css
/* Mobile default */
.primary-nav {
  display: none;
}
#menu-toggle[aria-expanded="true"] ~ #primary-nav {
  display: flex;
}
.menu-toggle {
  display: inline-block;
}

@media (min-width: 768px) {
  .menu-toggle {
    display: none;
  }
  .primary-nav {
    display: flex !important;
  }
}
```

This is clean. The `!important` on the desktop nav ensures visibility regardless of aria-expanded.

Actually, I realize I should double check: at mobile, when aria-expanded is false, `.primary-nav { display: none }` applies (specificity 10). The attribute selector rule only applies when expanded. Good. When expanded, attribute selector (201) beats base (10), so display flex. Good.

Now let me also consider: the nav list is absolutely positioned so it drops down below the header. On mobile, links stacked vertically (flex-direction column). The `<ul>` with flex and list-style none. Each `<li>` contains an `<a>`. Let me make links full-width blocks.

Let me also add a subtle border/shadow to the dropdown for clarity.

Let me finalize the CSS with good styling and focus states.

For focus-visible, I'll add:
```css
a:focus-visible,
button:focus-visible {
  outline: 3px solid #facc15; /* yellow, high contrast */
  outline-offset: 2px;
}
```

Yellow #facc15 on dark header — is that accessible as an outline? The outline is a border, not text, so contrast requirement for text doesn't directly apply, but it should be visible. Yellow on dark slate is visible. Good. Actually for focus indicators, WCAG 2.4.7 requires visible focus indicator. The yellow outline on dark background is clearly visible. Good.

Let me write the main content:
```html
<main>
  <h1>Welcome</h1>
  <p>...</p>
</main>
```

Let me make the h1 have good contrast. Default body text color #111827 on white. h1 color could be darker. Fine.

Let me now also think about the site-name link. It should link to #home (Home). The requirement says "a site-name link". I'll make it `<a href="#home" class="site-name">MySite</a>`.

Now let me write all three files.

Let me reconsider the title — set it to something meaningful like "Responsive Accessible Header".

Let me also add skip link? Not required, but nice for accessibility. The requirement says no WCAG 2 A/AA violations. A skip link isn't required. I'll keep it minimal but maybe add one for good measure. Actually, let me keep it focused on requirements but add a skip link since it improves accessibility and doesn't hurt. Hmm, but it adds complexity. Let me add a simple skip link for completeness — it's a common AA expectation (SC 2.4.1 Bypass Blocks). Actually 2.4.1 is A. A skip link helps. But the header itself is a block; without a skip link, keyboard users must tab through everything. Let me add a skip link to be safe.

Actually, let me keep the scope reasonable. The task is specifically about the header. But requirement 6 says no WCAG A/AA violations. A missing skip link could be flagged by some auditors for SC 2.4.1. To be safe, I'll include a skip link to the main content.

Let me write it:

```html
<a class="skip-link" href="#main-content">Skip to main content</a>
```

CSS:
```css
.skip-link {
  position: absolute;
  left: -9999px;
  top: 0;
  background: #ffffff;
  color: #111827;
  padding: 0.5rem 1rem;
  z-index: 100;
}
.skip-link:focus {
  left: 0;
}
```

This is a common pattern. Good.

Now let me finalize.

Let me reconsider the JS to also handle the case where clicking a link closes the menu (mobile). Not strictly required, but good UX. The requirement says clicking toggle opens/closes. It doesn't mention clicking a link. I'll leave link behavior as default (they're anchors to #ids). Actually, for a nicer experience, closing the menu when a link is clicked would be good, but not required. I'll add it as a bonus since it's harmless and improves UX. Hmm, but it might interfere if the anchors are just placeholders. Let me add it — clicking a nav link closes the menu on mobile. Actually, let me keep it simple and not over-engineer. I'll add the close-on-link-click since it's a common expectation for mobile menus. Let me include it.

Actually, let me reconsider. The requirement is precise about what the toggle does. Adding link-click-to-close is a reasonable enhancement. I'll include it but guard it so it only closes (doesn't break navigation).

Let me write the final JS:

```javascript
(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');
  var DESKTOP_MEDIA = window.matchMedia('(min-width: 768px)');

  function isOpen() {
    return toggle.getAttribute('aria-expanded') === 'true';
  }

  function setOpen(isOpenState) {
    toggle.setAttribute('aria-expanded', String(isOpenState));
  }

  function openMenu() {
    setOpen(true);
  }

  function closeMenu() {
    setOpen(false);
  }

  // Toggle open/close on click.
  toggle.addEventListener('click', function () {
    if (isOpen()) {
      closeMenu();
    } else {
      openMenu();
    }
  });

  // Escape closes the menu and returns focus to the toggle.
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' && isOpen()) {
      closeMenu();
      toggle.focus();
      event.preventDefault();
    }
  });

  // Closing the menu when a nav link is activated (mobile UX).
  nav.addEventListener('click', function (event) {
    var link = event.target.closest('a');
    if (link && isOpen()) {
      closeMenu();
    }
  });

  // Keep ARIA state consistent when the layout switches to desktop,
  // where the toggle is hidden and the nav is always visible.
  function onLayoutChange() {
    if (DESKTOP_MEDIA.matches) {
      closeMenu();
    }
  }

  DESSKTOP_MEDIA.addEventListener
    ? DESSKTOP_MEDIA.addEventListener('change', onLayoutChange)
    : DESSKTOP_MEDIA.addListener(onLayoutChange);
})();
```

The `event.target.closest('a')` — closest is well supported. Good.

For matchMedia addListener fallback — good for older browsers.

Now, when we closeMenu on layout change to desktop, aria-expanded becomes false. But the desktop CSS forces nav display flex regardless. So nav stays visible. Good. And on mobile, nav respects aria-expanded. Good.

Wait, but there's a subtle issue: when resizing from mobile (open) to desktop, onLayoutChange closes the menu (aria-expanded false). Desktop CSS shows nav. Then if resizing back to mobile, nav will be closed (display none) since aria-expanded is false. That's the correct initial state. 

Let me double-check the CSS media query boundary. "Viewport width up to 767px" = mobile. "768px and wider" = desktop. So mobile is max-width: 767px, desktop min-width: 768px. My base CSS is mobile (nav hidden, toggle visible), and `@media (min-width: 768px)` is desktop. That matches "768px and wider". Good. And "up to 767px" is everything below 768, which is the base. Good.

Now let me write the complete files.

Let me refine the CSS for a polished look.

```css
:root {
  --header-bg: #1e293b;
  --header-bg-dropdown: #0f172a;
  --header-text: #f8fafc;
  --accent: #3b82f6;
  --accent-hover: #2563eb;
  --focus: #fde047;
  --body-text: #1f2937;
  --body-bg: #ffffff;
  --heading: #111827;
}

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
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
  color: var(--body-text);
  background: var(--body-bg);
}

/* Skip link */
.skip-link {
  position: absolute;
  left: 0.5rem;
  top: -3rem;
  z-index: 200;
  padding: 0.5rem 0.75rem;
  background: #ffffff;
  color: #111827;
  border-radius: 0.375rem;
  text-decoration: none;
  transition: top 0.15s ease-in-out;
}

.skip-link:focus {
  top: 0.5rem;
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

/* Header */
.site-header {
  display: flex;
  align-items: center;
  gap: 1rem;
  padding: 0.75rem 1rem;
  background: var(--header-bg);
  color: var(--header-text);
  position: relative;
}

.site-name {
  font-weight: 700;
  font-size: 1.25rem;
  color: var(--header-text);
  text-decoration: none;
  white-space: nowrap;
}

.site-header a:hover,
.site-header a:focus-visible {
  text-decoration: underline;
}

/* Nav */
.main-nav {
  margin-left: auto;
  display: flex;
  align-items: center;
}

.primary-nav {
  list-style: none;
  display: none;
  margin: 0;
  padding: 0.375rem 0;
  background: var(--header-bg-dropdown);
  position: absolute;
  top: 100%;
  left: 0;
  right: 0;
  z-index: 30;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.25);
}

#menu-toggle[aria-expanded="true"] ~ .primary-nav {
  display: flex;
  flex-direction: column;
}

.primary-nav li {
  border-top: 1px solid rgba(255, 255, 255, 0.08);
}

.primary-nav li:first-child {
  border-top: none;
}

.primary-nav a {
  display: block;
  padding: 0.625rem 1rem;
  color: var(--header-text);
  text-decoration: none;
  min-width: 12rem;
}

.primary-nav a:hover,
.primary-nav a:focus-visible {
  background: rgba(255, 255, 255, 0.1);
  text-decoration: none;
}

/* Toggle button */
.menu-toggle {
  margin-left: auto;
  display: inline-block;
  padding: 0.5rem 0.875rem;
  font-size: 1rem;
  font-weight: 600;
  line-height: 1;
  color: #0b1020;
  background: var(--accent);
  border: none;
  border-radius: 0.375rem;
  cursor: pointer;
}

.menu-toggle:hover {
  background: var(--accent-hover);
}

.menu-toggle:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

/* Global focus-visible */
a:focus-visible,
button:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

/* Main content */
main {
  max-width: 48rem;
  margin: 0 auto;
  padding: 2rem 1rem;
}

h1 {
  color: var(--heading);
  margin-top: 0;
}

/* Desktop: 768px and wider */
@media (min-width: 768px) {
  .site-header {
    position: static;
  }

  .menu-toggle {
    display: none;
  }

  .primary-nav {
    position: static;
    display: flex !important;
    flex-direction: row;
    gap: 0.25rem;
    background: transparent;
    box-shadow: none;
  }

  .primary-nav li {
    border-top: none;
  }

  .primary-nav a {
    min-width: auto;
    padding: 0.5rem 0.75rem;
    border-radius: 0.375rem;
  }

  .primary-nav a:hover,
  .primary-nav a:focus-visible {
    background: rgba(255, 255, 255, 0.12);
  }
}
```

Wait, I have both `.main-nav` and `.menu-toggle { margin-left: auto }`. Let me reconsider the layout. The header is a flex container with the site-name link and the nav. The nav contains the toggle and the ul. To push the nav to the right, I can use margin-left: auto on the nav or on the toggle.

Let me simplify: put margin-left: auto on the toggle so it pushes to the right, keeping site-name on the left. Actually, in a header with just two flex items (site-name and nav), to push nav to the right, margin-left: auto on nav works. But the nav contains toggle + ul. At mobile, ul is hidden (display:none, absolutely positioned), so nav effectively is just the toggle. So margin-left: auto on the nav pushes the toggle to the right. Let me apply margin-left: auto to .main-nav. Then remove margin-left: auto from .menu-toggle.

Wait, but `.primary-nav` at mobile is absolutely positioned, so it's out of flow and doesn't affect the flex. So .main-nav flex contains only .menu-toggle. margin-left: auto on .main-nav pushes it right. Good.

Let me remove `.menu-toggle { margin-left: auto }` and keep `.main-nav { margin-left: auto }`. But at desktop, .main-nav contains toggle (display none) + ul (flex row). margin-left: auto pushes the row right. Good.

Hmm, actually with the toggle display:none at desktop, the nav is just the ul row. margin-left: auto pushes it right. Good.

Let me finalize without the redundant margin.

Also, I set `.site-header { position: relative }` at mobile so the absolute dropdown positions relative to it. At desktop I set position: static — but the dropdown is only relevant at mobile. At desktop the nav is static (position static) anyway. Fine. Actually the `position: static` in desktop media query is redundant since base is static, but the dropdown absolute positioning is scoped to mobile via base CSS `.primary-nav { position: absolute }`. At desktop I override to `position: static`. Good.

Let me reconsider: base `.primary-nav { position: absolute }`. At desktop media query, `.primary-nav { position: static }`. Good.

Now, the dropdown at mobile: `.primary-nav` is absolute, top: 100%, so it appears below the header. The header has position relative. Good.

Let me verify the toggle is visible at mobile and hidden at desktop. `.menu-toggle { display: inline-block }` base, `display: none` at desktop. Good. Nav list hidden at mobile (`display: none` base), shown when expanded via attribute selector, and always shown at desktop via `!important`. Good.

Now the accessibility: toggle accessible name "Menu" — the button text is "Menu". Good. aria-controls="primary-nav" points to the ul id. aria-expanded toggles. Good.

One thing: the `<nav aria-label="Main">`. The requirement says `<nav aria-label="Main">`. Good.

Let me also make sure the button's aria-expanded starts as "false" in HTML.

Let me write the final HTML:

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
    <a href="#home" class="site-name">Acme Co.</a>
    <nav class="main-nav" aria-label="Main">
      <button id="menu-toggle" class="menu-toggle" type="button" aria-controls="primary-nav" aria-expanded="false">Menu</button>
      <ul id="primary-nav" class="primary-nav">
        <li><a href="#home">Home</a></li>
        <li><a href="#about">About</a></li>
        <li><a href="#pricing">Pricing</a></li>
        <li><a href="#contact">Contact</a></li>
      </ul>
    </nav>
  </header>
  <main id="main-content">
    <h1>Welcome to Acme Co.</h1>
    <p>This page demonstrates a responsive, accessible site header built with plain HTML, CSS, and JavaScript.</p>
    <p>Resize the browser window (or run it on a device narrower than 768px) to see the hamburger menu toggle. Click <strong>Menu</strong> to reveal the navigation links, then press <kbd>Escape</kbd> to close it and return focus to the toggle.</p>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

I added `type="button"` to the button to prevent form submission issues. Good practice.

Now let me double check contrast for the menu-toggle text. Button bg #3b82f6 (blue), text #0b1020 (very dark). 
#3b82f6 = rgb(59, 130, 246).
R: 59/255 = 0.23137 -> ((0.23137+0.055)/1.055)^2.4 = (0.27144)^2.4
ln(0.27144) = -1.30407, ×2.4 = -3.12977, e^ = 0.04376
G: 130/255 = 0.50980 -> ((0.50980+0.055)/1.055)^2.4 = (0.53536)^2.4
ln(0.53536) = -0.62493, ×2.4 = -1.49983, e^ = 0.22329
B: 246/255 = 0.96471 -> ((0.96471+0.055)/1.055)^2.4 = (0.96655)^2.4
ln(0.96655) = -0.03403, ×2.4 = -0.08168, e^ = 0.92159
L = 0.2126×0.04376 + 0.7152×0.22329 + 0.0722×0.92159
= 0.009304 + 0.159706 + 0.066540
= 0.235550

Text #0b1020 = rgb(11, 16, 32):
R: 11/255 = 0.04314 -> <= 0.03928? No, 0.04314 > 0.03928. ((0.04314+0.055)/1.055)^2.4 = (0.09302)^2.4
ln(0.09302) = -2.37518, ×2.4 = -5.70043, e^ = 0.003345
G: 16/255 = 0.06275 -> ((0.06275+0.055)/1.055)^2.4 = (0.11161)^2.4
ln(0.11161) = -2.19296, ×2.4 = -5.26310, e^ = 0.005185
B: 32/255 = 0.12549 -> ((0.12549+0.055)/1.055)^2.4 = (0.17108)^2.4
ln(0.17108) = -1.76554, ×2.4 = -4.23730, e^ = 0.014455
L = 0.2126×0.003345 + 0.7152×0.005185 + 0.0722×0.014455
= 0.000711 + 0.003708 + 0.001044
= 0.005463

Contrast = (0.235550 + 0.05)/(0.005463 + 0.05) = 0.285550 / 0.055463 = 5.148

About 5.1:1, passes AA for normal text (requires 4.5:1). Good.

Header text #f8fafc on #1e293b: near white on dark slate, very high contrast. Good.

Links in nav #f8fafc on #0f172a (dropdown) — high contrast. Good.

Skip link: #111827 on #ffffff — high contrast. Good.

Focus outline #fde047 (yellow) on dark header — visible. On white main bg, also visible. Good.

h1 #111827 on white — high contrast. Good.

Everything looks accessible.

Let me reconsider the `:focus-visible` on `a` and `button` globally — this applies focus outlines to all links and buttons. That's fine and good for accessibility. But it might override the skip-link's own focus style? The skip-link has `outline: 3px solid var(--focus)` in `.skip-link:focus`. The global `a:focus-visible` also sets outline. Since skip-link uses `:focus` (not `:focus-visible`), and it's more specific? `.skip-link:focus` specificity = 10 (class) + 0 (pseudo-class focus) = 11. Global `a:focus-visible` = element (1) + pseudo (1) = 2. So `.skip-link:focus` wins. But actually both set the same outline color, so no conflict. Fine.

Actually, wait — should I worry that `:focus-visible` won't trigger on mouse click? That's the intended behavior — focus-visible only shows for keyboard. Good.

Let me reconsider one thing about the dropdown and the `~` sibling selector. The button and ul are both children of `.main-nav`. So `#menu-toggle ~ .primary-nav` works as they're siblings. Yes.

But note: the site-name `<a>` comes before the nav. The selector `#menu-toggle[aria-expanded="true"] ~ .primary-nav` — the `~` selects subsequent siblings of #menu-toggle. .primary-nav comes after #menu-toggle within .main-nav. Yes, it's a following sibling. Good.

Now let me also double check: when the menu is open on mobile and I click a link, JS closes it (sets aria-expanded false), then the anchor navigates to #home. Since it's the same page anchor, the page might not scroll if already there. That's fine for demo. The menu closes. Good.

Hmm, but there's a subtle timing issue: the click handler on nav closes the menu (aria-expanded false -> display none), but the navigation to #home still happens. The menu closing is instantaneous via CSS. Should be fine.

Let me also make sure that pressing Escape when focus is on a link inside the menu works. The document keydown listener checks isOpen() and closes + focuses toggle. Good. Even if focus is on a link, Escape closes and moves focus to toggle. Good.

Now, one concern: when the menu is open and focus is on a link, and user presses Escape, we close the menu and focus the toggle. But the CSS `display: none` on the nav removes the links from the accessibility tree. Focus moves to toggle. Good.

Let me also consider: should Escape also work when the menu is closed? No, only when open. Correct.

I think the implementation is solid. Let me also verify there are no issues with the `DESKTOP_MEDIA.addEventListener` fallback. matchMedia returns a MediaQueryList which has addEventListener in modern browsers and addListener in older Safari. I handle both. Good.

Let me reconsider whether resetting aria-expanded on entering desktop could cause any flash. When at desktop, nav always visible via !important. Setting aria-expanded false has no visual effect at desktop. When resizing to mobile, nav respects aria-expanded (false -> hidden). So no flash. Good.

Actually, wait. There's a potential issue: when the user is on desktop and the nav is visible, then resizes down to mobile. The onLayoutChange fires when exiting desktop (DESKTOP_MEDIA.matches becomes false). In that case, I only close the menu when entering desktop, not when leaving. So when leaving desktop to mobile, aria-expanded retains its value. If it was "false" (which it is, because we set it false upon entering desktop), then on mobile the nav is closed. Good. If somehow it was "true" on desktop (e.g., user opened on mobile, then resized to desktop — onLayoutChange sets it false). So it's always false when on desktop. Good. So entering mobile always shows closed nav. 

Wait, but what if user opens menu on mobile (aria-expanded true), then resizes to desktop. onLayoutChange fires (now desktop matches), sets aria-expanded false. Nav still visible via !important. Good. Then resizes back to mobile. onLayoutChange fires (desktop no longer matches) — but my handler only does something when DESSKTOP_MEDIA.matches is true. So it does nothing. aria-expanded is still false (set earlier). Nav closed on mobile. Correct initial state. 

Now let me finalize all files.

Actually, let me reconsider the mobile nav positioning and the `min-width: 12rem` on links. That's fine for touch targets. Good.

Let me also add `min-height`/touch target sizes. WCAG 2.5.5 Target Size (Minimum) is Level AAA, and 2.5.8 Target Size (Minimum) is Level AA (introduced in WCAG 2.2). The requirement says WCAG 2 A/AA. 2.5.8 AA requires 44×44 CSS px target size. My toggle is 0.875rem padding, roughly... let me make sure it's at least 44px. The toggle padding 0.5rem top/bottom = 8px each, plus font height ~16px, total ~32px height. That might be under 44px. Let me increase padding to ensure 44px min. Let me set padding: 0.625rem 0.875rem and min-height: 2.75rem (44px). Actually 0.625rem = 10px top+bottom = 20px, + line height 1.25rem (20px) = 40px. Still under. Let me use padding 0.75rem 0.875rem and line-height normal. 0.75rem×2 = 24px + ~20px = 44px. Good. Let me set the toggle with min-height: 44px and padding to ensure it. Actually, let me just set padding: 0.625rem 0.875rem and font-size 1rem, and min-height: 44px. With min-height: 44px it's guaranteed. Let me add min-height: 2.75rem.

Similarly, nav links: padding 0.625rem 1rem vertically + line height ~20px = ~30px. Under 44px. Let me increase. For AA 2.5.8, links need 44×44. Let me set link padding to make them at least 44px tall. padding: 0.75rem 1rem gives 24px + ~20px line = 44px. Let me use that. And min-width 12rem is fine for width.

Actually, to be safe and simple, let me set a min-height on the link area. Let me set `.primary-nav a { min-height: 2.75rem; display: flex; align-items: center; }`. That guarantees 44px. Good.

Hmm, but using flex with align-items center on the link. Let me do that. Actually simpler: set padding and min-height. Let me use:
```css
.primary-nav a {
  display: flex;
  align-items: center;
  min-height: 2.75rem;
  padding: 0 1rem;
  ...
}
```
That gives 44px height. Good.

For desktop, the nav links in a row — they should also be at least 44px tall for AA. Let me set min-height there too. Actually, in a nav row, the links inherit the row height from the tallest item. The header has padding, so the row might be taller than 44px. Let me ensure the header is at least 44px + padding. Header padding 0.75rem top/bottom = 24px. Content area needs to be at least 44px for the links. So header total ~ 24 + 44 = 68px. That's fine, links will be 44px+ within. Good.

But the toggle at mobile — with min-height 44px, good.

Let me also double-check: does the desktop nav row have links that are at least 44px? The header height at desktop: padding 24px + link line height. If links have no explicit min-height, they'd be ~20px + padding. Let me add min-height to desktop links too, or rely on header. To be safe, let me add min-height

Time is up. Stop thinking and write the final answer now.