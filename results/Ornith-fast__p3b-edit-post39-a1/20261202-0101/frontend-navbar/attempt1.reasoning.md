Let me build a responsive, accessible site header. I need to edit three files: index.html, style.css, and app.js.

Let me think through the requirements carefully:

1. A `<header>` containing a site-name link and a `<nav aria-label="Main">`.
2. Inside the nav: a `<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">` whose accessible name is "Menu", and a `<ul id="primary-nav">` with exactly 4 links, in this order: Home (`#home`), About (`#about`), Pricing (`#pricing`), Contact (`#contact`).
3. Viewport width up to 767px: the toggle is visible and the list is hidden until the toggle is clicked. Clicking the toggle opens the list (`aria-expanded="true"`, links visible and stacked vertically); clicking again closes it. Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle.
4. Viewport width 768px and wider: the toggle is not visible and the 4 links are visible on a single horizontal row.
5. The page has a `<main>` with an `<h1>`.
6. No WCAG 2 A/AA accessibility violations (colour contrast included).

Let me plan the HTML structure:

```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>TODO</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <header class="site-header">
    <a class="site-name" href="#home">SiteName</a>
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
    ...
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Now the CSS. I need to make sure the toggle is hidden at 768px and wider, and the links are visible horizontally. Below 768px, the toggle is visible and the list is hidden until toggled.

Let me think about the breakpoints:
- Up to 767px (i.e., max-width: 767px): toggle visible, list hidden until toggled.
- 768px and wider (min-width: 768px): toggle hidden, list visible horizontally.

I'll use a mobile-first approach or desktop-first. Let me use desktop-first to keep things clear, or mobile-first. Let me think.

Mobile-first: base styles are for mobile (narrow), then a media query at 768px changes things for wider.

Base (mobile, up to 767px):
- Toggle visible
- List hidden (display: none unless a class is added)

At 768px and wider:
- Toggle hidden
- List visible, horizontal

Let me write it mobile-first:

```css
:root {
  --bg: #ffffff;
  --fg: #1a1a1a;
  --header-bg: #1b1b1b;
  --header-fg: #ffffff;
  --accent: #0b5cad;
  --accent-fg: #ffffff;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  color: var(--fg);
  background: var(--bg);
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

.site-header nav {
  display: flex;
  align-items: center;
  gap: 1rem;
}

#menu-toggle {
  padding: 0.5rem 0.75rem;
  font-size: 1rem;
  color: var(--header-fg);
  background: transparent;
  border: 1px solid var(--header-fg);
  border-radius: 4px;
  cursor: pointer;
}

#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  gap: 1rem;
}

#primary-nav a {
  color: var(--header-fg);
  text-decoration: none;
  padding: 0.5rem 0.5rem;
  display: block;
}

#primary-nav a:hover,
#primary-nav a:focus-visible {
  text-decoration: underline;
}

/* Mobile: list hidden until toggled */
#primary-nav {
  display: none;
  flex-direction: column;
  position: absolute;
  ... 
}
```

Wait, I need to think about the layout more carefully. On mobile, when the list is closed, it should be hidden. When open, it should be stacked vertically. The toggle and list are both inside the nav. If I put the list in a flex row with the toggle, when hidden it's fine, but when open it should stack vertically below.

Let me restructure. On mobile, the nav contains the toggle button. When open, the list appears below as a vertical stack. 

One approach: the nav is a flex container. On desktop, the toggle is hidden, so the flex row shows just the list horizontally. On mobile, the toggle is visible. The list, when closed, is display:none. When open, it's a vertical column that takes full width.

But if the nav is `display: flex; align-items: center`, and the list is display:none when closed, then the toggle is centered. When open, the list is flex-direction: column. But it would be next to the toggle in the same flex flow... Actually if the list is display:block with flex-direction column and width 100%, it would push down.

Let me think. Actually, let me make the nav a block container on mobile so the list stacks below the toggle.

Let me reconsider. I'll use this structure:

```css
.site-header nav {
  display: flex;
  align-items: center;
  margin-left: auto;
}
```

On mobile:
```css
.site-header nav {
  flex-direction: column;
  align-items: stretch;
  width: 100%;
}
#menu-toggle {
  display: block;
  width: 100%;
}
#primary-nav {
  display: none; /* hidden */
}
#primary-nav.open {
  display: block; /* show */
}
#primary-nav li {
  ...
}
```

When open on mobile, the list is display:block and stacks vertically naturally (each li is a block). Good.

On desktop (768px+):
```css
#menu-toggle {
  display: none;
}
#primary-nav {
  display: flex !important; /* override the mobile display:none */
  flex-direction: row;
}
```

Hmm, but the `.open` class adds display:block via inline? No, I won't use inline styles for display. Let me use a class-based approach but handle the display carefully.

Actually, let me reconsider. The requirement says "the list is hidden until the toggle is clicked". This is a visual thing. I could use `display: none` on the list when closed, and `display: block` when open. But that might cause issues with the desktop media query.

Let me think about using max-height or visibility... Actually display:none/block is cleanest for accessibility too (removed from accessibility tree when closed? Actually display:none removes from a11y tree).

Let me use a clean approach:

Mobile-first base styles handle the narrow viewport:
- Toggle visible
- List hidden (display: none)
- When `.open` class present on nav or list, display it

Desktop (min-width: 768px):
- Toggle hidden (display: none)
- List always visible (display: flex), overriding the mobile display:none

The issue: on desktop, even if the list has `.open` or not, it should be visible. Since I set `#primary-nav { display: flex }` in the desktop query, and the mobile `display: none` only applies when not... wait, the mobile `display: none` is a base style that applies at all widths unless overridden.

