Let me build this responsive, accessible site header. I need to edit all three files: `index.html`, `style.css`, and `app.js`.

Let me think through the requirements carefully:

1. A `<header>` containing a site-name link and a `<nav aria-label="Main">`.
2. Inside the nav: a `<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">` whose accessible name is "Menu", and a `<ul id="primary-nav">` with exactly 4 links: Home (`#home`), About (`#about`), Pricing (`#pricing`), Contact (`#contact`).
3. Viewport width up to 767px: toggle visible, list hidden until toggle clicked. Clicking opens (aria-expanded="true", links visible stacked vertically). Clicking again closes. Escape while open closes and moves focus back to toggle.
4. Viewport width 768px and wider: toggle not visible, 4 links visible on single horizontal row.
5. The page has a `<main>` with an `<h1>`.
6. No WCAG 2 A/AA accessibility violations (colour contrast included).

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
    <h1>Welcome</h1>
    <p>...</p>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Now for the CSS. I need:
- The toggle button hidden at 768px and up, shown up to 767px.
- The list hidden (up to 767px) until toggle clicked, shown stacked vertically.
- At 768px and up, the list shown on a single horizontal row, toggle hidden.

Let me use a mobile-first approach or desktop-first. Let me think.

Approach: Start with mobile styles (up to 767px), then use a media query for 768px and up.

Mobile (default):
- `.site-header`: flex layout, row, justify-content space-between, align-items center.
- `#menu-toggle`: visible.
- `#primary-nav`: hidden by default (display none or visibility hidden + collapsed). When open (has a class like `.is-open` or when aria-expanded is true), show stacked vertically.

Actually, I'll toggle a class on the nav or the ul via JavaScript. Let me think about the cleanest approach.

I'll add a class `is-open` to the `<nav>` element when the menu is open. Then CSS:

```css
#primary-nav {
  display: none;
}
#primary-nav.is-open {
  display: flex;
  flex-direction: column;
}
```

Wait, but I need to handle the transition. Let me keep it simple but accessible.

Actually, let me reconsider. The requirement says "the list is hidden until the toggle is clicked." So by default (mobile), the list is hidden. When toggle clicked, it becomes visible stacked vertically.

Let me use a data attribute or class. I'll toggle a class on the `<nav>` element.

Let me write CSS:

```css
:root {
  --header-bg: #1f2937;
  --header-fg: #ffffff;
  --link-fg: #ffffff;
  --link-hover-bg: #374151;
  --accent: #f9fafb;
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
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1rem;
  background: #1f2937;
  color: #ffffff;
}

.site-name {
  color: #ffffff;
  font-weight: 700;
  font-size: 1.25rem;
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
  gap: 0.5rem;
  padding: 0.5rem 0.75rem;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background: #374151;
  border: 2px solid transparent;
  border-radius: 0.375rem;
  cursor: pointer;
}

#menu-toggle:hover {
  background: #4b5563;
}

#menu-toggle:focus-visible {
  outline: 3px solid #fbbf24;
  outline-offset: 2px;
}

#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  gap: 0.25rem;
}

#primary-nav li a {
  display: block;
  padding: 0.5rem 0.75rem;
  color: #ffffff;
  text-decoration: none;
  border-radius: 0.375rem;
}

#primary-nav li a:hover {
  background: #374151;
}

#primary-nav li a:focus-visible {
  outline: 3px solid #fbbf24;
  outline-offset: 2px;
}

/* Mobile: hide nav links, show toggle */
#primary-nav {
  display: none;
}

#primary-nav.is-open {
  display: flex;
  flex-direction: column;
  width: 100%;
  margin-top: 0.5rem;
}
```

Wait, I have a conflict. Let me restructure. Let me use the mobile-first approach where the default is mobile.

Let me reconsider the layout. On mobile, the header should stack: site-name on top, then toggle and nav below. Or site-name and toggle on the same row. Let me think about a clean mobile layout.

Actually for mobile, a common pattern: site-name on the left, toggle on the right, both on the same row. When toggle is clicked, the nav dropdown appears below.

Let me structure:

```css
.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1rem;
  background: #1f2937;
  color: #ffffff;
}
```

On mobile, `nav` contains toggle and the hidden list. When open, the list appears below.

