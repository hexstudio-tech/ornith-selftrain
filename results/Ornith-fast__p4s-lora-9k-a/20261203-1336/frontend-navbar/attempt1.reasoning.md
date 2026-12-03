Let me build this responsive, accessible site header. Let me think through all the requirements carefully.

Requirements:
1. A `<header>` containing a site-name link and a `<nav aria-label="Main">`.
2. Inside the nav: a `<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">` whose accessible name is "Menu", and a `<ul id="primary-nav">` with exactly 4 links: Home (`#home`), About (`#about`), Pricing (`#pricing`), Contact (`#contact`).
3. Viewport width up to 767px: toggle visible, list hidden until toggle clicked. Clicking opens (aria-expanded="true", links visible stacked vertically). Clicking again closes. Escape while open closes it and moves focus back to toggle.
4. Viewport width 768px and wider: toggle not visible, 4 links visible on single horizontal row.
5. Page has a `<main>` with an `<h1>`.
6. No WCAG 2 A/AA accessibility violations (colour contrast included).

Let me plan the HTML structure:

```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Site Name</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <header class="site-header">
    <a class="site-name" href="#home">Site Name</a>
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

Now the CSS. I need to think about how to hide the list on mobile until toggle is clicked.

Approach: Use a class-based approach. The list is hidden by default on mobile. When the button has aria-expanded="true", we show it.

Actually, a common accessible pattern is to use `hidden` attribute or a class. Let me use a class approach with CSS.

Let me think about the responsive behavior:

Mobile (up to 767px):
- Toggle visible
- List hidden (display: none) unless aria-expanded="true"
- When expanded: links stacked vertically

Desktop (768px+):
- Toggle hidden (display: none)
- List visible on single horizontal row

For the list visibility on mobile, I'll toggle a class on the nav or use the aria-expanded state. Let me use a class on the `<ul>` or a parent. Actually, the cleanest is to add a class to the `<ul>` when open, or toggle the `hidden` attribute.

Let me use a `.is-open` class approach. Actually, I'll toggle the `hidden` attribute on the ul, or use a class.

Let me think about contrast. I need good colour contrast. Let me use a dark background with light text, or light background with dark text.

Let me go with a light header: white background, dark text. Text colour like #1a1a1a on white gives very high contrast.

Let me design:
- Header background: #ffffff (white)
- Header text: #1a1a1a (near black) - contrast ratio ~18:1, great
- Links: #1a1a1a or a dark blue like #0b5fff... let me use a dark colour for contrast. Let me use #1a1a1a for links too, or a dark teal. Let me keep it simple and accessible.

Actually, let me make links a distinct colour but still high contrast. Dark blue #0a4d8c on white has good contrast. Let me verify: #0a4d8c is rgb(10, 77, 140). Relative luminance... let me just use a safe dark colour. #1a1a1a is safest. Let me use a dark navy for links: #0b3d91 maybe.

Let me just use #1a1a1a for all text to be safe, with links having underline or a slightly different shade. Actually for accessibility, let me use:
- Site name: #1a1a1a
- Links: #0b57a0 (a dark blue) - let me check contrast. #0b57a0 = rgb(11, 87, 160). 

Let me compute luminance for #0b57a0:
R = 11/255 = 0.043, G = 87/255 = 0.341, B = 160/255 = 0.627
Linearize:
R_lin = ((0.043+0.055)/1.055)^2.4 = (0.098/1.055)^2.4 = (0.0929)^2.4 
Hmm this is getting complex. Let me just use very dark colours to be safe.

Let me use:
- Background: #ffffff
- Text: #141414 (very dark gray)
- Links hover/focus: #0056b0 (dark blue)

For focus visibility, I need a visible focus ring. Let me add `:focus-visible` styles.

Let me now write the CSS.

```css
:root {
  --bg: #ffffff;
  --text: #141414;
  --link: #0b4a8c;
  --link-hover: #08345f;
  --focus: #0056b0;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  color: var(--text);
  background: #fff;
}

.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1.25rem;
  background: var(--bg);
  border-bottom: 1px solid #e0e0e0;
}

.site-name {
  font-weight: 700;
  font-size: 1.25rem;
  color: var(--text);
  text-decoration: none;
}

.site-name:hover {
  text-decoration: underline;
}

nav {
  display: flex;
  align-items: center;
  gap: 1rem;
}

#menu-toggle {
  font: inherit;
  font-size: 1rem;
  padding: 0.5rem 0.9rem;
  cursor: pointer;
  color: var(--text);
  background: #fff;
  border: 1px solid #141414;
  border-radius: 4px;
}