Let me structure:

```css
/* Base (mobile-first): narrow viewport */
#primary-nav {
  display: none;
  flex-direction: column;
}

/* Open state on mobile */
#primary-nav.is-open {
  display: block;
}

/* Desktop: 768px and wider */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }
  #primary-nav {
    display: flex !important;
    flex-direction: row;
  }
}
```

The `!important` ensures the desktop flex overrides the `.is-open` display:block, but actually both would be display... `display: flex !important` beats `display: block` (which has no !important). And `display: none` (base, no !important) also gets overridden. Good.

Actually, do I even need `.is-open`? On mobile, when closed display:none, when open display:block. Yes I need it because base is display:none.

Alternatively, I could manage display via JS setting inline styles, but class-based is cleaner and more robust. Let me use classes.

Let me also add a focus-visible outline for accessibility.

Now, let me think about the mobile menu appearing. When open on mobile, should it be a dropdown below the header, or push content down? For simplicity and to match "links visible and stacked vertically", I'll make it appear below the header. I could use position:absolute to overlay, or just let it push down. Let me keep it simple — just stack it in the flow. Actually, a dropdown that overlays is nicer but push-down is simpler and fine. Let me do push-down within the header, or make the header grow.

Actually, let me make the header contain everything and just grow when the menu opens. That's simplest.

Let me reconsider the whole layout. The header is a flex row: [site-name][nav]. The nav is a flex row: [toggle][list]. 

On desktop: nav shows [list] horizontally (toggle hidden).
On mobile: nav shows [toggle] and when open [list] below.

If nav is `flex-direction: column` on mobile, then toggle and list stack vertically. But list is display:none when closed. When open, list is display:block (or flex column). Good, it stacks below toggle.

Let me write:

```css
.site-header {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 1rem;
  padding: 0.75rem 1rem;
  background: #1b1b1b;
  color: #fff;
}

.site-header .site-name {
  font-weight: 700;
  font-size: 1.25rem;
  color: #fff;
  text-decoration: none;
}

.site-header nav {
  display: flex;
  align-items: center;
  margin-left: auto;
  gap: 1rem;
}

#menu-toggle {
  margin-left: auto;
  ...
}
```

Hmm, wait. On mobile, if nav is a flex row with toggle and list, and list is display:none, then toggle is at the right. When list opens, it should go below toggle, not next to it. So I need nav flex-direction: column on mobile.

Let me just do:

```css
/* Mobile: nav stacks toggle above list */
@media (max-width: 767px) {
  .site-header nav {
    flex-direction: column;
    align-items: stretch;
    width: 100%;
    gap: 0.5rem;
  }
  #menu-toggle {
    width: 100%;
  }
}
```

And base styles for the list hidden.

Let me write the full CSS now.

