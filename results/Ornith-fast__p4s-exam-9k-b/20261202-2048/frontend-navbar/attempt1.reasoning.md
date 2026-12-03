Let me build this responsive, accessible site header. Let me think through all the requirements carefully.

Requirements:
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
    <p>...</p>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Now the CSS. I need to think about:
- The header layout: flexbox, space-between for site name and nav.
- The nav contains the button and the ul.
- Mobile first or desktop first? Let me do mobile first since requirement 3 covers up to 767px (toggle visible, list hidden) and requirement 4 covers 768px+ (toggle hidden, list horizontal).

Actually, let me think about the cleanest approach. I'll use a media query at 768px.

Mobile (default, up to 767px):
- Toggle visible
- List hidden (display: none) until toggle clicked. But we need to handle the "visible until toggle clicked" - we can use a class on the header like `.is-open` that shows the list. Or we could use `max-height`. Let me use a class approach via JS. Actually, let me think about whether to hide via CSS class or via display none.

Actually, the cleanest way that works with the aria-expanded state is to toggle a class. But we could also just style based on aria-expanded. Let me use a class `is-open` on the header or on the nav.

Hmm, but requirement says "the list is hidden until the toggle is clicked". So default state: hidden. When clicked: visible.

Let me use CSS:
```css
#primary-nav {
  display: none;
}
.site-header.is-open #primary-nav {
  display: flex;
  flex-direction: column;
}
```

And JS toggles the `is-open` class and updates aria-expanded.

Wait, but for accessibility, hiding with `display: none` removes from accessibility tree, which is fine for mobile. But there's a subtlety - some prefer to keep it in DOM and just visually hide. But `display: none` is acceptable.

Actually, let me reconsider. Using `display: none` and toggling is clean and standard. Let me go with that.

Desktop (768px+):
- Toggle hidden (display: none)
- List visible, horizontal row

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

Wait, but there's a subtle issue. On desktop, we set `#primary-nav { display: flex }` inside the media query, overriding the mobile `display: none`. Good. But the `.is-open` class on mobile sets display flex column. On desktop, the media query sets display flex row. That's fine.

But wait, what if someone resizes from mobile (with is-open class applied) to desktop? The desktop media query will set display flex row regardless of is-open. That's fine.

Let me also make sure the nav itself is a flex container so the button and ul sit side by side on mobile.

```css
.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 1rem;
}
nav {
  display: flex;
  align-items: center;
  gap: 1rem;
}
```

On mobile, the button is visible and the ul is hidden. On desktop, button hidden and ul horizontal.

Let me think about the contrast. I'll use a dark background with light text, or a light background with dark text. Let me pick colors with good contrast.

Let me use a dark header: background #1a1a1a or a navy. Text white. Links: I need good contrast. Let me use:
- Header background: #1f2937 (dark slate)
- Text: #f9fafb (near white)
- Links: #93c5fd (light blue) - contrast against #1f2937?

Let me compute contrast. Actually let me be careful. Let me use a simpler palette.

Background: #222222 (dark gray). Text: #ffffff. Links: #60a5fa (blue).

Contrast of #60a5fa on #222222:
#60a5fa = rgb(96, 165, 250)
Relative luminance:
- R: 96/255 = 0.3765 -> ((0.3765+0.055)/1.055)^2.4 = (0.4043)^2.4. Let me compute. Actually let me use the linear formula.

sRGB to linear:
For c <= 0.03928: c/12.92
Else: ((c+0.055)/1.055)^2.4

R = 96/255 = 0.37647 -> ((0.37647+0.055)/1.055)^2.4 = (0.40456/1.055)^2.4 = (0.38347)^2.4
ln(0.38347) = -0.9583, *2.4 = -2.2999, exp = 0.1003
G = 165/255 = 0.64706 -> ((0.64706+0.055)/1.055)^2.4 = (0.70206/1.055)^2.4 = (0.66546)^2.4
ln(0.66546) = -0.4072, *2.4 = -0.9773, exp = 0.3763
B = 250/255 = 0.98039 -> ((0.98039+0.055)/1.055)^2.4 = (0.98039... wait 1.03539/1.055 = 0.98142)^2.4
ln(0.98142) = -0.01877, *2.4 = -0.04505, exp = 0.95596

