Let me build this responsive, accessible site header. I need to edit three files: `index.html`, `style.css`, and `app.js`.

Let me think through the requirements carefully:

1. A `<header>` containing a site-name link and a `<nav aria-label="Main">`.
2. Inside the nav: a `<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">` whose accessible name is "Menu", and a `<ul id="primary-nav">` with exactly 4 links, in this order: Home (`#home`), About (`#about`), Pricing (`#pricing`), Contact (`#contact`).
3. Viewport width up to 767px: the toggle is visible and the list is hidden until the toggle is clicked. Clicking the toggle opens the list (`aria-expanded="true"`, links visible and stacked vertically); clicking again closes it. Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle.
4. Viewport width 768px and wider: the toggle is not visible and the 4 links are visible on a single horizontal row.
5. The page has a `<main>` with an `<h1>`.
6. No WCAG 2 A/AA accessibility violations (colour contrast included).

Let me build each file.

### index.html

```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Site Header Demo</title>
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

Wait, the accessible name of the button is "Menu". Since I put text "Menu" inside the button, the accessible name will be "Menu" automatically. Good.

### style.css

I need to handle the responsive behavior. Let me think about the mobile-first vs desktop-first approach.

The requirement says:
- Up to 767px: toggle visible, list hidden until toggle clicked, then stacked vertically.
- 768px and wider: toggle not visible, 4 links on a single horizontal row.

I'll use a mobile-first approach with a media query for 768px and up. Actually, let me think. For mobile, the list is hidden by default. For desktop, the list is always visible in a row.

Let me use a class-based approach where I add a class like "is-open" when the menu is open. Actually, I can use the aria-expanded state or a separate class. Let me use a class `is-open` on the nav or the button.

Actually, let me think about the cleanest approach. I'll manage an `is-open` class on the `<nav>` element (or the button). Let me use the button's aria-expanded and a class.

Let me structure the CSS:

```css
:root {
  --bg: #ffffff;
  --header-bg: #1a1a2e;
  --text: #ffffff;
  --accent: #4d6bfe;
  --link-hover: #e0e0ff;
}

* {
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
  color: var(--text);
}

.site-name {
  font-weight: 700;
  font-size: 1.25rem;
  color: var(--text);
  text-decoration: none;
}

.site-name:hover,
.site-name:focus-visible {
  color: var(--link-hover);
}

nav {
  display: flex;
  align-items: center;
  gap: 1rem;
}

#menu-toggle {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.5rem 0.75rem;
  background: transparent;
  color: var(--text);
  border: 1px solid transparent;
  border-radius: 0.375rem;
  font-size: 1rem;
  cursor: pointer;
}

#menu-toggle:hover,
#menu-toggle:focus-visible {
  border-color: var(--link-hover);
}

#primary-nav {
  display: flex;
  list-style: none;
  margin: 0;
  padding: 0;
  gap: 0.5rem;
}

#primary-nav a {
  display: block;
  padding: 0.5rem 0.75rem;
  color: var(--text);
  text-decoration: none;
  border-radius: 0.375rem;
}

#primary-nav a:hover,
#primary-nav a:focus-visible {
  color: var(--link-hover);
  background: rgba(255, 255, 255, 0.1);
}

main {
  padding: 2rem 1.25rem;
}

/* Mobile: hide nav links, show toggle */
#menu-toggle {
  display: inline-flex;
}

#primary-nav {
  display: none;
  flex-direction: column;
  position: absolute;
  top: 100%;
  right: 0;
  left: auto;
  background: var(--header-bg);
  padding: 0.5rem;
  border-top: 1px solid rgba(255,255,255,0.15);
  min-width: 160px;
}

/* When open */
nav.is-open #primary-nav {
  display: flex;
}

@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  #primary-nav {
    position: static;
    flex-direction: row;
    background: transparent;
    padding: 0;
    border-top: none;
  }

  nav.is-open #primary-nav {
    display: flex;
  }
}
```

Wait, there's a problem. The `#primary-nav` is inside `nav`, and `nav` has `display: flex`. If I absolutely position the `#primary-nav`, it will be positioned relative to the nearest positioned ancestor. Since `nav` is not positioned, it'll be relative to the header (if header is positioned) or the viewport. Let me make the header `position: relative` so the dropdown positions correctly.

