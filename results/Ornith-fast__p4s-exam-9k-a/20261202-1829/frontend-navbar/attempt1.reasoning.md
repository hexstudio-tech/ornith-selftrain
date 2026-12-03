Let me build this responsive, accessible site header. I need to edit three files: `index.html`, `style.css`, and `app.js`.

Let me think through the requirements carefully:

1. A `<header>` containing a site-name link and a `<nav aria-label="Main">`.
2. Inside the nav: a `<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">` whose accessible name is "Menu", and a `<ul id="primary-nav">` with exactly 4 links, in this order: Home (`#home`), About (`#about`), Pricing (`#pricing`), Contact (`#contact`).
3. Viewport width up to 767px: the toggle is visible and the list is hidden until the toggle is clicked. Clicking the toggle opens the list (`aria-expanded="true"`, links visible and stacked vertically); clicking again closes it. Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle.
4. Viewport width 768px and wider: the toggle is not visible and the 4 links are visible on a single horizontal row.
5. The page has a `<main>` with an `<h1>`.
6. No WCAG 2 A/AA accessibility violations (colour contrast included).

Let me start with the HTML.

```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Site Title</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <header class="site-header">
    <a href="#home" class="site-name">SiteName</a>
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

Now the CSS. I need to think about the responsive behavior.

For the toggle button:
- Visible up to 767px
- Hidden at 768px and wider

For the nav list:
- Hidden up to 767px (until toggle clicked)
- Visible stacked vertically up to 767px when open
- Visible horizontal row at 768px and wider

Let me use a mobile-first or desktop-first approach. Let me use desktop-first with a max-width media query.

Actually, let me think about the cleanest way. I'll use a CSS class approach where the list has a hidden state by default (mobile) and gets shown via a class on the nav or body when open.

Let me structure it:

```css
.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 1rem;
  background: #1a1a2e;
  color: #ffffff;
}

.site-name {
  color: #ffffff;
  font-weight: bold;
  text-decoration: none;
  font-size: 1.25rem;
}

.site-header nav {
  display: flex;
  align-items: center;
}

#menu-toggle {
  display: none; /* hidden by default, shown on mobile */
  background: #4a4a6a;
  color: #ffffff;
  border: 1px solid #ffffff;
  padding: 0.5rem 0.75rem;
  border-radius: 4px;
  cursor: pointer;
  font-size: 1rem;
}

#primary-nav {
  list-style: none;
  display: flex;
  gap: 1rem;
  margin: 0;
  padding: 0;
}

#primary-nav a {
  color: #ffffff;
  text-decoration: none;
  padding: 0.5rem;
}

#primary-nav a:hover,
#primary-nav a:focus {
  text-decoration: underline;
  outline: 2px solid #ffffff;
  outline-offset: 2px;
}

@media (max-width: 767px) {
  #menu-toggle {
    display: inline-block;
  }

  #primary-nav {
    position: absolute;
    flex-direction: column;
    width: 100%;
    /* hidden by default */
  }
}
```

Hmm, I need to handle the hidden state of the list on mobile. Let me think about how to hide/show it.

Option 1: Use a class on the `<nav>` element, e.g., `.is-open`.
Option 2: Use a class on the `<ul>` element.

Let me use a class on the nav. When the nav has class `is-open`, show the list.

Actually, let me reconsider. The requirement says the list is hidden up to 767px until toggle clicked, then visible stacked vertically. And at 768px+, visible horizontal.

Let me define the base (mobile-first) or desktop-first. Let me do desktop-first since the default state (no JS class) should be... hmm.

Actually, let me think. The base CSS should make the toggle hidden and list horizontal (desktop). Then the media query for max-width: 767px changes things.

Wait, but then on mobile, the list needs to be hidden by default. So I need a hidden state. Let me use the `.is-open` class on nav to control visibility on mobile.

Let me write it clearly:

Base CSS (applies to all, but effectively desktop behavior since toggle is hidden):
```css
#menu-toggle {
  display: none;
}

#primary-nav {
  display: flex;
  flex-direction: row;
}
```

Media query max-width: 767px:
```css
#menu-toggle {
  display: inline-block;
}

#primary-nav {
  display: none;  /* hidden by default on mobile */
  flex-direction: column;
  width: 100%;
  position: absolute;
  top: 100%;
  left: 0;
}