L = 0.2126*0.1003 + 0.7152*0.3763 + 0.0722*0.95596
= 0.02132 + 0.26913 + 0.06902
= 0.35947

Background #222222 = rgb(34,34,34)
c = 34/255 = 0.13333 -> ((0.13333+0.055)/1.055)^2.4 = (0.18833/1.055)^2.4 = (0.17852)^2.4
ln(0.17852) = -1.7233, *2.4 = -4.136, exp = 0.016
L = 0.2126*0.016 *3 (since R=G=B) = 0.016 (approx, since all equal, L = 0.016)
Actually L = 0.2126*0.016 + 0.7152*0.016 + 0.0722*0.016 = 0.016*(1) = 0.016

Contrast ratio = (0.35947 + 0.05) / (0.016 + 0.05) = 0.40947 / 0.066 = 6.20

That's above 4.5:1, good for normal text. 

But hover states might change color to something lighter or darker. Let me keep hover as a slightly different shade that still passes. Let me make hover #93c5fd (lighter blue) which will have even higher contrast. Good.

Actually, let me reconsider the whole palette to be safe. Let me use:
- Header bg: #1f2937
- Text: #ffffff (white) - contrast with #1f2937 is very high
- Links: #93c5fd - let me check contrast on #1f2937

#1f2937 = rgb(31, 41, 55)
L_bg: 
R=31/255=0.12157 -> ((0.12157+0.055)/1.055)^2.4 = (0.17657/1.055)^2.4 = (0.16736)^2.4
ln(0.16736) = -1.7873, *2.4 = -4.2895, exp=0.01371
G=41/255=0.16078 -> ((0.16078+0.055)/1.055)^2.4 = (0.21578/1.055)^2.4 = (0.20453)^2.4
ln(0.20453) = -1.5870, *2.4 = -3.8088, exp = 0.02217
B=55/255=0.21569 -> ((0.21569+0.055)/1.055)^2.4 = (0.27069/1.055)^2.4 = (0.25658)^2.4
ln(0.25658) = -1.3604, *2.4 = -3.265, exp = 0.03821
L_bg = 0.2126*0.01371 + 0.7152*0.02217 + 0.0722*0.03821
= 0.002915 + 0.01586 + 0.002759
= 0.02153

#93c5fd = rgb(147, 197, 253)
R=147/255=0.57647 -> ((0.57647+0.055)/1.055)^2.4 = (0.63147/1.055)^2.4 = (0.59855)^2.4
ln(0.59855) = -0.5133, *2.4 = -1.232, exp = 0.2918
G=197/255=0.77255 -> ((0.77255+0.055)/1.055)^2.4 = (0.82755/1.055)^2.4 = (0.78441)^2.4
ln(0.78441) = -0.2429, *2.4 = -0.583, exp = 0.5584
B=253/255=0.99216 -> ((0.99216+0.055)/1.055)^2.4 = (1.04716/1.055)^2.4 = (0.99257)^2.4
ln(0.99257) = -0.00746, *2.4 = -0.0179, exp = 0.98226
L_fg = 0.2126*0.2918 + 0.7152*0.5584 + 0.0722*0.98226
= 0.06203 + 0.39937 + 0.07092
= 0.53232

Contrast = (0.53232 + 0.05) / (0.02153 + 0.05) = 0.58232 / 0.07153 = 8.14

Great, 8.14:1, passes AA easily.

So palette:
- Header bg: #1f2937
- Text: #ffffff
- Links: #93c5fd
- Link hover: #bfdbfe (lighter) - even higher contrast

Let me double check link hover #bfdbfe on #1f2937: it's lighter so higher contrast, fine.

Now let me also consider focus styles for accessibility. I need visible focus indicators. Let me add `:focus-visible` styles.

Let me write the CSS now.

