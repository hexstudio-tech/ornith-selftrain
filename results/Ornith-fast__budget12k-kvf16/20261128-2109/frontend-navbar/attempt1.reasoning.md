Let me build a responsive, accessible site header. Let me think through all the requirements carefully.

Requirements:
1. A `<header>` containing a site-name link and a `<nav aria-label="Main">`.
2. Inside the nav: a `<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">` whose accessible name is "Menu", and a `<ul id="primary-nav">` with exactly 4 links, in this order: Home (`#home`), About (`#about`), Pricing (`#pricing`), Contact (`#contact`).
3. Viewport width up to 767px: the toggle is visible and the list is hidden until the toggle is clicked. Clicking the toggle opens the list (`aria-expanded="true"`, links visible and stacked vertically); clicking again closes it. Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle.
4. Viewport width 768px and wider: the toggle is not visible and the 4 links are visible on a single horizontal row.
5. The page has a `<main>` with an `<h1>`.
6. No WCAG 2 A/AA accessibility violations (colour contrast included).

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
    <p>Content goes here.</p>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Now the CSS. I need to consider color contrast. Let me pick good colors.

For WCAG 2 AA, normal text needs a contrast ratio of at least 4.5:1. Let me use dark text on light background or light text on dark background.

Let me design:
- Header background: a dark color like #1a1a2e or a navy. Text: white or light gray.
- Actually let me use a clean design.

Let me use header background #232349 (dark navy), text white (#ffffff). Contrast of white on #232349... #232349 is quite dark, so contrast should be high. Let me compute. Actually let me just use a well-tested combination.

Let me use:
- Header background: #1f2933 (dark slate)
- Header text: #f5f5f5 (near white)