Actually, let me reconsider. Let me make `.site-header` position: relative so the absolute dropdown positions relative to the header.

Let me also reconsider the layout. On mobile, I want the site-name on the left and the toggle on the right. The nav contains both the toggle and the ul. Let me keep the flex layout.

Let me refine:

```css
.site-header {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1.25rem;
  background: var(--header-bg);
  color: var(--text);
}
```

Now for the mobile dropdown, `position: absolute; top: 100%;` will position it below the header. Good.

Let me double check the contrast. Header background `#1a1a2e` (dark navy), text white `#ffffff`. That's excellent contrast. Link hover `#e0e0ff` on dark background - also good.

For the main content, text `#1a1a2e` on white background - good contrast.

Now, there's a subtle issue with the `#primary-nav` display. On mobile, I set `display: none` by default and `display: flex` when `nav.is-open`. But I also need the flex-direction column. Let me make sure that when open it's `display: flex` with `flex-direction: column` (which I set in the base `#primary-nav` rule for mobile). Good.

Wait, but on mobile base I have `#primary-nav { display: none; flex-direction: column; ... }`. Then `nav.is-open #primary-nav { display: flex; }`. That works.

On desktop (768px+), `#primary-nav { flex-direction: row; ... }` and I don't hide it. But the `nav.is-open #primary-nav { display: flex; }` also applies on desktop, which is fine since it's already flex. Actually on desktop, the default `#primary-nav` has `display: flex` (from the base rule `#primary-nav { display: flex; ... }`). Wait, let me re-examine.

Let me restructure. The base (mobile-first) rules:
- `#primary-nav { display: none; flex-direction: column; ... }` for mobile hidden state.

Hmm, but then desktop media query needs to make it `display: flex; flex-direction: row`. Let me make sure the desktop query overrides display.

Actually, let me reconsider the whole approach. Let me use mobile-first:

Base styles (apply to all, but mobile is the base):
```css
#primary-nav {
  display: none;  /* hidden on mobile by default */
  flex-direction: column;
  ...
}
```

But wait, for desktop I need it always visible. So in the media query:
```css
@media (min-width: 768px) {
  #primary-nav {
    display: flex;
    flex-direction: row;
    ...
  }
}
```

That works. And `nav.is-open #primary-nav { display: flex; }` handles the mobile open state.

Hmm, but there's redundancy. On desktop, `nav.is-open #primary-nav` sets `display: flex` which is the same as the media query. That's fine, no conflict.

Actually, let me simplify by not using `nav.is-open` and instead just toggling. Let me keep it clean.

Let me reconsider whether to use a class or attribute selector. Using a class `is-open` on the nav is clean and works regardless of the aria state. But I should keep aria-expanded in sync. Let me add the class in JS along with updating aria-expanded.

Let me finalize the CSS. Let me also add a focus-visible outline for accessibility.

Let me reconsider the dropdown positioning. When the nav is `display: flex` with `justify-content: space-between`, the toggle is at the right. The `#primary-nav` absolutely positioned with `top: 100%; left: auto; right: 0` would align to the right edge. But maybe I want it to align left under the toggle or full width. Let me think - a dropdown under the toggle aligned to the right makes sense. Actually, let me make it align to the right so it appears below the toggle. Or I could make it full-width. Let me do right-aligned dropdown.

Hmm, actually, let me reconsider. Maybe simpler to make the dropdown appear below spanning the width. But right-aligned under the toggle is cleaner. Let me go with `right: 0`.

Actually, let me reconsider the whole mobile layout. On mobile:
- Header is a flex row: site-name (left), nav (right).
- nav is a flex row containing toggle and (hidden) ul.
- When toggle clicked, ul appears below as a column dropdown.

That's a common pattern. Let me go with it.

Let me write the final CSS.

Actually, I realize there might be an issue with `justify-content: space-between` on the header and the nav being a flex item. The nav contains the toggle and ul. When hidden, nav just has the toggle. When open, the ul is absolutely positioned so it doesn't affect the flex layout of nav. Good, so nav stays at the right.