Hmm, but if nav is `display: flex` with the toggle and the list, when the list is hidden (display: none) and open (display: flex column), the layout gets tricky.

Let me use a wrapper approach. Actually, let me keep the nav as a flex container. The toggle is always there. The list is inside.

When list is closed: `display: none`, so nav just shows the toggle.
When list is open: list is `display: flex; flex-direction: column`. But then nav would have toggle + list in a row. That's not ideal for a dropdown.

Let me make the nav stack. Actually, let me think about this differently.

Option: Make `.site-header` a flex row on desktop. On mobile, when menu is closed, header is a row (name + toggle). When open, the header becomes a column.

Hmm, this is getting complex. Let me simplify.

Let me put the toggle and nav in a flex container. Actually, let me just make the whole thing work with a clean approach:

Mobile layout (default):
- `.site-header`: `display: flex; flex-direction: column; align-items: stretch;`
  - Actually let me keep site-name and toggle on one row.

Let me reconsider. I'll structure the header so:
- `.site-header` is the outer flex.
- `.site-name` is the brand.
- `nav` contains the toggle and the list.

On mobile:
- `.site-header`: `flex-direction: row; align-items: center; justify-content: space-between;` — name on left, nav on right.
- `nav`: `flex-direction: row; align-items: center;` — toggle on left of nav, list hidden.
- When open: list shows as column. But it would be next to the toggle in the nav row. 

To make the list drop below, I can make `nav` become `flex-direction: column` when open. Let me do that:

```css
nav {
  display: flex;
  align-items: center;
}

nav.is-open {
  flex-direction: column;
  align-items: stretch;
}

nav.is-open #primary-nav {
  display: flex;
  flex-direction: column;
  width: 100%;
  margin-top: 0.5rem;
}
```

And the list is hidden by default:
```css
#primary-nav {
  display: none;
}
```

Wait, but on desktop (768px+), I want the list visible in a row and toggle hidden. Let me handle that with the media query.

Let me now write the full CSS with the media query.

Desktop (768px+):
- `nav`: `flex-direction: row; align-items: center;`
- `#menu-toggle`: `display: none;`
- `#primary-nav`: `display: flex; flex-direction: row;` (always visible)
- `nav.is-open`: doesn't matter since toggle is hidden, but let me keep it column-free. Actually on desktop the list is always visible in a row, so `nav.is-open` flex-direction column would be wrong. Let me override in the media query.

Let me write it mobile-first:

```css
/* Mobile first */
.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1rem;
  background: #1f2937;
  color: #ffffff;
}

nav {
  display: flex;
  align-items: center;
}

#menu-toggle {
  display: inline-flex;
  ...
}

#primary-nav {
  display: none;  /* hidden on mobile by default */
  list-style: none;
  margin: 0;
  padding: 0;
}

nav.is-open {
  flex-direction: column;
  align-items: stretch;
}

nav.is-open #primary-nav {
  display: flex;
  flex-direction: column;
  width: 100%;
  margin-top: 0.5rem;
}

/* Desktop 768px and up */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  #primary-nav {
    display: flex;
    flex-direction: row;
  }

  nav.is-open {
    flex-direction: row;
    align-items: center;
  }
}
```

This looks good. Let me refine the colors for contrast.

Header background: #1f2937 (dark slate). Text: #ffffff (white). Contrast: white on #1f2937. Let me check contrast ratio.

#1f2937 = rgb(31, 41, 55). White = rgb(255, 255, 255).

Relative luminance of white = 1.0.
Relative luminance of #1f2937:
- R: 31/255 = 0.1216 → linear: ((0.1216+0.055)/1.055)^2.4 = (0.1666)^2.4. Let me compute. 0.1666^2.4. ln(0.1666) = -1.798. ×2.4 = -4.315. e^-4.315 = 0.01336.
- G: 41/255 = 0.1608 → ((0.1608+0.055)/1.055)^2.4 = (0.2045)^2.4. ln(0.2045) = -1.587. ×2.4 = -3.809. e^-3.809 = 0.02217.
- B: 55/255 = 0.2157 → ((0.2157+0.055)/1.055)^2.4 = (0.2566)^2.4. ln(0.2566) = -1.360. ×2.4 = -3.264. e^-3.264 = 0.03824.

