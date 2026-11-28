Let me build this responsive, accessible site header. I need to edit three files: `index.html`, `style.css`, and `app.js`.

Let me think through the requirements carefully:

1. A `<header>` containing a site-name link and a `<nav aria-label="Main">`.
2. Inside the nav: a `<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">` whose accessible name is "Menu", and a `<ul id="primary-nav">` with exactly 4 links, in this order: Home (`#home`), About (`#about`), Pricing (`#pricing`), Contact (`#contact`).
3. Viewport width up to 767px: the toggle is visible and the list is hidden until the toggle is clicked. Clicking the toggle opens the list (`aria-expanded="true"`, links visible and stacked vertically); clicking again closes it. Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle.
4. Viewport width 768px and wider: the toggle is not visible and the 4 links are visible on a single horizontal row.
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
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Now for the CSS. I need to:
- Make the header styled nicely with good color contrast.
- Mobile-first approach: up to 767px, the list is hidden until toggled.
- 768px and wider, the toggle is hidden and links shown in a row.

Let me think about the approach. I'll use a mobile-first design where the nav list is hidden by default on mobile, and shown on larger screens.

Actually, let me think about how to hide/show the list. The toggle controls the visibility via `aria-expanded`. I'll use a class like `.is-open` on the nav or toggle to show the list.

Let me structure:

```css
/* Base / mobile-first */
* {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  color: #1a1a1a;
  background: #ffffff;
}

.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 1rem 1.5rem;
  background: #1f2937; /* dark blue-gray */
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
  gap: 1rem;
}

#menu-toggle {
  ...
}

/* Mobile: hide the nav list by default */
#primary-nav {
  display: none;
  flex-direction: column;
  list-style: none;
  margin: 0;
  padding: 0;
  ...
}

#primary-nav.is-open {
  display: flex;
}
```

Wait, but for mobile, the toggle should be visible and the list hidden until toggled. For larger screens, toggle hidden and list shown in a row.

Let me think about the toggle visibility. On mobile, toggle visible. On desktop, toggle hidden.

Let me write it mobile-first:

```css
/* Toggle visible on mobile */
#menu-toggle {
  display: inline-block;
}
```

Then at 768px+, hide the toggle:

```css
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }
  #primary-nav {
    display: flex;
    flex-direction: row;
  }
}
```

Hmm, but there's a subtlety. On mobile, when the list is open, we want it stacked vertically. When closed, hidden.

Let me reconsider the layout. On mobile:
- Header shows site-name on left, toggle on right.
- When toggle clicked, list appears (stacked vertically).

On desktop:
- Header shows site-name on left, links in a row on right. Toggle hidden.

Let me think about the flex layout. The header is a flex container with `justify-content: space-between`. On mobile, it has site-name and toggle. When the menu opens, the list appears below... hmm, this is tricky with flex.

Actually, let me make the header a flex row. site-name first, then nav. The nav contains toggle and the list. On mobile, when list is hidden, nav shows just the toggle. When list is open, the list is shown stacked.

Let me think about how the list displays. When open on mobile, I want it stacked vertically. I could make it a block below the toggle, or within the flex.

Let me use a cleaner approach. Let me make the nav a flex container. The toggle is always there on mobile. The list, when open, displays as a column.

Actually, the simplest robust approach: 

For mobile, when menu is closed, list is `display: none`. When open, list is `display: flex; flex-direction: column`.

The toggle button itself needs a hamburger-style appearance or at least be clearly a button. Let me give it a distinct look.

Let me also make sure focus-visible styles are present for accessibility.

Let me think about color contrast. Dark background `#1f2937` (dark gray-blue) with white text gives good contrast. Let me verify: #1f2937 is rgb(31, 41, 55). White text on it. Contrast ratio is very high, well above 4.5:1. Good.

For the toggle button, maybe a slightly different background. Let me use a button with a border or different shade.

Let me now think about the contrast for links. Links on dark background — white or a light color. White is fine.

Let me also consider the hover/focus states.

Now for the JavaScript:

```js
(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');
  var isOpen = false;

  function setOpen(open) {
    isOpen = open;
    toggle.setAttribute('aria-expanded', open ? 'true' : 'false');
    nav.classList.toggle('is-open', open);
  }

  toggle.addEventListener('click', function () {
    setOpen(!isOpen);
  });

  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' && isOpen) {
      setOpen(false);
      toggle.focus();
    }
  });
})();
```

