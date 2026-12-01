Let me build this responsive, accessible site header. I need to edit all three files: index.html, style.css, and app.js.

Let me think through the requirements carefully:

1. A `<header>` containing a site-name link and a `<nav aria-label="Main">`.
2. Inside the nav: a `<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">` whose accessible name is "Menu", and a `<ul id="primary-nav">` with exactly 4 links: Home (`#home`), About (`#about`), Pricing (`#pricing`), Contact (`#contact`).
3. Viewport up to 767px: toggle visible, list hidden until toggle clicked. Clicking opens (`aria-expanded="true"`, links visible stacked vertically). Escape closes and moves focus back to toggle.
4. Viewport 768px+ : toggle hidden, 4 links visible on single horizontal row.
5. Page has `<main>` with `<h1>`.
6. No WCAG 2 A/AA violations (color contrast included).

Let me write the HTML first.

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
    <a class="site-name" href="#home">My Site</a>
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
    <h1>Welcome to My Site</h1>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Now the CSS. I need to think about color contrast. Let me use dark text on light background or light text on dark background.

Let me use a dark header with light text. For contrast, I'll use a near-black background like #1a1a1a with white text. Actually, let me pick colors that definitely pass WCAG AA.

Let me use:
- Header background: #1f2937 (dark slate) 
- Text: #ffffff (white) - contrast ratio is very high, passes.

For links, I want them visible. Let me use a lighter accent. Links on dark background... let me use #93c5fd (light blue) which has decent contrast on #1f2937.

Actually, let me compute contrast ratios to be safe.

WCAG AA requires 4.5:1 for normal text, 3:1 for large text.

Let me use:
- Background: #1f2937 (rgb 31, 41, 55)
- White text: #ffffff (255, 255, 255) - contrast ~15:1, passes easily.
- Link color: Let me use #bfdbfe (rgb 191, 219, 254) - light blue. Contrast on #1f2937?

Luminance calculation:
For #1f2937: R=31, G=41, B=55
For #bfdbfe: R=191, G=219, B=254

Relative luminance L = 0.2126*R + 0.7152*G + 0.0722*B (after linearization)

Let me just pick safe colors. White text on dark background is safe. For links, I'll use a light blue that's clearly readable. Let me use #93c5fd.

Actually, to be safe, let me make links white too, or use a clearly light color. Let me use #e5e7eb (light gray) for links which is very close to white.

Hmm, but then links and normal text look the same. That's fine for contrast. Let me use a distinct but safe link color.

Let me compute for #93c5fd on #1f2937:

#93c5fd: R=147, G=197, B=253
Normalize: 
R: 147/255 = 0.5765 -> ((0.5765+0.055)/1.055)^2.4 = (0.5986)^2.4
Let me compute: 0.5986^2.4. ln(0.5986) = -0.5133, *2.4 = -1.232, e^-1.232 = 0.2917
G: 197/255 = 0.7725 -> ((0.7725+0.055)/1.055)^2.4 = (0.7844)^2.4
ln(0.7844) = -0.2429, *2.4 = -0.583, e^-0.583 = 0.5584
B: 253/255 = 0.9922 -> ((0.9922+0.055)/1.055)^2.4 = (0.9926)^2.4
ln(0.9926) = -0.00743, *2.4 = -0.0178, e^-0.0178 = 0.9824

L = 0.2126*0.2917 + 0.7152*0.5584 + 0.0722*0.9824
= 0.0620 + 0.3994 + 0.0709 = 0.5323

For #1f2937: R=31, G=41, B=55
R: 31/255 = 0.1216 -> ((0.1216+0.055)/1.055)^2.4 = (0.1674)^2.4
ln(0.1674) = -1.787, *2.4 = -4.289, e^-4.289 = 0.0137
G: 41/255 = 0.1608 -> ((0.1608+0.055)/1.055)^2.4 = (0.2045)^2.4
ln(0.2045) = -1.587, *2.4 = -3.809, e^-3.809 = 0.0222
B: 55/255 = 0.2157 -> ((0.2157+0.055)/1.055)^2.4 = (0.2566)^2.4
ln(0.2566) = -1.360, *2.4 = -3.264, e^-3.264 = 0.0382

L = 0.2126*0.0137 + 0.7152*0.0222 + 0.0722*0.0382
= 0.00291 + 0.01588 + 0.00276 = 0.02155

Contrast ratio = (0.5323 + 0.05) / (0.02155 + 0.05) = 0.5823 / 0.07155 = 8.14:1

That passes AA. Good. #93c5fd on #1f2937 gives ~8:1.