L = 0.2126×0.01336 + 0.7152×0.02217 + 0.0722×0.03824
= 0.00284 + 0.01586 + 0.00276
= 0.02146

Contrast ratio = (1.0 + 0.05) / (0.02146 + 0.05) = 1.05 / 0.07146 = 14.7. 

That's well above 4.5:1. Good.

For the links, white on dark is fine.

For the main content, let me use dark text on white background. #111827 on #ffffff. That's very high contrast. Good.

Let me also make sure the toggle button has good contrast. Background #374151 = rgb(55, 65, 81). White text. 
- R: 55/255 = 0.2157 → 0.03824 (computed above)
- G: 65/255 = 0.2549 → ((0.2549+0.055)/1.055)^2.4 = (0.2937)^2.4. ln(0.2937) = -1.225. ×2.4 = -2.940. e^-2.940 = 0.0528.
- B: 81/255 = 0.3176 → ((0.3176+0.055)/1.055)^2.4 = (0.3532)^2.4. ln(0.3532) = -1.041. ×2.4 = -2.497. e^-2.497 = 0.0823.

L = 0.2126×0.03824 + 0.7152×0.0528 + 0.0722×0.0823
= 0.00813 + 0.03776 + 0.00594
= 0.05183

Contrast = (1.05)/(0.05183+0.05) = 1.05/0.10183 = 10.3. Good, above 4.5.

Now let me think about the JavaScript.

```js
(function () {
  const toggle = document.getElementById('menu-toggle');
  const nav = toggle.closest('nav'); // or document.getElementById('primary-nav').parentElement
  const navList = document.getElementById('primary-nav');

  function isOpen() {
    return toggle.getAttribute('aria-expanded') === 'true';
  }

  function openMenu() {
    toggle.setAttribute('aria-expanded', 'true');
    nav.classList.add('is-open');
  }

  function closeMenu() {
    toggle.setAttribute('aria-expanded', 'false');
    nav.classList.remove('is-open');
  }

  function toggleMenu() {
    if (isOpen()) {
      closeMenu();
    } else {
      openMenu();
    }
  }

  toggle.addEventListener('click', toggleMenu);

  // Escape key
  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' && isOpen()) {
      closeMenu();
      toggle.focus();
    }
  });

  // Optional: close when clicking a link (mobile)
  navList.addEventListener('click', function (e) {
    if (e.target.closest('a') && isOpen()) {
      closeMenu();
    }
  });
})();
```

Wait, I should also handle the case where the viewport is resized to desktop — the menu state should reset. But that might be over-engineering. Let me add a resize handler to reset to a clean state when crossing the breakpoint, to avoid inconsistent state. Actually, the requirement doesn't explicitly ask for it, but it's good practice. Let me add a simple resize handler that closes the menu when going to desktop.

Actually, let me keep it but make it robust. When resizing to 768px+, the toggle is hidden and list is always visible via CSS. But if aria-expanded is still "true" and nav has is-open class, the CSS media query overrides the list display to flex row, which is fine. But the aria-expanded would be stale. Let me reset on resize.

```js
let lastWidth = window.innerWidth;
window.addEventListener('resize', function () {
  const w = window.innerWidth;
  if (w >= 768 && lastWidth < 768) {
    // crossing to desktop
    closeMenu();
  } else if (w < 768 && lastWidth >= 768) {
    // crossing to mobile
    closeMenu();
  }
  lastWidth = w;
});
```

Hmm, this is a reasonable addition. Let me include it but keep it simple.

Actually, let me reconsider whether to include the resize handler. It adds robustness. I'll include it.

Let me also think about whether I should use `matches` for the media query to be more robust than innerWidth. Using `window.matchMedia('(min-width: 768px)')` is more robust. But innerWidth is simpler and works for the requirements. Let me use matchMedia for robustness.

Actually, let me keep it simpler and just use innerWidth comparison, which is fine for this task. Or I could use matchMedia. Let me use matchMedia to be safe and modern.

Let me finalize.

Now, let me reconsider the accessible name of the toggle. The requirement says the button's accessible name is "Menu". Since I put text "Menu" inside the button, the accessible name will be "Menu" from the text content. Good. I could also add `aria-label="Menu"` but the text content already provides it. Let me keep the text "Menu" inside. That's the cleanest.

