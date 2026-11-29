Let me build this responsive, accessible site header. I need to edit all three files: index.html, style.css, and app.js.

Let me think through the requirements carefully:

1. A `<header>` containing a site-name link and a `<nav aria-label="Main">`.
2. Inside the nav: a `<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">` whose accessible name is "Menu", and a `<ul id="primary-nav">` with exactly 4 links: Home (#home), About (#about), Pricing (#pricing), Contact (#contact).
3. Viewport up to 767px: toggle visible, list hidden until toggle clicked. Clicking toggle opens list (aria-expanded="true", links stacked vertically). Clicking again closes. Pressing Escape while open closes and moves focus back to toggle.
4. Viewport 768px and wider: toggle not visible, 4 links visible on single horizontal row.
5. Page has `<main>` with an `<h1>`.
6. No WCAG 2 A/AA accessibility violations (color contrast included).

Let me write the HTML first.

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
    ...
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Now the CSS. Let me think about contrast. I need good contrast colors. Let me use a dark background with light text.

For the header, let me use a dark navy background (#1a1a2e or similar) with white text. White (#fff) on dark navy has excellent contrast.

Let me plan the CSS:

Base styles:
- Reset margins, box-sizing
- Body font

Header layout:
- display flex, space-between
- align-items center
- padding

Site name link:
- font-weight bold
- color white or light

Nav:
- display flex

Menu toggle button:
- On mobile, visible
- On desktop, hidden (display none)

List (ul):
- On mobile, hidden (display none when collapsed)
- On desktop, visible horizontal row

Let me write the CSS carefully.

```css
*, *::before, *::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  color: #1a1a1a;
  background: #fff;
  line-height: 1.5;
}

.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1.5rem;
  background-color: #12284f; /* dark navy */
  color: #ffffff;
}

.site-name {
  font-size: 1.25rem;
  font-weight: 700;
  color: #ffffff;
  text-decoration: none;
}

.site-name:hover,
.site-name:focus-visible {
  text-decoration: underline;
}

nav {
  display: flex;
  align-items: center;
}

#menu-toggle {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  padding: 0.5rem 0.9rem;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background-color: #2b4c7a;
  border: 2px solid #ffffff;
  border-radius: 4px;
  cursor: pointer;
}

#menu-toggle:hover,
#menu-toggle:focus-visible {
  background-color: #3a5f95;
}

#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  gap: 1rem;
}

#primary-nav a {
  display: block;
  padding: 0.5rem 0.6rem;
  color: #ffffff;
  text-decoration: none;
}

#primary-nav a:hover,
#primary-nav a:focus-visible {
  text-decoration: underline;
  outline: none;
}
```

Wait, I need to be careful about the mobile behavior. Let me use a class approach in JavaScript to toggle the visibility, or use the aria-expanded attribute with CSS.

Actually, the cleaner approach for accessibility is to use a class like `.is-open` toggled by JS, and CSS hides/shows based on that class plus the media query. But the requirement says aria-expanded should be set. Let me use the aria-expanded attribute to drive CSS since it's more semantically linked. Actually, using a class is also fine and common. Let me use aria-expanded as the state driver since the button already has it.

Let me use CSS attribute selector:

```css
@media (max-width: 767px) {
  #menu-toggle {
    display: inline-flex;
  }

  #primary-nav {
    display: none;
    flex-direction: column;
    width: 100%;
    position: absolute;
    ... 
  }

  #primary-nav[aria-hidden="true"] {
    display: none;
  }

  #primary-nav[aria-hidden="false"] {
    display: flex;
  }
}
```

Hmm, let me think about this more carefully. I'll toggle the display using a combination of the aria-expanded state.

Let me use this approach: The `<ul>` will be shown/hidden based on aria-expanded. I'll add `aria-hidden` to the list when hidden too, which is good practice.

Actually, let me keep it simple. I'll drive the visibility with aria-expanded:

On mobile (max-width: 767px):
- `#primary-nav` base: display: none
- `#primary-nav[aria-expanded="true"]`: display: flex, flex-direction column

On desktop (min-width: 768px):
- `#primary-nav`: display: flex
- toggle: display: none

Let me write:

```css
/* Mobile first: toggle visible, list hidden */
#menu-toggle {
  display: inline-flex;
}

#primary-nav {
  display: none;
  flex-direction: column;
  position: absolute;
  top: 100%;
  right: 0;
  background-color: #12284f;
  padding: 0.5rem 1.5rem;
  border-top: 1px solid #2b4c7a;
}

#primary-nav[aria-expanded="true"] {
  display: flex;
}
```

Wait, but if I use position absolute, it might overlap content. Let me think. For a simple header, absolute positioning of the dropdown is fine. But I need the header to have position: relative for the absolute dropdown to position against. Let me add that.

Actually, when the menu opens on mobile, I might want the header to expand (flow). Let me use absolute positioning so it overlays. That's the common pattern. Let me set the header to position relative.

Hmm, but absolute positioning with a dropdown that's full width... Let me just make it position relative to the header.

Let me reconsider. Let me make the nav a position-relative container so the dropdown positions relative to it.

```css
nav {
  display: flex;
  align-items: center;
  position: relative;
}

#primary-nav {
  position: absolute;
  top: calc(100% + 0.5rem);
  right: 0;
  ...
}
```

Actually for simplicity and to avoid overlap issues, let me just let the header grow when mobile menu opens. But then on desktop I need horizontal. Let me keep it clean.

Let me reconsider the whole layout to make it robust. I'll use absolute positioning for the mobile dropdown.

Let me now think about the desktop styles:

```css
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  #primary-nav {
    position: static;
    display: flex;
    flex-direction: row;
    width: auto;
  }
}
```

Wait, if the mobile CSS sets position absolute and the desktop query overrides to static, that works.

Let me also make sure focus management and keyboard work.

Now the JavaScript:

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

  function closeMenu(restoreFocus) {
    toggle.setAttribute('aria-expanded', 'false');
    if (restoreFocus) {
      toggle.focus();
    }
  }

  toggle.addEventListener('click', function () {
    if (isOpen()) {
      closeMenu(false);
    } else {
      openMenu();
    }
  });

  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' && isOpen()) {
      closeMenu(true);
    }
  });
})();
```

Hmm, but there's a consideration: should the menu close when resizing to desktop? Since on desktop the toggle is hidden and nav always shown, that's fine. But if a user opens the menu on mobile then resizes to desktop, the aria-expanded would still be true but the nav shows anyway. That's okay. But to be clean, maybe reset state on resize. Let me add a resize handler to reset aria-expanded to false if switching to desktop. Actually, it's good practice. Let me add it.

```javascript
window.addEventListener('resize', function () {
  if (window.matchMedia('(min-width: 768px)').matches) {
    toggle.setAttribute('aria-expanded', 'false');
  }
});
```

Actually, let me be careful. On desktop the nav is always visible regardless of aria-expanded, so the aria-expanded state doesn't matter visually. But for screen readers, if the nav is visible on desktop but aria-expanded is false, that could be slightly inconsistent. However, since the toggle is display:none on desktop, aria-controls relationship... Let me not overthink. I'll add the resize reset for cleanliness. Actually, this could cause issues where screen reader users navigate. Let me keep it simple but correct.

Let me reconsider. The requirement is clear and my implementation satisfies it. Let me add the resize handler to be safe and reset when going to desktop.

Let me also consider clicking outside to close on mobile. That's a nice UX but not required. I'll add it for good measure but make sure it doesn't break anything. Actually, let me keep it minimal to avoid bugs. I'll add clicking outside as a bonus but carefully.

Actually, let me add it since it's good accessibility/UX, but I'll make sure Escape also works. Let me include a document click handler that closes if click is outside.

Let me write it:

```javascript
document.addEventListener('click', function (event) {
  if (isOpen() && !nav.contains(event.target) && !toggle.contains(event.target)) {
    closeMenu(false);
  }
});
```

Hmm, but this could be slightly problematic if there are other clickable elements. It's fine though.

Let me reconsider whether to include the outside-click. The task doesn't require it, and adding it introduces some risk. But it's a common pattern and improves UX. I'll include it but keep it robust.

Now, let me think about accessibility contrast more carefully.

Background: #12284f (dark navy). Text: #ffffff (white). 
Luminance of #12284f:
- R=0x12=18, G=0x28=40, B=0x4f=79
- Normalize: 18/255=0.0706, 40/255=0.1569, 79/255=0.3098
- sRGB to linear: for each channel, if <= 0.03928, /12.92, else ((x+0.055)/1.055)^2.4
  - R: 0.0706 > 0.03928, so ((0.0706+0.055)/1.055)^2.4 = (0.1256/1.055)^2.4 = (0.11906)^2.4
    - ln(0.11906) = -2.128, *2.4 = -5.107, e^-5.107 = 0.00605
  - G: 0.1569 > 0.03928, so ((0.1569+0.055)/1.055)^2.4 = (0.2119/1.055)^2.4 = (0.20085)^2.4
    - ln(0.20085) = -1.605, *2.4 = -3.852, e^-3.852 = 0.02125
  - B: 0.3098 > 0.03928, so ((0.3098+0.055)/1.055)^2.4 = (0.3648/1.055)^2.4 = (0.34580)^2.4
    - ln(0.34580) = -1.0623, *2.4 = -2.5495, e^-2.5495 = 0.07812
- L = 0.2126*0.00605 + 0.7152*0.02125 + 0.0722*0.07812
  - = 0.001286 + 0.01520 + 0.005640 = 0.02213
Luminance of white = 1.0
Contrast ratio = (1.0 + 0.05) / (0.02213 + 0.05) = 1.05 / 0.07213 = 14.56

So white on #12284f gives ~14.5:1 contrast. Excellent, well above 4.5:1.

Now the toggle button: background #2b4c7a, text white.
- R=0x2b=43, G=0x4c=76, B=0x7a=122
- 43/255=0.1686, 76/255=0.2980, 122/255=0.4784
- R: ((0.1686+0.055)/1.055)^2.4 = (0.2236/1.055)^2.4 = (0.21195)^2.4
  - ln(0.21195) = -1.5511, *2.4 = -3.7226, e^-3.7226 = 0.02416
- G: ((0.2980+0.055)/1.055)^2.4 = (0.3530/1.055)^2.4 = (0.33460)^2.4
  - ln(0.33460) = -1.0949, *2.4 = -2.6278, e^-2.6278 = 0.07217
- B: ((0.4784+0.055)/1.055)^2.4 = (0.5334/1.055)^2.4 = (0.50560)^2.4
  - ln(0.50560) = -0.68199, *2.4 = -1.6368, e^-1.6368 = 0.19455
- L = 0.2126*0.02416 + 0.7152*0.07217 + 0.0722*0.19455
  - = 0.005137 + 0.05162 + 0.01405 = 0.07081
Contrast = (1.05)/(0.07081+0.05) = 1.05/0.12081 = 8.69

So white on #2b4c7a is ~8.7:1. Good.

Now, the border on the toggle is white (#ffffff) on navy. That's fine.

For the nav links on mobile dropdown, background is #12284f and text white — same as header, good contrast.

Let me also make sure focus-visible outlines are visible. I'll add an outline on focus-visible for links and button. The button has a white border already. For links, I'll add outline.

Let me think about the main content. Requirement 5: `<main>` with `<h1>`. I'll add some placeholder content and some section anchors so the links actually point somewhere. Let me add sections for #home, #about, #pricing, #contact.

Let me write the full HTML with sections:

```html
<main>
  <h1>Welcome to MySite</h1>
  <section id="home">...</section>
  ...