This handles the toggle and Escape key. 

Wait, I should double check the Escape behavior. The requirement says "Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle." My code does that.

Let me also consider: should the Escape listener only fire when the menu is open? Yes, I check `isOpen`.

Now let me think about whether the CSS `is-open` class approach works well with the mobile/desktop breakpoint. On desktop, the toggle is hidden and the list is always shown (via media query), so `is-open` doesn't matter there. On mobile, `is-open` controls visibility. Good.

But wait — there's a subtle issue. When the page loads on mobile, the list should be hidden. Since I set `#primary-nav { display: none; }` by default and only show it on desktop via media query, and add `is-open` class via JS only when toggled, this works. Initially `aria-expanded="false"` in HTML, so list is hidden. Good.

Let me also make sure that on desktop, even if JS hasn't run, the list is visible (progressive enhancement). Yes, media query shows it regardless of `is-open`.

Hmm, but actually there might be an issue: on desktop, the list is shown via `display: flex` in the media query. But the default `display: none` is overridden by the media query's `display: flex`. Good.

Let me refine the CSS to be clean and accessible.

Let me reconsider the header layout for mobile. I want:
```
[MySite]                    [Menu]
```
When opened:
```
[MySite]                    [Menu]
                           └ Home
             About
             Pricing
             Contact
```

So the list appears below the toggle, aligned to the right perhaps, or full width. Let me make it appear below.

Actually, with flex `justify-content: space-between` on the header, the site-name is left and nav is right. The nav is a flex column when open? Let me think.

If nav is `display: flex; align-items: center`, and contains toggle + list. When list is hidden (display:none), nav is just the toggle. When list is open, nav contains toggle and list stacked.

Let me make nav a flex column when the menu is open on mobile:

Actually, let me reconsider. Let me make the header layout simpler. Let me think about what happens to the flex layout.

Header (flex row, space-between):
- site-name (left)
- nav (right): contains toggle and list

On mobile, list hidden by default. When open, I want the list to drop down below. 

Option: Make nav a flex column when open. So:
```css
nav { display: flex; align-items: center; }
nav.menu-open { flex-direction: column; }
```

Hmm, but then the toggle and list would stack. The toggle on top, list below. That works.

But actually, simpler: let me just let the list be a block that appears. Since the list is inside the flex nav, if I make the list `display: flex; flex-direction: column; width: 100%;` when open, it would take full width and push... hmm.

Let me just go with a clean approach. Let me set the header to position relative and let the mobile menu be a block.

Actually, let me keep it simple and robust:

```css
.site-header {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: space-between;
  ...
}

nav {
  display: flex;
  align-items: center;
  gap: 1rem;
}

#primary-nav {
  display: none;
}

#primary-nav.is-open {
  display: flex;
  flex-direction: column;
  position: absolute;
  top: 100%;
  right: 0;
  background: #1f2937;
  padding: 0.5rem 1rem;
  min-width: 12rem;
}
```

Wait, using absolute positioning for the mobile menu would make it drop down from the toggle area. That's a common pattern. Let me use that.

Actually, let me reconsider. The nav is at the right of the header (space-between). The toggle is inside nav at the right. If I absolutely position the list below the nav, it'll appear below the toggle. Good.

Let me use `position: absolute` on the list with `top: 100%` and `right: 0`. The header needs `position: relative`.

Let me refine:

```css
.site-header {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 1rem 1.5rem;
  background-color: #1f2937;
  color: #ffffff;
}

nav {
  display: flex;
  align-items: center;
  gap: 1rem;
  position: relative; /* for positioning the dropdown */
}

#primary-nav {
  display: none;
  list-style: none;
  margin: 0;
  padding: 0.5rem 0;
  background-color: #1f2937;
}

#primary-nav.is-open {
  display: flex;
  flex-direction: column;
  position: absolute;
  top: 100%;
  right: 0;
  min-width: 12rem;
  box-shadow: 0 4px 8px rgba(0,0,0,0.2);
}

#primary-nav li a {
  display: block;
  padding: 0.5rem 1rem;
  color: #ffffff;
  text-decoration: none;
  border-radius: 4px;
}

#primary-nav li a:hover,
#primary-nav li a:focus-visible {
  background-color: #374151;
}
```

Hmm, this is getting complex. Let me simplify and make it clean.

Actually, let me reconsider the whole thing. Let me make it clean and correct.