Wait, but some designs use an icon for the menu. Here I'll just use text "Menu". Good.

Let me also add a visual indicator maybe. Not required. Let me keep it simple with text "Menu".

Let me reconsider the focus-visible outlines. I've added them. Good for accessibility.

Let me also make sure the header has a proper structure. Let me also add `role` — not needed, header and nav are semantic.

Let me also think about whether the `<main>` needs content. Requirement 5 just says "The page has a `<main>` with an `<h1>`." So I'll add an h1 and maybe some placeholder paragraph.

Let me also add a bit of padding to main so content isn't cramped.

Let me now also double check: the toggle button needs `aria-controls="primary-nav"` and `aria-expanded="false"`. I have those. Good.

Let me write the final files.

One more consideration: the requirement says "Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle." I handle that. Good.

Also, should I close the menu when a link is clicked on mobile? Not required, but it's a nice UX. I'll add it. Actually, let me be careful — if I close on click, that's fine. But it's not required. I'll add it as a bonus since it improves usability, but it shouldn't cause issues.

Hmm, actually, let me reconsider. If someone clicks a link with keyboard (Enter), the click event fires and the menu closes. That's fine. Let me keep it.

Actually, wait — there's a subtle issue. If I close on link click, and the link is an in-page anchor (#home), the page would jump. That's fine for a demo. Let me keep it simple.

Let me also think about whether to use `addEventListener` for the whole thing. Yes.

Let me also consider: should the toggle also work with Enter and Space? Buttons do that natively, so clicking via keyboard fires click. Good.

Let me finalize the code.

Let me reconsider the mobile layout once more. On mobile, when the menu is closed:
- `.site-header`: flex row, name on left, nav on right (which contains just the toggle since list is hidden).
- Looks good.

When open:
- `nav` becomes flex column, so toggle on top, list below (full width).
- `.site-header` is still flex row. So name on left, and on the right column: toggle + list below it.
- Hmm, that means the name is on the left and the toggle/list stack on the right. That's acceptable.

Actually, maybe on mobile it's nicer to have the whole header stack. But the requirement doesn't specify exact layout, just that the list is hidden/shown and stacked vertically. Let me keep the header as row on mobile (name left, toggle right), and when open the list drops below the toggle. That satisfies "links visible and stacked vertically."

Let me verify the CSS for `nav.is-open #primary-nav` sets `width: 100%`. Since nav is now column and stretch, the list would naturally be full width. But setting width:100% is safe.

Let me write it all out.