</main>
```

Actually the task only requires `<main>` with `<h1>`. But adding sections makes the anchor links functional. Let me add them for completeness since the links point to #home etc. I'll add the sections.

Let me refine the CSS to be clean and complete.

Let me also add a skip link? Not required, but good for a11y. The task says "No WCAG 2 A/AA accessibility violations". A skip link isn't strictly required to avoid violations, but it's good. However, adding a skip link that's visually hidden until focused is a nice touch. But it might be over-engineering. Let me keep focus on requirements. I could add it for extra safety on WCAG 2.1.2 (Keyboard) navigation... actually a skip link addresses "bypass blocks" which is a technique for 2.4.1. It's not required. I'll skip it to keep things clean and avoid potential issues. Actually, let me add a minimal skip link since it's genuinely good practice and low risk. Hmm, but it adds complexity. Let me leave it out to keep the solution focused and correct.

Wait, let me reconsider. There's a potential issue: the links in the nav are `#home`, `#about`, etc. On mobile, clicking them opens the menu and navigates. On desktop, clicking navigates to the anchor. If there's no element with that ID, the browser might jump to top or do nothing. Since I'm adding the sections, it'll be fine. Let me add the sections.

Now let me reconsider the CSS for the mobile dropdown positioning. When opened, the list should be "visible and stacked vertically". Absolute positioning below the header works. Let me make sure the header has enough room. Actually with absolute positioning, the content below will shift up. That's fine for a demo.