#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  gap: 1.25rem;
}

#primary-nav a {
  color: var(--link);
  text-decoration: none;
  padding: 0.5rem 0.25rem;
}

#primary-nav a:hover {
  text-decoration: underline;
  color: var(--link-hover);
}

/* Focus visibility */
a:focus-visible,
button:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
  border-radius: 2px;
}

/* Mobile: hide list by default */
@media (max-width: 767px) {
  #menu-toggle {
    display: inline-block;
  }
  #primary-nav {
    display: none;
    flex-direction: column;
    position: absolute;
    top: 100%;
    right: 0;
    background: #fff;
    border: 1px solid #e0e0e0;
    padding: 0.5rem 1rem;
    box-shadow: 0 4px 12px rgba(0,0,0,0.1);
    min-width: 160px;
  }
  #primary-nav.is-open {
    display: flex;
  }
  #primary-nav li {
    padding: 0.25rem 0;
  }
}

/* Desktop: hide toggle, show row */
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

Wait, there's an issue. On mobile, when the list is absolutely positioned, it might overlap content. That's fine for this task. But I should make sure the header has enough height when the menu is open. Since it's absolutely positioned, it will overlap the main content. Let me consider using a different approach — maybe just display:flex column within the header so it pushes content down.

Actually, for a mobile menu, absolute positioning is common, but it overlaps content. To keep it simple and not overlap, I could make the list a block within the flex column of the header. But then the header would need to grow. Let me think.

Option: On mobile, when open, the nav becomes a column with the button on top and list below. Let me do that — it's cleaner and doesn't overlap.

Let me restructure. The header is a flex row. On mobile, when menu is open, I want:
- site-name on left
- toggle and list below

Hmm, this gets tricky with flex layout. Let me use absolute positioning for the dropdown, which is the standard mobile pattern. The overlap is acceptable and typical. Actually, let me reconsider — the task says "links visible and stacked vertically". It doesn't specify positioning. Absolute positioning is fine.

But to be safe and avoid overlap issues, let me make the header expand. Actually, let me keep it simple with absolute positioning for the dropdown menu on mobile. This is the most common and expected pattern.

Actually, let me reconsider. If I use absolute positioning, the header height stays the same and the menu drops over the content. That's fine and standard. Let me go with that.

Hmm, but there's a subtlety: on desktop, the nav is a flex row with toggle hidden and list visible. On mobile, toggle visible, list hidden (absolute). When opened, list shows as absolute dropdown.

Let me refine the CSS to handle the mobile dropdown properly.

Now for the JavaScript:

```js
(function () {
  const toggle = document.getElementById('menu-toggle');
  const nav = document.getElementById('primary-nav');
  
  function isOpen() {
    return toggle.getAttribute('aria-expanded') === 'true';
  }
  
  function closeMenu() {
    toggle.setAttribute('aria-expanded', 'false');
    nav.classList.remove('is-open');
  }
  
  function openMenu() {
    toggle.setAttribute('aria-expanded', 'true');
    nav.classList.add('is-open');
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
      closeMenu();
      toggle.focus();
    }
  });
})();
```

This handles the toggle and Escape. 

Now, one consideration: the `is-open` class is only relevant on mobile. On desktop, the toggle is hidden and list always shown. The class toggle doesn't hurt on desktop. But when resizing from mobile-open to desktop, the list will show anyway due to CSS. And aria-expanded might remain true but that's fine since toggle is hidden.

Actually, there's a subtle concern: if user opens menu on mobile then resizes to desktop, aria-expanded stays true but toggle is display:none. That's fine. If they resize back to mobile, the menu would still be open (is-open class present). That might be slightly unexpected but acceptable. To be cleaner, I could reset state on resize, but it's not required. Let me keep it simple but maybe add a resize handler to close if needed. Actually, let me not overcomplicate. The requirements don't mention resize behavior. I'll keep it simple.

Wait, actually there's a potential issue. Let me reconsider the mobile list display. When `is-open` is not present, `display: none`. When present, `display: flex`. Good.

Let me double check the contrast requirements. Let me pick colours with verified contrast.

Text #141414 on #ffffff:
Luminance of #141414: R=G=B=0x14=20. 20/255=0.0784. Linearize: ((0.0784+0.055)/1.055)^2.4 = (0.1334/1.055)^2.4 = (0.1264)^2.4. 
ln(0.1264) = -2.069, times 2.4 = -4.966, e^-4.966 = 0.00696. So L ≈ 0.00696 (same for all channels).
White L = 1.0.
Contrast = (1.0 + 0.05)/(0.00696 + 0.05) = 1.05/0.05696 = 18.4. Great, well above 4.5.