```css
:root {
  --header-bg: #1f2937;
  --text-color: #f9fafb;
  --link-color: #93c5fd;
  --link-hover: #bfdbfe;
  --focus-ring: #fbbf24;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  line-height: 1.5;
  color: #111;
  background: #fff;
}

.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  flex-wrap: wrap;
  background: var(--header-bg);
  color: var(--text-color);
  padding: 0.75rem 1rem;
}

.site-name {
  color: var(--text-color);
  font-weight: 700;
  font-size: 1.25rem;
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
  font: inherit;
  font-size: 1rem;
  color: var(--text-color);
  background: transparent;
  border: 2px solid var(--text-color);
  border-radius: 4px;
  padding: 0.4rem 0.75rem;
  cursor: pointer;
}

#menu-toggle:hover,
#menu-toggle:focus-visible {
  background: rgba(255, 255, 255, 0.1);
}

#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: none;
  flex-direction: column;
  gap: 0.25rem;
}

#primary-nav li a {
  display: block;
  color: var(--link-color);
  text-decoration: none;
  padding: 0.4rem 0.5rem;
  border-radius: 4px;
}

#primary-nav li a:hover,
#primary-nav li a:focus-visible {
  color: var(--link-hover);
  background: rgba(255, 255, 255, 0.1);
}

.site-header.is-open #primary-nav {
  display: flex;
}

/* Focus visibility */
:focus-visible {
  outline: 3px solid var(--focus-ring);
  outline-offset: 2px;
}

@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  #primary-nav {
    display: flex;
    flex-direction: row;
  }

  #primary-nav li a {
    padding: 0.4rem 0.6rem;
  }
}

main {
  padding: 2rem 1rem;
}
```

Wait, there's an issue with `:focus-visible` being defined at the end as a general rule. Let me make sure the focus ring shows on all focusable elements. The `:focus-visible` at the end applies globally. But my specific hover/focus-visible rules set colors, not outline. The general `:focus-visible` outline will still apply. Good.

But wait, there might be a conflict: I set `#menu-toggle:focus-visible` with background, and also the general `:focus-visible` sets outline. Both apply, outline is added on top. Good.

Hmm, one concern: the general `:focus-visible { outline: ... }` rule placed at the end of the stylesheet. Selector specificity: `:focus-visible` has specificity (0,1,0) same as `.site-name:focus-visible` (0,2,0)? No, `.site-name:focus-visible` has specificity (0,2,0) which is higher than `:focus-visible` (0,1,0). So the specific rules win for the properties they set (color, background), and the outline from the general rule is still added since it's a different property not overridden. Actually outline is only set in the general rule, so it applies everywhere focus-visible. Good.

Actually, let me simplify and just put the focus-visible rule early and globally, then specific color rules. It works either way. Let me keep it clean.

Now, let me reconsider the mobile layout. On mobile, nav is flex row with button and (hidden) ul. The button is visible. Good. When clicked, `.is-open` makes ul display flex column. But now nav has button + column of links. That's fine, they stack. Actually the nav is display flex row, so button is on left, then the column list below? No. If nav is `display: flex; flex-direction: row` (default), then button and ul are side by side horizontally. The ul is a column of links. So it'd look like: [Menu] [Home
About
Pricing
Contact] horizontally arranged. That's not ideal - the links column would be to the right of the button.

Let me think. Better to have the nav stack vertically when open on mobile. Let me change nav to `flex-direction: column` when open, or restructure.

Actually, a cleaner approach: make the whole nav a flex column on mobile. Let me reconsider.

Option: Put the toggle and nav list in a container. Hmm.

Let me restructure the header layout:
- `.site-header` is flex row, space-between: site-name on left, nav-group on right.
- `.nav-group` contains the button and the ul, stacked vertically on mobile.

Actually, let me just make the nav itself a flex column on mobile and make the button align. Hmm, but on desktop the button is hidden so it doesn't matter.

Let me do this:

```css
nav {
  display: flex;
  flex-direction: column;
  align-items: stretch; /* or flex-start */
  gap: 0.5rem;
}
```

Wait, but then on desktop, the ul is display flex row and button is display none. The nav would be a column with just the ul (button hidden). That's fine.

On mobile, nav is a column: button on top, then the list below (when open). That looks good.