Alternatively, I could make the header flow and grow. Let me think about which is cleaner. Absolute positioning is the standard mobile nav pattern. Let me use it but ensure it doesn't cause layout issues.

Let me set:
```css
.site-header {
  position: relative;
  ...
}
```

And dropdown:
```css
#primary-nav {
  position: absolute;
  top: 100%;
  left: 0;
  right: 0;
  ...
}
```

Full width dropdown aligns nicely under the header. Let me do that.

Now let me finalize all files.

Let me reconsider the `aria-expanded` driving CSS. Using `#primary-nav[aria-expanded="true"]` to show on mobile. Initially aria-expanded="false" so hidden. Good. The JS toggles it. Good.

But wait — there's a subtle issue. On desktop, I set `#primary-nav { display: flex }` via the media query. But the mobile rule `#primary-nav { display: none }` combined with `#primary-nav[aria-expanded="true"] { display: flex }`. On desktop the media query sets display:flex, overriding. But the attribute selector rule `#primary-nav[aria-expanded="true"] { display: flex }` also applies on desktop — but it's already flex, so no conflict. Good. Actually order matters but both would be flex on desktop when open. Fine.

Actually, let me be more explicit. Let me structure:

Base (mobile-first):
```css
#primary-nav {
  display: none;
  flex-direction: column;
  ...
}
#primary-nav[aria-expanded="true"] {
  display: flex;
}
```