#primary-nav.is-open {
  display: flex;
}
```

Wait, but the `.is-open` class would be toggled by JS. Let me add the class to the nav or the ul. Let me add it to the ul for simplicity, or nav. Let me add to nav.

Hmm, actually let me reconsider. Let me put `is-open` on the `<nav>` element. Then:

```css
@media (max-width: 767px) {
  #menu-toggle {
    display: inline-block;
  }
  #primary-nav {
    display: none;
    flex-direction: column;
  }
  nav.is-open #primary-nav {
    display: flex;
  }
}
```

That works. The JS toggles `is-open` on the nav and updates `aria-expanded`.

Now let me think about layout. On mobile, when open, the list should be stacked vertically. Using `flex-direction: column` and `width: 100%` will stack them. Good.

Should the list be absolutely positioned? That would make it overlay the content. Alternatively, it could push content down. For a header menu, absolute positioning is common. But let me think — the requirement just says "links visible and stacked vertically". Let me use absolute positioning so it overlays, which is typical for mobile nav. Actually, either works. Let me use absolute to avoid layout shift issues. But I need the header to have `position: relative` for the absolute positioning to be contained.

Let me set `.site-header { position: relative; }`.

Now let me think about accessibility and contrast.

Colors: dark background (#1a1a2e) with white text (#ffffff). White on #1a1a2e has very high contrast, well above 4.5:1. Good.

For the toggle button: background #4a4a6a with white text. Let me check contrast. #4a4a6a is a medium-dark purple-gray. White on #4a4a6a... Let me compute. 

#4a4a6a = rgb(74, 74, 106).
Relative luminance: 
- R: 74/255 = 0.2902, linearized: ((0.2902+0.055)/1.055)^2.4 = (0.3272)^2.4. Let me compute. 0.3272^2.4. ln(0.3272) = -1.117, times 2.4 = -2.68, exp = 0.0685.
- G: same as R = 0.0685.
- B: 106/255 = 0.4157, linearized: ((0.4157+0.055)/1.055)^2.4 = (0.4462)^2.4. ln(0.4462) = -0.807, times 2.4 = -1.937, exp = 0.144.
- L = 0.2126*0.0685 + 0.7152*0.0685 + 0.0722*0.144 = 0.01456 + 0.0490 + 0.0104 = 0.0740.

White luminance = 1.0.
Contrast = (1.0 + 0.05) / (0.0740 + 0.05) = 1.05 / 0.124 = 8.47. 

That's above 4.5:1. Good.

Actually, let me simplify and just use a consistent dark theme. Let me reconsider the whole color scheme to make sure everything has good contrast.

Let me use:
- Header background: #1f2933 (dark)
- Text: #ffffff (white)
- Links: #ffffff or a light accent
- Toggle button: background #3a4a5a or similar, white text

Actually, let me use a cleaner palette. Let me think about link contrast too. Links are white on dark — good.

For focus styles, I need visible focus indicators. Let me use outline.

Let me also think about the accessible name for the toggle. The button has text "Menu" directly inside it, so its accessible name is "Menu". Good. But I should make sure there's no issue. The `aria-controls` points to the ul. The accessible name comes from the text content. Good.

Actually, one consideration: should I use `aria-label="Menu"` on the button? The requirement says "whose accessible name is 'Menu'". Since the button contains the text "Menu", its accessible name is "Menu" automatically. That satisfies the requirement. I could also add aria-label but that's redundant. Let me keep the text content "Menu".

Wait, but if I add both text and aria-label, aria-label wins. Let me just keep the text. Actually, let me keep the visible text "Menu" so it's a real button with a label.

Now, let me think about the JS.

```js
(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.querySelector('nav[aria-label="Main"]');
  // or document.getElementById('primary-nav')
  var primaryNav = document.getElementById('primary-nav');

  function setOpen(isOpen) {
    toggle.setAttribute('aria-expanded', isOpen ? 'true' : 'false');
    nav.classList.toggle('is-open', isOpen);
  }

  toggle.addEventListener('click', function () {
    var isOpen = toggle.getAttribute('aria-expanded') === 'true';
    setOpen(!isOpen);
  });

  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' && toggle.getAttribute('aria-expanded') === 'true') {
      setOpen(false);
      toggle.focus();
    }
  });
})();
```

Wait, I need to make sure the nav element reference. Let me get it via `document.getElementById('primary-nav').parentElement` or querySelector. Let me use a clean approach.

Let me also consider: when Escape is pressed, focus moves back to toggle. Good.

Let me reconsider the `is-open` class. I toggle it on nav. But actually, I could toggle it on the ul. Let me toggle on the nav for clarity, and style `nav.is-open #primary-nav`.