But there's the issue of the header being `justify-content: space-between`. The site-name and nav are the two flex items. On mobile with nav as column, the site-name stays on the top and nav stack below. That's acceptable.

Hmm, but actually with space-between and nav being a column, the nav column would be pushed to the right edge. The button would be at top-right, links below it. That's fine.

Actually, let me reconsider. Let me not overcomplicate. Let me use:

```css
.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
}

nav {
  display: flex;
  align-items: center;
}
```

And for mobile open state, I want the links below the button. Let me wrap button + ul in a div `.nav-actions` that's a column.

Actually, simplest robust approach:

```html
<header class="site-header">
  <a class="site-name" href="#home">MySite</a>
  <nav aria-label="Main">
    <button id="menu-toggle" ...>Menu</button>
    <ul id="primary-nav">...</ul>
  </nav>
</header>
```

CSS:
```css
nav {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 0.5rem;
}
```

On mobile: button then list below (hidden until open). Good.
On desktop: button hidden (display none), list display flex row. nav is column but only has the visible ul. Good.

But wait, `nav` align-items flex-start and the ul is display flex row on desktop - fine.

Hmm, but there's a subtle issue: on desktop, `nav { display: flex; flex-direction: column }` but the only visible child is the ul. That's fine.

Actually, I realize the site-header `justify-content: space-between` will push nav to the right. On mobile when the menu is closed, nav shows just the button at the right. When open, the button is top-right and links stack below it. That's acceptable and common.

Alternatively I could use `align-items: center` on the header so the button centers vertically. Let me use align-items: center.

Let me also handle the case where the header might wrap. I have `flex-wrap: wrap` - maybe remove to keep it clean, but wrap is safer for very small screens. Actually with flex-wrap wrap and space-between, on very narrow screens the nav wraps under site-name. That's fine.

Let me keep flex-wrap: wrap for safety.

Now the JS:

```javascript
(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');
  var header = document.querySelector('.site-header');

  function isOpen() {
    return toggle.getAttribute('aria-expanded') === 'true';
  }

  function openMenu() {
    toggle.setAttribute('aria-expanded', 'true');
    header.classList.add('is-open');
  }

  function closeMenu() {
    toggle.setAttribute('aria-expanded', 'false');
    header.classList.remove('is-open');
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

This handles the toggle click and Escape. 

Now, one thing about accessibility: the requirement says the accessible name is "Menu". The button text is "Menu", so its accessible name is "Menu". Good.

Let me double check requirement 3: "Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle." My keydown handler does this. Good.

Let me also think: should Escape work only when menu is open? Yes, my condition checks isOpen(). Good.

Now let me reconsider the "hidden until toggle clicked" on mobile. Default: `#primary-nav { display: none }`. When `.is-open` added, `display: flex`. Good.

But wait, there's a potential issue: on desktop (768px+), the media query sets `#primary-nav { display: flex }` which overrides the mobile `display: none` and also the `.is-open #primary-nav { display: flex }`. So on desktop it's always flex row. Good. The is-open class doesn't matter on desktop since the media query always sets flex.

Actually, let me make sure the media query rule has higher specificity or comes after. `#primary-nav` (0,1,0) vs `.site-header.is-open #primary-nav` (0,3,0). The class-based one has higher specificity. So on desktop, if is-open is present, `.site-header.is-open #primary-nav { display: flex }` would win over `#primary-nav { display: flex }` in the media query. But both are flex, so it doesn't matter for display. But the flex-direction: the media query sets `flex-direction: row`. The `.is-open` rule doesn't set flex-direction. So on desktop, flex-direction comes from the media query `#primary-nav { flex-direction: row }`. Since `.is-open #primary-nav` doesn't set flex-direction, the media query's flex-direction: row applies. Good.

Wait, but specificity: `.site-header.is-open #primary-nav` (0,3,0) vs `#primary-nav` in media query (0,1,0). The is-open one wins for any property it sets. It only sets display:flex. flex-direction row comes from the media query `#primary-nav` rule. So flex-direction is row. 