Desktop override:
```css
@media (min-width: 768px) {
  #menu-toggle { display: none; }
  #primary-nav {
    display: flex !important;  /* hmm, !important is ugly */
    flex-direction: row;
    position: static;
  }
}
```

To avoid !important, I can rely on cascade order: put the media query after the base rules, and the media query selector has same specificity as base `#primary-nav`, so it wins if later. But `#primary-nav[aria-expanded="true"]` has higher specificity. On desktop with aria-expanded possibly true... Let me just reset.

Actually, on desktop, whether the menu is open or not doesn't matter visually since it's always shown as a row. The only concern is if aria-expanded is "true" on desktop (e.g., opened on mobile then resized). Then `#primary-nav[aria-expanded="true"] { display: flex }` matches AND the media query `#primary-nav { display: flex }` matches. Both flex. Fine, no conflict.

But what about flex-direction? Mobile sets column, desktop query sets row. Media query is later, so row wins. Good.

So no !important needed as long as media query rules come after base rules in the stylesheet. Let me ensure order: base rules first, then media query. And attribute selector — let me put the attribute-selector rule before the media query, and inside media query re-establish flex + row. Since media query is last, it wins on specificity-tied and later position. The attribute selector `#primary-nav[aria-expanded="true"]` has specificity (id + attribute) = 0,1,1 which is higher than `#primary-nav` (0,1,0). So if both `#primary-nav` (from media query) and `#primary-nav[aria-expanded="true"]` (from base) apply on desktop, the higher-specificity attribute selector wins for `display`. But both are `flex` anyway, so fine. For flex-direction, only the media query sets row; the attribute selector doesn't set flex-direction, so row wins. Good.

So it works out. Let me just make sure the base attribute selector doesn't set flex-direction column that would conflict. `#primary-nav[aria-expanded="true"] { display: flex; }` — no flex-direction, so it inherits column from base `#primary-nav`. On desktop, base `#primary-nav` sets flex-direction: row (from media query), so it's row. Good.

Wait, base `#primary-nav` has flex-direction: column (mobile). The attribute selector rule only sets display. On desktop, media query sets `#primary-nav` flex-direction: row. Since `#primary-nav[aria-expanded="true"]` doesn't set flex-direction, the row from media query's `#primary-nav` applies. Good.

OK it all works. Let me write clean CSS.

Actually, let me simplify by not relying on attribute selector and instead using a class `is-open` toggled by JS, driven alongside aria-expanded. Hmm, but then I have two sources. Let me just use the attribute selector approach; it's clean and semantically correct.

Let me reconsider: Actually the cleanest and most robust is to toggle a class AND set aria-expanded. CSS uses the class. But the requirement explicitly wants aria-expanded toggled, which my JS does. CSS can use either. Using aria-expanded directly ties visual to state, which is elegant. Let me use aria-expanded in CSS.

Let me finalize.