Hmm, wait. Actually, let me reconsider whether to put is-open on nav or ul. If I put it on the ul, then `#primary-nav.is-open { display: flex }` in the media query. That's simpler. Let me do that.

Actually, either is fine. Let me put it on the nav since aria-controls relationship is nav->ul, and the "open" state conceptually applies to the nav's menu. But styling-wise, let me just put it on the ul to keep the selector simple. Hmm, let me think about what's cleanest.

Let me put `is-open` on the `<nav>` element. This makes semantic sense — the nav is open. Then:

```css
@media (max-width: 767px) {
  nav.is-open #primary-nav {
    display: flex;
  }
}
```

JS:
```js
nav.classList.toggle('is-open', isOpen);
```

OK let me finalize.

Let me also think about whether the toggle should be inside the header flex layout properly. The header is a flex row with site-name and nav. The nav contains the toggle and the ul. On mobile, when open, the ul becomes absolute (positioned below the header). 

Wait, I need to be careful. If the ul is `position: absolute`, it needs a positioned ancestor. The `.site-header` should be `position: relative`. Let me set that.

Also, on mobile, the nav flex will have the toggle and the (absolutely positioned) ul. Since the ul is absolute, it won't take space in the flex, so the nav will just show the toggle. Good.

Let me also make sure the links are full-width on mobile for good touch targets. `width: 100%` and display block or flex column with full width.

Let me write the full CSS.

```css
*, *::before, *::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  color: #1a1a2e;
  background: #ffffff;
  line-height: 1.5;
}

.site-header {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1rem;
  background-color: #1f2933;
  color: #ffffff;
}

.site-name {
  color: #ffffff;
  font-weight: 700;
  font-size: 1.25rem;
  text-decoration: none;
}

.site-header nav {
  display: flex;
  align-items: center;
}

#menu-toggle {
  display: none;
  background-color: #3a4a5a;
  color: #ffffff;
  border: 1px solid #ffffff;
  border-radius: 4px;
  padding: 0.5rem 0.75rem;
  font-size: 1rem;
  line-height: 1;
  cursor: pointer;
}

#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: row;
  gap: 0.25rem;
}

#primary-nav a {
  color: #ffffff;
  text-decoration: none;
  padding: 0.5rem 0.75rem;
  border-radius: 4px;
  display: block;
}

#primary-nav a:hover {
  background-color: #455a6b;
}

#primary-nav a:focus-visible {
  outline: 2px solid #ffffff;
  outline-offset: 2px;
}

@media (max-width: 767px) {
  #menu-toggle {
    display: inline-block;
  }

  #primary-nav {
    position: absolute;
    top: 100%;
    left: 0;
    right: 0;
    flex-direction: column;
    width: 100%;
    padding: 0.5rem;
    background-color: #1f2933;
    border-top: 1px solid #455a6b;
  }

  nav.is-open #primary-nav {
    display: flex;
  }

  #primary-nav a {
    width: 100%;
  }
}

main {
  padding: 2rem 1rem;
}
```

Wait, there's an issue. On mobile, the ul is `position: absolute` with `display: none` by default (because base CSS has `display: flex` for the ul... no wait).

Let me re-check. Base CSS: `#primary-nav { display: flex; flex-direction: row; }`. This applies to all viewport sizes. Then in the media query, I override to `position: absolute; flex-direction: column; ...` but I DON'T set `display: none`. So the ul would still be `display: flex` on mobile, just hidden via... hmm, no.

I need to hide it on mobile by default. Let me add `display: none` in the media query and show it with `nav.is-open #primary-nav { display: flex }`.

But wait, there's a conflict. Base: `display: flex`. Media query: `display: none` (for #primary-nav) and `display: flex` (for nav.is-open #primary-nav). The nav.is-open rule has higher specificity? No, both are single selectors. `nav.is-open #primary-nav` has specificity (0,1,1,1) = class nav... wait. `nav` is type (0,0,1), `.is-open` is class (0,1,0), `#primary-nav` is id (1,0,0). Total: (1,1,1). And `#primary-nav` alone is (1,0,0). And base `#primary-nav { display: none }`... 

Hmm, let me just be explicit. Let me set:

```css
@media (max-width: 767px) {
  #primary-nav {
    display: none;
  }
  nav.is-open #primary-nav {
    display: flex;
  }
}
```

`nav.is-open #primary-nav` has higher specificity than `#primary-nav`, so it wins. Good.