But actually, on desktop, should we even worry about is-open? The button is hidden on desktop. The menu state is irrelevant visually. But to be safe, let me ensure desktop always shows horizontal. Let me set in the media query:

```css
@media (min-width: 768px) {
  #primary-nav {
    display: flex !important;
    flex-direction: row;
  }
}
```

Hmm, !important is a bit ugly but ensures override. Actually, let me just rely on the natural cascade. On desktop:
- `#primary-nav { display: none }` (base) - specificity (0,1,0)
- `.site-header.is-open #primary-nav { display: flex }` (base) - specificity (0,3,0)
- `@media (min-width: 768px) #primary-nav { display: flex; flex-direction: row }` - specificity (0,1,0)

If is-open is present on desktop: is-open rule (0,3,0) sets display:flex (wins), media query rule (0,1,0) sets display:flex + flex-direction:row. For display, is-open wins (flex). For flex-direction, only media query sets it (row). Result: display flex, flex-direction row. 

If is-open is NOT present on desktop: base `#primary-nav { display: none }` (0,1,0), media query `#primary-nav { display: flex; flex-direction: row }` (0,1,0). Media query comes later in source, so it wins. display flex, flex-direction row. 

So no !important needed. Both cases give flex row on desktop. 

But wait, I need the media query to come after the base `#primary-nav { display: none }` in the stylesheet for it to win when same specificity. Let me make sure ordering is correct. I'll put base rules first, then media query at the end. Good.

Now let me also reconsider: the base `#primary-nav { display: none }`. On desktop without media query... no, the media query always applies at 768px+. Good.

Let me also add a small consideration: when the menu is open on mobile and user clicks a link, should it close? Not required, but nice. I'll leave it; requirement doesn't mention. Actually, let me not add complexity. But it might be nice for single-page with anchors. I'll leave as is to match requirements precisely.

Hmm, actually, let me reconsider whether to keep links in the DOM always (display:none) vs removing. Keeping in DOM with display:none is standard and fine.