Actually, let me keep it simpler and just use white text with a hover state. But having a distinct link color is nice. Let me use #93c5fd.

For the main content area, let me use a light background #f9fafb with dark text #111827. That's high contrast.

Let me also think about focus states for accessibility. I need visible focus indicators. Let me add :focus-visible styles.

Now let me think about the responsive behavior.

Up to 767px (mobile):
- Toggle visible
- List hidden
- When open, list shows stacked vertically

768px+ (desktop):
- Toggle hidden
- List visible in horizontal row

For the desktop layout, I'll use flexbox on the header to put site-name and nav side by side, and the ul as a horizontal row.

For mobile, the list is hidden (display: none) by default, and shown when the parent nav has an "open" state.

Let me structure the CSS:

```css
/* Base/reset */
* { box-sizing: border-box; }

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  color: #111827;
  background: #f9fafb;
}

.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1.25rem;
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
  color: #93c5fd;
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
  background: #374151;
  color: #ffffff;
  border: 1px solid #4b5563;
  border-radius: 0.375rem;
  font-size: 1rem;
  cursor: pointer;
}

#menu-toggle:hover {
  background: #4b5563;
}

#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  gap: 1rem;
}

#primary-nav a {
  color: #ffffff;
  text-decoration: none;
  padding: 0.5rem 0.75rem;
  border-radius: 0.375rem;
}

#primary-nav a:hover,
#primary-nav a:focus-visible {
  background: #374151;
  color: #93c5fd;
}

main {
  padding: 2rem 1.25rem;
}

/* Focus visible */
:focus-visible {
  outline: 3px solid #93c5fd;
  outline-offset: 2px;
}

/* Mobile: up to 767px */
@media (max-width: 767px) {
  #menu-toggle {
    display: inline-flex;
  }

  #primary-nav {
    display: none;
    flex-direction: column;
    position: absolute;
    top: 100%;
    right: 0;
    background: #1f2937;
    padding: 0.5rem;
    min-width: 160px;
    border-top: 1px solid #4b5563;
  }

  /* Show when open */
  nav[aria-hidden="false"] #primary-nav,
  nav.open #primary-nav {
    display: flex;
  }
}

/* Desktop: 768px+ */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  #primary-nav {
    display: flex;
  }
}
```

Wait, I need to be careful. Let me use a class approach or attribute approach. Let me use the aria-expanded attribute on the button. I can target `#menu-toggle[aria-expanded="true"] ~ #primary-nav`. But the button comes before the ul in DOM order, so sibling selector works.

Actually, let me reconsider the mobile layout. If I use position: absolute for the dropdown, it needs the nav to be position: relative. Let me handle that.

Actually, a simpler approach for mobile: just show the list stacked below. Let me not use absolute positioning to keep it simple, but absolute is more typical for mobile menus. Let me use relative on nav and absolute on the list.

Let me reconsider. The requirement says "links visible and stacked vertically". So flex-direction: column. Good.

Let me use the sibling combinator:
```css
#menu-toggle[aria-expanded="true"] ~ #primary-nav {
  display: flex;
}
```

This works because the button and ul are siblings within nav.

But wait, there's a subtlety. In the mobile media query, I set #primary-nav to display:none. Then when aria-expanded is true, I set it to display:flex. That works.

Let me also make sure that when the menu is closed, the links are not accessible to keyboard users. Actually, the requirement just says hidden. But for true accessibility, I should also manage whether links are focusable. A common pattern is to use `inert` or hide from AT. But the requirement doesn't explicitly demand that. Let me keep it reasonably accessible by hiding via display:none which removes from tab order visually. Actually display:none does remove from tab order too. Good.

Hmm, but there's the concern: when closed on mobile, the links are display:none so they're not focusable. Good. When open, they're flex and focusable. Good.

Let me also consider: should I add aria-hidden to the nav or list when closed? Some guidelines suggest it. But with display:none it's already hidden from AT in most cases... actually display:none does hide from AT. So it's fine.

Let me now write the JavaScript.