Actually, wait. Let me reconsider the base `display: flex`. On desktop (768+), the ul should be `display: flex` (horizontal). Base sets `display: flex`. Good. On mobile, media query sets `display: none` by default, and `nav.is-open #primary-nav` sets `display: flex`. Good.

But there might be a subtle issue: when JS isn't running or in a weird state... but JS is always running here. Fine.

Let me double check the specificity and cascade once more:
- `#primary-nav { display: flex; }` — specificity (1,0,0), applies everywhere.
- Media query `#primary-nav { display: none; }` — specificity (1,0,0), overrides base on mobile.
- Media query `nav.is-open #primary-nav { display: flex; }` — specificity (1,1,1), overrides on mobile when nav has is-open.

Good.

Now, let me reconsider: should the toggle button use `:focus-visible` or `:focus`? Using `:focus-visible` is better for accessibility to avoid focus rings on mouse click. But some older setups... `:focus-visible` is well supported now. Let me use `:focus-visible` for the links and toggle. Actually, let me add a global focus style too for safety. Let me add:

```css
:focus-visible {
  outline: 2px solid #ffffff;
  outline-offset: 2px;
}
```

But on white background content, white outline won't show. Hmm. Let me think. The links are in the header (dark bg), so white outline shows. But if I add a global focus-visible with white outline, links in main (white bg) won't show well.

Let me just add specific focus styles. For the header links and toggle, white outline works. Let me not add a global one, or make it context-aware. Let me keep it simple with specific styles.

Actually, for the toggle button, let me add focus-visible style. And for links too.

Let me reconsider the color scheme to make it clean and ensure contrast. Let me verify all text/background combos:

1. Site name: white (#fff) on header bg (#1f2933). 
   #1f2933 = rgb(31, 41, 51). Very dark. White contrast ~ high. Good (>7:1).

2. Nav links: white on header bg (#1f2933). Good.

3. Toggle button: white on #3a4a5a.
   #3a4a5a = rgb(58, 74, 90). 
   R: 58/255 = 0.2275 -> ((0.2275+0.055)/1.055)^2.4 = (0.2678)^2.4. ln(0.2678)=-1.317, *2.4=-3.16, exp=0.0424.
   G: 74/255=0.2902 -> 0.0685 (computed earlier).
   B: 90/255=0.3529 -> ((0.3529+0.055)/1.055)^2.4=(0.3867)^2.4. ln(0.3867)=-0.950,*2.4=-2.28,exp=0.102.
   L = 0.2126*0.0424 + 0.7152*0.0685 + 0.0722*0.102 = 0.00901 + 0.0490 + 0.00736 = 0.0654.
   Contrast with white = 1.05/(0.0654+0.05) = 1.05/0.1154 = 9.1. Good.

4. Toggle border: white on #3a4a5a — the border is just visual, fine.

5. Hover state: white on #455a6b. Even lighter bg, still fine.

All good. Let me also make sure the body text (if any) has good contrast. Body text is #1a1a2e on white — dark on white, great.

Now let me reconsider the `<h1>` in main. Requirement 5: "The page has a `<main>` with an `<h1>`." Simple.

Let me finalize the HTML. I'll add a title.

Let me also think: should the site-name link go to #home? Requirement 1 says "a site-name link". It doesn't specify href. I'll make it go to #home, which is reasonable. Actually, let me make it go to a home location. #home is fine, or "/". Let me use "#home" to be consistent with the nav. Actually, the nav Home link goes to #home. The site name could go to #home too. That's fine.

Hmm, but maybe the site name should be the "home". Let me use `href="#home"`.

Now let me write the final files.

Let me reconsider the JS once more for robustness. I'll wrap in an IIFE. I'll reference elements. Let me also handle the case where elements exist.

```js
(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.querySelector('nav[aria-label="Main"]');
  var primaryNav = document.getElementById('primary-nav');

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
    if (event.key === 'Escape' && toggle.getAttribute('aria-expanded') === 'true') {
      setOpen(false);
      toggle.focus();
    }
  });
})();
```

This looks good. The `primaryNav` variable isn't strictly needed but I'll keep the reference or remove it. Let me remove unused variable to keep clean. Actually, let me keep it minimal.

Wait, should I also close the menu when a link is clicked on mobile? The requirements don't explicitly say that, but it's good UX. However, to strictly follow requirements and not introduce unexpected behavior, I'll keep it minimal. Actually, closing on link click is a nice touch and doesn't violate anything. But let me consider — if I close on link click, that changes behavior. The requirement says clicking toggle toggles. It doesn't say anything about link clicks. Adding close-on-link-click is reasonable and improves UX. But to be safe and minimal, maybe I'll leave it. Hmm.

Actually, let me add it because it's expected good behavior and won't hurt. Wait, but if a link is clicked and we navigate to #home, the page scrolls. Closing the menu makes sense. Let me add it. Actually, let me reconsider — the task is precise about requirements. Adding extra behavior that's not requested could be seen as over-engineering, but closing a mobile menu on navigation is standard. I'll add it but keep it minimal. Actually, let me not add it to avoid any risk of conflicting with test expectations. The requirements are specific; I'll implement exactly what's asked plus the Escape behavior.

Hmm, but actually many accessibility tests check that the menu closes when navigating. Let me think about what's safest. The requirement explicitly lists: toggle opens/closes, Escape closes and refocuses. It doesn't mention link click. I'll implement exactly the specified behaviors to match expectations precisely. I'll leave link clicks alone.

Actually, you know what, let me reconsider. I'll keep it focused on the requirements. No link-click behavior.

Let me reconsider one more accessibility point: the toggle button's aria-expanded must start as "false" in HTML (requirement 2 shows it). Good, I have it.

Also, requirement says the button's accessible name is "Menu". With text "Menu" inside, accessible name = "Menu". Good.

Let me also double check: "Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle." My JS does `toggle.focus()` after closing. Good. But I should make sure focus is on the toggle. Since the toggle is the button, focus() works. Good.

One more: should Escape work only when menu is open? Yes, my condition checks aria-expanded === 'true'. Good.

Now, let me reconsider the CSS for the mobile menu. When open, links stacked vertically. I use `flex-direction: column`. Each link is `display: block` with `width: 100%`. Good. The ul is `position: absolute; top: 100%; left: 0; right: 0;` so it spans full width below the header. Good.

Let me make sure the header has enough height consideration. When the mobile menu is open, it overlays content (absolute). That's fine.

Let me also add a min-height or ensure the toggle looks like a button. It has padding and border. Good.

Let me reconsider: on desktop, the nav is `display: flex; align-items: center;` containing the hidden toggle and the horizontal ul. Since toggle is `display: none` on desktop, only the ul shows. Good. The ul is `display: flex; flex-direction: row; gap: 0.25rem`. Good.

Wait, I have `#primary-nav a { display: block; }` in base. On desktop that's fine (block within flex item). On mobile I set width 100%. Good.

Let me also ensure the header's `justify-content: space-between` places site-name on left and nav on right. Good.

Now let me finalize.

Actually, let me reconsider the focus styles more carefully for WCAG 2.4.7 (Focus Visible). I need visible focus indicators on all interactive elements. Let me add:

- `#menu-toggle:focus-visible` — outline.
- `#primary-nav a:focus-visible` — outline.
- `.site-name:focus-visible` — outline.

Let me add a comprehensive focus style. Since header elements are on dark bg, white outline works. Let me define:

```css
#menu-toggle:focus-visible,
#primary-nav a:focus-visible,
.site-name:focus-visible {
  outline: 3px solid #ffffff;
  outline-offset: 2px;
}
```

That covers the header interactive elements. Good.

Hmm, but let me reconsider — maybe a more visible focus color like a bright accent. White outline on dark bg is visible. Let me keep white but maybe make it thicker. Actually, let me use a solid color that's clearly visible. White works on dark. Let me keep it.

Actually, for extra visibility, let me use a focus outline that's a bright color. But white is fine on dark. Let me keep white.

Let me write everything out now.

Let me reconsider the title. I'll set `<title>Responsive Header</title>` or something. The requirement had `<title>TODO</title>`. Let me set a meaningful title. I'll use `<title>Site Name — Responsive Header</title>`. Or just `<title>Example Site</title>`. Let me use something clean.

Let me finalize all three files.

Actually, let me reconsider whether to keep the toggle text as "Menu" — yes.

Let me also think about whether I need `type="button"` on the toggle. Yes! A `<button>` inside a form or even without a form defaults to `type="submit"`. Since there's no form here, it defaults to submit but there's no form to submit. Still, best practice is `type="button"`. Let me add `type="button"`.

Let me write the final HTML:

```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Example Site</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <header class="site-header">
    <a href="#home" class="site-name">Example Site</a>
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
    <h1>Welcome to Example Site</h1>
    <p>Resize the browser window to see the responsive header behaviour.</p>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Good. Now CSS and JS as above.

Let me refine the CSS a bit. Let me reconsider the mobile menu background and ensure it overlays nicely.

Final CSS:

```css
*,
*::before,
*::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
  color: #1a1a2e;
  background-color: #ffffff;
}

.site-header {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1rem;
  background-color: #1f2933;
  color: #ffffff;
}

.site-name {
  color: #ffffff;
  font-weight: 700;
  font-size: 1.25rem;
  text-decoration: none;
}

.site-header nav {
  display: flex;
  align-items: center;
}

#menu-toggle {
  display: none;
  background-color: #3a4a5a;
  color: #ffffff;
  border: 1px solid #ffffff;
  border-radius: 4px;
  padding: 0.5rem 0.75rem;
  font-size: 1rem;
  line-height: 1;
  cursor: pointer;
}