Let me reconsider: should I use `display: none` to hide the list, or visually hide it? Using `display: none` removes it from accessibility tree, which is fine since `aria-expanded` communicates state. Actually, there's a consideration: screen readers might announce the links even when hidden via display:none? No — `display: none` removes from a11y tree, so they won't be announced. That's fine. The `aria-expanded` on the button communicates the state.

Actually wait, there's a subtle accessibility consideration. When using `display: none` on the list, and the button has `aria-controls` and `aria-expanded`, that's a good pattern. Good.

Let me finalize the CSS. Let me make sure contrast is good everywhere.

Colors:
- Header background: #1f2937 (dark slate) — white text, contrast ~13:1. 
- Links: #ffffff on #1f2937 — great.
- Toggle button: Let me give it a distinct look. Maybe background #374151, white text, border. Contrast of #374151 (rgb 55,65,81) with white text: let me estimate. Luminance... it's a medium-dark gray, white text gives good contrast, around 7:1. Good.
- Link hover: #374151 background, white text — good.

Let me also add a focus-visible outline for keyboard users.

```css
:focus-visible {
  outline: 3px solid #fbbf24; /* amber */
  outline-offset: 2px;
}
```

Wait, but I want to be careful not to reduce contrast. Focus outline is fine.

Let me write the final files.

Let me reconsider the toggle button styling. It should look clickable. Let me give it padding, a background, border, and make it clear.

```css
#menu-toggle {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.5rem 0.9rem;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background-color: #374151;
  border: 1px solid #ffffff;
  border-radius: 6px;
  cursor: pointer;
}

#menu-toggle:hover,
#menu-toggle:focus-visible {
  background-color: #4b5563;
}
```

Now let me think about the hamburger icon. I could add a hamburger using spans or just text "Menu". The requirement says the accessible name is "Menu", so text "Menu" works. I could add a hamburger icon with aria-hidden. Let me keep it simple with just "Menu" text, maybe with a hamburger symbol. Actually, let me add a simple hamburger using CSS or just keep text. The accessible name is "Menu" from the text content. Let me keep it clean.

Actually, I'll add a hamburger icon made of three spans for visual clarity, with aria-hidden="true", and keep the text "Menu" for the accessible name. But that adds complexity. Let me keep it simple with just "Menu" text — it satisfies the requirement.

Hmm, but a hamburger icon is more recognizable. Let me add it but keep it accessible. Actually, to keep things robust and simple, I'll just use the text "Menu". That's the accessible name required.

Wait, let me reconsider. Let me add a hamburger icon for polish but ensure accessibility. I'll do:

```html
<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">
  <span class="hamburger" aria-hidden="true"></span>
  <span class="menu-label">Menu</span>
</button>
```

The accessible name would be "Menu hamburger" or "hamburger Menu" depending on order. Since aria-hidden spans don't contribute to accessible name, the accessible name is just "Menu". Good.

Actually, let me keep it really simple and just use text "Menu" to avoid any complications. The requirement is clear.

Let me finalize.

Let me reconsider whether I need `overflow-x: hidden` on body to prevent horizontal scroll when the dropdown appears. Probably not necessary but safe. Let me add it.

Now, let me reconsider the mobile menu behavior more carefully. On mobile:
- Toggle visible, list hidden.
- Click toggle → list shown (stacked vertically), aria-expanded true.
- Click again → hidden.

The list when open should be "visible and stacked vertically". My `#primary-nav.is-open { display: flex; flex-direction: column; }` does that. Good.

On desktop (768px+):
- Toggle hidden.
- List shown in a row.

```css
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }
  #primary-nav {
    display: flex;
    flex-direction: row;
    position: static;
    min-width: auto;
    box-shadow: none;
    padding: 0;
    background: transparent;
  }
  #primary-nav li a {
    padding: 0.5rem 0.75rem;
  }
}
```

Wait, but on desktop, the list is shown via the media query `display: flex`. But the default is `display: none`. The media query overrides it. Good. And `is-open` isn't needed on desktop. Good.

But there's a subtlety: on desktop, I set `#primary-nav { display: flex; }` in the media query. But I also have `#primary-nav.is-open { display: flex; ... }`. The media query applies regardless of class. Good.