```js
(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');
  var parentNav = nav.parentElement; // the <nav>

  function isOpen() {
    return toggle.getAttribute('aria-expanded') === 'true';
  }

  function openMenu() {
    toggle.setAttribute('aria-expanded', 'true');
  }

  function closeMenu(moveFocus) {
    toggle.setAttribute('aria-expanded', 'false');
    if (moveFocus) {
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

Wait, there's a concern about the Escape key handler being global. That's fine for this task. But let me make sure it only acts when the menu is open.

Also, I should consider: when the viewport is resized to desktop (768px+), the toggle is hidden and the nav shows the horizontal list. The aria-expanded state doesn't matter for desktop because CSS controls visibility. But it might be good to reset it. Actually, since desktop uses `display: flex` on the list regardless, and toggle is `display:none`, the aria-expanded state is irrelevant visually. But for correctness, if someone resizes from mobile-open to desktop, the list shows horizontally anyway. That's fine.

Let me also handle the case where Escape should move focus back to toggle. I've done that.

Now, one more consideration: the accessible name. The button has text "Menu" so its accessible name is "Menu". Good. I don't need aria-label since the text content provides it. But the requirement says "whose accessible name is 'Menu'". Text content "Menu" provides that. Good.

Let me double check the button markup:
```html
<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">Menu</button>
```
Good.

Now let me reconsider the color contrast for the toggle button. Background #374151, text white. That's fine (high contrast).

For the nav links on hover, background #374151 with text #93c5fd - that's the same as computed earlier, ~8:1. Good.

Let me reconsider the main content. Background #f9fafb, text #111827. That's high contrast, passes.

Let me also think about whether I need to worry about the `<title>`. I'll set it to something meaningful like "My Site".

Now let me refine the CSS for a cleaner result. Let me reconsider the mobile dropdown positioning. I'll make nav position relative.

Actually, let me reconsider whether to use absolute positioning or just flow. For a mobile menu that drops down, absolute positioning is cleaner. But if the header is at the top, the dropdown would appear below it. Let me use position relative on nav and absolute on the ul with top: 100%.

But there's an issue: if I use absolute positioning, the nav's flex layout might collapse. Let me think. The nav is display:flex with the toggle and the ul. If the ul is absolutely positioned, it's removed from flow, so nav only contains the toggle in terms of layout. That's fine.

Let me finalize:

```css
nav {
  position: relative;
  display: flex;
  align-items: center;
  gap: 1rem;
}
```

Then ul absolute in mobile.

Let me write the final CSS.

Actually, let me reconsider the focus outline. `:focus-visible` with outline is good. But I put it as a global `:focus-visible` selector. Let me keep it but make sure it doesn't interfere. Actually a global focus-visible outline is fine.

Let me also add a skip link? Not required. I'll skip it to keep focused on requirements, but it wouldn't hurt. The task says no WCAG violations. A skip link is recommended but not strictly required for AA. I'll leave it out to avoid scope creep, but actually adding one is harmless and improves a11y. Hmm, but it could introduce layout concerns. Let me keep it minimal and focused.

Actually, let me reconsider requirement 6: "No WCAG 2 A/AA accessibility violations (colour contrast included)." The main things: color contrast, accessible names, keyboard operability, focus visibility, semantic structure. I've covered these.

Let me make sure the header has proper structure and that there's a single main heading.

Let me also double-check: the `<nav aria-label="Main">` - good.

Now, one concern: on mobile, when the menu is closed, the links are display:none. But the toggle is the only visible nav control. Good.

Let me also think about whether the Escape handler should be scoped. If Escape is pressed anywhere, it closes. That's the requirement: "Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle." So global handler is fine.

Let me also consider clicking outside to close - not required. I'll skip.

Let me write everything out now.

Actually, let me reconsider the mobile menu open state styling. When open, I want the links stacked vertically. I'll set the ul to flex-direction: column. And position absolute so it drops down.

Let me also add a subtle transition? Not necessary and could complicate. I'll keep it simple with display toggling.

Let me reconsider: should the dropdown be aligned to the right or left? Let me align to the right edge of the nav (which is at the right side of the header). Actually, let me align right: 0. Or left: 0. Let me do right: 0 so it appears under the toggle. Since nav is at the end of header (justify-content: space-between), the toggle is at the right. So the dropdown should align right. Let me set right: 0.

Hmm, but actually let me reconsider the header layout. With justify-content: space-between, site-name is on the left, nav on the right. The toggle is inside nav at the right. So dropdown aligning right makes sense.

Let me finalize.

Let me write clean, well-commented code.

One more thing about the JS: I want to make sure the Escape handler doesn't prevent default or cause issues. Just close and focus.

Also, I realize I should consider: what if the user is on desktop and presses Escape? The menu is always open on desktop (display:flex from CSS). The isOpen() checks aria-expanded. On desktop, aria-expanded might be "false" (initial) but the list is shown via CSS. So Escape wouldn't "close" it because isOpen() is false, but CSS keeps it visible. That's fine because on desktop the toggle is hidden and the menu is always visible. No conflict.

But wait, there's a subtle issue: on desktop, if the user had opened the menu on mobile (aria-expanded=true), then resized to desktop, the aria-expanded stays true. That's fine. If they resize from desktop to mobile, aria-expanded is whatever it was. If it was false (desktop default), then on mobile the menu starts closed. That's the desired behavior. Good.

Actually, let me reset aria-expanded to false when transitioning to desktop via a resize listener, for cleanliness. Hmm, but that might be over-engineering. Let me think about whether it matters. On desktop, the toggle is display:none and list is display:flex regardless of aria-expanded. So the visual state is always correct on desktop. The aria-expanded only matters for the toggle's accessibility state, but the toggle isn't focusable when display:none. So it doesn't matter. I'll leave it.

Actually, to be safe and clean, let me add a resize handler that resets the mobile menu state when going to desktop. This prevents a scenario where the menu is "open" (aria-expanded=true) but then resized to mobile and... no wait, if resized to mobile with aria-expanded=true, the menu would open automatically. Is that desired? Probably the menu should start closed on mobile fresh load. But on resize from desktop to mobile, if aria-expanded was false, it starts closed. Good. If it was true (opened on desktop then resized to mobile), it opens. That's an edge case that's acceptable.

I'll keep it simple without resize handling. The requirements don't mention resize behavior explicitly.

Hmm, but let me reconsider. Let me add minimal resize handling to reset to closed state when at desktop, to keep things tidy. Actually, let me not overcomplicate. The core requirements are met.

Let me write the final files.

Let me reconsider the CSS media query breakpoints:
- Up to 767px: `@media (max-width: 767px)`
- 768px and wider: `@media (min-width: 768px)`

These are clean and non-overlapping. Good.

Let me write it all out.

Final HTML:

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
    <h1>Welcome to Acme Co</h1>
    <p>Resize the browser window to see the responsive header behaviour.</p>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Final CSS:

```css
/* ----- Base ----- */
*,
*::before,
*::after {
  box-sizing: border-box;
}