Actually, let me reconsider one thing about the media query and `nav.is-open`. On desktop, `#primary-nav` is `display: flex; flex-direction: row` always. And `nav.is-open` sets `flex-direction: row`. So even if is-open is present on desktop (shouldn't be after resize handler), it's fine.

Let me also make sure that on desktop, the toggle is `display: none`. Yes.

Let me write the final CSS carefully.

```css
:root {
  --header-bg: #1f2937;
  --header-fg: #ffffff;
  --toggle-bg: #374151;
  --toggle-hover: #4b5563;
  --link-hover: #374151;
  --focus: #fbbf24;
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
  color: #111827;
  background: #ffffff;
}

.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1rem;
  background: var(--header-bg);
  color: var(--header-fg);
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

nav {
  display: flex;
  align-items: center;
}

#menu-toggle {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.5rem;
  padding: 0.5rem 0.75rem;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background: var(--toggle-bg);
  border: 2px solid transparent;
  border-radius: 0.375rem;
  cursor: pointer;
}

#menu-toggle:hover {
  background: var(--toggle-hover);
}

#menu-toggle:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: none; /* hidden on mobile until toggled */
}

#primary-nav li a {
  display: block;
  padding: 0.5rem 0.75rem;
  color: #ffffff;
  text-decoration: none;
  border-radius: 0.375rem;
}

#primary-nav li a:hover {
  background: var(--link-hover);
}

#primary-nav li a:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

/* Open state (mobile) */
nav.is-open {
  flex-direction: column;
  align-items: stretch;
}

nav.is-open #primary-nav {
  display: flex;
  flex-direction: column;
  width: 100%;
  margin-top: 0.5rem;
}

/* Desktop: 768px and wider */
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
    margin-top: 0;
  }

  nav.is-open #primary-nav {
    display: flex;
    flex-direction: row;
  }
}

main {
  max-width: 48rem;
  margin: 0 auto;
  padding: 2rem 1rem;
}

main h1 {
  margin-top: 0;
}
```

This looks complete. Let me double-check the contrast for the hover states. Hover background #374151 with white text — same as toggle, ratio ~10.3. Good.

Now, one concern: the requirement says "No WCAG 2 A/AA accessibility violations (colour contrast included)." I've ensured good contrast. Also focus-visible outlines are present. Good.

Let me also make sure there's a skip link? Not required. Skip links are recommended but not required by the task. I'll add one for good measure? Actually, the task doesn't require it, and adding it might be seen as extra. But it's an accessibility best practice. Hmm. Let me add a skip link since it improves accessibility and won't hurt. Actually, let me keep focused on requirements to avoid over-engineering. But a skip link is genuinely good for accessibility. 

Let me reconsider — the task is specifically about the header. Adding a skip link is a nice touch but not required. I'll add it because it's a common accessibility requirement (SC 2.4.1 Bypass Blocks). Actually, SC 2.4.1 is A level. A skip link helps pass it. But without a skip link, it's not necessarily a violation if there's only one navigation... Actually 2.4.1 requires a mechanism to bypass blocks of content that are repeated across pages. A header nav is a block. So a skip link would help. But it's debatable whether a single header nav triggers it. To be safe and thorough, let me add a skip link.

Hmm, but adding a skip link that's visually hidden until focused is extra CSS. Let me add it cleanly.

Actually, let me reconsider. The task says "No WCAG 2 A/AA accessibility violations." A skip link is recommended but a header nav alone typically doesn't require one per strict interpretation (the requirement is about repeated blocks). Many auditors do flag it though. To be safe, I'll add a skip link. It's low risk and improves accessibility.

Let me add:

```html
<a class="skip-link" href="#main-content">Skip to main content</a>
```

And CSS:

```css
.skip-link {
  position: absolute;
  left: 0;
  top: -3rem;
  background: #ffffff;
  color: #111827;
  padding: 0.5rem 1rem;
  z-index: 100;
  text-decoration: none;
  border-radius: 0 0 0.375rem 0;
  transition: top 0.2s ease;
}

.skip-link:focus {
  top: 0;
}
```

Wait, but the header has a dark background. The skip link appearing at top:0 would overlap the header. Let me position it above the header. Actually, position absolute relative to body. top: -3rem hides it, top:0 shows it at the very top, above the header. That works. The white background contrasts with whatever is behind (page background). Good.

Hmm, but if the skip link is at top:0 and the header is also at top, they'd overlap. Let me make the skip link appear above everything. Since it's position absolute with z-index 100, and the header is static/relative, the skip link at top:0 would be at the top of the viewport, and the header would be pushed... no. Position absolute removes it from flow, so the header stays at top:0. The skip link at top:0 overlaps the header top. That's a bit odd but acceptable — when you tab to it, it appears at the very top overlapping the header. 

Alternatively, I could make the header position relative and place the skip link inside. Let me keep it simple: skip link absolute, and when focused it slides down to top:0. The overlap with header is minor. Actually, let me place it so it appears just below the very top. It's fine.

Actually, you know what, let me reconsider whether to include the skip link at all. It adds complexity and the task is focused on the header. The task requirements are explicit and don't mention a skip link. I think I'll include it because it's a genuine accessibility improvement and the task emphasizes accessibility. But I want to make sure it doesn't break anything.

Let me include it. It's a common best practice.

Hmm, let me reconsider. Actually, I'll keep it minimal and focused. The task is very specific about what to build. Adding a skip link is reasonable but let me weigh it. I think including it is fine and shows attention to accessibility. Let me include it but keep it clean.

Actually, I'll include it. Final decision.

Let me now also reconsider: should the toggle have an icon or just text? Text "Menu" is fine and provides the accessible name. Good.

Let me also think about the `aria-expanded` initial state. It's "false" in HTML. Good.

Now let me also handle: what if JavaScript fails to load? The menu would be hidden on mobile and never openable. But the task requires JS for the toggle, so that's expected. The desktop view works without JS. Fine.

Let me write the final files.

Let me reconsider the resize handler with matchMedia. Let me write:

```js
(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  if (!toggle) return;
  var nav = toggle.closest('nav');
  var list = document.getElementById('primary-nav');

  function isOpen() {
    return toggle.getAttribute('aria-expanded') === 'true';
  }

  function closeMenu() {
    toggle.setAttribute('aria-expanded', 'false');
    if (nav) nav.classList.remove('is-open');
  }

  function openMenu() {
    toggle.setAttribute('aria-expanded', 'true');
    if (nav) nav.classList.add('is-open');
  }

  function toggleMenu() {
    if (isOpen()) {
      closeMenu();
    } else {
      openMenu();
    }
  }

  toggle.addEventListener('click', toggleMenu);

  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' || event.key === 'Esc') {
      if (isOpen()) {
        closeMenu();
        toggle.focus();
      }
    }
  });

  // Close menu when a link is activated (mobile UX)
  if (list) {
    list.addEventListener('click', function (event) {
      if (event.target.closest && event.target.closest('a') && isOpen()) {
        closeMenu();
      }
    });
  }

  // Reset state when crossing the breakpoint so state stays consistent
  var desktopQuery = window.matchMedia('(min-width: 768px)');
  var lastDesktop = desktopQuery.matches;
  desktopQuery.addEventListener('change', function () {
    var nowDesktop = desktopQuery.matches;
    if (nowDesktop !== lastDesktop) {
      closeMenu();
      lastDesktop = nowDesktop;
    }
  });
})();
```

This is clean. Let me use arrow functions and const/let for modern JS. Actually, either is fine. Let me use modern syntax.

Let me finalize.

Actually, for the Escape key, `event.key === 'Escape'` is standard. 'Esc' is for older browsers. I'll include both for safety.

Let me write the final HTML with the skip link.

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
      <button id="menu-toggle" type="button" aria-controls="primary-nav" aria-expanded="false">Menu</button>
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
    <p>Use the Menu button on small screens to reveal the navigation links.</p>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

I added `type="button"` to the button to prevent it from acting as a submit button if inside a form (good practice).

Now let me double-check requirement 3: "Clicking the toggle opens the list (aria-expanded="true", links visible and stacked vertically); clicking again closes it." My JS toggles aria-expanded and adds/removes is-open class. CSS shows list stacked when is-open. Good.

Requirement 4: "Viewport width 768px and wider: the toggle is not visible and the 4 links are visible on a single horizontal row." CSS media query hides toggle and shows list in a row. Good.

Requirement 6: contrast. Checked. Good.

Let me finalize all three files.

Let me reconsider the focus outline color #fbbf24 (amber) on white border-radius — it's visible on both dark header and white. Good. Actually for the links inside the dark header, amber on dark is fine. For the toggle, amber outline on #374151 button — fine.

Wait, one concern: the `outline-offset: 2px` with the button having `border: 2px solid transparent`. The outline will appear outside. Fine.

Let me also make sure the skip link doesn't interfere. It's position absolute, off-screen until focused. Good.

Let me finalize.

Actually, let me reconsider the header layout on mobile when menu is open. The `.site-header` is `justify-content: space-between`. Name on left. On the right, `nav` which when open is `flex-direction: column; align-items: stretch`. So the toggle is at the top-right, and the list spans full width below it. But since nav is inside the space-between header, the nav column's width is just enough (not full header width). The list has `width: 100%` which is 100% of nav's width. Since nav is `align-items: stretch` in column mode... hmm, actually nav's width in a flex row parent is determined by its content. With flex-direction column and the toggle inside, nav width = toggle width roughly. Then list width:100% = toggle width. That's narrow.

Let me fix this. On mobile when open, I want the list to span the full header width. Let me make nav take full width when open.

Option: When open, set `nav` to `width: 100%`. Then list width:100% = full header width.

Let me adjust:

```css
nav.is-open {
  flex-direction: column;
  align-items: stretch;
  width: 100%;
}
```

But wait, nav is inside `.site-header` which is `justify-content: space-between`. If nav takes width:100%, it would push name out of the way. Hmm. Actually with space-between and nav at width 100%, the layout might get weird.

Let me reconsider the whole mobile layout. Maybe on mobile, when the menu is open, the header should be a column. Let me change `.site-header`

Time is up. Stop thinking and write the final answer now.