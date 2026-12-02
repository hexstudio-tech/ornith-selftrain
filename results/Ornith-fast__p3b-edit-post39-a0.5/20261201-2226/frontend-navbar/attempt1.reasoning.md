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
    <h1>Welcome to MySite</h1>
    <p>...</p>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Now the CSS. I need to think about colour contrast for WCAG 2 AA. That requires a contrast ratio of at least 4.5:1 for normal text and 3:1 for large text.

Let me pick colours. A common accessible choice: dark text on light background, or light text on dark background.

For the header, let's use a dark background with light text. E.g., background #1a1a1a (very dark grey) with text #ffffff (white) — that's very high contrast. Links should be distinguishable. Let me use a link colour that's accessible on the dark background.

Actually, let me think about the links. On a dark header background, links need 4.5:1 contrast against the background. White (#ffffff) on #1a1a1a gives a very high ratio. Let me use a slightly different colour for links to distinguish them, like a light blue.

Let me compute contrast ratios roughly.

#1a1a1a = rgb(26, 26, 26). Relative luminance: 
For each channel, divide by 255: 26/255 = 0.10196. Since < 0.03928, use (c/255 + 0.055)/1.055... wait let me recall the sRGB to linear formula.

c_srgb = c/255. If c_srgb <= 0.03928, linear = c_srgb/12.92. Else linear = ((c_srgb + 0.055)/1.055)^2.4.

For 26/255 = 0.10196 > 0.03928, so linear = ((0.10196+0.055)/1.055)^2.4 = (0.15696/1.055)^2.4 = (0.14878)^2.4.

ln(0.14878) = -1.905, times 2.4 = -4.572, exp = 0.01034. So luminance of channel ~0.01034. Since all channels equal, L = 0.01034.

White = 1.0.

Contrast = (1.0 + 0.05)/(0.01034 + 0.05) = 1.05/0.06034 = 17.4. Very high. Good.

For links, let me use a light blue. Let's pick #7fb3ff or similar. Actually, let me use a colour that's clearly accessible but distinguishable. Let me use #9ec5ff? Let me just use a nice accessible blue.

Let me pick link colour #8ab4f8 (a light Material blue). Let me compute its luminance.
#8ab4f8 = rgb(138, 180, 248).
138/255 = 0.5412 > 0.03928 → ((0.5412+0.055)/1.055)^2.4 = (0.5962/1.055)^2.4 = (0.5651)^2.4.
ln(0.5651) = -0.5707, ×2.4 = -1.3697, exp = 0.2542.
180/255 = 0.7059 → ((0.7059+0.055)/1.055)^2.4 = (0.7609/1.055)^2.4 = (0.7212)^2.4.
ln(0.7212) = -0.3268, ×2.4 = -0.7843, exp = 0.4565.
248/255 = 0.9725 → ((0.9725+0.055)/1.055)^2.4 = (1.0275/1.055)^2.4 = (0.9739)^2.4.
ln(0.9739) = -0.02643, ×2.4 = -0.06344, exp = 0.9385.
L = 0.2126×0.2542 + 0.7152×0.4565 + 0.0722×0.9385 = 0.05404 + 0.32649 + 0.06776 = 0.4483.

Contrast with #1a1a1a (L=0.01034): (0.4483+0.05)/(0.01034+0.05) = 0.4983/0.06034 = 8.26. Good, well above 4.5.

Actually, let me reconsider. Maybe simpler to use a standard dark header. Let me use background #222222 and text white. That's fine.

Hmm, but I want to make sure the design is clean. Let me use:
- Header background: #1f2933 (dark slate) or just #222.
- Site name: white.
- Links: a light colour.

Let me also handle the hover/focus states. Focus states are important for accessibility — need visible focus indicators.

Now for the responsive behavior. I'll use CSS media queries.

For ≤767px (mobile):
- Toggle visible.
- List hidden by default.
- When open (we can use a class on body or on the nav, or use :focus-within, but better to toggle a class via JS).
- Links stacked vertically.

For ≥768px (desktop):
- Toggle hidden.
- Links in horizontal row.

Let me use a media query approach:

```css
/* Base / mobile-first */
.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 1rem;
  background: #1f2933;
  color: #ffffff;
}

.site-name {
  color: #ffffff;
  font-weight: bold;
  text-decoration: none;
  font-size: 1.25rem;
}

nav {
  display: flex;
  align-items: center;
}

#menu-toggle {
  display: inline-block; /* visible on mobile */
  ...
}

#primary-nav {
  list-style: none;
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  /* hidden on mobile by default */
  display: none;
  ...
}

#primary-nav li a {
  display: block;
  padding: 0.5rem 1rem;
  color: #8ab4f8;
  text-decoration: none;
}
```

Wait, I need to be careful. On mobile, the list is hidden until toggle clicked. On desktop, list is visible in a row and toggle hidden.

Let me structure:

Base (mobile):
- `#menu-toggle` display: block (visible)
- `#primary-nav` display: none (hidden)
- When `[aria-expanded="true"]` on the toggle, show the nav. I'll target `nav[aria-...]`? Actually the aria-expanded is on the button. I can target `#menu-toggle[aria-expanded="true"] ~ #primary-nav { display: flex; }`. That's a nice CSS-only approach but the toggle visibility... hmm.

Actually, let me use JS to toggle a class on the nav or body, which is cleaner and more robust. But the CSS sibling selector approach works too. Let me use JS class toggling for clarity and to control things.

Let me think about what's cleanest. I'll have JS toggle `aria-expanded`. For the CSS, I can use the sibling combinator: `#menu-toggle[aria-expanded="true"] + ... ` but the button and ul aren't adjacent siblings in a way... Actually they are siblings within nav. `#menu-toggle` is first child, `#primary-nav` is second child. So `#menu-toggle[aria-expanded="true"] ~ #primary-nav` works.

But wait — for the mobile hidden-by-default and shown when expanded, this CSS approach handles it without needing a class. But I still need JS to toggle aria-expanded. That's fine.

However, there's a subtlety: the task says "Clicking the toggle opens the list (`aria-expanded="true"`, links visible and stacked vertically)". Using the sibling selector based on aria-expanded means the CSS automatically shows links when aria-expanded is true. That's clean and semantic.

But actually, I realize the toggle button visibility also depends on viewport. Let me handle:

Desktop (≥768px):
- `#menu-toggle` display: none
- `#primary-nav` display: flex (row)

Mobile (≤767px):
- `#menu-toggle` display: block
- `#primary-nav` display: none, unless `#menu-toggle[aria-expanded="true"] ~ #primary-nav` → display: flex (column)

Let me write it mobile-first.

```css
/* Mobile first */
.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 1rem;
  padding: 0.75rem 1rem;
  background-color: #1f2933;
  color: #ffffff;
}

.site-link {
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
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.5rem;
  padding: 0.5rem 0.9rem;
  font-size: 1rem;
  font-weight: 600;
  color: #ffffff;
  background-color: #374151;
  border: 2px solid #ffffff;
  border-radius: 6px;
  cursor: pointer;
}

#menu-toggle:hover { background-color: #4b5563; }

#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: none;
  flex-direction: column;
  gap: 0.25rem;
  position: absolute;  /* so dropdown doesn't push content */
  top: 100%;
  right: 1rem;
  min-width: 12rem;
  background-color: #1f2933;
  border: 1px solid #4b5563;
  border-radius: 6px;
  padding: 0.5rem;
}

#primary-nav li a {
  display: block;
  padding: 0.6rem 0.9rem;
  color: #8ab4f8;
  text-decoration: none;
  border-radius: 4px;
}

#primary-nav li a:hover { background-color: #374151; }

#menu-toggle[aria-expanded="true"] ~ #primary-nav {
  display: flex;
}
```

Hmm, wait, using absolute positioning for the nav dropdown. But the nav is a flex container. If the ul is absolutely positioned, it will be positioned relative to the nearest positioned ancestor. The header isn't positioned, so it'd be relative to the viewport-ish (body). That might be okay but could cause layout issues. Let me add `position: relative` to the header or nav.

Actually, let me reconsider the layout. On mobile, I want the toggle on the right, and when clicked, the menu drops down below. Let me make the header `position: relative` and the ul `position: absolute; top: 100%;`.

But wait, there's a concern with the sibling selector and flex. When the ul is display:none, the flex nav just has the button. When expanded, the ul becomes display:flex (column). Since it's absolutely positioned, it floats above the content. Good.

Let me reconsider whether to use absolute positioning. It might complicate things. An alternative: on mobile, when expanded, the nav becomes column layout and the links appear below the header. But then the links would push the main content down. That's actually fine and simpler. But then the header would grow. Let me think...

Actually a common pattern: the mobile menu is a full-width dropdown that appears below the header. Whether it pushes content or overlays is a design choice. Let me make it overlay with absolute positioning for a cleaner dropdown effect, but I need to ensure the header has enough height or the content doesn't overlap weirdly.

Hmm, actually let me keep it simpler and more robust: on mobile, when open, the links stack below the toggle within the header, making the header taller. This avoids absolute positioning complications. But then links are not "stacked vertically" in a dropdown sense — they'd be in a column. That satisfies "links visible and stacked vertically".

Wait, but if the flex nav is row by default (button + list inline), when the list becomes visible with flex-direction column, the list items stack vertically but the whole thing is still in the row with the button. That looks awkward.

Let me restructure. I think the cleanest is:

On mobile:
- The header has the site-name on left, and on the right a group containing the toggle and (when open) the menu below it.

Let me use a wrapper approach. Actually, let me just use the absolute-positioned dropdown. It's the standard hamburger pattern.

Let me set:
```css
.site-header {
  position: relative;
}
```

And the ul absolutely positioned. When closed (display:none), no layout impact. When open (display:flex), it overlays.

Actually, I realize there might be an issue: when the ul is display:none, and we set it to display:flex when expanded via the sibling selector. The flex-direction column stacks the links. Good.

But the toggle button — on mobile it should be visible. The sibling selector handles the ul visibility. The toggle is always displayed on mobile via `#menu-toggle { display: inline-flex }`. Good.

Let me also think: should the toggle button be inside the flex nav? Yes. The nav contains both the button and the ul. On mobile, nav is flex row: [toggle][ul]. The ul is absolutely positioned so it doesn't take horizontal space. So the nav effectively just shows the toggle. Good.

Now, the focus styles. I need visible focus indicators for keyboard users. Let me add:
```css
:focus-visible {
  outline: 3px solid #ffd54f;
  outline-offset: 2px;
}
```
Wait, but I need to make sure the focus outline is visible against backgrounds. #ffd54f (yellow) on dark or light should be visible. Let me use a bright focus colour.

Actually, let me compute contrast for focus. The focus ring is 3px solid. On the header background #1f2933, a yellow #ffd54f — that's very visible. On white links... let me just make sure.

Let me also add specific focus styles for links and the button.

Now let me reconsider the colour choices to ensure contrast:
- Header bg: #1f2933. Let me compute luminance.
  #1f2933 = rgb(31, 41, 51).
  31/255 = 0.1216 → ((0.1216+0.055)/1.055)^2.4 = (0.1766/1.055)^2.4 = (0.1674)^2.4. ln(0.1674)=-1.787×2.4=-4.289 exp=0.01372.
  41/255 = 0.1608 → ((0.1608+0.055)/1.055)^2.4 = (0.2158/1.055)^2.4=(0.2045)^2.4. ln(0.2045)=-1.587×2.4=-3.809 exp=0.02218.
  51/255 = 0.2 → ((0.2+0.055)/1.055)^2.4=(0.255/1.055)^2.4=(0.2417)^2.4. ln(0.2417)=-1.420×2.4=-3.408 exp=0.03311.
  L = 0.2126×0.01372 + 0.7152×0.02218 + 0.0722×0.03311 = 0.002917 + 0.015865 + 0.002391 = 0.02117.
- White text: L=1.0. Contrast = (1.0+0.05)/(0.02117+0.05) = 1.05/0.07117 = 14.75. 
- Links #8ab4f8: L=0.4483 (computed earlier). Contrast with bg = (0.4483+0.05)/(0.02117+0.05) = 0.4983/0.07117 = 7.0. Good (>4.5).
- Toggle button bg #374151 = rgb(55,65,81).
  55/255=0.2157→((0.2157+0.055)/1.055)^2.4=(0.2707/1.055)^2.4=(0.2566)^2.4. ln(0.2566)=-1.360×2.4=-3.264 exp=0.03825.
  65/255=0.2549→((0.2549+0.055)/1.055)^2.4=(0.3099/1.055)^2.4=(0.2937)^2.4. ln(0.2937)=-1.225×2.4=-2.940 exp=0.05282.
  81/255=0.3176→((0.3176+0.055)/1.055)^2.4=(0.3726/1.055)^2.4=(0.3532)^2.4. ln(0.3532)=-1.041×2.4=-2.498 exp=0.08224.
  L=0.2126×0.03825+0.7152×0.05282+0.0722×0.08224=0.008132+0.037777+0.005938=0.051847.
  White text on #374151: (1.0+0.05)/(0.051847+0.05)=1.05/0.101847=10.31. Good.

Now the main content area. Let me have a white background with dark text.
- main bg: #ffffff, text: #1a1a1a. Contrast high. Good.

Let me set main padding and font.

Now, let me reconsider the desktop layout. On ≥768px:
- Toggle hidden: `#menu-toggle { display: none }`.
- ul: `display: flex; flex-direction: row`.
- Links in a row, no vertical padding.

```css
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }
  #primary-nav {
    position: static;
    display: flex;
    flex-direction: row;
    position: static;
    background: none;
    border: none;
    padding: 0;
    min-width: 0;
  }
  #primary-nav li a {
    padding: 0.5rem 0.75rem;
  }
}
```

Wait, but the mobile rule uses `#menu-toggle[aria-expanded="true"] ~ #primary-nav { display: flex; }`. On desktop, I set `#primary-nav { display: flex }` directly, which overrides. But the sibling selector also targets it. Order matters. Since I want desktop to always show the nav in a row regardless of aria-expanded, I need the desktop media query to set display:flex with higher specificity or later position.

Let me structure the media query to come after the base rules. The base rule `#primary-nav { display: none }` and the sibling `#menu-toggle[aria-expanded="true"] ~ #primary-nav { display: flex }`. Then in the min-width:768px media query, I set `#primary-nav { display: flex; flex-direction: row }`. Since the media query block comes later and has the same specificity as the base `#primary-nav` rule, the later one wins. The sibling selector has higher specificity (two IDs + element vs one ID), so actually the sibling selector would win over the plain `#primary-nav` rule even in desktop. Hmm.

Let me think about specificity:
- `#primary-nav` → specificity (1,0,0) = 100.
- `#menu-toggle[aria-expanded="true"] ~ #primary-nav` → IDs: #menu-toggle (1), [aria-expanded] attribute (1), #primary-nav (1) = (3,1,0) = 310.

So the sibling selector has higher specificity. In the desktop media query, if I only write `#primary-nav { display: flex }` (specificity 100), it would be overridden by the sibling selector (310) which is in the base. But wait, the sibling selector only applies when aria-expanded="true". On desktop, if aria-expanded happens to be "true" (it shouldn't be, since we hide the toggle), then... Actually on desktop we never toggle. But the attribute could theoretically be set. To be safe, in the media query I should write a rule with specificity ≥ 310, or use a more specific selector.

Let me just write in the media query:
```css
@media (min-width: 768px) {
  #primary-nav {
    display: flex !important;  /* avoid specificity fight */
    ...
  }
}
```

Hmm, !important is a bit ugly. Alternatively, I can use a different approach: instead of the sibling selector for mobile, use a class on the nav or body that JS toggles.

Actually, let me reconsider. Maybe cleaner: JS toggles `aria-expanded` on the button AND I rely on the CSS sibling selector. But to avoid the specificity issue on desktop, let me handle mobile hide/show differently.

Alternative approach: Use a class `.is-open` on the `<nav>` element that JS toggles. Then:
- Base (mobile): `#primary-nav { display: none }`, `.nav.is-open #primary-nav { display: flex }`.
- Desktop: `#primary-nav { display: flex; flex-direction: row }` and `#menu-toggle { display: none }`.

With the `.is-open` class on nav, the specificity of `.nav.is-open #primary-nav` = class(1)+class(1)+id(1) = (2,1,0)=210. And desktop `#primary-nav` = 100. So desktop rule (100) vs `.nav.is-open #primary-nav` (210). On desktop, nav won't have is-open (we don't toggle on desktop), so no conflict. Good. But wait, what if the user resizes from mobile (where is-open was set) to desktop without clicking? Then is-open class persists but toggle is hidden and nav shows in row anyway. Since desktop rule is 100 and is-open is 210, the is-open would win and set display:flex (column). That's actually fine because flex-direction would still be column from the is-open rule... but I want row on desktop.

Hmm, let me set flex-direction in desktop media query too. Let me make the desktop rule:
```css
@media (min-width: 768px) {
  #primary-nav,
  .nav.is-open #primary-nav {
    display: flex;
    flex-direction: row;
  }
}
```
This way, even if is-open persists, desktop forces row. Good.

Actually, this is getting complicated. Let me simplify by using the aria-expanded sibling selector but handle the desktop specificity properly.

Let me reconsider: The cleanest robust approach:

CSS:
```css
/* Mobile first */
#primary-nav {
  display: none;
  flex-direction: column;
}
#menu-toggle[aria-expanded="true"] ~ #primary-nav {
  display: flex;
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
```

The specificity concern: On desktop, `#menu-toggle[aria-expanded="true"] ~ #primary-nav` (310) vs `#primary-nav` in media query (100). If aria-expanded is "true" on desktop, the sibling selector wins → display:flex (but column, since flex-direction column is in base #primary-nav... wait no).

Let me trace: base `#primary-nav { display: none; flex-direction: column }`. Sibling selector `#menu-toggle[aria-expanded="true"] ~ #primary-nav { display: flex }` — this only sets display, not flex-direction, so flex-direction stays column from base.

On desktop media query: `#primary-nav { display: flex; flex-direction: row }` (100).

Case: desktop + aria-expanded="true":
- Sibling selector (310): display:flex.
- Media query `#primary-nav` (100): display:flex, flex-direction:row.
- display: both say flex, fine. flex-direction: only media query sets it → row. 
Result: display:flex, flex-direction:row. 

Case: desktop + aria-expanded="false":
- Sibling selector doesn't apply.
- Media query: display:flex, flex-direction:row.
Result: row. 

So actually it works out! Because flex-direction is only set by the base `#primary-nav` rule (100) and the media query (100), and the media query comes later so it wins for flex-direction. And display is flex in both relevant cases. 

But wait, there's still a subtle issue. The base rule `#primary-nav { display: none }` (100) vs media query `#primary-nav { display: flex }` (100). Media query later → wins → flex. Good. And the sibling selector sets display:flex (310) but that's consistent.

So actually the sibling selector approach works fine. Let me go with it. No !important needed.

But hold on, let me double check the mobile case doesn't break. Mobile + aria-expanded="false": sibling selector doesn't apply, base `#primary-nav{display:none}` applies. Good, hidden. Mobile + aria-expanded="true": sibling selector applies → display:flex (column). Good.

Now, one concern: on mobile, when the menu is closed, the ul is display:none. When open, display:flex column, absolutely positioned dropdown. Let me make sure the absolutely positioned dropdown doesn't cause issues. Let me set the header to position: relative and the ul top:100%.

Actually, wait. If the ul is absolutely positioned relative to the header, and it's display:none when closed, then when open it overlays below the header. The header itself doesn't grow. That's fine. But the links might overlap the main content below. That's a common tradeoff but acceptable. Alternatively I can make the header grow. Let me think about which is better for the task.

The task says: "Clicking the toggle opens the list (`aria-expanded="true"`, links visible and stacked vertically)". It doesn't specify overlay vs push. Either is fine. Let me go with the push approach actually, to keep main content below and avoid overlap issues, OR the overlay approach. 

Hmm, let me reconsider. If I use absolute positioning, the dropdown overlays content. If a user has a short page, the menu covers the main content. That could be considered a minor UX issue but not an accessibility violation. 

Let me go with a cleaner approach: on mobile, when open, the menu pushes content down (header grows). This is simpler and avoids overlap. But then the flex layout... Let me think.

On mobile, the nav is a flex row: button + ul. If ul is display:flex column and NOT absolutely positioned, it would appear to the right of the button in the row. That's bad — I want it below.

To have the button on top and the menu below on mobile, I'd restructure. One option: put the button and a wrapper. Actually, let me just use the absolute-positioned dropdown. It's the cleanest for the hamburger pattern and the standard expectation.

Actually, you know what, let me reconsider the whole mobile layout. A very common and clean approach:

Mobile layout:
```
[SiteName]                    [Menu button]
```
When Menu clicked:
```
[SiteName]                    [Menu button]
                              ┌─────────────┐
                              │ Home        │
                              │ About       │
                              │ Pricing     │
                              │ Contact     │
                              └─────────────┘
```

The dropdown overlays the content below. I'll use absolute positioning. Let me make sure the header has position: relative.

Let me finalize the CSS.

Actually, let me reconsider using absolute positioning vs a simpler approach where the mobile menu is a full-width bar below the header. Let me do the full-width bar that pushes content down — it's more accessible (no overlap) and simpler.

To do that, on mobile I want:
```
Row 1: [SiteName ...] [Menu button]
Row 2 (when open): [Home][About][Pricing][Contact] full width stacked
```

This means the button should be on its own row, and the menu below. I can achieve this by making the nav a flex column on mobile? No, because then button and ul stack, but ul items should also stack. Let me think.

If nav is flex column on mobile:
```css
nav { display: flex; flex-direction: column; width: 100%; }
```
Then button is row 1, ul is row 2. Button aligns... I want it right-aligned. And ul items stack vertically (they already do in column). But the ul being display:none when closed.

Wait, but on desktop I want the button hidden and the ul in a row. Let me handle:

Mobile:
```css
nav {
  display: flex;
  flex-direction: column;
  width: 100%;
  align-items: flex-end; /* align button to right */
}
#menu-toggle { /* visible */ }
#primary-nav { display: none; width: 100%; text-align: right; }
#menu-toggle[aria-expanded="true"] ~ #primary-nav { display: flex; flex-direction: column; width: 100%; }
```

Hmm, but align-items: flex-end on nav would right-align both button and ul. The ul when open would be right-aligned column of links. That's fine, but maybe I want them left-aligned or full-width. Let me make the mobile links full-width blocks. Actually right-aligned single column is fine.

Wait, but there's a problem: on mobile, the site-name and nav are siblings in the header. Header is flex row: [site-name][nav]. If nav is flex column with align-items flex-end, the button is on the right side, and the ul (when open) is below the button, also right-aligned. That works but the ul being directly below the button might be at the far right. That's acceptable.

Hmm, but actually I realize the header flex row with site-name taking left and nav taking right — the nav's internal column layout puts button then menu. Since nav is aligned to the end of the header (justify-content space-between), the button sits at the far right. The menu below also at far right. OK.

Actually, let me simplify and just use the absolute-positioned dropdown. It's the most standard and I'm confident in it. Let me not overthink. The overlap is a non-issue for this task.

Let me reconsider: actually the push-down approach avoids overlap which is nicer. But the absolute approach is more standard for hamburger menus. Both are valid. Let me go with absolute positioning for the dropdown since it's cleaner to reason about and is the conventional mobile header pattern.

Final decision: absolute-positioned dropdown.

Let me write the full CSS now.

```css
/* ===== Base / mobile-first ===== */
:root {
  --header-bg: #1f2933;
  --header-text: #ffffff;
  --link-color: #8ab4f8;
  --link-hover-bg: #374151;
  --toggle-bg: #374151;
  --toggle-border: #ffffff;
  --focus: #ffd54f;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
  color: #1a1a1a;
  background: #ffffff;
}

.site-header {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1rem;
  background-color: var(--header-bg);
  color: var(--header-text);
}

.site-name {
  color: var(--header-text);
  font-weight: 700;
  font-size: 1.25rem;
  text-decoration: none;
}

.site-header nav {
  display: flex;
  align-items: center;
}

#menu-toggle {
  display: inline-flex;
  align-items: center;
  gap: 0.4rem;
  padding: 0.5rem 0.85rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--header-text);
  background-color: var(--toggle-bg);
  border: 2px solid var(--toggle-border);
  border-radius: 6px;
  cursor: pointer;
  line-height: 1.2;
}

#menu-toggle:hover {
  background-color: #4b5563;
}

#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0.5rem;
  display: none;
  flex-direction: column;
  gap: 0.25rem;
  position: absolute;
  top: 100%;
  right: 1rem;
  min-width: 12rem;
  background-color: var(--header-bg);
  border: 1px solid #4b5563;
  border-radius: 8px;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.35);
}

#primary-nav li a {
  display: block;
  padding: 0.6rem 0.75rem;
  color: var(--link-color);
  text-decoration: none;
  border-radius: 6px;
  white-space: nowrap;
}

#primary-nav li a:hover {
  background-color: var(--link-hover-bg);
  color: #ffffff;
}

/* Show the menu when the toggle is expanded (mobile) */
#menu-toggle[aria-expanded="true"] ~ #primary-nav {
  display: flex;
}

/* Visible focus indicator for keyboard users */
a:focus-visible,
button:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

/* ===== Desktop: 768px and up ===== */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  #primary-nav {
    position: static;
    display: flex;
    flex-direction: row;
    min-width: 0;
    padding: 0;
    gap: 0.25rem;
    background: none;
    border: none;
    box-shadow: none;
  }

  #primary-nav li a {
    padding: 0.5rem 0.75rem;
  }
}

/* ===== Main content ===== */
main {
  max-width: 48rem;
  margin: 0 auto;
  padding: 2rem 1rem;
}

h1 {
  margin-top: 0;
}
```

Wait, I need to double-check the desktop specificity issue again. On desktop, `#menu-toggle[aria-expanded="true"] ~ #primary-nav` (310) sets display:flex. And `#primary-nav` in media query (100) sets display:flex, flex-direction:row. If aria-expanded is true on desktop (shouldn't happen, but defensively), display:flex both, flex-direction: row from media query (since sibling selector doesn't set flex-direction). Good. If aria-expanded false, media query sets it. Good.

But there's another concern: the `#menu-toggle[aria-expanded="true"] ~ #primary-nav` rule sets display:flex. On desktop with aria-expanded=false, this doesn't apply, and `#primary-nav{display:flex}` from media query applies. Good.

Now, the mobile dropdown uses absolute positioning. When closed (display:none), no space. When open, overlays. Good.

But wait — the header has `align-items: center` and the nav contains the button (visible on mobile) and the ul (absolutely positioned, display:none when closed). So the nav's height is determined by the button. Good.

Let me reconsider: on mobile, is the site-name and button layout OK? Header flex row, space-between. Site-name left, nav (with button) right. Good.

Now, one thing: the dropdown is positioned `right: 1rem; top: 100%`. Since header is position:relative, the dropdown appears below the header, aligned to the right. Good.

Let me also double check: the `<a>` inside the header has color var(--link-color) #8ab4f8 which has contrast 7.0 against header bg. Good. On hover it goes white which is even better.

Now the focus-visible outline #ffd54f. On the toggle button (#374151 bg), yellow outline is visible. On links (#8ab4f8 text on #1f2933 bg), the yellow outline around the link box is visible. Good.

Now let me reconsider accessibility beyond contrast:
- The button has accessible name "Menu" — I put the text "Menu" inside it, which gives it an accessible name. Good. Also aria-controls points to primary-nav. Good.
- The nav has aria-label="Main". Good.
- Links have text labels. Good.
- The header has a skip... well, not required. 
- Structure: header > site-name link + nav. Good.
- The button toggles aria-expanded. Good.
- Escape key handling in JS. Good.
- Focus management on Escape: move focus back to toggle. Good.

Let me also consider: should the toggle have an aria-label? The task says "whose accessible name is 'Menu'". Since the button contains the text "Menu", its accessible name is "Menu" automatically. Good. But if I add an icon (like hamburger lines), I'd need aria-label. Let me keep it simple with just text "Menu" to ensure the accessible name is correct. Actually, I could add a hamburger icon with aria-hidden and keep "Menu" text. But simplest: just "Menu" text. Let me keep the text visible. Actually, a hamburger icon is nicer but let me keep it accessible-first with text. I'll just use text "Menu". Maybe add a small icon before it for aesthetics but with aria-hidden. Let me keep it minimal — just "Menu" text. Actually, let me add a visual hamburger using span with aria-hidden, but ensure the accessible name is still "Menu" via the text. Hmm, but if I add hidden spans, the accessible name is still from the visible "Menu" text. Let me just do plain "Menu" to be safe and simple.

Now the JS:

```javascript
(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  if (!toggle || !nav) {
    return;
  }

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

  function toggleMenu() {
    if (isOpen()) {
      closeMenu(false);
    } else {
      openMenu();
    }
  }

  toggle.addEventListener('click', toggleMenu);

  // Close on Escape and return focus to the toggle.
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' || event.key === 'Esc') {
      if (isOpen()) {
        closeMenu(true);
      }
    }
  });

  // Optional: close when clicking a link (nice for single-page anchors)
  nav.addEventListener('click', function (event) {
    if (event.target.closest('a')) {
      closeMenu(false);
    }
  });
})();
```

Wait, the Escape handler is global (on document). That's fine. But should Escape only work when menu is open? Yes, I check isOpen(). Good.

Should Escape close even when not focused on the toggle? The task says "Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle." So global Escape listener checking isOpen() is correct. Good.

The click-on-link to close: this is a nice touch but not required. It might interfere if the link is an anchor and we want to navigate. Actually closing the menu then navigating is fine. But let me keep it since it improves UX for a single-page site with #home etc. Actually, it could be debatable. Let me keep it but it's optional. Actually, let me keep it minimal and just do the required behaviors plus the Escape. Hmm, the click-to-close is a reasonable enhancement. Let me keep it.

Actually, wait — there's a subtle issue. On desktop, the menu is always open and links are in a row. Clicking a link on desktop shouldn't do anything weird. The closeMenu just sets aria-expanded=false, but on desktop the nav is display:flex regardless (media query). So aria-expanded=false on desktop doesn't hide anything. That's fine. No harm.

Let me reconsider whether I even need the click-to-close. It's fine to keep.

Now, let me reconsider the Escape key. event.key for Escape is 'Escape' in modern browsers. 'Esc' is legacy. I'll check both. Good.

Let me also think: should I prevent the toggle button from being a form submit or anything? It's a button without type, default type is "submit" only within a form. There's no form, so default is "button". Actually, default type of <button> is "submit" but only matters inside forms. Outside a form, clicking does nothing by default. But to be safe, let me add `type="button"` to the button. Good idea.

Let me add type="button".

Now let me reconsider the requirement about the toggle being visible up to 767px and hidden at 768px+. My media query is min-width: 768px hides the toggle. So at exactly 768px and above, toggle hidden. Below 768 (i.e., ≤767px), toggle visible. Good. The boundary: "up to 767px" = ≤767, "768px and wider" = ≥768. My media query min-width:768px matches ≥768. Correct.

Now let me reconsider the contrast of the link color once more and whether the hover state changes things. Fine.

Let me also make sure the site-name link contrast: white on #1f2933 = 14.75. Good.

Let me reconsider the main h1 color: #1a1a1a on white. Very high contrast. Good.

Now, let me reconsider: the task says "No WCAG 2 A/AA accessibility violations (colour contrast included)." I've ensured contrast. Let me also ensure:
- Language attribute: html lang="en". Good.
- Title: meaningful. Good.
- The header, nav, main landmarks. Good.
- Buttons have accessible names. Good.
- Focus visible. Good.

One more: the toggle button — when I set aria-expanded, screen readers announce it. Good.

Let me also think about whether the dropdown menu items should have aria attributes. The button has aria-controls pointing to the ul. That's a good association. Some might add aria-haspopup, but that's for menus that open submenus. Not needed here. Actually, aria-haspopup="true" or "menu" could be added to indicate it controls a menu. It's optional. The task doesn't require it. I'll leave it out to avoid confusion, or add aria-haspopup="true". Hmm. Let me leave it out since not required and could be misinterpreted. Actually, aria-controls is sufficient.

Now let me also consider: the task says the nav contains the button and the ul. I have that. Good.

Let me reconsider the CSS for when the menu is open on mobile — the dropdown should be clickable outside to close? Not required. Skip.

Let me also double check: on mobile, when closed, the ul is display:none so it doesn't affect layout. The nav shows only the button. Good.

Let me also verify the flex layout of header doesn't break when ul is display:none. Header is flex, space-between, align-items center. Children: site-name (flex-shrink), nav (contains button). With space-between, site-name left, nav right. Good.

Now, let me write out the final files.

Actually, let me reconsider the dropdown positioning. When the menu opens, it's absolutely positioned relative to the header. The header has padding 0.75rem 1rem. The ul is at top:100%, right:1rem. So it appears just below the header's content area, aligned right. Good. But the ul has its own padding 0.5rem and border. Fine.

Let me reconsider: is there a risk the dropdown is cut off at the right edge on very narrow screens? min-width:12rem (192px). On screens narrower than ~200px it might overflow, but that's extreme. Fine.

Let me also add a small hamburger icon? I'll skip to keep accessible name clean. Actually, let me reconsider — a visual hamburger icon next to "Menu" would be nice but I'll keep it text-only for guaranteed accessible name. Actually, I could add the icon as aria-hidden. Let me keep it simple: just "Menu" text. That satisfies "accessible name is Menu".

Hmm, but maybe I want it to look like a toggle. Let me keep "Menu" text. It's clear and accessible.

Let me finalize.

Actually, let me reconsider one more time the desktop nav layout. On desktop, nav is flex row: [toggle(hidden)][ul(row of links)]. Since toggle is display:none, only the ul shows, in a row. Good. The links are horizontal. Good.

But wait, the ul is inside nav which is display:flex (from base). On desktop, ul is display:flex row. The nav being flex row with just the ul (row) inside — nested flex. That's fine; the ul stretches. Actually nav align-items center, ul aligns. Fine.

Let me make sure the ul on desktop doesn't have the absolute positioning leftover. In the media query I set position: static. Good.

Now let me also reconsider: the base `#primary-nav { display: none }` — on desktop the media query overrides to flex. Good. But specificity: base `#primary-nav` (100) vs media `#primary-nav` (100), media later wins. Good.

Alright, let me also think about whether I should use `display: flex` or just show. The requirement "links visible and stacked vertically" on mobile when open. flex-direction: column gives vertical stacking. Good.

Let me write the final files.

Let me reconsider the title. The TODO title should be replaced. Let me use "Responsive Accessible Header" or a site name. Let me use "Acme Co — Responsive Accessible Header". Actually simpler: "Acme Co". Let me use a reasonable title. I'll use "Acme Co".

Let me also add a bit of content in main so it's not empty, plus an h1. The task requires main with h1

Time is up. Stop thinking and write the final answer now.