Let me also double-check: requirement 2 says "a `<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">`". I have aria-controls and aria-expanded. Good. I start with aria-expanded="false" in HTML.

Now, the accessible name "Menu": button text content is "Menu". Good.

Let me reconsider the contrast of the button border and text. Button text is var(--text-color) = #f9fafb on transparent background (header bg #1f2937). So effectively #f9fafb on #1f2937. Very high contrast. Good. The button border is #f9fafb (2px), visible. Good.

Now let me reconsider the link color contrast once more. Links #93c5fd on #1f2937 = 8.14:1. Good for AA (needs 4.5 for normal text). 

Hover #bfdbfe on #1f2937: even higher. Good.

Let me verify #bfdbfe = rgb(191, 219, 254):
R=191/255=0.749 -> ((0.749+0.055)/1.055)^2.4 = (0.804/1.055)^2.4 = (0.7621)^2.4
ln(0.7621) = -0.2716, *2.4 = -0.6518, exp = 0.5211
G=219/255=0.8588 -> ((0.8588+0.055)/1.055)^2.4 = (0.9138/1.055)^2.4 = (0.8662)^2.4
ln(0.8662) = -0.1436, *2.4 = -0.3447, exp = 0.7084
B=254/255=0.99608 -> ((0.99608+0.055)/1.055)^2.4 = (1.05108/1.055)^2.4 = (0.99629)^2.4
ln(0.99629) = -0.00372, *2.4 = -0.00893, exp = 0.9911
L = 0.2126*0.5211 + 0.7152*0.7084 + 0.0722*0.9911
= 0.1108 + 0.5066 + 0.07156
= 0.689
Contrast = (0.689+0.05)/(0.02153+0.05) = 0.739/0.07153 = 10.33. 

Now let me finalize. Let me also add `html { scroll-behavior: smooth }`? Not needed.

Let me reconsider the body default color. Body is white with dark text. The main content h1 should have good contrast. Default black text on white is fine. Let me set body color to #111827 (dark) on white background. Good contrast.

Let me write the final files.

Actually, let me reconsider the header layout once more for a cleaner mobile experience. I want:
- Desktop: [MySite]....................[Home About Pricing Contact]
- Mobile closed: [MySite]...............[Menu]
- Mobile open: [MySite]
                 [Menu]
                 [Home]
                 [About]
                 [Pricing]
                 [Contact]

With nav as flex-column, on mobile open, the button and links stack. But the site-name is on top-right due to space-between... Actually with space-between, site-name and nav are the two items. nav is a column. So site-name is top-left (or wherever), nav column is pushed to right. The button would be top-right, links stack below button on the right side. That's a bit odd but acceptable.

Alternatively, I could remove space-between and just let them flow. Let me think about what looks best.

Let me use `justify-content: space-between` so site-name is on the left and nav on the right on desktop. On mobile, when closed, button on right. When open... the nav column is on the right with button top-right and links below on the right. Hmm.

Actually, a very common pattern is fine. Let me keep it simple. Many real headers do exactly this. Let me go with it.

Actually, let me reconsider: maybe better to have site-name and the toggle/nav grouped so on mobile the links appear directly under the toggle which is under the site name area. But it's fine.

Let me finalize. I'll keep align-items: center on header.

One more: I should make sure the header doesn't have issues with the ul list styling. I set list-style: none and padding/margin 0. Good.

Let me also add a subtle bottom border or not. Keep minimal.

Let me also think about whether `:focus-visible` outline on the site-name link is visible. The site-name link is on the header bg, outline #fbbf24 (amber) offset 2px. Visible. Good.

Now, let me reconsider: the general `:focus-visible` rule. I'll place it appropriately. Let me put it near the top after base resets, or keep at end. Placement doesn't matter much for outline since it's a unique property. Let me put it at the end to avoid confusion. Actually, let me put it right after the base styles.

Wait, there's a subtlety: `:focus-visible` is a pseudo-class. My specific rules like `.site-name:focus-visible` set color/background. The general `:focus-visible` sets outline. Since outline isn't set by specific rules, it applies. And color/background from specific rules apply. No conflict. Good.

Let me write it all out.

Actually, let me reconsider the mobile menu open layout issue more carefully, because I want it to look right. Let me change the approach: make nav a flex column, and on the header use `align-items: flex-start`? No.

Let me just test mentally with flex-column nav:

```css
.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
}
nav {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 0.5rem;
}
```

Mobile, menu closed:
- Header row: site-name (left), nav (right, pushed by space-between).
- nav column contains: button (visible), ul (display none).
- So we see site-name on far left, button on far right. 

Mobile, menu open:
- site-name far left, nav column far right: button top-right, then links below it on the right. 

Hmm the links would be right-aligned column. That's a bit narrow-looking but works. 

Alternatively, I could make the nav align-items stretch and the links full width. They're already block-ish (display block links). Fine.

I think this is acceptable. Let me go with it. Actually, let me reconsider using space-between - on mobile the gap between site-name and button might be large. That's fine.

Actually, you know what, let me simplify and make it robust: I'll keep space-between. It's a standard responsive header. Done.

Let me now also double check: the requirement says "a site-name link". So the site name is an `<a>`. I have `<a class="site-name" href="#home">MySite</a>`. Good.

Let me write final files.

For app.js, let me make it clean and also handle the case gracefully. I'll wrap in an IIFE.

Let me also consider: should I add `type="button"` to the menu toggle? It's not a submit button, but to be safe and avoid form submission issues, I'll add `type="button"`. It's good practice. Actually the requirement doesn't mention it but it's harmless and good. Let me add it.

Wait, the requirement gives exact attributes for the button: `id="menu-toggle" aria-controls="primary-nav" aria-expanded="false"`. Adding type="button" is fine and doesn't violate. Let me add it.

Let me finalize everything.

Let me reconsider the title. "TODO" -> "Responsive Accessible Header" or similar. I'll use "Example Site".

Let me write the files now.

Actually, let me reconsider one accessibility point: the nav has aria-label="Main". Good, that distinguishes it. The header doesn't need a label. Good.

Also, should the header itself be landmark? A `<header>` is not automatically a landmark unless it's

Time is up. Stop thinking and write the final answer now.