:root {
  --header-bg: #1f2937;
  --header-fg: #ffffff;
  --accent: #93c5fd;
  --accent-hover-bg: #374151;
  --nav-btn-bg: #374151;
  --nav-btn-border: #4b5563;
  --body-bg: #f9fafb;
  --body-fg: #111827;
}

html {
  -webkit-text-size-adjust: 100%;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
  color: var(--body-fg);
  background: var(--body-bg);
}

/* ----- Header ----- */
.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1.25rem;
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
  color: var(--accent);
}

nav {
  position: relative;
  display: flex;
  align-items: center;
  gap: 1rem;
}

/* ----- Toggle button ----- */
#menu-toggle {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.5rem 0.75rem;
  background: var(--nav-btn-bg);
  color: var(--header-fg);
  border: 1px solid var(--nav-btn-border);
  border-radius: 0.375rem;
  font: inherit;
  cursor: pointer;
}

#menu-toggle:hover {
  background: var(--accent-hover-bg);
}

/* ----- Nav list ----- */
#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  gap: 0.5rem;
}

#primary-nav a {
  display: block;
  padding: 0.5rem 0.75rem;
  color: var(--header-fg);
  text-decoration: none;
  border-radius: 0.375rem;
}

#primary-nav a:hover,
#primary-nav a:focus-visible {
  background: var(--accent-hover-bg);
  color: var(--accent);
}

/* ----- Main ----- */
main {
  max-width: 60rem;
  margin: 0 auto;
  padding: 2rem 1.25rem;
}

/* ----- Visible focus for keyboard users ----- */
:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

/* ----- Mobile: up to 767px ----- */
@media (max-width: 767px) {
  #menu-toggle {
    display: inline-flex;
  }

  #primary-nav {
    position: absolute;
    inset-inline-end: 0;
    top: 100%;
    flex-direction: column;
    min-width: 12rem;
    padding: 0.5rem;
    background: var(--header-bg);
    border: 1px solid var(--nav-btn-border);
    border-radius: 0.375rem;
    margin-top: 0.5rem;
    /* Hidden until toggled open */
    display: none;
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.25);
  }

  /* Show the list when the toggle reports it as expanded */
  #menu-toggle[aria-expanded="true"] ~ #primary-nav {
    display: flex;
  }
}