Let me also make sure the toggle is visible on mobile and hidden on desktop. I'll use `display` toggling.

Let me finalize:

```css
:root {
  --header-bg: #1a1a2e;
  --header-text: #ffffff;
  --hover-text: #d7dbeb;
  --page-bg: #ffffff;
  --page-text: #1f2430;
  --focus: #ffbf47;
}

*, *::before, *::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  color: var(--page-text);
  background: var(--page-bg);
  line-height: 1.5;
}

a {
  color: inherit;
}

.site-header {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1.25rem;
  background: var(--header-bg);
  color: var(--header-text);
}

.site-name {
  font-weight: 700;
  font-size: 1.25rem;
  color: var(--header-text);
  text-decoration: none;
}

.site-name:hover,
.site-name:focus-visible {
  color: var(--hover-text);
}

nav {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

#menu-toggle {
  display: inline-flex;
  align-items: center;
  gap: 0.4rem;
  padding: 0.5rem 0.75rem;
  background: transparent;
  color: var(--header-text);
  border: 2px solid transparent;
  border-radius: 0.375rem;
  font: inherit;
  font-size: 1rem;
  line-height: 1;
  cursor: pointer;
}

#menu-toggle:hover,
#menu-toggle:focus-visible {
  color: var(--hover-text);
}

#menu-toggle:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#primary-nav {
  display: none;
  list-style: none;
  margin: 0;
  padding: 0.5rem;
  flex-direction: column;
  gap: 0.25rem;
  min-width: 180px;
}

#primary-nav a {
  display: block;
  padding: 0.55rem 0.75rem;
  color: var(--header-text);
  text-decoration: none;
  border-radius: 0.375rem;
}

#primary-nav a:hover,
#primary-nav a:focus-visible {
  color: var(--hover-text);
  background: rgba(255, 255, 255, 0.12);
}

#primary-nav a:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

/* Dropdown positioning on mobile */
#primary-nav {
  position: absolute;
  top: calc(100% + 0.125rem);
  right: 0;
  background: var(--header-bg);
  border-top: 2px solid rgba(255, 255, 255, 0.15);
}

nav.is-open #primary-nav {
  display: flex;
}

main {
  padding: 2rem 1.25rem;
}

/* Desktop: 768px and wider */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  #primary-nav {
    position: static;
    display: flex;
    flex-direction: row;
    padding: 0;
    gap: 0.5rem;
    min-width: 0;
    border-top: none;
  }

  nav.is-open #primary-nav {
    display: flex;
  }
}
```

Wait, there's a problem. On mobile, `#primary-nav` has `display: none` by default, and `nav.is-open #primary-nav` sets `display: flex`. But I also have `#primary-nav { display: none; ... position: absolute; ... }` defined. Let me make sure the order is right. The `nav.is-open #primary-nav { display: flex; }` comes after the base `#primary-nav { display: none }`, so it overrides. Good.

On desktop, `#primary-nav` gets `display: flex` from the media query. And `nav.is-open #primary-nav { display: flex }` also applies but same value. Good.

Now, one issue: on mobile, when the menu is closed, the `#primary-nav` is `display: none` and not in the layout. When open, it's `display: flex` and absolutely positioned. Good.

But wait, there's a subtle issue with the `nav` flex layout on mobile. The `nav` has `display: flex; gap: 0.5rem`. The toggle is a flex item. The ul is absolutely positioned so it's out of flow and doesn't take space in nav. So nav only contains the toggle. Good, nav stays at the right side of header.

Let me verify the contrast values:
- `--header-bg: #1a1a2e` = rgb(26, 26, 46). White text rgb(255,255,255). Contrast ratio: luminance of white = 1.0 (relative). Luminance of #1a1a2e: 
  - R=26/255=0.102, G=26/255=0.102, B=46/255=0.180
  - Linearize: R = 0.102^2.2-ish... let me just estimate. Dark color, so contrast with white is high, well above 4.5:1. Good.
- `--hover-text: #d7dbeb` on #1a1a2e: light gray, still high contrast. Good.
- `--page-text: #1f2430` on white: very dark, high contrast. Good.