Let me make sure the media query `display: flex` on `#primary-nav` doesn't conflict. The specificity: `#primary-nav` (0,1,0) vs `#primary-nav.is-open` (0,2,0). In the media query I use `#primary-nav` which has lower specificity than `.is-open`. But on desktop, we don't toggle is-open, so it doesn't matter. Actually, to be safe, let me just make sure desktop always shows the row.

Hmm, wait. There's a potential issue. On desktop, if somehow is-open is set (it won't be, since toggle is hidden and can't be clicked), but JS Escape handler checks isOpen... Actually on desktop the toggle is `display: none` so it can't receive focus or be clicked. But the Escape keydown listener is on document. If isOpen were true on desktop... but it can never become true on desktop since the toggle is hidden. So no issue.

Actually, wait. What if the user resizes from mobile to desktop while menu is open? The menu would still be open (is-open class present) but on desktop the list shows as a row anyway. And the toggle is hidden. So the list is visible either way. Fine. And there's no way to close it via toggle since toggle is hidden. But that's an edge case not covered by requirements. Let me not worry about it, or I could handle resize. Let me add a resize handler to reset state when crossing the breakpoint, for robustness. Actually, let me keep it simple but maybe add a small safety. Hmm, the requirements don't mention resize handling. I'll keep it simple but I could add it. Let me add a simple resize listener that closes the menu when going to desktop, to be safe. Actually, that might interfere. Let me think.