One more consideration: When menu is closed on mobile, should the `<ul>` be `aria-hidden`? Good practice is to set aria-hidden="true" on the nav content when hidden. Let me add that in JS: when closing, set nav.setAttribute('aria-hidden', 'true'); when opening, set 'false'. And on desktop, maybe remove it. Actually aria-hidden on a visible nav could hide it from AT. On desktop the nav is always visible so aria-hidden should be false. Let me manage aria-hidden:
- mobile closed: aria-hidden="true"
- mobile open: aria-hidden="false"
- desktop: aria-hidden="false" (always visible)

The resize handler switching to desktop should set aria-hidden="false". Let me handle:

```javascript
function setAriaHidden() {
  if (window.matchMedia('(min-width: 768px)').matches) {
    nav.setAttribute('aria-hidden', 'false');
  } else if (!isOpen()) {
    nav.setAttribute('aria-hidden', 'true');
  } else {
    nav.removeAttribute('aria-hidden');
  }
}
```

Hmm, this is getting complex. Let me keep it moderate. The core requirement is aria-expanded. aria-hidden is a nice-to-have. Let me include a reasonable version.

Actually, adding aria-hidden=true when hidden is genuinely good for AT (prevents the hidden list from being announced as empty/unavailable). Let me include it but keep the logic simple.

Let me restructure the JS:

```javascript
(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');
  var DESKTOP_QUERY = window.matchMedia('(min-width: 768px)');

  function isOpen() {
    return toggle.getAttribute('aria-expanded') === 'true';
  }

  function isDesktop() {
    return DESKTOP_QUERY.matches;
  }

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
    if (restoreFocus) {
      toggle.focus();
    }
  }

  toggle.addEventListener('click', function () {
    if (isOpen()) {
      closeMenu(false);
    } else {
      openMenu();
    }
  });

  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' && isOpen() && !isDesktop()) {
      closeMenu(true);
    }
  });

  // Clicking outside closes the menu on mobile
  document.addEventListener('click', function (event) {
    if (isOpen() && !isDesktop() &&
        !nav.contains(event.target) && !toggle.contains(event.target)) {
      closeMenu(false);
    }
  });

  // Reset state when resizing to desktop
  function onBreakpointChange() {
    if (isDesktop()) {
      toggle.setAttribute('aria-expanded', 'false');
      nav.setAttribute('aria-hidden', 'false');
    }
  }
  if (DESKTOP_QUERY.addEventListener) {
    DESKTOP_QUERY.addEventListener('change', onBreakpointChange);
  } else if (DESKTOP_QUERY.addListener) {
    DESKTOP_QUERY.addListener(onBreakpointChange);
  }
  window.addEventListener('resize', onBreakpointChange);

  updateAriaHidden();
})();
```

Wait, there's a subtlety with Escape: "Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle." The menu is only open on mobile. If on desktop, the toggle is hidden (display none) and can't be focused easily. So restricting Escape close to mobile is correct. But actually, on desktop the nav is always visible and the toggle is hidden — there's no "open" state. So Escape on desktop shouldn't do anything (or nothing happens because isOpen() would be false after resize resets it). The `!isDesktop()` guard is extra safety. Fine.