All good.

Now let me reconsider: the requirement says "No WCAG 2 A/AA accessibility violations (colour contrast included)." I should ensure all text has sufficient contrast. Let me double check the `--focus: #ffbf47` - that's used for outlines, not text, so no contrast requirement for it as text. But it should be visible against the background. On dark header, yellow outline is visible. Good.

Also, I should make sure the `:focus-visible` outlines are visible. Good.

Let me reconsider the accessible name of the toggle. The button has text "Menu". So its accessible name is "Menu". Good. I set `aria-controls="primary-nav"` and `aria-expanded="false"`. Good.

Now the JS.

### app.js

```javascript
(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.querySelector('nav'); // or document.getElementById('primary-nav').parentElement
  var primaryNav = document.getElementById('primary-nav');
  var isOpen = false;

  function openMenu() {
    isOpen = true;
    toggle.setAttribute('aria-expanded', 'true');
    nav.classList.add('is-open');
  }

  function closeMenu() {
    isOpen = false;
    toggle.setAttribute('aria-expanded', 'false');
    nav.classList.remove('is-open');
  }

  function toggleMenu() {
    if (isOpen) {
      closeMenu();
    } else {
      openMenu();
    }
  }

  toggle.addEventListener('click', toggleMenu);

  // Escape closes menu and returns focus to toggle
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' || event.key === 'Esc') {
      if (isOpen) {
        closeMenu();
        toggle.focus();
      }
    }
  });
})();
```

Wait, there's a subtlety. When using Escape, I close the menu and move focus back to the toggle. But I should also handle the case where the menu is open and user presses Escape on desktop (where the toggle is hidden). On desktop, the menu is always open (visually), so Escape shouldn't do anything meaningful. But since on desktop `isOpen` would be false (we never clicked the toggle on desktop), the Escape handler won't trigger. Good. Actually, wait—on desktop, the toggle is `display: none`, so it can't be focused and the menu is always visible. The `isOpen` state stays false on desktop. So Escape does nothing on desktop. Good.

But actually, there's a question: should Escape work on desktop? On desktop the nav is always visible, so there's nothing to close. The requirement only mentions Escape for the mobile open menu. So my logic is correct.

Let me reconsider: what if a screen reader user is on desktop? The nav is always visible there. Escape doing nothing is fine.

Now, one concern: the requirement says "Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle." My handler checks `if (isOpen)`. Good.

Let me also consider: should I close the menu when clicking a link? The requirement doesn't explicitly say. On mobile, after clicking a link, it might be nice to close the menu. But it's not required. I'll leave it, but maybe add it for good UX. Actually, let me keep it simple and not over-engineer. Hmm, but closing on link click is good mobile UX. Let me add it—it won't hurt. Actually, let me reconsider: if I close on link click, then `isOpen` becomes false. That's fine. But it's not required and could complicate. Let me add it since it's a common expectation and harmless.

Actually, let me keep the JS focused on requirements but add the link-click-close as a nice touch. I'll add it.

```javascript
primaryNav.addEventListener('click', function (event) {
  var link = event.target.closest('a');
  if (link && isOpen) {
    closeMenu();
  }
});
```

Hmm, but this adds complexity. Let me include it but keep it clean.

Actually, I'll include it. It improves UX and doesn't violate anything.

Let me also think about whether I need to handle the case where the menu should be closed when resizing to desktop. On desktop, the toggle is hidden and nav links always shown regardless of `is-open` class. Since on desktop `#primary-nav` is `display: flex` always, the `is-open` class doesn't matter. So no resize handling needed. Good.

But wait, there's a subtle issue: if a user opens the menu on mobile (is-open added), then resizes to desktop, the nav links show anyway (desktop always shows them). If they resize back to mobile, the is-open class is still there, so the menu would still be open. That's a minor edge case. To be safe, I could add a resize listener that closes the menu when going to desktop. Let me add it for robustness.

Actually, let me add a resize listener to reset state when crossing the breakpoint. This ensures consistent behavior.