```css
:root {
  --header-bg: #16202e;
  --header-fg: #ffffff;
  --link-hover: #ffd166;
  --focus: #1c6ee0;
  --page-bg: #ffffff;
  --page-fg: #1a1a1a;
}

*, *::before, *::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
  color: var(--page-fg);
  background: var(--page-bg);
}

.site-header {
  display: flex;
  align-items: center;
  gap: 1rem;
  padding: 0.75rem 1rem;
  background: var(--header-bg);
  color: var(--header-fg);
}

.site-name {
  font-weight: 700;
  font-size: 1.25rem;
  color: var(--header-fg);
  text-decoration: none;
  white-space: nowrap;
}

.site-header nav {
  display: flex;
  align-items: center;
  margin-left: auto;
  gap: 1rem;
}

#menu-toggle {
  margin-left: auto;
  padding: 0.5rem 0.85rem;
  font-size: 1rem;
  font-family: inherit;
  color: var(--header-fg);
  background: var(--header-bg);
  border: 1px solid var(--header-fg);
  border-radius: 4px;
  cursor: pointer;
}

#menu-toggle:hover {
  background: rgba(255, 255, 255, 0.1);
}

#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  gap: 1rem;
}

#primary-nav a {
  color: var(--header-fg);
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
}

/* ---- Mobile (up to 767px) ---- */
@media (max-width: 767px) {
  .site-header nav {
    flex-direction: column;
    align-items: stretch;
    width: 100%;
    gap: 0.5rem;
  }

  #menu-toggle {
    margin-left: 0;
    width: 100%;
  }

  #primary-nav {
    display: none;
    flex-direction: column;
    gap: 0;
  }

  #primary-nav.is-open {
    display: flex;
  }

  #primary-nav li {
    border-top: 1px solid rgba(255, 255, 255, 0.15);
  }

  #primary-nav li:first-child {
    border-top: 0;
  }

  #primary-nav a {
    padding: 0.75rem 0.25rem;
  }
}

/* ---- Desktop (768px and wider) ---- */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  #primary-nav {
    display: flex !important;
  }
}

main {
  padding: 2rem 1rem;
}

h1 {
  margin: 0;
}
```

Wait, there's an issue. On desktop, the toggle is display:none, and nav is a flex row. The list is display:flex. Good. But the nav has `margin-left: auto` which pushes it right. That's fine.

On mobile, nav flex-direction: column, so toggle and list stack. Toggle width 100%. List display:none until .is-open. Good.

Now, the `margin-left: auto` on nav... on mobile with flex-direction column, margin-left:auto doesn't matter much. Let me keep it but it's fine.

Actually, let me reconsider. On mobile, I want the toggle to be on the right or full width? Full width is fine and accessible. Let me keep full width.

Now the JS:

```javascript
(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');
  var M breakpoint check...
})();
```

Requirements:
- Toggle opens/closes the list (aria-expanded, .is-open class, links visible).
- Escape while open closes and moves focus back to toggle.
- At 768px+, toggle hidden and links visible regardless.

I should handle the case where the page loads at desktop width — the toggle shouldn't be functional in a weird way, and the list should be visible. Since desktop CSS forces display:flex regardless of .is-open, the list is visible. The toggle is display:none so it can't be clicked via mouse, but a keyboard user could still tab to it? No — display:none elements aren't focusable. Good. So on desktop, the toggle is out of the tab order entirely.

But wait — if a user resizes from mobile to desktop while menu is open, the list should become visible (it does via CSS) and toggle hidden. The aria-expanded might still say true but that's fine since toggle isn't visible. Actually, to be safe, I could reset state on resize. Let me add a resize handler that checks width and if >= 768, closes the menu (removes is-open, sets aria-expanded false) since it's not needed. Actually the CSS handles visibility, but resetting aria-expanded is cleaner. However, if I remove is-open on desktop, the CSS `display: flex !important` keeps it visible. Good.

Let me add a resize listener:

```javascript
var mq = window.matchMedia('(min-width: 768px)');

function handleViewportChange() {
  if (mq.matches) {
    // Desktop: menu always visible, toggle hidden
    // Reset mobile state
    toggle.setAttribute('aria-expanded', 'false');
    nav.classList.remove('is-open');
  }
}
```

Hmm, but if I remove is-open, and the base CSS on mobile... no, on desktop the media query min-width:768 applies, so display:flex !important. Removing is-open is fine. But actually, do I want to remove is-open? It doesn't hurt. But it might be cleaner to just leave it. Actually, if a user is at desktop and the list has is-open, CSS still shows it. If they resize to mobile, then is-open would show it open — which might be unexpected but not wrong. Let me reset on resize to be clean.