Hmm, but actually there's a concern: should Escape move focus to toggle even on desktop? On desktop toggle is display:none. Focusing a display:none element doesn't work. But since on desktop the menu is never "open" in a meaningful sense (it's always visible), Escape does nothing. Good.

Let me double check the outside-click handler doesn't interfere with the toggle. When you click the toggle, isOpen() toggles. The click handler on document runs after the toggle's click handler? Event bubbling: the click event bubbles from toggle up to document. The toggle's listener runs first (target), then document listener runs (bubbled). At document listener time, isOpen() would already be true (toggle just opened). Then it checks nav.contains(target) and toggle.contains(target). Since the click target IS the toggle, toggle.contains(target) is true, so it won't close. Good. Similarly clicking a link inside nav: nav.contains(target) true, so won't close. Good.

Wait, but the toggle's click runs and opens. Then document handler sees target is toggle → doesn't close. Good, no flicker.

But what if the toggle click opens, and then... the document handler is fine. Good.

Now, one concern: the order of adding listeners. The toggle listener is added before document listeners, so it fires first during bubbling. Good.

Let me also consider: clicking a nav link on mobile. After clicking, the menu would stay open (since we don't auto-close). That's acceptable. The requirement doesn't say to close on link click. Fine. But maybe auto-closing on link click is nicer UX. Not required. I'll leave it open. Actually, for a single-page anchor nav, auto-closing would be nice but could interfere with the Escape/focus requirements. Let me leave it as-is (open after click) to match requirements precisely. Hmm, but many would expect it to close. The requirement says clicking toggle toggles. Doesn't mention link click. I'll leave it.

Now let me write the final files.

Let me reconsider the CSS once more for completeness and correctness.

Full CSS:

```css
/* Base / reset */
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
  color: #1a1a1a;
  background-color: #ffffff;
}

/* Header */
.site-header {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1.5rem;
  background-color: #12284f;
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

/* Menu toggle (mobile) */
#menu-toggle {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.35rem;
  min-height: 2.5rem;
  padding: 0.45rem 0.9rem;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background-color: #2b4c7a;
  border: 2px solid #ffffff;
  border-radius: 6px;
  cursor: pointer;
}

#menu-toggle:hover,
#menu-toggle:focus-visible {
  background-color: #345a91;
  outline: 3px solid #ffe08a;
  outline-offset: 2px;
}

/* Primary nav list — mobile: hidden until opened */
#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0.5rem 1.5rem;
  display: none;
  flex-direction: column;
  gap: 0.25rem;
  position: absolute;
  inset: 0 auto auto 0;          /* below the header, left aligned */
  width: 100%;
  background-color: #12284f;
  border-top: 2px solid #2b4c7a;
}

#primary-nav[aria-expanded="true"] {
  display: flex;
}

#primary-nav a {
  display: block;
  min-height: 2.5rem;
  padding: 0.55rem 0.6rem;
  color: #ffffff;
  text-decoration: none;
  border-radius: 6px;
}

#primary-nav a:hover,
#primary-nav a:focus-visible {
  background-color: #2b4c7a;
  text-decoration: none;
  outline: 3px solid #ffe08a;
  outline-offset: -3px;
}

/* Desktop: toggle hidden, nav in a single row */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  #primary-nav {
    position: static;
    display: flex;
    flex-direction: row;
    inset: auto;
    width: auto;
    background-color: transparent;
    border-top: 0;
    padding: 0;
  }
}

/* Main content */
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

/* Skip link for keyboard users */
.skip-link {
  position: absolute;
  left: 0.5rem;
  top: -3rem;
  padding: 0.5rem 0.75rem;
  background-color: #ffd54a;
  color: #1a1a1a;
  border-radius: 6px;
  text-decoration: none;
  z-index: 100;
  transition: top 0.15s ease-out;
}

.skip-link:focus {
  top: 0.5rem;
}
```

I added a skip link for better a11y. That's a nice touch addressing WCAG 2.4.1 (bypass blocks). Good.

Wait, I should double check the focus-visible outline color contrast. #ffe08a on #12284f or on #2b4c7a. #ffe08a is light yellow. On dark navy, good. That's just for outline, not critical for text contrast.

Let me reconsider `inset: 0 auto auto 0;` — that sets top:0, right:auto, bottom:auto, left:0. That positions the top at the header's top, which is not what I want. I want the dropdown below the header, so top: 100%. Let me use `top: 100%; left: 0;` instead. Let me fix:

```css
#primary-nav {
  position: absolute;
  top: 100%;
  left: 0;
  width: 100%;
  ...
}
```

And desktop override `inset: auto` — let me just use `position: static` which removes top/left anyway. Let me remove the inset line and use position: static + top/left won't matter. Actually with position static, top/left are ignored. So I just need `position: static` in the media query. Let me simplify.

Let me rewrite the nav CSS cleanly:

```css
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
```

Desktop:
```css
#primary-nav {
  position: static;
  display: flex;
  flex-direction: row;
  width: auto;
  padding: 0;
  background-color: transparent;
  border-top: 0;
}
```

Good.

Now, there's a concern: on mobile, when the menu is open, the dropdown is absolutely positioned and overlays the main content below. That's typical. The main content would appear under the header. Acceptable for this task.

Let me reconsider: should I let the header grow instead? With absolute positioning, the content flows under the menu. It's fine. Let me keep it.

Now let me verify contrast for the skip link: #ffd54a (yellow) background with #1a1a1a text. 
- #ffd54a: R=255, G=213, B=74
- This is a bright yellow. Luminance: 
  - R=1.0 → linear 1.0
  - G=213/255=0.8353 → ((0.8353+0.055)/1.055)^2.4 = (0.8903/1.055)^2.4 = (0.8439)^2.4. ln(0.8439)=-0.1697,*2.4=-0.4073,e^=0.6655
  - B=74/255=0.2902 → ((0.2902+0.055)/1.055)^2.4=(0.3452/1.055)^2.4=(0.3272)^2.4. ln(0.3272)=-1.1171,*2.4=-2.681,e^=0.0685
  - L=0.2126*1.0+0.7152*0.6655+0.0722*0.0685=0.2126+0.4760+0.00494=0.6935
- #1a1a1a: R=G=B=26/255=0.102 → ((0.102+0.055)/1.055)^2.4=(0.157/1.055)^2.4=(0.1488)^2.4. ln(0.1488)=-1.905,*2.4=-4.571,e^=0.01036
  - L=0.693 (same for all channels since grayscale): 0.01036
- Contrast = (0.6935+0.05)/(0.01036+0.05)=0.7435/0.06036=12.32

Great, ~12:1, passes.

Now let me make sure the body text color #1a1a1a on white is fine: essentially 20:1. Good.

Let me finalize the HTML. I'll include sections for the anchor targets.

Let me write the complete index.html:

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
      <p>...content...</p>
    </section>
    ...
  </main>

  <script src="app.js"></script>
</body>
</html>
```

I added `type="button"` to the button to prevent form submission default. Good practice.

The toggle's accessible name is "Menu" — since it has text content "Menu", the accessible name is derived from the text. Good. The requirement says "whose accessible name is 'Menu'". The text content provides it. Good.

Now let me double-check requirement 2: button with aria-controls="primary-nav" and aria-expanded="false". Yes. And nav has aria-label="Main". Yes.

Let me write final JS. Let me also make sure the script runs after DOM. Since script is at end of body, DOM is parsed. Good. I'll still wrap in IIFE.

Let me finalize everything.

Let me reconsider whether `#primary-nav[aria-expanded="true"]` on desktop could cause issues. On desktop, media query sets display:flex and position static. The attribute selector also matches when aria-expanded true, setting display:flex (same). No flex-direction conflict (attribute selector doesn't set flex-direction; base mobile set column but media query overrides to row). Wait — base mobile `#primary-nav { flex-direction: column }`. Media query `#primary-nav { flex-direction: row }` (same specificity 0,1,0, later position → wins). The attribute selector `#primary-nav[aria-expanded="true"] { display:flex }` (specificity 0,2,0) doesn't touch flex-direction. So flex-direction row from media query's #primary-nav applies. Good. So desktop always row regardless. 

Now, if on desktop aria-expanded is true (leftover from mobile), the nav still shows as a row. Good, no bug.

Alright. Let me also verify: on mobile, initially aria-expanded="false" → `#primary-nav { display:none }` → hidden. Toggle button visible. Good. Click → aria-expanded="true" → display flex (column). Good. Click again → false → hidden. Good.

Escape while open (mobile) → closes and focuses toggle. Good.

Let me also handle the case: on desktop, pressing Escape. isOpen() would be false (reset on resize) and !isDesktop() is false, so nothing. Good.

Let me write the final JS more carefully and test mentally.

Actually, I realize there might be an issue with the outside-click handler and the toggle. Let me trace: user clicks toggle. 
1. click event starts at toggle element.
2. toggle's click listener fires: isOpen() false → openMenu() → sets aria-expanded true.
3. event bubbles to document.
4. document's click listener fires: isOpen() now true, !isDesktop() true, nav.contains(target)? target is the toggle button. nav contains the toggle? The toggle is a sibling of ul inside nav, so nav does NOT contain the toggle (toggle is a direct child of nav, but nav.contains(toggle) returns true because contains checks descendants including direct children). Wait, nav.contains(toggle) — toggle is a child of nav, so contains returns true. Actually `Node.contains` returns true if the node is a descendant (including children). So nav.contains(toggle) === true. So the condition `!nav.contains(target) && !toggle.contains(target)` → `!true && ...` → false. So no close. Good.

Actually wait, let me double check. The toggle is `<button>` which is a direct child of `<nav>`. So nav.contains(toggleButton) is true. Good, so clicking toggle won't trigger the outside-close. 

And clicking a link: link is inside ul inside nav. nav.contains(link) true. So no close. Good.

Now let me reconsider: is there any issue with the document click listener running after toggle's and the toggle already opened? We established it's fine.

But what about: user clicks toggle to close (already open). 
1. toggle click listener: isOpen() true → closeMenu(false). aria-expanded false.
2. bubbles to document: isOpen() now false → condition fails. No double-close. Fine.

Good.

Now, potential issue: the `updateAriaHidden` sets aria-hidden on nav. On desktop after resize, I set aria-hidden false. On mobile closed, aria-hidden true. Good. But there's a timing: initial call updateAriaHidden() at end of IIFE. At that point, mobile (assuming), isOpen false, not desktop → aria-hidden true. Good. But wait, is the nav hidden from AT initially on mobile? Yes, it's display:none and aria-hidden true. Good.

Hmm, but actually setting aria-hidden="true" on an element that has display:none is redundant but harmless. Fine.

Actually, let me reconsider whether to even manage aria-hidden. It adds complexity and a subtle point: if aria-hidden="true" is set while display:none, when we set display:flex (via aria-expanded) we set aria-hidden false. Consistent. OK.

But there's a subtle AT behavior: some screen readers might not re-scan when aria-hidden changes. But this is standard practice. Let me keep it.

Actually, let me simplify and drop aria-hidden to reduce risk, since the requirement only mentions aria-expanded. Hmm. But aria-hidden when hidden is genuinely better. Many a11y checkers flag "hidden content still in accessibility tree". Let me keep aria-hidden management but ensure correctness.

Actually, let me reconsider. When display:none + aria-hidden true, it's clean. When we open, display flex + aria-hidden false. When closed again, display none + aria-hidden true. On desktop, display flex + aria-hidden false. This is all consistent. I'll keep it.

Let me finalize.

Let me reconsider the `section` anchors. The requirement says links point to #home, #about, #pricing, #contact. I'll add sections with those IDs so clicking works. Good.

Let me write out the final files now.

Actually, let me reconsider the skip-link color and make sure it's accessible and doesn't violate anything. It's fine.

Let me also double check: the `:focus-visible` pseudo-class support is good in modern browsers. For older browsers, :focus would be a fallback, but :focus-visible is preferred to avoid visible focus on mouse. I'll use :focus-visible primarily. Some checkers want :focus too. Using :focus-visible is the modern best practice. I'll keep :focus-visible.

Hmm, but one concern: some automated WCAG checkers (like axe) might flag elements that have :focus-visible but no :focus style for older browsers. But that's not really a violation. I'll keep :focus-visible.

Actually, let me add both :focus and :focus-visible for buttons and links to be safe, with :focus-visible having priority via order. Actually, mixing can cause double outlines. Let me just use :focus-visible. It's the recommended approach.

Wait, but there's a subtle issue: the toggle button has a white border, and when focused I add a yellow outline. Good contrast for the outline. The link focus adds yellow outline. Good.

Let me reconsider: for the site-name and nav links, I use :focus-visible with underline or outline. Good.

Now, let me also make sure the body font-size is reasonable (default browser ~16px). Fine.

Let me write final versions.

Let me reconsider the mobile nav link min-height 2.5rem for touch targets (WCAG 2.5.5 Target Size minimum 24px, or 2.5.8 Target Size (Minimum) 44px in WCAG 2.2). 2.5rem = 40px, close to 44. Let me use min-height: 44px for mobile links and toggle to satisfy WCAG 2.2 (though 2.2 isn't required by "WCAG 2 A/AA" which likely means 2.1/2.2. 2.5.5 min 24px is in 2.1. 40px satisfies 24px minimum anyway). Let me keep 2.5rem (40px) which exceeds 24px. Actually to be safe for 2.5.8 (44px) let me bump to 2.75rem or 44px. I'll use min-height: 44px for interactive elements. Let me use 2.75rem? 44px = 2.75rem. Let me use 44px to be explicit and clear. Actually let me use min-height: 44px.

Hmm, but the toggle has padding; min-height 44px ensures touch target. Good.

Let me set:
- #menu-toggle min-height: 44px
- #primary-nav a min-height: 44px

Good.

Let me finalize.

Actually, I realize I should double-check: the requirement says "exactly 4 links". I have 4 li with one a each. Good. Order: Home, About, Pricing, Contact. Good.

Now let me write everything out.

For the main content sections, let me add brief placeholder content.

Let me also reconsider: should the `<main>` have an id for the skip link target? Yes, I used id="main-content" and skip link href="#main-content". Good.

Let me write the final files.

Final index.html:

```html
<!doctype html>
<html lang="en">
<head>


Time is up. Stop thinking and write the final answer now.