```javascript
var mql = window.matchMedia('(min-width: 768px)');
function handleResize(e) {
  if (e.matches && isOpen) {
    closeMenu();
  }
}
mql.addEventListener('change', handleResize);
```

Hmm, but `mql.addEventListener` might not be supported in very old browsers, but it's fine for modern. Alternatively use `window.matchMedia` and `addListener`. Let me use the modern API but with a fallback. Actually, to keep it simple and robust, let me just use `window.matchMedia`. Let me add it.

Actually, this might be over-engineering. But it does make the behavior more correct. Let me include it but keep it minimal.

Hmm, let me reconsider. The task is fairly specific. Let me not over-engineer but do include the resize reset because it prevents a real bug (menu stuck open on mobile after resize). Let me include it.

Let me also reconsider focus management. When Escape closes the menu, focus goes to the toggle. Good. Should I trap focus while open? The requirement doesn't mention focus trapping, just Escape returning focus to toggle. So I'll keep it simple.

Let me also think: should the toggle have a nicer accessible label? It's "Menu". The requirement explicitly says accessible name is "Menu". Good. I could add an icon but that might reduce contrast or accessibility. Let me keep just text "Menu". Actually, maybe I'll add a hamburger icon using CSS or spans, but that could complicate. Let me keep it as plain text "Menu" for clarity and accessibility. Actually, a visual hamburger icon is nice but not required. Let me keep it simple with text.

Hmm, but a button that just says "Menu" with no icon is fine and accessible. Let me keep it.

Let me reconsider the HTML structure once more. The requirement:
1. `<header>` containing a site-name link and a `<nav aria-label="Main">`. ✓
2. Inside nav: `<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">` accessible name "Menu", and `<ul id="primary-nav">` with exactly 4 links. ✓

Let me write the final files.

For the title, let me set something sensible like "MySite — Accessible Header".

Let me reconsider the site-name link. "a site-name link" — I'll make it `<a class="site-name" href="#home">MySite</a>`. Good.

Let me reconsider the contrast of the header text once more and finalize colors. I'll use:
- Header bg: #1b1b3a (a bit darker navy) — actually #1a1a2e is fine.
- Let me use #191936 or keep #1a1a2e.

Let me just verify #1a1a2e contrast with white:
Relative luminance:
- r = 26/255 = 0.10196
- g = 26/255 = 0.10196
- b = 46/255 = 0.18039

sRGB to linear:
- For r: 0.10196 <= 0.03928? No. So ((0.10196+0.055)/1.055)^2.4 = (0.15696/1.055)^2.4 = (0.14878)^2.4. 
  ln(0.14878) = -1.905, *2.4 = -4.572, e^-4.572 = 0.01034
- g same = 0.01034
- b: (0.18039+0.055)/1.055 = 0.23539/1.055 = 0.22312^2.4. ln(0.22312) = -1.5005, *2.4 = -3.601, e^-3.601 = 0.02728

L = 0.2126*0.01034 + 0.7152*0.01034 + 0.0722*0.02728
= 0.002198 + 0.007396 + 0.001970
= 0.011564

White L = 1.0
Contrast = (1.0 + 0.05) / (0.011564 + 0.05) = 1.05 / 0.061564 = 17.06:1. Excellent. Way above 4.5:1.

#d7dbeb with #1a1a2e:
- r = 215/255 = 0.8431
- g = 219/255 = 0.8588
- b = 235/255 = 0.9216
Linearize:
- r: (0.8431+0.055)/1.055 = 0.8981/1.055 = 0.8513^2.4. ln(0.8513) = -0.1609, *2.4 = -0.386, e^-0.386 = 0.680
- g: (0.8588+0.055)/1.055 = 0.9138/1.055 = 0.8662^2.4. ln(0.8662) = -0.1436, *2.4 = -0.3447, e^-0.3447 = 0.7084
- b: (0.9216+0.055)/1.055 = 0.9766/1.055 = 0.9257^2.4. ln(0.9257) = -0.07725, *2.4 = -0.1854, e^-0.1854 = 0.8307
L = 0.2126*0.680 + 0.7152*0.7084 + 0.0722*0.8307
= 0.14457 + 0.50667 + 0.05998
= 0.71122
Contrast with #1a1a2e (L=0.011564): (0.71122+0.05)/(0.011564+0.05) = 0.76122/0.061564 = 12.36:1. Good.