Link colour #0b4a8c on #ffffff:
R=0x0b=11, G=0x4a=74, B=0x8c=140.
R: 11/255=0.0431 → ((0.0431+0.055)/1.055)^2.4 = (0.0981/1.055)^2.4 = (0.0930)^2.4
ln(0.093) = -2.375, ×2.4 = -5.70, e^-5.70 = 0.00334
G: 74/255=0.2902 → ((0.2902+0.055)/1.055)^2.4 = (0.3452/1.055)^2.4 = (0.3272)^2.4
ln(0.3272) = -1.117, ×2.4 = -2.681, e^-2.681 = 0.0685
B: 140/255=0.549 → ((0.549+0.055)/1.055)^2.4 = (0.604/1.055)^2.4 = (0.5725)^2.4
ln(0.5725) = -0.558, ×2.4 = -1.339, e^-1.339 = 0.262
L = 0.2126×0.00334 + 0.7152×0.0685 + 0.0722×0.262
= 0.000710 + 0.04899 + 0.01892 = 0.0686
Contrast with white = (1.0+0.05)/(0.0686+0.05) = 1.05/0.1186 = 8.85. Above 4.5. 

So #0b4a8c links on white = 8.85:1. Good.

Hover #08345f: even darker, higher contrast. Fine.

Focus outline #0056b0 — this is an outline, not text, so contrast requirement for text doesn't directly apply, but it should be visible. On white it's fine. Actually focus indicator needs 3:1 contrast against adjacent colours per WCAG 2.4.11 (Level AA). #0056b0 on white: 
R=0, G=0x56=86, B=0xb0=176.
This is a medium blue. Contrast against white... let me estimate. It should be around 4:1+. Let me just use a darker focus colour to be safe. Actually the focus outline is 3px solid with offset, quite visible. But let me use a darker blue #004080 to be safe for the 3:1 requirement. Actually, let me reconsider.

WCAG 2.4.11 Focus Indicated (AA) requires a visual indicator minimum 3:1 against adjacent colours. The outline offset of 2px and 3px width should make it visible. #0056b0 has luminance... let me just pick something clearly visible. A dark navy #003366 would be very visible on white. Let me use that for focus.

Actually, let me reconsider the whole colour scheme. Let me use a clean, high-contrast scheme:
- Header bg: #ffffff
- Body text: #141414
- Links: #0b4a8c (8.85:1)
- Focus outline: #003366 (very dark, high contrast) — but wait, that might be too dark / look like the text. Let me use a distinct focus colour. A bright but high-contrast colour. Hmm.

For focus, a common accessible choice is a strong colour that contrasts with both the element and background. Let me use a blue #005fcc or navy. Let me just go with #004080 which is clearly visible.

Actually, let me reconsider. The focus ring just needs to be visible. Let me use a 3px solid outline in a colour like #0056b0 with offset. That's typically fine. But to be safe for 2.4.11, let me verify #0056b0 contrast against white header.

#0056b0: R=0, G=86, B=176.
R: 0 → 0
G: 86/255=0.337 → ((0.337+0.055)/1.055)^2.4 = (0.392/1.055)^2.4 = (0.3716)^2.4
ln(0.3716)=-0.990, ×2.4=-2.376, e^-2.376=0.0929
B: 176/255=0.690 → ((0.690+0.055)/1.055)^2.4=(0.745/1.055)^2.4=(0.7062)^2.4
ln(0.7062)=-0.348, ×2.4=-0.835, e^-0.835=0.434
L = 0 + 0.7152×0.0929 + 0.0722×0.434 = 0.0664 + 0.0313 = 0.0977
Contrast vs white = 1.05/(0.0977+0.05) = 1.05/0.1477 = 7.11. That's above 3:1. Good enough for focus indicator.

OK #0056b0 focus is fine at 7.1:1 against white.

But wait, the focus outline also appears around the toggle button which has a border. And around links. As long as it's 3:1 against adjacent it's fine. 7.1:1 against white header is good.

Let me finalize.

Now let me reconsider the mobile dropdown positioning. When I absolutely position the nav, it positions relative to the nearest positioned ancestor. The header is not positioned (no position: relative). So the dropdown would position relative to the viewport/initial containing block. That could misplace it. Let me add `position: relative` to the header so the dropdown positions correctly.

Let me add `position: relative` to `.site-header`.

Also, I should make sure the dropdown doesn't get cut off. For simplicity, I'll position it at top:100%, left:0 or right:0. Let me put it to align under the toggle. Since the nav is at the right (justify-content space-between puts nav on right), let me position the dropdown at right:0.