White (#ffffff) on #1f2933: 
#1f2933 = rgb(31, 41, 51).
Relative luminance: 
R = 31/255 = 0.1216, linearize: ((0.1216+0.055)/1.055)^2.4 = (0.1665)^2.4... let me compute. Actually this is getting complex. Let me just use safe choices.

A commonly known good combo: white text (#FFFFFF) on background #212529 (Bootstrap dark) gives high contrast ~15:1. That's fine.

Let me use:
- Header bg: #212529
- Header text/link: #ffffff

For the nav links, maybe a slightly different color. Let me keep links white or use a light blue #b3e0ff? Let me check contrast. Actually, let me keep it simple and accessible.

Let me think about focus states too. I need visible focus indicators for keyboard users (WCAG 2.4.7 Focus Visible). So I'll add outline styles.

Let me design the CSS:

```css
*, *::before, *::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  line-height: 1.5;
  color: #212529;
  background: #f8f9fa;
}

.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 1rem;
  padding: 1rem 1.5rem;
  background: #212529;
  color: #ffffff;
}

.site-name {
  color: #ffffff;
  font-weight: 700;
  font-size: 1.35rem;
  text-decoration: none;
}

.site-name:hover,
.site-name:focus-visible {
  color: #ffd43b;
}

nav {
  display: flex;
  align-items: center;
  gap: 1rem;
}

#menu-toggle {
  ...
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
}
```

Now for the mobile behavior. Up to 767px, the list is hidden until toggle clicked. I'll use a class approach or aria-based hidden. Actually, let me hide the list with CSS when a class is present, or use max-width media queries.

Approach: 
- Default (desktop, 768px+): toggle hidden (`display: none`), nav list is a flex row.
- Mobile (max-width: 767px): toggle visible, list hidden by default. When `aria-expanded="true"`, show the list stacked.

But I want the "hidden" state to not just be `display:none` because I want to control visibility via the toggle. Actually for accessibility, using display:none on the ul while hidden is fine for screen readers too (they won't announce hidden content). But the requirement says "the list is hidden until the toggle is clicked" — I can use `display: none` on the ul in mobile when closed, and show it when open.

Hmm, but there's a subtlety. If I use `display: none` and then toggle to display, that's fine. Let me use a class `.is-open` on the nav or a data attribute.

Let me structure:

Mobile CSS (max-width: 767px):
```css
#menu-toggle {
  display: inline-block;
}

#primary-nav {
  flex-direction: column;
  position: absolute;  /* or just block */
  ...
}

#primary-nav.hidden {
  display: none;
}
```

Wait, but I need to be careful. Let me use a class on the ul that I toggle with JS, e.g., `hidden`. Actually, let me use the `aria-expanded` attribute combined with CSS. I can use `#primary-nav[aria-hidden="true"]` or a class.

Let me use a class approach for reliability and clarity. The JS toggles a class `is-open` on the nav, or toggles `display`.

Actually, simplest: JS toggles `aria-expanded` on the button and toggles a class `open` on the ul. CSS hides ul by default in mobile, shows when `.open`.

Let me write:

Mobile (up to 767px):
```css
#menu-toggle {
  display: inline-flex;
  align-items: center;
  justify-content: center;
}

#primary-nav {
  flex: 1;
  flex-direction: column;
  gap: 0.25rem;
  background: #2b3035;
  ...
}

#primary-nav.is-hidden {
  display: none;
}
```

Wait, but I need the list to be stacked vertically. flex-direction: column handles that.

Let me think about the layout more carefully. In mobile, when closed, only the toggle shows. When open, toggle + stacked list.

Desktop (768px+): toggle hidden, list is a horizontal row.

Let me write the media queries.

Actually, let me reconsider. The toggle visibility:
- Mobile: toggle visible, list hidden until clicked.
- Desktop: toggle not visible, list visible horizontal.

So:

Base styles (applies to all, but I'll make the default the mobile-first or desktop-first?).

Let me do mobile-first:

Base (mobile, up to 767px):
- toggle: display inline-block (visible)
- list: display none by default (hidden), when `.is-open` show it flex column

Desktop (min-width: 768px):
- toggle: display none
- list: display flex row always (ignore the hidden class)

Let me write:

```css
/* Mobile first */

nav {
  display: flex;
  align-items: center;
  gap: 1rem;
}

#menu-toggle {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.5rem;
  padding: 0.5rem 0.9rem;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background: #343a40;
  border: 2px solid #ffffff;
  border-radius: 6px;
  cursor: pointer;
}

#menu-toggle:hover {
  background: #494e54;
}

#primary-nav {
  display: none;  /* hidden on mobile by default */
  flex-direction: column;
  gap: 0.25rem;
  flex: 1;
}

#primary-nav.is-open {
  display: flex;
}

#primary-nav li a {
  display: block;
  padding: 0.5rem 0.75rem;
  color: #ffffff;
  text-decoration: none;
  border-radius: 6px;
}

#primary-nav li a:hover,
#primary-nav li a:focus-visible {
  background: #343a40;
}

/* Desktop */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  #primary-nav {
    display: flex;  /* always visible on desktop */
    flex-direction: row;
    align-items: center;
    flex: none;
  }
}
```

Wait, there's an issue. On desktop I set `display: flex` inside the media query, which overrides the mobile `display: none`. Good. But I also need to make sure the `.is-open` class doesn't break desktop. Since desktop always shows it, fine.

But wait — there's a subtle issue with the base `#primary-nav { display: none }` and the media query `display: flex`. The media query has higher specificity? No, same specificity (both are single element selectors essentially). Actually `#primary-nav` and `@media #primary-nav` — the media query doesn't change specificity; the rule `#primary-nav { display: flex }` inside media has specificity (0,1,0) same as `#primary-nav { display: none }`. But since it comes later in the source, it wins. Good.

Actually, to be safe, let me give the desktop rule higher specificity or just rely on source order. Source order: the media query block comes after the base rule, so it wins for the same specificity. Good.

Now, focus-visible styles:

```css
:focus-visible {
  outline: 3px solid #ffd43b;
  outline-offset: 2px;
}
```

But I should be careful — a global :focus-visible might be fine. Let me add it.

Actually, the yellow #ffd43b on dark background #212529: contrast? #ffd43b is a light yellow. On #212529 (very dark), contrast is high enough for outline. Let me check: yellow #ffd43b on #212529. That should be > 4.5:1, probably around 6:1. Fine for outline.

Hmm, but let me reconsider the overall color scheme for better contrast and aesthetics. Let me use a nice scheme.

Let me reconsider. I'll pick:
- Header background: #1b2a3a (deep navy blue)
- Text/links: #ffffff (white)
- Accent (hover/focus): #63d1c8 or #ffd43b

Actually, let me keep it clean. Let me use a slightly different approach with good contrast.

Let me finalize colors:
- Header bg: #1f2833 (dark charcoal)
- Name & links: #ffffff
- Toggle bg: #364049
- Focus outline: #ffd23f (amber) — good on dark bg

Actually, let me verify white on #1f2833 contrast. #1f2833 = rgb(31, 40, 51).
Luminance calculation:
For each channel, divide by 255, apply gamma:
R: 31/255 = 0.12157 → ((0.12157+0.055)/1.055)^2.4 = (0.16736)^2.4
Let me compute 0.16736^2.4. ln(0.16736) = -1.7876. ×2.4 = -4.290. e^-4.290 = 0.0137.
Wait, the sRGB linearization: if c <= 0.03928, use c/12.92, else ((c+0.055)/1.055)^2.4.
R: 0.12157 > 0.03928, so ((0.12157+0.055)/1.055)^2.4 = (0.17657/1.055)^2.4 = (0.16736)^2.4 ≈ 0.0137.
G: 40/255 = 0.15686 → ((0.15686+0.055)/1.055)^2.4 = (0.21186/1.055)^2.4 = (0.20082)^2.4. ln(0.20082)=-1.6057, ×2.4=-3.854, e^-3.854=0.0212.
B: 51/255 = 0.2 → ((0.2+0.055)/1.055)^2.4 = (0.255/1.055)^2.4 = (0.24171)^2.4. ln(0.24171)=-1.4201, ×2.4=-3.408, e^-3.408=0.0331.
L = 0.2126×0.0137 + 0.7152×0.0212 + 0.0722×0.0331 = 0.00291 + 0.01516 + 0.00239 = 0.02046.
White L = 1.0.
Contrast = (1.0 + 0.05)/(0.02046 + 0.05) = 1.05/0.07046 = 14.9. 

So white on #1f2833 is ~15:1. 

Now let me also think: the requirement says "No WCAG 2 A/AA accessibility violations (colour contrast included)." So I need to make sure all text has adequate contrast. White links on dark header = good. Let me also make sure the body text has good contrast. Body bg #f8f9fa, text #212529: dark text on near-white, high contrast. Good.

Now let me write the JS.

Requirements:
- Toggle button toggles aria-expanded and the list visibility.
- Escape key closes menu and moves focus back to toggle when open.

```javascript
(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  function setExpanded(isOpen) {
    toggle.setAttribute('aria-expanded', isOpen ? 'true' : 'false');
    if (isOpen) {
      nav.classList.add('is-open');
    } else {
      nav.classList.remove('is-open');
    }
  }

  toggle.addEventListener('click', function () {
    var isOpen = toggle.getAttribute('aria-expanded') === 'true';
    setExpanded(!isOpen);
  });

  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' || event.key === 'Esc') {
      if (toggle.getAttribute('aria-expanded') === 'true') {
        setExpanded(false);
        toggle.focus();
      }
    }
  });
})();
```

Wait, should Escape close the menu even when focus isn't on the toggle? The requirement says "Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle." So yes, whenever menu is open, Escape closes it and focuses the toggle. My implementation does that. Good.

But there's a subtle concern: when we call toggle.focus() after Escape, and then a focus-visible outline shows. That's fine.

Also, I should consider: should the toggle also close when clicking a link (mobile)? Not required, but it's common. The requirement doesn't mention it, so I'll leave it. Actually, it might be nice but not required. I'll keep it minimal to match requirements exactly. Actually, let me not add extra behavior that could conflict.

Hmm, wait. Let me reconsider the `display: none` approach for hiding the nav on mobile. When `display: none`, the content is removed from accessibility tree, which is good (screen readers won't announce it). When opened, it becomes available. This is a common and acceptable pattern. Good.

But actually, some accessibility experts prefer using `hidden` attribute or `aria-hidden` so that the links are still there. But `display: none` is fine and simpler. Let me keep `display: none` via the CSS class.

Actually wait, there's a consideration. With `display: none`, when the menu is closed on mobile, the links aren't focusable. That's fine. When open, they are. Good.

Let me also think about whether the toggle should have a more descriptive accessible name. The requirement says "whose accessible name is 'Menu'". Since I put the text "Menu" inside the button, its accessible name is "Menu". Good. I could also use `aria-label="Menu"` but the text content already provides it. Let me keep text "Menu". Maybe add a hamburger icon? If I add an icon with aria-hidden, the accessible name stays "Menu". Let me keep it simple with just text "Menu" to be safe. Actually, I could add a visual hamburger with text "Menu". Let me keep just "Menu" text — simplest and clearly meets requirement.

Let me reconsider the header layout. The requirement: header contains a site-name link and a nav. I have them as flex children. Good.

Now let me also double check: "exactly 4 links, in this order: Home (#home), About (#about), Pricing (#pricing), Contact (#contact)." I have that. Good.

Let me also make sure the `<main>` has an `<h1>`. I have `<h1>Welcome</h1>`. Good. Let me add some content.

Let me reconsider focus visibility for the site-name link and nav links. I have a global :focus-visible outline. But I also added specific hover/focus styles. Let me make sure :focus-visible is defined. Let me add it globally.

Actually, let me reconsider: I set `.site-name:hover, .site-name:focus-visible { color: #ffd43b; }`. And global `:focus-visible { outline: ... }`. That's fine.

Let me reconsider the amber focus outline color contrast on the header background. #ffd43b on #1f2833. Let me compute contrast of #ffd43b (rgb 255, 212, 59) on #1f2833 (rgb 31, 40, 51).
R: 255/255 = 1.0 → ((1.0+0.055)/1.055)^2.4 = (1.0)^2.4 = 1.0.
G: 212/255 = 0.8314 → ((0.8314+0.055)/1.055)^2.4 = (0.8864/1.055)^2.4 = (0.8402)^2.4. ln(0.8402) = -0.1742, ×2.4 = -0.418, e^-0.418 = 0.658.
B: 59/255 = 0.2314 → ((0.2314+0.055)/1.055)^2.4 = (0.2864/1.055)^2.4 = (0.2715)^2.4. ln(0.2715) = -1.3036, ×2.4 = -3.129, e^-3.129 = 0.0437.
L = 0.2126×1.0 + 0.7152×0.658 + 0.0722×0.0437 = 0.2126 + 0.4706 + 0.00316 = 0.6864.
Contrast with #1f2833 (L=0.02046): (0.6864+0.05)/(0.02046+0.05) = 0.7364/0.07046 = 10.45. 
So amber outline on dark bg is ~10.4:1, well above 4.5. Good.

Now let me also verify the toggle button text (white on #364049). #364049 = rgb(54, 64, 73). That's a bit lighter than the header bg. White on it:
R: 54/255=0.2118 → ((0.2118+0.055)/1.055)^2.4 = (0.2668/1.055)^2.4=(0.2529)^2.4. ln(0.2529)=-1.3747,×2.4=-3.299,e^-3.299=0.0369.
G: 64/255=0.2510 → ((0.2510+0.055)/1.055)^2.4=(0.3060/1.055)^2.4=(0.2901)^2.4. ln(0.2901)=-1.2374,×2.4=-2.970,e^-2.970=0.0513.
B: 73/255=0.2863 → ((0.2863+0.055)/1.055)^2.4=(0.3413/1.055)^2.4=(0.3235)^2.4. ln(0.3235)=-1.129,×2.4=-2.710,e^-2.710=0.0666.
L=0.2126×0.0369+0.7152×0.0513+0.0722×0.0666=0.00785+0.03669+0.00481=0.04935.
White contrast: (1.05)/(0.04935+0.05)=1.05/0.09935=10.57. Good, >4.5.

Hmm, but the toggle bg #364049 vs header bg #1f2833 — they're similar which is fine, the border distinguishes it. Actually let me make the toggle stand out more. Let me use a border that contrasts. White border on #364049 is visible. Good.

Actually, let me reconsider the whole color scheme to be more polished. Let me use:
- Header bg: #1f2833
- Name: #ffffff
- Links: #e9ecef (slightly off-white, still high contrast) — actually white is fine. Let me use #ffffff for links too, with hover background.
- Toggle: #364049 with white border
- Hover/focus accent: #ffd43b

Let me reconsider: maybe make links a light color and hover to amber. That gives nice feedback.

Let me refine:

```css
#primary-nav li a {
  color: #ffffff;
}
#primary-nav li a:hover,
#primary-nav li a:focus-visible {
  color: #ffd43b;
}
```

OK. Let me also handle the case where JS is disabled — but the requirement doesn't require graceful degradation for no-JS, and the toggle behavior needs JS anyway. The desktop view works without JS (links always visible). The mobile view without JS would show... hmm. Without JS, the list has `display: none` in mobile (from base CSS), so mobile users without JS can't see nav. That's a concern for accessibility but the task is about JS-driven behavior. 

Actually, to be safe and more robust, I could use the `hidden` attribute or a different approach. But let me think: the cleanest approach that works is to rely on JS. However, I could make the mobile default not hide via CSS but via a class that JS adds. Hmm.

Actually, let me reconsider. A common robust pattern: always render the nav, and use a class to hide it on mobile. Without JS, on mobile the nav would be hidden (bad). 

Alternative: Use the approach where the list is shown by default and JS adds a "closed" state. But then without JS, mobile shows the list (good for accessibility) but it might not be styled as a collapsible.

Hmm, let me think about what's best. The task explicitly wants JS-driven toggle. I'll go with the class approach where CSS hides by default on mobile and JS toggles. But to improve no-JS fallback, I could... actually, the task doesn't test no-JS. Let me keep it clean and JS-driven.

Wait, actually, let me reconsider. There might be a cleaner approach: use CSS to hide the list on mobile by default (display:none), and when the button has aria-expanded=true, show it. I can target `#menu-toggle[aria-expanded="true"] ~ #primary-nav`. But the button and ul are siblings inside nav, and the ul comes after the button. So `#menu-toggle[aria-expanded="true"] ~ #primary-nav { display: flex; }` works! This means I don't even need JS to toggle a class — I just toggle aria-expanded and CSS handles visibility. That's elegant and also works without JS if... no wait, without JS nothing toggles aria-expanded.

Hmm, but using CSS to react to aria-expanded is nice because it keeps a single source of truth. But the requirement says JS should toggle aria-expanded. Let me use JS to toggle aria-expanded AND use CSS to show/hide based on it. That's a clean approach.

Let me do:

Mobile base:
```css
#primary-nav {
  display: none;
  flex-direction: column;
}
#menu-toggle[aria-expanded="true"] ~ #primary-nav {
  display: flex;
}
```

Desktop:
```css
@media (min-width: 768px) {
  #menu-toggle { display: none; }
  #primary-nav {
    display: flex;
    flex-direction: row;
  }
}
```

This way, JS only toggles aria-expanded, and CSS shows the list. This is clean. But wait, does the `~` sibling combinator work? The button and ul are both children of nav, button first, ul second. Yes, `#menu-toggle ~ #primary-nav` matches since nav is a sibling of... no. `~` matches siblings (elements with the same parent). `#menu-toggle` and `#primary-nav` are siblings (both children of nav). So `#menu-toggle[aria-expanded="true"] ~ #primary-nav` works. 

But actually, I realize using JS to toggle a class is more explicit and easier to reason about, and also lets me control focus etc. But the CSS approach is elegant. Let me use the class approach actually, because it's more explicit and I toggle it in JS, and it's clearer. Both work. Let me go with a class `is-open` on the ul that JS toggles. Actually, let me reconsider — combining: I'll toggle aria-expanded in JS (required) and toggle a class for display. That's the most explicit.

Hmm, but there's redundancy. Let me just use the class for display and aria-expanded for a11y state, toggling both in JS. Clean enough.

Actually, you know what, let me use the CSS `aria-expanded` approach because it's DRY and the visibility is directly tied to the accessibility state, which is conceptually correct (visible ⟺ expanded). Let me go with that. It also means if I forget to toggle a class, it still works.

Wait, but one concern: on desktop, `#menu-toggle[aria-expanded="true"] ~ #primary-nav` — on desktop the toggle is display:none but might still have aria-expanded="true" if it was opened on mobile then resized. But desktop rule sets `#primary-nav { display: flex }` which overrides. And toggle is display:none so not clickable. Fine. Also when resizing from mobile-open to desktop, the nav is still flex (visible row), which is correct behavior. Good.

Let me finalize with the CSS aria-expanded approach.

Let me reconsider the mobile layout when open. The nav is `display: flex; align-items: center; gap: 1rem;`. The toggle is first, then the ul. When ul is `display: flex; flex-direction: column`, the items (links) stack vertically. But the flex container `nav` is row direction, so toggle and ul are side by side. That means the toggle stays on the left and the stacked list is to its right. That might look odd on mobile (list to the right of toggle, possibly overflowing). 

Hmm. Let me reconsider. On mobile, maybe I want the toggle and the list to stack vertically (toggle on top, list below). Or the toggle to be right-aligned and list full-width below.

Let me think about typical mobile header: logo on left, toggle (hamburger/menu) on right, and when opened, a dropdown menu below spanning full width.

Let me restructure the mobile layout. Maybe:
- On mobile, `nav` should allow the list to wrap below the toggle.

Option: Use `flex-wrap: wrap` on nav. Then when the ul is tall (stacked), it wraps to the next line. But flex-wrap with align-items center... Let me think.

Actually, simpler: on mobile, make the toggle and the list stack vertically by using a different structure or by making the ul full width below.

Let me reconsider. Maybe I should put the toggle outside the flex row on mobile. But the structure is fixed: nav contains button and ul.

Let me use `flex-wrap: wrap` on nav and let the ul take full width when open:

```css
nav {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 1rem;
}

#primary-nav {
  display: none;
  flex-direction: column;
  width: 100%;  /* full width on mobile */
}

#menu-toggle[aria-expanded="true"] ~ #primary-nav {
  display: flex;
}
```

With flex-wrap: wrap, when the ul has width:100%, it wraps below the toggle. But the toggle has its own width; with gap and wrap, the ul would go to next line if it needs 100%. Setting width: 100% forces it to next line. That gives: toggle on top-left, list full-width below. That looks like a proper mobile dropdown. 

But wait, if ul is width:100% and there's a gap, the total might exceed 100% and cause wrapping issues. Let me set width: 100% on the ul in mobile. Actually with flex-basis, let me use `flex: 1 1 100%` on the ul so it always takes full width and wraps. Hmm, but on desktop I want it as a row.

Let me be careful with the media query. Let me set:

Mobile base:
```css
#primary-nav {
  display: none;
  flex-direction: column;
  flex: 1 1 100%;
  width: 100%;
}
```

Desktop:
```css
#primary-nav {
  display: flex;
  flex-direction: row;
  flex: 0 1 auto;
  width: auto;
}
```

Hmm, this is getting complicated. Let me simplify.

Actually, the simplest robust mobile dropdown: make the ul position absolute, dropping below the header. But that takes it out of flow and might overlap content. Let me avoid absolute positioning to keep it simple and flowing.

Let me reconsider. Maybe the cleanest is:

Mobile:
- nav: display flex, align-items center, flex-wrap wrap, gap.
- toggle: flex 0 0 auto (won't shrink).
- ul: display none normally; when open display flex, flex-direction column, flex 1 1 100% (so it wraps to full-width row below).

Let me just test the logic: nav is a flex container with flex-wrap. Children: toggle (flex-basis auto), ul (flex-basis 100% when open). Since ul flex-basis is 100%, it wraps to a new line. Good. The toggle stays on first line. 

When ul is closed (display:none), it's not in the flex layout at all. So just the toggle on the first line. Good.

Let me write:

```css
nav {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 1rem;
}

#menu-toggle {
  flex: 0 0 auto;
}

#primary-nav {
  display: none;
  flex-direction: column;
  flex: 1 1 100%;
  list-style: none;
  margin: 0;
  padding: 0.5rem 0;
}

#menu-toggle[aria-expanded="true"] ~ #primary-nav {
  display: flex;
}
```

Desktop:
```css
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }
  #primary-nav {
    display: flex;
    flex-direction: row;
    flex: 0 1 auto;
    flex-basis: auto;
    align-items: center;
  }
}
```

Wait, on desktop I set display: flex overriding the mobile display:none. But the `#menu-toggle[aria-expanded="true"] ~ #primary-nav { display: flex }` rule also sets display:flex with same specificity as `#primary-nav { display: none }`. The media query rule `#primary-nav { display: flex }` comes after, so it wins. Actually, let me check specificity:
- `#menu-toggle[aria-expanded="true"] ~ #primary-nav` = two IDs + combinator = (0,2,0).
- `#primary-nav` = (0,1,0).

So the `~` rule has HIGHER specificity (0,2,0) than `#primary-nav { display:flex }` (0,1,0)! That means even in the media query, `#menu-toggle[aria-expanded="true"] ~ #primary-nav { display: flex }` would win over `#primary-nav { display: flex }`. But both set display:flex so it doesn't matter for desktop (both flex). 

But wait, what about when the toggle is NOT expanded on desktop? Then the `~` rule doesn't apply. And `#primary-nav { display: none }` (mobile base) vs `#primary-nav { display: flex }` (desktop media). Same specificity (0,1,0), media query comes later, so flex wins. Good. So on desktop, nav is always flex regardless of toggle state. 

But hold on, there's still the mobile base `#primary-nav { display: none }`. On desktop, does the media query `#primary-nav { display: flex }` override it? Yes, same specificity, later source order. Good.

Actually wait, I need to double-check: is `#menu-toggle[aria-expanded="true"] ~ #primary-nav` going to force display:flex on desktop even when closed? Only if the toggle has aria-expanded=true. On desktop, if the user opened on mobile (aria-expanded=true) then resized to desktop, the toggle still has aria-expanded=true, so the `~` rule applies (display:flex, same as desktop rule anyway). Fine. And toggle is display:none so can't be interacted. If later they resize back to mobile, the menu shows (aria-expanded still true). That's acceptable.

OK this all works. But let me reconsider — do I even need the `~` CSS approach, or should I just toggle a class in JS? The `~` approach is elegant and reduces JS. But some might argue toggling a class is more explicit. Both are fine. I'll go with the `~` approach since it directly ties visibility to the a11y attribute, which is semantically clean. Actually, let me reconsider potential issues: the `~` combinator requires the ul to be a sibling after the button. It is. Good.

Hmm, but actually, let me reconsider whether to use JS to toggle a class instead, for maximum clarity and to not rely on CSS reacting to a11y state (which is fine but let me just pick one). 

I'll go with JS toggling a class `is-open` on the ul, and CSS hiding/showing based on that class. This is the most common, explicit pattern and easy to verify. Let me redo:

```css
#primary-nav {
  display: none;
  flex-direction: column;
  flex: 1 1 100%;
}

#primary-nav.is-open {
  display: flex;
}
```

Desktop:
```css
@media (min-width: 768px) {
  #menu-toggle { display: none; }
  #primary-nav {
    display: flex;
    flex-direction: row;
    flex: 0 1 auto;
  }
}
```

Wait, specificity conflict again: `#primary-nav.is-open` = (0,2,0) [one ID + one class]. Desktop `#primary-nav` = (0,1,0). So `.is-open` wins even on desktop. But both are display:flex, so fine. On desktop, is-open class doesn't matter. Good.

Actually, on desktop, if is-open class is present (from mobile), `#primary-nav.is-open { display: flex }` (0,2,0) applies, and desktop `#primary-nav { display: flex }` (0,1,0) also applies — both flex. Fine.

When closed on desktop (no is-open): desktop `#primary-nav { display: flex }` applies → flex. Good.

OK both approaches work. Let me go with the JS class toggle approach as it's the most explicit and I control everything in JS. Final decision: JS toggles `is-open` class AND `aria-expanded`.

Hmm, wait, but then I have two things toggled. Let me just toggle both; it's fine and explicit.

Actually, let me simplify and just use the CSS `aria-expanded` approach — it's DRY and elegant, single source of truth. Let me go with that. Final: CSS reacts to aria-expanded. JS only toggles aria-expanded (and handles Escape + focus).

Let me reconsider once more for robustness. The concern with CSS reacting to aria-expanded: it's totally fine and a well-established pattern. I'll go with it.

Let me now also make sure that when the menu is closed on mobile (aria-expanded=false), the list is display:none (not focusable). And when open, display:flex. Good.

Let me write final CSS:

```css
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
  color: #1f2833;
  background-color: #f4f6f8;
}

.site-header {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 1rem;
  padding: 0.875rem 1.5rem;
  background-color: #1f2833;
  color: #ffffff;
}

.site-name {
  color: #ffffff;
  font-size: 1.35rem;
  font-weight: 700;
  text-decoration: none;
}

.site-name:hover,
.site-name:focus-visible {
  color: #ffd23f;
}

.site-header nav {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 1rem;
  margin-left: auto;
}

#menu-toggle {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.4rem;
  padding: 0.5rem 0.85rem;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background-color: #364049;
  border: 2px solid #ffffff;
  border-radius: 6px;
  cursor: pointer;
  line-height: 1;
}

#menu-toggle:hover {
  background-color: #45505a;
}

#menu-toggle::before {
  content: "\2630"; /* hamburger icon ☰ */
}

#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0.5rem 0 0;
  display: none;
  flex-direction: column;
  flex: 1 1 100%;
}

#menu-toggle[aria-expanded="true"] ~ #primary-nav {
  display: flex;
}

#primary-nav li a {
  display: block;
  padding: 0.6rem 0.75rem;
  color: #ffffff;
  font-weight: 600;
  text-decoration: none;
  border-radius: 6px;
}

#primary-nav li a:hover,
#primary-nav li a:focus-visible {
  color: #ffd23f;
  background-color: #364049;
}

@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  #primary-nav {
    display: flex;
    flex-direction: row;
    flex: 0 1 auto;
    flex-basis: auto;
    padding: 0;
    align-items: center;
  }

  #primary-nav li a {
    padding: 0.5rem 0.6rem;
  }
}

/* Visible focus indicators (WCAG 2.4.7) */
:focus-visible {
  outline: 3px solid #ffd23f;
  outline-offset: 2px;
}

main {
  max-width: 50rem;
  margin: 0 auto;
  padding: 2rem 1.5rem;
}

main h1 {
  margin-top: 0;
  color: #1f2833;
}
```

Wait, I added a hamburger icon via `::before` with content "\2630" (☰). The accessible name of the button: the button has text "Menu" and a ::before pseudo-element. Pseudo-element content is included in the accessible name computation! So the accessible name would be "☰Menu" or "Menu ☰" depending on order. Actually, `::before` content appears before the text content in the accessibility tree. So accessible name = "☰ Menu". That might not exactly equal "Menu". 

The requirement says "whose accessible name is 'Menu'". To be safe, I should make the icon aria-hidden so it's not part of the accessible name. But `::before` content can't be easily aria-hidden. Hmm.

To keep the accessible name exactly "Menu", let me either:
1. Remove the icon (just text "Menu").
2. Use an actual element (like a span with the icon) and mark it aria-hidden="true".

Option 2 is cleaner and keeps the icon. Let me use a span:

```html
<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">
  <span class="icon" aria-hidden="true">☰</span> Menu
</button>
```

Then accessible name = "Menu" (the aria-hidden span is excluded). 

But wait, if I use CSS ::before it's trickier. Let me use the span approach. Actually, let me reconsider — is the hamburger icon necessary? The requirement just wants the accessible name to be "Menu". A plain "Menu" text button is perfectly fine and clearly accessible. Adding an icon is a nice touch but introduces complexity. 

Let me use the span with aria-hidden to be safe and have a nice icon. Actually, let me reconsider: having both an icon and "Menu" text is redundant but fine (icon is decorative). The accessible name is "Menu". Good.

Hmm, but actually let me reconsider whether to include the icon at all. It adds visual polish. Let me include it with aria-hidden. Let me use CSS ::before but make it aria-hidden... actually ::before can't be aria-hidden. So span it is. Or I could use ::before and rely on the fact that... no.

Let me just use the span approach:

```html
<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">
  <span aria-hidden="true">☰</span>
  <span>Menu</span>
</button>
```

Wait, but then there are two spans. The accessible name would be the concatenation of visible text excluding aria-hidden: "Menu". Good. Let me structure it cleanly. Actually simpler:

```html
<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">
  <span aria-hidden="true" class="hamburger">☰</span>Menu
</button>
```

Accessible name: the ☰ is aria-hidden, so excluded. Remaining text "Menu". So accessible name = "Menu". 

Let me verify: the button's accessible name computation takes the text content, removing aria-hidden subtrees. Text content: "☰Menu" but ☰ is in an aria-hidden span, so it's removed → "Menu". Good.

Actually, I realize there might be whitespace issues. "☰Menu" with no space — but since ☰ is aria-hidden, it's removed entirely (not even its whitespace?). The aria-hidden span contains only "☰", so removing it leaves "Menu". Good. No leading/trailing space issues.

Let me use that.

Now, let me reconsider the focus outline. I have a global `:focus-visible { outline: 3px solid #ffd23f; outline-offset: 2px; }`. This applies to all focusable elements when focused via keyboard. Good for WCAG 2.4.7. But I also have specific hover/focus color changes. The outline will show in addition. That's fine.

But wait — the global :focus-visible might apply to the body or html? No, :focus-visible matches elements that are focused and the browser determines it's keyboard focus. Body doesn't get focusable. Fine.

Let me double check the outline contrast: #ffd23f on various backgrounds. On header bg #1f2833: computed earlier similar to amber, ~10:1. Good. On the link hover bg #364049: outline #ffd23f on #364049, similar high contrast. Good. On body bg #f4f6f8 (light): #ffd23f on #f4f6f8 — that's yellow on near-white, LOW contrast! Outline would be barely visible on light backgrounds.

Hmm, #ffd23f (yellow) on #f4f6f8 (near white). Let me compute. #ffd23f L ≈ 0.68 (computed earlier similar). #f4f6f8: rgb(244,246,248). 
R: 244/255=0.9569 → ((0.9569+0.055)/1.055)^2.4=(1.0119/1.055)^2.4=(0.9591)^2.4. ln(0.9591)=-0.0418,×2.4=-0.1003,e^-0.1003=0.9046.
G: 246/255=0.9647 → ((0.9647+0.055)/1.055)^2.4=(1.0197/1.055)^2.4=(0.9666)^2.4. ln(0.9666)=-0.034,×2.4=-0.0816,e^-0.0816=0.9216.
B: 248/255=0.9725 → ((0.9725+0.055)/1.055)^2.4=(1.0275/1.055)^2.4=(0.9739)^2.4. ln(0.9739)=-0.02646,×2.4=-0.0635,e^-0.0635=0.9385.
L=0.2126×0.9046+0.7152×0.9216+0.0722×0.9385=0.1923+0.6591+0.0678=0.9192.
Contrast of #ffd23f (0.68) on #f4f6f8 (0.9192): (0.9192+0.05)/(0.68+0.05)=0.9692/0

Time is up. Stop thinking and write the final answer now.