Actually, let me reconsider. There might be a subtle issue: if I remove is-open on resize to desktop, then when resizing back to mobile, the menu starts closed (good, that's the default expectation). So resetting is the right behavior.

Let me also handle the Escape key:

```javascript
document.addEventListener('keydown', function (e) {
  if (e.key === 'Escape' && nav.classList.contains('is-open')) {
    nav.classList.remove('is-open');
    toggle.setAttribute('aria-expanded', 'false');
    toggle.focus();
  }
});
```

And the click handler:

```javascript
toggle.addEventListener('click', function () {
  var expanded = toggle.getAttribute('aria-expanded') === 'true';
  toggle.setAttribute('aria-expanded', expanded ? 'false' : 'true');
  nav.classList.toggle('is-open', !expanded);
});
```

Let me put it all together. I'll use matchMedia for the breakpoint check.

Let me also consider: the requirement says "Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle." This applies to mobile. On desktop, the toggle is display:none so not focusable and Escape handler checks is-open which won't be set on desktop. Fine.

Now let me double check contrast. Header bg #16202e (dark blue), text #ffffff (white) — excellent contrast. Links #ffffff on #16202e — excellent. Hover color #ffd166 (gold) on #16202e — let me check contrast. #ffd166 is a light gold. Contrast with #16202e... gold #ffd166 has luminance fairly high. #16202e is very dark. Contrast ratio should be well above 4.5:1. Let me verify roughly. #ffd166 = rgb(255, 209, 102). Relative luminance: 
- R: 255/255 = 1.0 → (1.0+0.055)/1.055 = 0.9952
- G: 209/255 = 0.8196 → (0.8196+0.055)/1.055 = 0.8290... wait the formula: if cs <= 0.03928 use cs/12.92 else ((cs+0.055)/1.055)^2.4
  - G: 0.8196 → ((0.8196+0.055)/1.055)^2.4 = (0.8746/1.055)^2.4 = (0.8291)^2.4. ln(0.8291) = -0.1875, *2.4 = -0.45, e^-0.45 = 0.6376
- B: 102/255 = 0.4 → ((0.4+0.055)/1.055)^2.4 = (0.455/1.055)^2.4 = (0.4313)^2.4. ln(0.4313) = -0.841, *2.4 = -2.018, e^-2.018 = 0.133
- L = 0.2126*0.9952 + 0.7152*0.6376 + 0.0722*0.133 = 0.2116 + 0.4560 + 0.0096 = 0.6772

#16202e = rgb(22, 32, 46).
- R: 22/255 = 0.0863 → ((0.0863+0.055)/1.055)^2.4 = (0.1413/1.055)^2.4 = (0.1339)^2.4. ln(0.1339) = -2.011, *2.4 = -4.826, e^-4.826 = 0.008. Actually wait, 0.0863 > 0.03928 so use the power formula. (0.1339)^2.4 ≈ 0.00806.
- G: 32/255 = 0.1255 → (0.1805/1.055)^2.4 = (0.1711)^2.4. ln(0.1711) = -1.765, *2.4 = -4.236, e^-4.236 = 0.0145.
- B: 46/255 = 0.1804 → (0.2354/1.055)^2.4 = (0.2231)^2.4. ln(0.2231) = -1.50, *2.4 = -3.6, e^-3.6 = 0.0273.
- L = 0.2126*0.00806 + 0.7152*0.0145 + 0.0722*0.0273 = 0.00171 + 0.01037 + 0.00197 = 0.01405

Contrast = (0.6772 + 0.05) / (0.01405 + 0.05) = 0.7272 / 0.06405 = 11.35:1. Excellent, well above 4.5:1.

White text (#ffffff, L=1.0) on #16202e (L=0.01405): (1.0+0.05)/(0.01405+0.05) = 1.05/0.06405 = 16.4:1. Excellent.

Page: white bg #ffffff with #1a1a1a text — (1.05)/(0.025+0.05)... #1a1a1a L: 26/255=0.102 → (0.157/1.055)^2.4=(0.1488)^2.4. ln(0.1488)=-1.905,*2.4=-4.57,e^-4.57=0.0104. L≈0.0104. (1.05)/(0.0604)=17.4:1. Excellent.

Focus outline #1c6ee0 (blue) — used as outline on white links? The focus ring is on the nav links which are white on dark. The focus outline #1c6ee0 with outline-offset — it's a ring around the link. For focus visibility, WCAG 2.4.11 (AA requires non-text contrast for focus indicator when using automatic detection). The blue #1c6ee0 on the dark header bg... let me check. #1c6ee0 = rgb(28, 110, 224). 
- R: 28/255=0.1098 → (0.1648/1.055)^2.4=(0.1562)^2.4. ln(0.1562)=-1.857,*2.4=-4.457,e^-4.457=0.0116.
- G: 110/255=0.4314 → (0.4864/1.055)^2.4=(0.4611)^2.4. ln(0.4611)=-0.774,*2.4=-1.858,e^-1.858=0.156.
- B: 224/255=0.8784 → (0.9334/1.055)^2.4=(0.8848)^2.4. ln(0.8848)=-0.1224,*2.4=-0.2938,e^-0.2938=0.745.
- L = 0.2126*0.0116+0.7152*0.156+0.0722*0.745 = 0.00246+0.1116+0.0538=0.1679

On #16202e (L=0.01405): (0.1679+0.05)/(0.01405+0.05) = 0.2179/0.06405 = 3.4:1. Hmm, that's for the outline against the dark bg. But the outline is 3px with offset 2px, and there's the white link behind. The focus ring sits partly over the white link text and partly over the dark bg. The requirement 2.4.11 says the focus indicator must have contrast against all colors it touches. Against the dark bg it's 3.4:1 which is above 3:1 (AA non-text threshold). Actually 2.4.11 requires 3:1 contrast. 3.4 > 3, so it passes. But to be safe, maybe I should use a lighter focus color or a white outline. 

Actually, let me reconsider. The focus-visible outline on the nav links: the links are white text on dark. The focus ring is around each link. Where the ring overlaps dark bg, need 3:1. Where it overlaps the white text... white text on blue ring? That's fine, it's a boundary. 3.4:1 against dark bg is acceptable but a bit close. Let me use a brighter focus color to be safe, like a light yellow or white. Actually, let me use a 3px solid white outline with offset — white on dark bg is 16:1, great. But white on the white link text area... the link text is white, so a white outline adjacent to white text might be low contrast there. Hmm.

Let me think differently. Use a focus outline that contrasts with both. Actually, the standard accessible approach: use a contrasting outline color. Let me use `#ffd166` (gold) which we calculated has 11.35:1 against the dark bg, and against white text... gold on white? That would be low. But the outline is a ring around the link with offset 2px, so it doesn't overlap the text much.

Actually, the simplest robust approach: give the focus ring a color with high contrast against the header background (dark), since that's the main surface. Gold #ffd166 has 11.35:1 against dark bg — great. And with outline-offset, it won't overlap the white text. Let me use gold for focus. That's clean.

Actually, let me reconsider the whole focus strategy. Many accessible headers just use a standard focus outline. Let me use:

```css
:focus-visible {
  outline: 3px solid #ffd166;
  outline-offset: 2px;
}
```

Applied to links and the toggle. Gold on dark bg = 11.35:1. Good.

But wait, on the page (not header), if there were focusable elements with white text on white bg, gold outline would be 11.35:1 against white too? Gold #ffd166 on white #ffffff: L_white=1.0, L_gold=0.6772. (1.0+0.05)/(0.6772+0.05) = 1.05/0.7272 = 1.44:1. That's terrible against white! But the header links are on dark bg, so it's fine there. The page main content — I don't have interactive elements there except maybe none. The h1 is not focusable. So the only focusable elements are the header links and toggle, all on dark bg. Gold outline works.

But to be safe and general, let me keep focus on the header context. Actually the nav links and toggle are the only focusable elements (the site-name link is also focusable!). Site-name link is white text on dark bg, no background itself. A gold focus ring around it — gold on dark bg = 11.35:1. Good.

OK let me finalize with gold focus.

Now let me also make sure the toggle button has good contrast. Toggle: background = header bg #16202e, border = white, text = white. So it's white text + white border on dark bg. The text is white on dark = 16:1. The button "background" is same as header so it blends but the border delineates it. That's fine. Actually, maybe give the toggle a slightly different background so it's clearly a button. Let me give it a subtle background like a lighter shade. But then white text on that background needs contrast. Let me use a background of rgba(255,255,255,0.1) over dark — effectively still dark, white text fine. Or a medium blue. Let me use a background that's a bit lighter than header but still dark enough for white text.

Let me use toggle background #243447 (slightly lighter dark blue). Contrast of white on #243447:
#243447 = rgb(36, 52, 71).
- R: 36/255=0.1412 → (0.1962/1.055)^2.4=(0.186)^2.4. ln(0.186)=-1.682,*2.4=-4.037,e^-4.037=0.0177.
- G: 52/255=0.2039 → (0.2589/1.055)^2.4=(0.2454)^2.4. ln(0.2454)=-1.405,*2.4=-3.372,e^-3.372=0.0344.
- B: 71/255=0.2784 → (0.3334/1.055)^2.4=(0.316)^2.4. ln(0.316)=-1.152,*2.4=-2.765,e^-2.765=0.0629.
- L=0.2126*0.0177+0.7152*0.0344+0.0722*0.0629=0.00376+0.0246+0.00454=0.0329
White on #243447: (1.05)/(0.0329+0.05)=1.05/0.0829=12.7:1. Good.

Actually, simpler: just keep toggle background same as header but with border. The hover state adds a subtle background. It's fine. But for clarity as a control, let me give it a distinct background. I'll use #243447.

Alright. Let me also double-check: the requirement says the toggle's accessible name is "Menu". Since I put text "Menu" inside the button, its accessible name is "Menu". Good. I could also use aria-label but the text content suffices.

Let me also add aria-label to nav: "Main". Done.

Now let me reconsider the requirement 3: "Viewport width up to 767px: the toggle is visible and the list is hidden until the toggle is clicked." My CSS: at max-width:767px, toggle is visible (display:block-ish), list display:none. Good. Clicking toggles is-open → display:flex. Good.

"Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle." Handled in JS.

Requirement 4: "Viewport width 768px and wider: the toggle is not visible and the 4 links are visible on a single horizontal row." CSS: min-width:768px, toggle display:none, list display:flex row. Good.

Now, there's a subtle issue with the nav flex layout on desktop. The nav has `margin-left: auto` and contains toggle (hidden) + list. With toggle hidden, the list is a flex row. Good. But wait, I set `#primary-nav { display: flex !important }` in the desktop query. The base `#primary-nav { display: flex; gap: 1rem }` already makes it a row. The !important just overrides the mobile display:none. Actually on desktop, the mobile media query (max-width:767px) doesn't apply, so display:none from mobile query isn't active. So I don't even need !important on desktop... but the `.is-open` class... on desktop, if nav has is-open, that sets display:flex (from mobile `.is-open` rule which is inside max-width:767px query — not active on desktop). Hmm, so on desktop, .is-open rule doesn't apply. So the base display:flex applies. So actually I don't need the !important. But it doesn't hurt to have it for safety. Let me keep it minimal but safe. I'll keep `display: flex !important` to be robust against any ordering.

Wait, actually there's a subtlety. On desktop, if the menu was open (is-open class present from a previous mobile state before resize), the mobile `.is-open { display: flex }` doesn't apply (it's in the max-width query). The base `#primary-nav { display: flex }` applies. So it's visible. Good. And I reset is-open on resize anyway.

Let me reconsider whether to reset is-open on resize. If user opens menu on mobile (is-open added, aria-expanded true), then resizes to desktop: my resize handler sets aria-expanded false and removes is-open. CSS keeps list visible (base display:flex). Toggle hidden. Good. This is clean.

But actually, do I want to reset? If I don't reset, on desktop the list is still visible (good), toggle hidden (good), but aria-expanded says true. Since toggle isn't focusable on desktop, it doesn't matter functionally. But resetting is cleaner. However, resetting on every resize event could be janky if it causes the list to... no, CSS keeps it visible. It's fine. Let me reset.

Actually, let me reconsider — there's a potential issue. When I remove is-open on resize to desktop, and the base CSS has `#primary-nav { display: flex }` (row), it stays visible. Good. When resizing back to mobile, is-open is not present, so display:none (mobile rule), menu closed. Good, that's the expected default.

Let me write the resize handler to only act when entering desktop:

```javascript
function onViewportEnterDesktop() {
  if (mq.matches) {
    nav.classList.remove('is-open');
    toggle.setAttribute('aria-expanded', 'false');
  }
}
mq.addEventListener('change', onViewportEnterDesktop);
```

Using matchMedia change event. Good.

Now, let me reconsider: is there any issue with the toggle being clicked on desktop? It's display:none, so not clickable/focusable. Good.

Let me also think about whether the Escape handler should be global or on the nav. Global keydown is fine. But I should make sure it only acts when menu is open (is-open present), which only happens on mobile. Good.

Let me also handle focus management more carefully. When Escape closes, focus goes to toggle. Good. Should I also trap focus? The requirement doesn't require focus trapping, just that Escape closes and returns focus to toggle. So minimal.

Let me write app.js:

```javascript
(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  if (!toggle || !nav) {
    return;
  }

  function openMenu() {
    toggle.setAttribute('aria-expanded', 'true');
    nav.classList.add('is-open');
  }

  function closeMenu() {
    toggle.setAttribute('aria-expanded', 'false');
    nav.classList.remove('is-open');
  }

  toggle.addEventListener('click', function () {
    if (nav.classList.contains('is-open')) {
      closeMenu();
    } else {
      openMenu();
    }
  });

  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' && nav.classList.contains('is-open')) {
      closeMenu();
      toggle.focus();
    }
  });

  // When the viewport is wide enough that the toggle is hidden,
  // the menu is always shown as a horizontal row; reset mobile state.
  var wide = window.matchMedia('(min-width: 768px)');
  function handleWideChange() {
    if (wide.matches) {
      closeMenu();
    }
  }
  if (wide.addEventListener) {
    wide.addEventListener('change', handleWideChange);
  } else if (wide.addListener) {
    wide.addListener(handleWideChange); // legacy Safari
  }
  // Initialise in case we already are in the wide viewport
  if (wide.matches) {
    closeMenu();
  }
})();
```

This looks good.

Now let me reconsider the HTML. The title is "TODO" — I should probably set a meaningful title. The task says edit index.html. Let me set a title like "Acme Co" or something. Actually, the requirement doesn't specify a title, but "TODO" is a placeholder. Let me set a reasonable title. I'll use "Acme — Responsive Header". Actually, let me keep it simple but not TODO. I'll set <title>Acme Co</title> or similar. Let me use a site name. I'll call the site "Acme". Site name link text "Acme".

Let me also add some main content to demonstrate. The requirement says "The page has a `<main>` with an `<h1>`." I'll add an h1 and maybe a short paragraph. I should also add the anchor targets? The links point to #home, #about, etc. It's not strictly required to have those sections, but it would be nice. The requirement only says the page has a main with an h1. I'll add a couple of sections for the anchors to be meaningful, but it's optional. Let me add minimal sections to make anchors work, but keep it focused. Actually, to keep it simple and meet requirements exactly, I'll add main with h1 and a short intro, plus maybe the four sections. Let me add the sections since the links reference them — makes it a coherent page. But I don't want to over-engineer. I'll add a main with h1 and a brief note, plus four sections with headings matching the anchors. That's reasonable and makes the demo functional.

Let me write the HTML:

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
    <a class="site-name" href="#home">Acme</a>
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
    <h1>Welcome to Acme Co</h1>
    <p>Resize the browser window to see the responsive, accessible header in action. Below 768px wide, use the <strong>Menu</strong> button to reveal the navigation links.</p>

    <section id="home" aria-label="Home">
      <h2>Home</h2>
      <p>...</p>
    </section>
    ...
  </main>

  <script src="app.js"></script>
</body>
</html>
```

I'll keep the sections minimal. Actually, let me reconsider — do I need the sections? The links reference anchors. Without sections, clicking would jump to top (no-op). For a coherent demo, sections are nice. But the task strictly requires only main with h1. I'll include the sections for completeness but keep them short. Let me include them.

Actually, let me keep it clean and just include the sections since they make the anchors meaningful. I'll add short content.

Now, one concern: the site-name link `href="#home"` — that's fine.

Let me reconsider the CSS for the header layout once more. On desktop, I want site-name on left, nav on right. The header is `display: flex; align-items: center; gap: 1rem`. The nav has `margin-left: auto` to push it right. Good.

On mobile, header is still flex row: [site-name][nav]. nav is flex-direction column (from mobile query) with width 100%? Wait, if nav has width 100% and margin-left auto, it would take full width and push site-name... no. Let me reconsider.

On mobile, the header contains site-name and nav. If nav is width 100%, it would wrap below site-name (since flex-wrap? I didn't set flex-wrap on header). Without flex-wrap, flex items won't wrap, so nav width 100% would overflow. Hmm.

Let me set header flex-wrap: wrap so items can wrap on narrow screens. Then on mobile, nav (width 100%) goes to next line. Actually, let me think about desired mobile layout:

Option A: site-name on left, toggle on right (same row), list below full width when open.
Option B: site-name on top, toggle + list below.

Let me go with: on mobile, header row has site-name (left) and toggle (right). When menu opens, list appears below the toggle, full width.

For this, header should be `display:flex; flex-wrap:wrap`. On mobile, nav is `flex-direction: column; align-items: stretch; width: 100%`? No — if nav is width 100% it pushes site-name out of the row.

Let me reconsider. I want on mobile:
- Row 1: [site-name ........ toggle]
- Row 2 (when open): [list full width]

If nav is a flex column with the toggle at top and list below, and nav itself is placed... The issue is nav is a single flex item in the header. If nav is width auto (not 100%), then on row 1, site-name and nav sit side by side. nav contains toggle (top) and list (below, but list is display:none when closed). So row 1 shows site-name + toggle. When list opens, it's inside nav below toggle, and nav grows taller. Since nav is a flex item, the header grows to fit nav's height. The list would be within nav's column, so it appears below the toggle, aligned with toggle (right side, not full width).

Hmm, that means the list would be right-aligned (below toggle), not full width. That's acceptable actually — it's a dropdown under the toggle. But it might look odd. Let me make it full width for nicer appearance.

To make the list full width on mobile, I can set the list to `width: 100vw` with negative positioning, or make nav full width. Let me make nav full width on mobile:

If nav has margin-left: auto AND width: 100% on mobile, then in the header flex row, nav wants 100% width but there's site-name too. With flex-wrap: wrap, the site-name takes its space, and nav (100%) would try to wrap but... flex-basis 100% means it takes full available width on its line, wrapping to next line. So site-name on line 1, nav on line 2. That's not what I want (I want toggle on line 1 with site-name).

This is getting complicated. Let me simplify: 

Mobile layout: 
- Header row: site-name (left), then toggle pushed to right via margin-left:auto within nav.
- When open: list appears below, full width.

To achieve this cleanly, let me NOT make nav a column. Instead:

Header: display:flex; align-items:center; 
- site-name: flex-shrink:0
- nav: display:flex; align-items:center; margin-left:auto (holds toggle)
- toggle: the menu button

When menu opens on mobile, the list should drop down below full width. I can position the list absolutely relative to the header (which is position... not static? header is static by default). Let me make header position: relative, and list position: absolute, left:0; right:0; top:100%; so it spans full width below the header. That gives a nice full-width dropdown.

But absolute positioning removes it from flow, so header height doesn't grow. That's fine for a dropdown. And when closed (display:none), it's gone.

Let me use this approach:

```css
.site-header {
  position: relative;
  display: flex;
  align-items: center;
  gap: 1rem;
  padding: 0.75rem 1rem;
  background: var(--header-bg);
  color: var(--header-fg);
}

.site-header nav {
  display: flex;
  align-items: center;
  margin-left: auto;
  gap: 1rem;
}

#menu-toggle {
  margin-left: auto;
  ...
}

#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  gap: 1rem;
}

/* Mobile */
@media (max-width: 767px) {
  #menu-toggle {
    display: block;
  }
  #primary-nav {
    position: absolute;
    top: 100%;
    left: 0;
    right: 0;
    display: none;
    flex-direction: column;
    width: 100%;
    background: var(--header-bg);
    border-top: 1px solid rgba(255,255,255,0.15);
  }
  #primary-nav.is-open {
    display: flex;
  }
  #primary-nav li {
    width: 100%;
  }
  #primary-nav a {
    padding: 0.75rem 1rem;
  }
}

/* Desktop */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }
  #primary-nav {
    position: static;
    display: flex !important;
  }
}
```

Wait, but on mobile the toggle is `margin-left: auto` in nav, and nav is `margin-left:auto` in header. So toggle ends up on the right. Good. And the list, when open, is absolute full width below header. Good. This is clean.

But hold on — the base `#menu-toggle` rule: I don't have a base display rule. By default buttons are display:inline-block. On mobile I set display:block. On desktop display:none. Good.

Also, on mobile, the nav still has the toggle; the list is absolutely positioned (out of flow), so nav only contains the toggle. Good, toggle stays in the header row on the right.

Let me reconsider: the header is position:relative, list is position:absolute top:100% left:0 right:0. The list dropdown will overlay

Time is up. Stop thinking and write the final answer now.