If a user opens the menu on mobile (list visible, stacked), then resizes to desktop, the list would show as a row (good, it's visible). The toggle is hidden. aria-expanded would still be "true". That's slightly inconsistent (toggle hidden but aria-expanded true), but since the toggle is not visible/interactive, it doesn't matter much. But for cleanliness, let me reset it on resize to desktop.

Let me add:
```js
function handleResize() {
  if (window.innerWidth >= 768 && isOpen) {
    setOpen(false);
  }
}
window.addEventListener('resize', handleResize);
```

This ensures that when we cross to desktop, the menu state resets. But wait, on desktop the list is shown via CSS regardless, so closing it (setting is-open false) just removes the class, but the media query keeps it displayed as a row. Good. And aria-expanded becomes false. Good.

Hmm, but actually there's a subtle issue: when we call setOpen(false) on resize to desktop, is-open is removed, but the media query `#primary-nav { display: flex }` still shows it. So the list remains visible as a row. Good. And since the toggle is hidden, the user can't accidentally hide it. Good.

Let me include this for robustness.

Actually, let me reconsider. Is it worth the complexity? The requirements are specific and don't mention resize. But robustness is good. Let me include it but keep it clean.

Let me also think about whether I should use a media query min-width: 768px. The requirement says "Viewport width 768px and wider". So `min-width: 768px`. And "up to 767px" is the mobile range. So the breakpoint is at 768px. Good.

Let me write the final files now.

Let me reconsider the title. The requirement says `<title>TODO</title>`. I should set a meaningful title. Let me use "Responsive Accessible Header" or similar.

Let me write everything.

index.html:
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
    <a class="site-name" href="#home">Acme Co.</a>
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

  <main>
    <h1>Welcome to Acme Co.</h1>
    <p>Resize the browser window to see the responsive, accessible header in action.</p>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

I added `type="button"` to the button so it doesn't submit a form if placed in one (good practice).

style.css:
```css
/* Reset & base */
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
  color: #111827;
  background-color: #ffffff;
  overflow-x: hidden;
}

/* Header */
.site-header {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1.5rem;
  background-color: #1f2937;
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
  gap: 1rem;
  position: relative;
}

/* Toggle button (mobile only) */
#menu-toggle {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.5rem 0.85rem;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background-color: #374151;
  border: 1px solid #ffffff;
  border-radius: 6px;
  cursor: pointer;
}

#menu-toggle:hover,
#menu-toggle:focus-visible {
  background-color: #4b5563;
}

/* Navigation list */
#primary-nav {
  display: none;
  list-style: none;
  margin: 0;
  padding: 0.5rem 0;
  background-color: #1f2937;
}

#primary-nav a {
  display: block;
  padding: 0.6rem 1rem;
  color: #ffffff;
  text-decoration: none;
  border-radius: 6px;
  white-space: nowrap;
}

#primary-nav a:hover,
#primary-nav a:focus-visible {
  background-color: #374151;
}

/* Mobile: show list when toggled open */
#primary-nav.is-open {
  display: flex;
  flex-direction: column;
  position: absolute;
  top: 100%;
  right: 0;
  min-width: 12rem;
  box-shadow: 0 6px 12px rgba(0, 0, 0, 0.25);
  z-index: 10;
}

/* Focus visibility for keyboard users */
:focus-visible {
  outline: 3px solid #fbbf24;
  outline-offset: 2px;
}

/* Small screens: up to 767px -> toggle visible, list hidden by default */
@media (max-width: 767px) {
  #menu-toggle {
    display: inline-flex;
  }
}

/* Large screens: 768px and wider -> toggle hidden, links in a row */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  #primary-nav {
    display: flex;
    flex-direction: row;
    position: static;
    min-width: auto;
    padding: 0;
    background-color: transparent;
    box-shadow: none;
  }

  #primary-nav a {
    padding: 0.5rem 0.75rem;
  }
}

/* Page content */
main {
  max-width: 48rem;
  margin: 0 auto;
  padding: 2rem 1.5rem;
}

h1 {
  margin-top: 0;
}
```

Wait, I have `#primary-nav.is-open` with `position: absolute`. But the nav container is `position: relative`. Good. The list will position relative to nav. On mobile, nav is at the right of the header. The list drops below the toggle. Good.

But there's an issue: the `#primary-nav.is-open` `display: flex` has higher specificity than the media query `#primary-nav { display: flex }`. Both are flex, so no conflict. On desktop, is-open isn't applied, and media query shows flex row. Good.

Hmm, wait, one concern: on desktop, if the list has `position: static` (from media query) overriding the `.is-open` absolute... but is-open isn't applied on desktop. Fine.

Let me double check the focus-visible. The global `:focus-visible` rule sets an amber outline. This applies to all focusable elements. Good for accessibility. But it might override the specific hover styles? No, focus-visible is about outline, not background. Good.

One issue: the `:focus-visible` on `.site-name` etc. The underline still shows on hover. Good.

Now let me reconsider color contrast for the toggle button. Background #374151, white text. Let me compute contrast.

#374151 = rgb(55, 65, 81).
Relative luminance: 
- R: 55/255 = 0.2157 → linearized: ((0.2157+0.055)/1.055)^2.4 = (0.2636)^2.4. Let me compute: 0.2636^2.4. ln(0.2636) = -1.333, ×2.4 = -3.199, e^-3.199 = 0.0408.
- G: 65/255 = 0.2549 → ((0.2549+0.055)/1.055)^2.4 = (0.2937)^2.4. ln(0.2937)=-1.225, ×2.4=-2.940, e^-2.940=0.0528.
- B: 81/255 = 0.3176 → ((0.3176+0.055)/1.055)^2.4 = (0.3532)^2.4. ln(0.3532)=-1.041, ×2.4=-2.498, e^-2.498=0.0822.

L = 0.2126×0.0408 + 0.7152×0.0528 + 0.0722×0.0822 = 0.00867 + 0.03776 + 0.00593 = 0.0524.

White L = 1.0.
Contrast = (1.0 + 0.05) / (0.0524 + 0.05) = 1.05 / 0.1024 = 10.25:1. 

That's well above 4.5:1. Good.

For the header background #1f2937 with white text: even higher contrast. Good.

For link hover #374151 with white text: 10.25:1. Good.

Body text #111827 on white: very dark, high contrast. Good.

Now the amber focus outline #fbbf24 on various backgrounds. When focused on the toggle (dark bg), amber outline is visible. When focused on a link (dark bg), amber visible. When focused on site-name (dark bg), amber visible. Good. For focus on body elements on white bg... there aren't many. The main content has no focusable elements except links if any. Fine.

Actually, wait — the focus outline amber on the header (dark) is fine. But what about when focus is on something with a light background? There's nothing really. OK.

Let me reconsider: the `:focus-visible` global rule. It applies outline to any element in :focus-visible state. The outline color amber with offset 2px. On the toggle which has border-radius 6px, the outline will show around it. Good.

Now, app.js:
```js
(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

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
    if (event.key === 'Escape' || event.key === 'Esc') {
      if (toggle.getAttribute('aria-expanded') === 'true') {
        setOpen(false);
        toggle.focus();
      }
    }
  });

  window.addEventListener('resize', function () {
    // Reset open state on large screens where the toggle is hidden.
    if (window.matchMedia('(min-width: 768px)').matches &&
        toggle.getAttribute('aria-expanded') === 'true') {
      setOpen(false);
    }
  });
})();
```

This is clean. Let me double-check the Escape handler. It checks if menu is open, then closes and focuses toggle. Good.

Wait, there's a subtle issue with the resize handler and the Escape key on desktop. On desktop, the toggle is `display: none`, so `toggle.focus()` would fail? Actually, focusing a `display: none` element does nothing (can't focus hidden elements). But on desktop, the Escape handler only fires if aria-expanded is "true", which can't happen on desktop because the toggle is hidden and can't be toggled open. So no issue.