Actually, let me reconsider the layout. The header uses justify-content: space-between, so site-name is on left, nav on right. On mobile, the toggle is part of nav. When dropdown opens, I want it under the toggle. Let me position it right:0 (aligned to right edge of header, matching nav position).

Let me write the final CSS.

Let me also think about whether the `<ul>` needs `role` or anything. No, nav + ul + li + a is semantic and accessible.

The button's accessible name: I put text "Menu" inside the button, so its accessible name is "Menu". Good. The aria-controls points to primary-nav. Good.

Let me also add `type="button"` to the button to prevent form submission (good practice, though not in a form). I'll add it.

Let me also consider: should the nav have the button and ul. Yes.

Now, one more accessibility thing: the links use hash anchors (#home etc.) which point to non-existent sections. That's fine for this task; the requirement says links to #home etc. I could add sections but not required. The requirement says "exactly 4 links, in this order: Home (#home), etc." So href="#home" etc. Good.

Let me also add an h1 in main. Good.

Let me also think about the title. Set a proper title.

Let me also consider focus management. When menu opens, focus stays on the toggle (we don't move it). That's acceptable — we don't need to move focus into the menu. When Escape closes, focus returns to toggle. Good.

Let me also handle the case where the user clicks outside to close — not required, skip.

Let me finalize all files.

Actually, let me reconsider the mobile menu display approach once more. Using `display: none` / `display: flex` with absolute positioning. When not open, `display:none` removes it from flow. When open, it appears as absolute dropdown. Good.

But there's a concern: on desktop (min-width 768), I set `#primary-nav { display: flex }` and toggle `display:none`. The `is-open` class from mobile doesn't matter because display:flex overrides. Good.

Let me also make sure that on desktop the `is-open` class being present (if user resized from mobile) doesn't cause issues. Since desktop sets display:flex regardless, it's fine.

Let me write it all out.

One more: I want the header to look decent. Let me add a max-width container maybe. Not required. Keep simple.

Let me also ensure the body has some padding so content isn't hidden under a fixed header — but header isn't fixed, it's static. Fine.

Let me write the final files.

For app.js, let me also consider using a data attribute approach vs class. I'll use both: aria-expanded on button, and is-open class on ul for CSS. That's clean.

Let me also add a small enhancement: close menu on Escape only when open. Done.

Let me also think about whether to use `querySelector` for body keydown — document-level keydown is fine.

Let me finalize.

Actually, I realize I should double-check: the requirement says "Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle." My handler does exactly that. Good.

Let me also consider: should I prevent default hash navigation? Not required. The links are just anchors. Fine.

Let me write the files now.

Let me reconsider the CSS for the toggle button visibility. On mobile, toggle is visible (it's a button, naturally displayed). On desktop, `display:none`. I set `#menu-toggle { display: inline-block }` in mobile media query — actually a button is inline-block by default, so I could omit, but explicit is fine. On desktop I set `display: none`. Good.

Let me make sure the mobile list is hidden by default. I set `#primary-nav { display: none }` in mobile query, and `#primary-nav.is-open { display: flex }`. Good.

Now let me write everything.

Let me reconsider: I want the dropdown to not overlap in a way that breaks accessibility. It's fine.

Final CSS:

```css
:root {
  --bg: #ffffff;
  --text: #141414;
  --link: #0b4a8c;
  --link-hover: #08345f;
  --focus: #0056b0;
  --border: #d0d0d0;
}

*, *::before, *::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  color: var(--text);
  background: #fff;
  line-height: 1.5;
}

.site-header {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1.25rem;
  background: var(--bg);
  border-bottom: 1px solid var(--border);
}

.site-name {
  font-weight: 700;
  font-size: 1.25rem;
  color: var(--text);
  text-decoration: none;
}

.site-name:hover {
  text-decoration: underline;
}

.site-name:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
  border-radius: 2px;
}

nav {
  display: flex;
  align-items: center;
  gap: 1rem;
}

#menu-toggle {
  font: inherit;
  font-size: 1rem;
  padding: 0.5rem 0.9rem;
  cursor: pointer;
  color: var(--text);
  background: #fff;
  border: 1px solid var(--text);
  border-radius: 4px;
}

#menu-toggle:hover {
  background: #f2f2f2;
}

#menu-toggle:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  gap: 1.25rem;
}

#primary-nav a {
  color: var(--link);
  text-decoration: none;
  padding: 0.5rem 0.25rem;
  display: block;
}

#primary-nav a:hover {
  text-decoration: underline;
  color: var(--link-hover);
}

#primary-nav a:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
  border-radius: 2px;
}

@media (max-width: 767px) {
  #menu-toggle {
    display: inline-block;
  }
  #primary-nav {
    display: none;
    flex-direction: column;
    position: absolute;
    top: 100%;
    right: 0;
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: 4px;
    padding: 0.5rem 1rem;
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.12);
    min-width: 180px;
  }
  #primary-nav.is-open {
    display: flex;
  }
  #primary-nav li {
    padding: 0.125rem 0;
  }
}

@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }
  #primary-nav {
    display: flex;
    flex-direction: row;
  }
}

main {
  padding: 2rem 1.25rem;
}
```

Wait, I need to double check the focus-visible outline doesn't get clipped by the header's overflow. The header doesn't have overflow hidden, so outline is fine. The dropdown has border-radius but outline will show. Fine.

Hmm, one issue: on mobile, the dropdown is absolutely positioned and will overlap the main content. That's typical for mobile nav. Acceptable.

Let me reconsider: should the dropdown be positioned relative to nav or header? Header has position:relative, nav doesn't. The dropdown is inside nav, so it positions relative to nearest positioned ancestor = header (position:relative). top:100% places it right below the header. right:0 aligns to right. Good.

Now app.js:

```js
(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  function isOpen() {
    return toggle.getAttribute('aria-expanded') === 'true';
  }

  function closeMenu() {
    toggle.setAttribute('aria-expanded', 'false');
    nav.classList.remove('is-open');
  }

  function openMenu() {
    toggle.setAttribute('aria-expanded', 'true');
    nav.classList.add('is-open');
  }

  toggle.addEventListener('click', function () {
    if (isOpen()) {
      closeMenu();
    } else {
      openMenu();
    }
  });

  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' && isOpen()) {
      closeMenu();
      toggle.focus();
    }
  });
})();
```

This is good. Let me also consider adding a resize handler to reset state — not required, skip.

Now index.html:

```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Acme Co</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <header class="site-header">
    <a class="site-name" href="#home">Acme Co</a>
    <nav aria-label="Main">
      <button type="button" id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">Menu</button>
      <ul id="primary-nav">
        <li><a href="#home">Home</a></li>
        <li><a href="#about">About</a></li>
        <li><a href="#pricing">Pricing</a></li>
        <li><a href="#contact">Contact</a></li>
      </ul>
    </nav>
  </header>
  <main>
    <h1>Welcome to Acme Co</h1>
    <p>Resize the browser window to see the responsive header behaviour.</p>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

This satisfies all requirements. Let me double-check each:

1. Header with site-name link and nav aria-label="Main". ✓
2. Button id menu-toggle aria-controls primary-nav aria-expanded="false" accessible name "Menu". ✓ (text content "Menu")
   ul id primary-nav with 4 links in order Home(#home), About(#about), Pricing(#pricing), Contact(#contact). ✓
3. Mobile ≤767px: toggle visible, list hidden until clicked. Click opens (aria-expanded true, links stacked vertically). Click closes. Escape closes and focus returns to toggle. ✓
4. Desktop ≥768px: toggle not visible, 4 links on single horizontal row. ✓
5. main with h1. ✓
6. WCAG contrast. Text #141414 on white ~18:1. Links #0b4a8c ~8.85:1. Focus #0056b0 ~7.1:1. ✓

All good. Let me also verify the accessible name of the button. The button has text "Menu" and no aria-label, so accessible name = "Menu". ✓

Let me also verify aria-expanded starts as "false" (string) in HTML. Yes, I wrote aria-expanded="false". ✓

I think this is complete. Let me also make sure there are no issues with the button being inside nav and the nav having aria-label. Good.

Let me reconsider one thing about the mobile dropdown overlapping content and whether that could be considered an accessibility issue. It's a standard pattern and doesn't create violations. Fine.

Let me also double check: the requirement says "the list is hidden until the toggle is clicked." My CSS hides it with display:none and shows on is-open class added by click. ✓

I'm confident. Let me write the final answer.

Actually, let me reconsider the focus outline color contrast more carefully for the links. The focus outline appears around link text on white background. #0056b0 on white = 7.1:1 > 3:1. Good. Around the toggle button which has white background and dark border — outline on white part is 7.1:1. Good. Around site-name on white — 7.1:1. Good.

Everything checks out.

Let me also make sure I'm not missing the requirement about the toggle's accessible name being "Menu". Some might argue using aria-label, but text content works. I'll keep text content "Menu" which gives accessible name "Menu". 

Let me finalize and present.

I'll present all three files.