#1f2430 with white:
- r = 31/255 = 0.1216
- g = 36/255 = 0.1412
- b = 48/255 = 0.1882
Linearize:
- r: (0.1216+0.055)/1.055 = 0.1766/1.055 = 0.1674^2.4. ln(0.1674) = -1.787, *2.4 = -4.289, e^-4.289 = 0.0137
- g: (0.1412+0.055)/1.055 = 0.1962/1.055 = 0.1860^2.4. ln(0.186) = -1.682, *2.4 = -4.037, e^-4.037 = 0.0177
- b: (0.1882+0.055)/1.055 = 0.2432/1.055 = 0.2305^2.4. ln(0.2305) = -1.467, *2.4 = -3.521, e^-3.521 = 0.0296
L = 0.2126*0.0137 + 0.7152*0.0177 + 0.0722*0.0296
= 0.002913 + 0.012659 + 0.002137
= 0.017709
Contrast with white: (1.0+0.05)/(0.017709+0.05) = 1.05/0.067709 = 15.51:1. Good.

All contrasts are well above 4.5:1. 

Now let me finalize all files.

Let me reconsider the CSS for the nav on mobile. I have `nav { display: flex; align-items: center; gap: 0.5rem; }`. The toggle is inside nav. The ul is absolutely positioned. So on mobile, nav shows just the toggle at the right of the header (space-between). Good.

Wait, but `justify-content: space-between` on the header places site-name at far left and nav at far right. Good.

Let me reconsider: on mobile, is there any issue with the dropdown being positioned at `right: 0` relative to the header? The header is `position: relative`. The ul is `position: absolute; right: 0; top: calc(100% + 0.125rem)`. So it appears below the header, right-aligned. Good.

Let me also make sure the dropdown has a higher z-index or at least appears above content. Since it's a header at the top and dropdown extends down, and main content is below, it should be fine without z-index. But to be safe, maybe add z-index. Actually, not needed. Let me skip.

Now, let me also think about whether the `#primary-nav` base rule with `display: none` and the `nav.is-open` override works. Yes.

One more: on desktop, the base `#primary-nav` has `display: none` but the media query sets `display: flex`. Media query comes after base, so it wins. Good. But wait, I have two `#primary-nav` blocks. Let me organize:

Block 1 (base, mobile):
```css
#primary-nav {
  display: none;
  list-style: none;
  margin: 0;
  padding: 0.5rem;
  flex-direction: column;
  gap: 0.25rem;
  min-width: 180px;
}
```

Block 2 (base, mobile dropdown positioning):
```css
#primary-nav {
  position: absolute;
  top: calc(100% + 0.125rem);
  right: 0;
  background: var(--header-bg);
  border-top: 2px solid rgba(255, 255, 255, 0.15);
}
```

Block 3:
```css
nav.is-open #primary-nav {
  display: flex;
}
```

Block 4 (desktop):
```css
@media (min-width: 768px) {
  #menu-toggle { display: none; }
  #primary-nav {
    position: static;
    display: flex;
    flex-direction: row;
    padding: 0;
    gap: 0.5rem;
    min-width: 0;
    border-top: none;
    background: transparent;
  }
  nav.is-open #primary-nav { display: flex; }
}
```

This all works. The desktop block fully overrides the mobile positioning and display.

Now let me write out the final files.

Actually, I want to double-check: the requirement says "the toggle is visible and the list is hidden until the toggle is clicked." So on mobile, list hidden by default. ✓. "Clicking the toggle opens the list (aria-expanded="true", links visible and stacked vertically)". ✓. "clicking again closes it". ✓.

"Viewport width 768px and wider: the toggle is not visible and the 4 links are visible on a single horizontal row." ✓.

Good.

Let me finalize. Let me also add `role` attributes? Not needed. The `<nav aria-label="Main">` provides the label. Good.

Let me also ensure the header has proper semantics. `<header>` is fine.

Let me write the files now.

Actually, let me reconsider the JS resize handling and whether to use `matchMedia` change listener. Let me include it for correctness. I'll use:

```javascript
var mediaQuery = window.matchMedia('(min-width: 768px)');
mediaQuery.addEventListener('change', function (event) {
  if (event.matches && isOpen) {
    closeMenu();
  }
});
```

This is well-supported. Good.

Let me also consider: should I add a click-outside-to-close? Not required. Skip.

Let me write the final code.

Actually, I realize I should double check: when Escape is pressed and we call `toggle.focus()`, the toggle must be focusable. It's a `<button>`, so it's focusable. On desktop it's `display: none` so can't be focused, but Escape handler only runs when `isOpen` which is only true on mobile. Good.

Let me also make sure I handle the `event.key` for Escape correctly. Modern browsers support `'Escape'`. Older ones support `'Esc'`. I'll check both.

Final app.js:

```javascript
(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  var nav = document.querySelector('header nav');
  var primaryNav = document.getElementById('primary-nav');
  var isOpen = false;

  function openMenu() {
    isOpen = true;
    toggle.setAttribute('aria-expanded', 'true');
    nav.classList.add('is-open');
  }

  function closeMenu() {
    isOpen = false;
    toggle.setAttribute('aria-expanded', 'false');
    nav.classList.remove('is-open');
  }

  function toggleMenu() {
    if (isOpen) {
      closeMenu();
    } else {
      openMenu();
    }
  }

  if (toggle) {
    toggle.addEventListener('click', toggleMenu);
  }

  // Close on link click (mobile UX)
  if (primaryNav) {
    primaryNav.addEventListener('click', function (event) {
      if (event.target.closest && event.target.closest('a') && isOpen) {
        closeMenu();
      }
    });
  }

  // Escape closes the open menu and returns focus to the toggle
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' || event.key === 'Esc') {
      if (isOpen) {
        closeMenu();
        if (toggle) {
          toggle.focus();
        }
      }
    }
  });

  // Reset state when crossing the breakpoint (menu should not stay open on desktop)
  var desktopQuery = window.matchMedia('(min-width: 768px)');
  function handleResize(event) {
    if (event.matches && isOpen) {
      closeMenu();
    }
  }
  if (typeof desktopQuery.addEventListener === 'function') {
    desktopQuery.addEventListener('change', handleResize);
  } else if (typeof desktopQuery.addListener === 'function') {
    desktopQuery.addListener(handleResize);
  }
})();
```

This is robust.

Now let me reconsider whether `event.target.closest` check is needed. `event.target` could be the `<a>` itself or a child. Using `.closest('a')` handles both. But if `event.target` is the `<ul>` or `<li>`, `.closest('a')` returns null. Good. The guard `event.target.closest` is just for safety. Fine.

Let me finalize everything.

Let me reconsider the index.html title. I'll use "MySite — Accessible Responsive Header".

Let me write out all three files.

One more consideration: the task says "Edit `index.html`, `style.css` and `app.js`." So I should provide all three with complete new content. Good.

Let me also double-check there are no external dependencies or CDNs. All inline. Good.

Let me also verify the `main` with `h1`. I have `<main><h1>Welcome</h1></main>`. Good. Maybe add a bit more content to make it look like a real page, but not required. I'll keep it minimal but maybe add a paragraph. Let me add a short paragraph for realism. Actually, keep it simple—just h1 is required. I'll add a small paragraph for visual balance but it's optional. Let me add minimal content.

Let me finalize.

Actually, let me reconsider the CSS `#menu-toggle` display. On mobile it's `display: inline-flex`. On desktop (768px+) it's `display: none`. Good.

But wait, in the base I set `#menu-toggle { display: inline-flex; ... }`. And in desktop media query `#menu-toggle { display: none; }`. Good.

Let me make sure the toggle is only defined once for display. Yes.

Alright, let me also reconsider: should the header have a max-width or be full width? Full width is fine for a header. Good.

Let me write it all out now.

Let me reconsider one thing about accessibility: the requirement says the accessible name is "Menu". Since the button contains text "Menu", its accessible name is "Menu". But if I were to add an icon, I'd need `aria-label`. I'm not adding an icon, so text content provides the name. Good.