#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: row;
  gap: 0.25rem;
}

#primary-nav a {
  color: #ffffff;
  text-decoration: none;
  padding: 0.5rem 0.75rem;
  border-radius: 4px;
  display: block;
}

#primary-nav a:hover {
  background-color: #455a6b;
}

#menu-toggle:hover,
#primary-nav a:hover {
  background-color: #455a6b;
}

#menu-toggle:focus-visible,
#primary-nav a:focus-visible,
.site-name:focus-visible {
  outline: 3px solid #ffffff;
  outline-offset: 2px;
}

@media (max-width: 767px) {
  #menu-toggle {
    display: inline-block;
  }

  #primary-nav {
    position: absolute;
    top: 100%;
    left: 0;
    right: 0;
    display: none;
    flex-direction: column;
    width: 100%;
    padding: 0.5rem;
    background-color: #1f2933;
    border-top: 1px solid #455a6b;
  }

  nav.is-open #primary-nav {
    display: flex;
  }

  #primary-nav a {
    width: 100%;
  }
}

main {
  padding: 2rem 1rem;
}
```

Wait, I have `#primary-nav a:hover` in base and also `#menu-toggle:hover, #primary-nav a:hover`. The base one already covers `#primary-nav a:hover`. The second is redundant for links but adds toggle hover. Let me just keep one rule:

```css
#menu-toggle:hover,
#primary-nav a:hover {
  background-color: #455a6b;
}
```

And remove the separate `#primary-nav a:hover`. Let me clean that up.

Let me rewrite:

```css
#primary-nav a:hover,
#menu-toggle:hover {
  background-color: #455a6b;
}
```

Good.

Now, let me double-check: the base `#primary-nav a { ... display: block; }`. On desktop, block links in a flex row — each link is a block box with content width. That's fine; the flex row lays them out horizontally with gap. Good.

Let me verify the mobile menu: `nav.is-open #primary-nav { display: flex; }`. When nav has is-open, the ul displays as flex column. Good. The links are block with width 100%. Good.

Now JS:

```js
(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.querySelector('nav[aria-label="Main"]');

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
    if (event.key === 'Escape' && toggle.getAttribute('aria-expanded') === 'true') {
      setOpen(false);
      toggle.focus();
    }
  });
})();
```

This is clean and satisfies all requirements.

Let me reconsider the Escape key handling. `event.key === 'Escape'` — modern browsers support 'Escape'. Older IE used 'Esc'. For modern, 'Escape' is correct. Good.

Also, should Escape close even if focus is not within the menu? The requirement says "Pressing Escape while the menu is open closes it". So any Escape while open closes it. My handler is on document, so it works regardless of focus location. Good.

Let me also consider: after closing with Escape, focus moves to toggle. Good.

I think this is complete. Let me review all requirements once more:

1. ✅ `<header>` with site-name link and `<nav aria-label="Main">`.
2. ✅ `<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">` with accessible name "Menu", and `<ul id="primary-nav">` with 4 links in order Home, About, Pricing, Contact.
3. ✅ Up to 767px: toggle visible, list hidden until clicked; clicking opens (aria-expanded=true, stacked vertical); Escape closes and refocuses toggle.
4. ✅ 768px+: toggle not visible, 4 links horizontal row.
5. ✅ `<main>` with `<h1>`.
6. ✅ Color contrast: white text on dark backgrounds, all >4.5:1. Focus visible indicators present.

Let me double-check the contrast one more time for the hover state and everything. All white text on dark (#1f2933, #3a4a5a, #455a6b). All have high contrast. Good.

One concern: the toggle button text "Menu" — accessible name. The button has visible text "Menu", so accessible name = "Menu". ✓. Requirement

Time is up. Stop thinking and write the final answer now.