Actually, let me reconsider: could the resize handler set it to false and then... no, it just closes. Fine.

Let me reconsider the Escape key fallback for 'Esc'. Modern browsers support 'Escape', but older ones use 'Esc'. I'll include both for robustness.

Now, let me reconsider requirement 3 once more: "Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle." My code does this. Good.

Let me also double check: on mobile, when the menu is open and user presses Escape, focus moves to toggle. Good. When menu is closed, Escape does nothing. Good.

Let me reconsider whether the list should be focusable for keyboard navigation when open. The links are `<a>` elements, so they're focusable. When the menu opens, users can Tab through them. Good. When Escape closes, focus returns to toggle. Good.

Now let me reconsider the mobile menu layout once more. The header is `justify-content: space-between`. site-name on left, nav on right. Nav contains toggle (visible on mobile) and list (hidden until open). When open, list is absolutely positioned below nav (which is at the right). So the dropdown appears below the toggle, aligned right. Good.

But wait, the nav has `position: relative` and the list is `position: absolute; top: 100%; right: 0`. So it positions relative to nav's box. Nav's box is at the right of the header. The list drops below the toggle area. Good.

Hmm, but `right: 0` on the list aligns its right edge with nav's right edge. Since nav is at the far right (space-between), the list's right edge aligns with the header's right content edge. Good. And `min-width: 12rem` ensures it's wide enough. Good.

Let me reconsider: is there enough room? On very narrow screens, the dropdown might overflow. But min-width 12rem = 192px. On screens narrower than that plus the toggle width, it might overflow. But that's acceptable. Could add left:0; right: auto to make it full width. Let me make it align to the right but cap max-width. Actually, let me keep it simple.

Actually, let me reconsider — maybe make the dropdown full-width for better UX. Let me set it to align right but that's fine. I'll leave as is.

Let me reconsider the whole thing once more for correctness against requirements:

1. ✓ `<header>` with site-name link and `<nav aria-label="Main">`.
2. ✓ `<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">` with accessible name "Menu". ✓ `<ul id="primary-nav">` with 4 links in order: Home (#home), About (#about), Pricing (#pricing), Contact (#contact).
3. ✓ Up to 767px: toggle visible, list hidden until clicked. Click toggles aria-expanded and visibility. Escape closes and focuses toggle.
4. ✓ 768px+: toggle hidden, 4 links in a row.
5. ✓ `<main>` with `<h1>`.
6. ✓ Color contrast good.

Let me reconsider requirement 2: "whose accessible name is 'Menu'". The button text is "Menu", so accessible name is "Menu". Good.

Let me reconsider whether I need `type="button"`. It's good practice to prevent form submission. I added it. Good.

Now let me reconsider the accessibility of hiding the list with `display: none`. When `display: none`, the list and its links are removed from the accessibility tree. The `aria-expanded` on the button indicates state. This is the standard pattern (e.g., W3C WAI ARIA examples use this). Good.

Actually, let me reconsider. Some argue that using `display: none` with `aria-expanded` is fine. Yes, this is the recommended approach. Good.

Let me also make sure the toggle is a proper button with a clear pointer cursor and hover state. Yes.

Let me reconsider the focus-visible outline width. 3px is good and visible. Offset 2px. Good.

One more: I should ensure the header doesn't cause horizontal scroll. I added `overflow-x: hidden` on body. Good.

Let me also think: should the header be sticky? Not required. Leave it static.

Let me reconsider the title text. "Responsive Accessible Header" is fine.

Now, let me reconsider one thing about the mobile menu and the `is-open` class interaction with the media query. On desktop, I set `#primary-nav { display: flex }`. On mobile, `#primary-nav.is-open { display: flex }` and default `#primary-nav { display: none }`. 

But what about when the viewport is exactly at the boundary? At 768px, the min-width: 768px query applies, so toggle hidden, list shown as row. At 767px, max-width: 767px applies, toggle shown, list hidden unless is-open. Good. No overlap between the two queries (767 and 768 are adjacent). Good.

Let me finalize. Let me also double check there are no syntax errors.

Actually, let me reconsider the CSS for the toggle on desktop. I set `#menu-toggle { display: none }` in the min-width: 768px query. But the base `#menu-toggle` has `display: inline-flex`. The media query overrides to none. Good. And in the max-width: 767px query, `display: inline-flex` (redundant with base, but explicit). Fine.

Let me reconsider: do I even need the max-width: 767px query? The base already sets `display: inline-flex`. So the toggle is visible by default (mobile-first). The min-width: 768px query hides it. So I don't strictly need the max-width query. But it doesn't hurt to have it explicit. Actually, let me remove it to keep things clean, since mobile-first means toggle visible by default. Hmm, but having it explicit documents intent. Let me keep it minimal and remove the redundant query. Actually, let me keep it for clarity — no, let me remove redundancy. I'll remove the max-width query since base handles it.

Wait, but actually, keeping it makes the code self-documenting about the two breakpoints. But it's redundant. Let me remove it for cleanliness. The mobile-first approach means the default (no media query) is the mobile state.

Hmm, but then someone reading the CSS might not immediately see the mobile behavior. It's fine with comments. Let me remove the redundant query.

Actually, let me keep both queries for clarity and explicitness about the two states. Redundancy is harmless and improves readability. Let me keep it. No — let me be clean. I'll keep just the min-width query and rely on mobile-first defaults. I'll add a comment.

Let me reconsider... I'll keep it simple: mobile-first, toggle visible by default, hide at 768px+. Remove the max-width query.

Final CSS. Let me write it out cleanly.

Actually, I realize I should double-check: with mobile-first, on mobile the list is `display: none` by default (from `#primary-nav { display: none }`), and shown via `.is-open`. Good. On desktop, `#primary-nav { display: flex }` in media query. Good.

Let me also reconsider: the `#primary-nav.is-open` uses `position: absolute`. On desktop, is-open isn't applied (toggle hidden). But what if JS sets is-open on desktop via resize reset? The resize handler closes it (removes is-open) when going to desktop. So is-open is never set on desktop. Good.

Alright, let me also reconsider: what about the case where JS is disabled? Then the toggle does nothing, but on desktop the links are shown via CSS (progressive enhancement). On mobile, the list stays hidden, but that's expected without JS — the toggle wouldn't work anyway. The requirement assumes JS is present for the toggle behavior. Fine.

Let me write the final files.

Let me reconsider the accessibility of the hamburger. I decided to keep just "Menu" text. Good, accessible name is "Menu".

Let me reconsider: should I add `aria-label` to the nav? Yes, requirement says `<nav aria-label="Main">`. I have it. Good.

Let me finalize.

Actually, let me reconsider the focus outline on the links inside the dropdown. When a link is focused, the amber outline shows. Good. And the hover background also shows on mouse hover. Good.

Let me reconsider the `white-space: nowrap` on links. On mobile dropdown, links shouldn't wrap. Good. On desktop row, nowrap is fine too. Good.

Let me write out the final answer.

Let me reconsider the body text color #111827 on white — that's near-black, contrast ~17:1. Good.

Let me reconsider whether the `<h1>` needs any styling. No special requirement. Default is fine. I set `margin-top: 0`. Good.

Let me reconsider the main content. I added a paragraph for context. That's fine, not required but helpful. Actually, the requirement only says "The page has a `<main>` with an `<h1>`." Adding a paragraph is fine and doesn't violate anything. Let me keep it minimal but include the paragraph for realism. Actually, let me keep it simple with just h1 and maybe a short paragraph.

Let me finalize everything.

One more consideration: the `box-sizing: border-box` reset. Good.

Let me also add `scroll-behavior` maybe. Not needed.

Let me write the final answer now.

Actually, let me reconsider the Escape key handler once more. The requirement: "Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle." My handler does exactly this. But I should make sure it only triggers when the menu is open (aria-expanded true). Yes, I check that. Good.

Also, should the Escape handler work regardless of where focus is? Yes, it's on document. Good.

Let me also think: after Escape closes and focuses toggle, if user presses Escape again, menu is closed so nothing happens. Good.

Alright, finalizing.

Let me reconsider the JS `resize` handler using `window.matchMedia`. That's fine and modern. Alternatively `window.innerWidth >= 768`. Let me use innerWidth for simplicity and to avoid matchMedia support issues (though matchMedia is widely supported). Let me use innerWidth.

```js
window.addEventListener('resize', function () {
  if (window.innerWidth >= 768 && toggle.getAttribute('aria-expanded') === 'true') {
    setOpen(false);
  }
});
```

Good.

Let me write everything out.

Final check on the HTML structure and the script placement. The script is at the end of body, so DOM is loaded when it runs. Good. The IIFE runs on load. Good.

Let me produce the final files.

I'll present each file with its path and a fenced code block.

Let me reconsider if I should include the redundant max-width query. I'll remove it for cleanliness since mobile-first handles it. Actually, you know what, let me keep the code clear and include a comment noting mobile-first. I'll remove the redundant query.

Let me write final CSS without the redundant max-width query.

Actually, I realize there might be value in being explicit. But cleaner is better. Let me remove it.

Final CSS:

```css
/* Reset & base */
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
  background-color: #ffffff;
  overflow-x: hidden;
}

/* Header */
.site-header {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1.5rem;
  background-color: #1f2937;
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
  gap: 1rem;
  position: relative;
}

/* Toggle button (visible on small screens) */
#menu-toggle {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.5rem 0.85rem;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background-color: #374151;
  border: 1px solid #ffffff;
  border-radius: 6px;
  cursor: pointer;
}

#menu-toggle:hover,
#menu-toggle:focus-visible {
  background-color: #4b5563;
}

/* Navigation list (hidden by default on small screens) */
#primary-nav {
  display: none;
  list-style: none;
  margin: 0;
  padding: 0.5rem 0;
  background-color: #1f2937;
}

#primary-nav a {
  display: block;
  padding: 0.6rem 1rem;
  color: #ffffff;
  text-decoration: none;
  border-radius: 6px;
  white-space: nowrap;
}

#primary-nav a:hover,
#primary-nav a:focus-visible {
  background-color: #374151;
}

/* Mobile: show the list, stacked vertically, when toggled open */
#primary-nav.is-open {
  display: flex;
  flex-direction: column;
  position: absolute;
  top: 100%;
  right: 0;
  min-width: 12rem;
  box-shadow: 0 6px 12px rgba(0, 0, 0, 0.25);
  z-index: 10;
}

/* Focus visibility for keyboard users */
:focus-visible {
  outline: 3px solid #fbbf24;
  outline-offset: 2px;
}

/* Large screens: 768px and wider -> hide toggle, show links in a row */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  #primary-nav {
    display: flex;
    flex-direction: row;
    position: static;
    min-width: auto;
    padding: 0;
    background-color: transparent;
    box-shadow: none;
  }

  #primary-nav a {
    padding: 0.5rem 0.75rem;
  }
}

/* Page content */
main {
  max-width: 48rem;
  margin: 0 auto;
  padding: 2rem 1.5rem;
}

h1 {
  margin-top: 0;
}
```

This looks good.

Now let me reconsider: on desktop, `#primary-nav` has `display: flex; flex-direction: row`. The links are in a row. Good. The toggle is hidden. Good.

On mobile, list hidden unless is-open. When open, flex column, absolutely positioned. Good.

I think this is solid. Let me finalize.

Wait, I want to double-check the contrast of the amber focus outline (#fbbf24) against the dark header. #fbbf24 is a bright amber. On #1f2937 dark bg, it's very visible. Good. On hover background #374151, amber outline visible. Good.

Also, the white border on the toggle (#ffffff) — that's a 1px border, fine.

Let me reconsider: is the toggle's white border + dark bg + white text too much? It's fine visually. The border distinguishes it. Good.

Alright, I'm confident. Let me write the final answer.

Let me reconsider the JS once more for the IIFE and strict mode. I'll include 'use strict'. Good.

Final app.js:
```js
(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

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
    if (event.key === 'Escape' || event.key === 'Esc') {
      if (toggle.getAttribute('aria-expanded') === 'true') {
        setOpen(false);
        toggle.focus();
      }
    }
  });

  window.addEventListener('resize', function () {
    // On large screens the toggle is hidden, so reset any open state.
    if (window.innerWidth >= 768 &&
        toggle.getAttribute('aria-expanded') === 'true') {
     

Time is up. Stop thinking and write the final answer now.