/* ----- Desktop: 768px and wider ----- */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  #primary-nav {
    display: flex;
  }
}
```

Wait, `inset-inline-end: 0` — this is a logical property. It should work in modern browsers. But to be safe and simple, let me use `right: 0`. Actually, logical properties are fine and modern. But let me use right: 0 for maximum compatibility. Hmm, either is fine. Let me use right: 0 to be safe.

Actually, let me reconsider. The dropdown aligning to the right makes sense since nav is on the right. Let me use `right: 0`.

Let me also double check: the toggle button has type="button" to prevent form submission issues (though it's not in a form, it's good practice).

Now the JS:

```js
(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  var navList = document.getElementById('primary-nav');

  if (!toggle || !navList) {
    return;
  }

  function isOpen() {
    return toggle.getAttribute('aria-expanded') === 'true';
  }

  function openMenu() {
    toggle.setAttribute('aria-expanded', 'true');
  }

  function closeMenu(focusToggle) {
    toggle.setAttribute('aria-expanded', 'false');
    if (focusToggle) {
      toggle.focus();
    }
  }

  // Click toggles the menu open/closed.
  toggle.addEventListener('click', function () {
    if (isOpen()) {
      closeMenu(false);
    } else {
      openMenu();
    }
  });

  // Escape closes the menu and returns focus to the toggle.
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' && isOpen()) {
      event.preventDefault();
      closeMenu(true);
    }
  });
})();
```

This looks good. Let me reconsider whether event.preventDefault() is needed for Escape. Not strictly, but harmless. Actually, it could prevent scrolling if Escape triggers something. Let me keep it minimal and remove preventDefault. Actually, it doesn't hurt. I'll leave it out to keep clean. Let me remove it.

Hmm, actually there's no default action for Escape on a button that needs preventing. I'll remove preventDefault.

Let me reconsider one accessibility aspect: when the menu is open on mobile and the user tabs through the links, that's fine. When closed, links are display:none so not focusable. Good.

Another aspect: should I add `aria-haspopup="dialog"`? No, it's a nav menu, not a dialog. Not needed.

Let me also reconsider: the requirement says the button's accessible name is "Menu". With text content "Menu", the accessible name is "Menu". Good. I could also add aria-label="Menu" but that's redundant. The text content suffices. Actually, having both text and aria-label would make aria-label win, still "Menu". I'll just use text content.

Let me finalize all three files.

Let me reconsider the contrast of the accent color used as text on white in the main area... Actually the accent is only used on the dark header background and for focus outlines. The focus outline on the toggle (dark bg) is fine. The focus outline on links in main? There are no links in main. The focus outline appears on the site-name (dark bg) and links (dark bg). All good.

Wait, actually the focus-visible outline is global. If focus moves to any element with the light body background... but the only interactive elements are in the header (dark bg). So the accent outline on dark bg is fine. Good.

Let me also verify the site-name hover color #93c5fd on #1f2937 header bg — computed ~8:1, passes. Good.

Now let me reconsider: is there any issue with the `#primary-nav a` being `display: block` inside flex items? The `<li>` is a flex item, and the `<a>` is display:block filling it. That's fine.

Let me also make sure the mobile dropdown links are full width. Since ul is min-width 12rem and links are block, they'll fill. Good.

I think this is complete. Let me also double check the breakpoint logic doesn't leave a gap. max-width: 767px and min-width: 768px cover everything with no gap. Good.

Let me write the final answer.

Actually, let me reconsider the mobile menu behavior once more. When closed (display:none), and clicked, aria-expanded=true, and CSS shows display:flex. Good. When clicked again, aria-expanded=false, display:none. Good.

One more: I want to ensure that on desktop, the `#menu-toggle[aria-expanded="true"] ~ #primary-nav` rule from the mobile query doesn't apply (since it's inside the mobile media query, it won't). And the desktop query sets `#primary-nav { display: flex }` which overrides. Good.

Let me also make sure the desktop `#menu-toggle { display: none }` takes precedence. In desktop media query, it's a direct rule. Good.

Alright, finalizing.

Let me reconsider whether I should include a small note or just the files. The task says "Reply with the COMPLETE new content of every file you change. For each file write its path on its own line, then a fenced code block." So I'll output the three files.

Let me make the code clean and complete.

Let me reconsider the `inset-inline-end` vs `right`. I'll use `right: 0`.

Final CSS media query for mobile:
```css
@media (max-width: 767px) {
  #menu-toggle {
    display: inline-flex;
  }

  #primary-nav {
    position: absolute;
    right: 0;
    top: 100%;
    flex-direction: column;
    min-width: 12rem;
    padding: 0.5rem;
    background: var(--header-bg);
    border: 1px solid var(--nav-btn-border);
    border-radius: 0.375rem;
    margin-top: 0.5rem;
    display: none;
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.25);
  }

  #menu-toggle[aria-expanded="true"] ~ #primary-nav {
    display: flex;
  }
}
```

Good.

I'm confident. Let me write the final output.