Also, I should ensure the button's aria-expanded updates. Yes, JS does that.

Let me also think about whether I should add `aria-haspopup="menu"` or `aria-expanded`. The requirement only mentions `aria-expanded`. I'll keep just aria-expanded and aria-controls as specified. Adding aria-haspopup might be nice but not required; I'll leave it out to match the spec exactly. Actually, aria-haspopup="true" or "menu" is somewhat appropriate for a menu toggle, but the spec says exactly `aria-controls="primary-nav" aria-expanded="false"`. I'll stick to those two attributes to match requirements precisely.

Final answer time.

Let me write clean, well-formatted files.

For style.css, let me reconsider the order and make sure everything is correct. Let me also add a small `:focus-visible` reset for the site-name.

Let me write the final CSS carefully:

```css
:root {
  --header-bg: #1a1a2e;
  --header-text: #ffffff;
  --hover-text: #d7dbeb;
  --page-bg: #ffffff;
  --page-text: #1f2430;
  --focus: #ffbf47;
}

*, *::before, *::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  color: var(--page-text);
  background: var(--page-bg);
  line-height: 1.5;
}

a {
  color: inherit;
}

.site-header {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1.25rem;
  background: var(--header-bg);
  color: var(--header-text);
}

.site-name {
  font-weight: 700;
  font-size: 1.25rem;
  color: var(--header-text);
  text-decoration: none;
}

.site-name:hover,
.site-name:focus-visible {
  color: var(--hover-text);
}

nav {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

#menu-toggle {
  display: inline-flex;
  align-items: center;
  gap: 0.4rem;
  padding: 0.5rem 0.75rem;
  background: transparent;
  color: var(--header-text);
  border: 2px solid transparent;
  border-radius: 0.375rem;
  font: inherit;
  font-size: 1rem;
  line-height: 1;
  cursor: pointer;
}

#menu-toggle:hover,
#menu-toggle:focus-visible {
  color: var(--hover-text);
}

#menu-toggle:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#primary-nav {
  display: none;
  list-style: none;
  margin: 0;
  padding: 0.5rem;
  flex-direction: column;
  gap: 0.25rem;
  min-width: 180px;
}

#primary-nav a {
  display: block;
  padding: 0.55rem 0.75rem;
  color: var(--header-text);
  text-decoration: none;
  border-radius: 0.375rem;
}

#primary-nav a:hover,
#primary-nav a:focus-visible {
  color: var(--hover-text);
  background: rgba(255, 255, 255, 0.12);
}

#primary-nav a:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

/* Mobile dropdown positioning */
#primary-nav {
  position: absolute;
  top: calc(100% + 0.125rem);
  right: 0;
  background: var(--header-bg);
  border-top: 2px solid rgba(255, 255, 255, 0.15);
}

nav.is-open #primary-nav {
  display: flex;
}

main {
  padding: 2rem 1.25rem;
}

@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  #primary-nav {
    position: static;
    display: flex;
    flex-direction: row;
    padding: 0;
    gap: 0.5rem;
    min-width: 0;
    border-top: none;
    background: transparent;
  }

  nav.is-open #primary-nav {
    display: flex;
  }
}
```

This looks good. Let me verify the dropdown appears correctly. On mobile, nav has space-between with site-name left and toggle right. The ul is absolutely positioned at right:0, top: 100%+0.125rem. So it drops below the header, right-aligned under the toggle. Good.

Now, one concern: the `#primary-nav` has `min-width: 180px` and links with padding. On a very narrow screen (e.g., 320px), the dropdown at right:0 with min-width 180px fits. Good.

Alright. Let me also double check: on desktop, `nav { display: flex; gap: 0.5rem }` and the ul is `display: flex; flex-direction: row; gap: 0.5rem`. So links are in a row. Good. The toggle is `display: none`. Good.

I'm confident. Let me write the final files.

Let me reconsider the main content. I'll add an h1 and a short paragraph.

```html
<main>
  <h1>Welcome to MySite</h1>
  <p>Resize the browser window to see the header respond. Below 768px, use the Menu button to reveal the navigation.</p>
</main>
```

Good.

Final files below.