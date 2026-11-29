Let me build this responsive, accessible site header. I need to edit three files: `index.html`, `style.css`, and `app.js`.

Let me think through the requirements carefully:

1. A `<header>` containing a site-name link and a `<nav aria-label="Main">`.
2. Inside the nav: a `<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">` whose accessible name is "Menu", and a `<ul id="primary-nav">` with exactly 4 links: Home (`#home`), About (`#about`), Pricing (`#pricing`), Contact (`#contact`).
3. Viewport width up to 767px: toggle visible, list hidden until toggle clicked. Clicking opens (aria-expanded="true", links stacked vertically), clicking again closes. Escape while open closes it and moves focus back to toggle.
4. Viewport width 768px and wider: toggle not visible, 4 links visible on single horizontal row.
5. Page has a `<main>` with an `<h1>`.
6. No WCAG 2 A/AA accessibility violations (colour contrast included).

Let me write the HTML.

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
    <a class="site-name" href="#home">Site Name</a>
    <nav aria-label="Main">
      <button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">Menu</button>
      <ul id="primary-nav" class="primary-nav">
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

Now let me think about the CSS. I'll use a mobile-first approach or desktop-first. Let me think.

Requirement 3: up to 767px, toggle visible, list hidden.
Requirement 4: 768px and wider, toggle not visible, links on single horizontal row.

I'll use a media query for 768px and wider. Let me use desktop-first or mobile-first. Let me do mobile-first where the base styles are for mobile (≤767px) and the media query handles ≥768px.

Actually, let me think about the cleanest approach.

Mobile-first:
- Base: toggle visible, nav list hidden (display: none), links stacked.
- @media (min-width: 768px): toggle hidden, nav list displayed as flex row.

For the nav list hidden/shown on mobile, I'll toggle a class or use a data attribute. Let me use a class `.is-open` on the nav or the ul.

Actually, I think it's cleaner to toggle a class on the `<ul>` or on the `<nav>`. Let me toggle a class on the ul, e.g., `open`.

Let me use the `aria-expanded` state to control visibility, but CSS can't read aria-expanded directly... Actually CSS can't select based on aria-expanded attribute easily. Wait, CSS can select based on attribute: `[aria-expanded="true"]`. Yes it can!

So I could style `[aria-expanded="false"] .primary-nav { display: none; }` and `[aria-expanded="true"] .primary-nav { display: block; }`. But wait, the aria-expanded is on the button, and the ul is a sibling. So `[aria-expanded="true"]` would need to be an ancestor or the button itself. The button contains aria-expanded, and the ul is a sibling. So I'd need `[aria-expanded="true"] + .primary-nav` ... but there's the button in between? No, button and ul are siblings inside nav.

`nav > button[aria-expanded="true"] + ul.primary-nav { display: flex; }`

That works! The button is a sibling of ul, and ul comes right after button. So `button[aria-expanded="true"] + ul` selects the ul that immediately follows the button.

Hmm, but that relies on the order and adjacency. That's fine.

But actually, using a class is more robust and conventional. Let me use a class approach where JS toggles `aria-expanded` and a class. Actually, let me just use the class for CSS control and set aria-expanded in JS for accessibility.

Let me think about what's cleanest and most robust. I'll have JS toggle a class `is-open` on the ul (or nav) and set aria-expanded on the button. Then CSS uses the class for visibility.

Actually, to keep it simple and robust, let me toggle the class on the `<nav>` element. Hmm, but the nav contains both. Let me toggle on the ul.

Let me structure:

```css
.primary-nav {
  display: none;
}
.primary-nav.is-open {
  display: flex;
  flex-direction: column;
}
```

And on desktop:
```css
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }
  .primary-nav {
    display: flex !important;
    flex-direction: row;
  }
  .primary-nav.is-open {
    /* doesn't matter */
  }
}
```

Wait, I need to be careful with the `!important` or specificity. On desktop, I want the nav always visible regardless of the is-open class. Let me just set `.primary-nav { display: flex; flex-direction: row; }` inside the media query which overrides the base `display: none`. But `.primary-nav.is-open` has higher specificity than `.primary-nav`. So on desktop, if the class is open, `.primary-nav.is-open` (specificity 0,2,0... wait let me count). 

`.primary-nav` = class = specificity (0,1,0)
`.primary-nav.is-open` = two classes = specificity (0,2,0)

So if JS adds is-open class on mobile, then on desktop the `.primary-nav.is-open { display: flex; flex-direction: column; }` would apply (since it's in the media query and has higher specificity). That's fine actually since it's still flex. But the direction would be column on desktop which is wrong.

To avoid this, I should reset in the media query. Let me set:

```css
@media (min-width: 768px) {
  #menu-toggle { display: none; }
  .primary-nav,
  .primary-nav.is-open {
    display: flex;
    flex-direction: row;
  }
}
```

Hmm, that's a bit hacky. Alternatively, I'll not rely on the class for desktop. Let me just always show on desktop and not worry about the class.

Actually, a cleaner approach: Let me use the `[aria-expanded]` attribute selector approach which is elegant and doesn't require a separate class. But the issue is the direction on desktop.

Let me reconsider. I think the cleanest is:

Base (mobile):
```css
.primary-nav {
  display: none;
  flex-direction: column;
}
.primary-nav.open {
  display: flex;
}
```

Desktop:
```css
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }
  .primary-nav {
    display: flex;
    flex-direction: row;
  }
}
```

The concern is `.primary-nav.open` in the base has specificity (0,2,0). In the desktop media query, `.primary-nav` has specificity (0,1,0). Since they're both active, the higher specificity (0,2,0) wins, so `.primary-nav.open { display: flex; flex-direction: column }` would win over `.primary-nav { display: flex; flex-direction: row }`. That gives column on desktop. Bad.

Solution: I can remove the `.open` class on resize, or use a higher specificity in the media query, or just not add direction column in open.

Let me simplify: 
```css
.primary-nav {
  display: none;
}
.primary-nav.open {
  display: flex;
  flex-direction: column;
}
```

```css
@media (min-width: 768px) {
  #menu-toggle { display: none; }
  .primary-nav {
    display: flex;
    flex-direction: row;
  }
}
```

To fix the specificity conflict, I can make the media query rule more specific or reset. Let me just add a rule:

```css
@media (min-width: 768px) {
  #menu-toggle { display: none; }
  .primary-nav {
    display: flex;
    flex-direction: row;
  }
  .primary-nav.open {
    flex-direction: row;
  }
}
```

Hmm, that still has the column issue resolved by overriding direction. Actually wait, `.primary-nav.open` in base sets `display: flex; flex-direction: column`. On desktop, `.primary-nav` sets `display: flex; flex-direction: row`, and `.primary-nav.open` (higher specificity) sets `flex-direction: column` again. So direction stays column. Bad.

OK let me just override both:
```css
@media (min-width: 768px) {
  #menu-toggle { display: none; }
  .primary-nav,
  .primary-nav.open {
    display: flex;
    flex-direction: row;
  }
}
```

This way both selectors in the media query set row, so regardless of the class, it's row. This works. The specificity of `.primary-nav.open` (0,2,0) matches `.primary-nav.open` in media query (0,2,0), and `.primary-nav` (0,1,0) matches `.primary-nav` in media query. Both set row. Good.

Actually, simpler: I could just not use a class at all and use the aria-expanded attribute. Let me reconsider that approach.

Using attribute selector:
```css
.primary-nav {
  display: none;
  flex-direction: column;
}
nav button[aria-expanded="true"] + .primary-nav {
  display: flex;
}
```

Wait, the button has aria-expanded. The ul `.primary-nav` immediately follows the button. So `button[aria-expanded="true"] + .primary-nav` selects it. 

On desktop:
```css
@media (min-width: 768px) {
  #menu-toggle { display: none; }
  .primary-nav {
    display: flex;
    flex-direction: row;
  }
}
```

Here `.primary-nav` (0,1,0) sets row. The `button[aria-expanded="true"] + .primary-nav` has specificity: attribute (0,1,0) + adjacent (0,0,0) + class (0,1,0) = (0,2,0). On desktop, if aria-expanded is true (which it might be if user opened menu on mobile and resized), this rule sets `display: flex` but the direction... the base `.primary-nav` sets `flex-direction: row`, and `button[aria-expanded="true"] + .primary-nav` doesn't set direction, so direction stays row. Good. And display is flex. Good.

But wait, there's a subtle issue: on desktop, the menu toggle is hidden, but if the user had opened it on mobile (aria-expanded=true) and then resized to desktop, the nav would still show (which is correct, it should always show on desktop). And it shows as row. Good.

Actually this attribute approach is elegant. But there's a concern: does CSS attribute selector work for `aria-expanded`? Yes, `aria-expanded` is a standard HTML attribute and can be selected with `[aria-expanded="true"]`.

However, relying on CSS to read aria state is a bit unusual but valid. Let me use the class approach as it's more conventional and JS-driven, which is clearer. Actually, let me use both: JS toggles the class AND sets aria-expanded. CSS uses the class. This is the most conventional and clear.

Let me finalize with the class approach but handle the specificity properly.

Actually, you know what, let me reconsider. The cleanest and most robust:

CSS:
```css
/* Mobile-first: nav hidden by default */
.primary-nav {
  display: none;
  flex-direction: column;
  width: 100%;
  margin: 0;
  padding: 0;
  list-style: none;
}

.primary-nav.is-open {
  display: flex;
}

/* Desktop: nav always visible, toggle hidden */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }
  .primary-nav {
    display: flex;
    flex-direction: row;
  }
}
```

Now the specificity conflict: On desktop, if `.is-open` class present, `.primary-nav.is-open { display: flex; flex-direction: column }` (0,2,0) vs `.primary-nav { display: flex; flex-direction: row }` (0,1,0). The is-open one wins → column. Bad.

To fix cleanly without hacks, I'll remove the flex-direction from `.is-open` and put it in base, or... Actually, let me just make `.is-open` not set direction:

```css
.primary-nav {
  display: none;
  flex-direction: column;
}
.primary-nav.is-open {
  display: flex;
}
```

`.is-open` only sets display. On desktop, base `.primary-nav` sets row. `.is-open` sets flex (same). No direction conflict because `.is-open` doesn't set direction. So direction comes from `.primary-nav` = row. 

But wait, on mobile, `.primary-nav` sets `flex-direction: column`, and `.is-open` sets `display: flex`. So on mobile open, it's flex + column. Good. On mobile closed, display none. Good.

On desktop, `.primary-nav` sets row, `.is-open` sets flex. So row. Good. And toggle hidden. Good.

This works cleanly. But I need to make sure `.is-open` doesn't override direction. Since it only sets `display: flex`, and `.primary-nav` sets `flex-direction: column` (mobile) or `flex-direction: row` (desktop), the direction is controlled by `.primary-nav` which always applies. 

Wait, but specificity: `.primary-nav` (0,1,0) sets flex-direction. `.primary-nav.is-open` (0,2,0) doesn't set flex-direction. So flex-direction is only set by `.primary-nav`. Good, no conflict.

OK this works. But actually, I realize there might be an even simpler and cleaner approach where I don't fight specificity. Let me just go with this.

Hmm, but actually let me reconsider using the attribute selector approach because it's cleaner conceptually — the CSS reflects the accessibility state directly. But the class approach is more conventional and I've seen it everywhere. Let me go with class approach but make JS update both.

Actually, let me reconsider once more. I want the code to be clean and correct. Let me use the class approach.

Let me now think about the full CSS including styling for contrast and layout.

Color contrast: I need to ensure text has at least 4.5:1 contrast ratio (AA for normal text). Let me pick colors.

Let me use a dark header background with light text. E.g., background `#1a1a1a` (very dark gray) and text `#ffffff` (white). White on #1a1a1a: contrast is very high (>12:1). Good.

For the site name and links, white on dark is fine.

Let me design:
- Header background: `#222831` (dark slate) or a solid dark color.
- Text: `#ffffff` or `#f5f5f5`.
- Links: maybe a slightly different color but still high contrast. If I use a blue link color, I need to ensure contrast. Let me use `#ffffff` for links too, or a light color. Actually, to show hover states, I can use a lighter accent. Let me use `#e0e0e0` for links and `#ffffff` for hover, or an accent like `#4fc3f7` (light blue) which on dark has good contrast. Let me check: #4fc3f7 on #222831. Hmm, might be borderline. Let me use a safe accent.

Actually, let me keep it simple and safe:
- Header bg: `#1f2430`
- Text: `#ffffff`
- Links default: `#ffffff`
- Links hover/focus: `#ffd166` (a warm yellow) — need contrast on #1f2430. #ffd166 is fairly light; contrast with #1f2430 (which is about #1f2430, luminance...). Let me just use white for everything and a background change on hover for links, plus underline. That guarantees contrast.

Actually, focus states are important for accessibility. I need a visible focus indicator. Let me add `:focus-visible` styles with a clear outline.

Let me define a focus style: `outline: 3px solid #ffd166; outline-offset: 2px;` on focus-visible. Yellow outline on dark bg is visible.

Let me also make sure the header has some padding and is laid out nicely.

Let me write the CSS:

```css
:root {
  --header-bg: #1f2430;
  --header-text: #ffffff;
  --accent: #ffd166;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  line-height: 1.5;
  color: #1a1a1a;
  background: #ffffff;
}

.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  flex-wrap: wrap;
  padding: 0.75rem 1.25rem;
  background: var(--header-bg);
  color: var(--header-text);
}

.site-name {
  color: var(--header-text);
  font-weight: 700;
  font-size: 1.25rem;
  text-decoration: none;
}

.site-name:hover,
.site-name:focus-visible {
  color: var(--accent);
}

/* Menu toggle button */
#menu-toggle {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.5rem;
  padding: 0.5rem 0.9rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--header-text);
  background: transparent;
  border: 2px solid var(--accent);
  border-radius: 6px;
  cursor: pointer;
}

#menu-toggle:hover,
#menu-toggle:focus-visible {
  background: var(--accent);
  color: #1f2430;
}

/* Navigation list */
.primary-nav {
  display: none;
  flex-direction: column;
  margin: 0;
  padding: 0;
  list-style: none;
  width: 100%;
}

.primary-nav.is-open {
  display: flex;
}

.primary-nav li {
  border-top: 1px solid rgba(255, 255, 255, 0.12);
}

.primary-nav li:first-child {
  border-top: none;
}

.primary-nav a {
  display: block;
  padding: 0.75rem 0.5rem;
  color: var(--header-text);
  text-decoration: none;
  border-radius: 6px;
}

.primary-nav a:hover,
.primary-nav a:focus-visible {
  color: var(--accent);
  background: rgba(255, 255, 255, 0.08);
}

/* Focus visibility for all interactive elements */
:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

/* Desktop: show links in a row, hide toggle */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  .primary-nav {
    display: flex;
    flex-direction: row;
    width: auto;
  }

  .primary-nav li {
    border-top: none;
  }

  .primary-nav a {
    padding: 0.5rem 0.75rem;
    border-radius: 6px;
  }
}

main {
  padding: 2rem 1.25rem;
}
```

Wait, I have a concern with `:focus-visible` being too broad. Setting `:focus-visible` globally is fine. But I set it on `.site-name:hover` etc. Let me make sure the focus-visible outline shows.

Also, I set `#menu-toggle:hover { background: var(--accent); color: #1f2430; }` — that's fine for contrast (yellow on dark = good).

Let me double check the `:focus-visible` global rule doesn't conflict. It sets outline on any focused-visible element. Good.

Now, there's a subtle issue: the `.primary-nav` global `:focus-visible` — the links themselves get focus. Good.

Let me reconsider the header layout. On mobile, I want the toggle and site-name on a row, and the nav below (stacked). With `display: flex; justify-content: space-between; flex-wrap: wrap;`, the site-name and nav would be flex items. The nav contains the toggle and the ul. Hmm, let me think about the structure.

Actually, let me restructure the header so the toggle and nav are grouped together on the right.

Option: 
```html
<header class="site-header">
  <a class="site-name" href="#home">Site Name</a>
  <nav aria-label="Main">
    <button id="menu-toggle">Menu</button>
    <ul id="primary-nav">...</ul>
  </nav>
</header>
```

On mobile: site-name on left, nav group (toggle + hidden list) on right. The nav is a flex item. Inside nav, toggle and ul are stacked? The ul is hidden on mobile anyway. So nav shows just the toggle. Good.

On desktop: toggle hidden, nav shows ul as a row. So the nav becomes a row of links. site-name on left, links on right. Good.

But wait, with `justify-content: space-between`, on mobile the site-name takes left and nav (just the toggle) takes right. Good. On desktop, site-name left, nav (links row) right. Good.

But there's a concern: on mobile, when the menu is open, the ul appears below. But the ul is inside nav which is a flex item at the end. If ul is `display: flex; flex-direction: column; width: 100%`, it would try to take full width but as a flex item within the header's flex container, it's constrained. Hmm.

Let me reconsider the header layout. Maybe I shouldn't use `justify-content: space-between` with the nav as a single flex item that contains a full-width list.

Alternative: Put the toggle and nav list as separate direct children of header:
```html
<header class="site-header">
  <a class="site-name" href="#home">Site Name</a>
  <nav aria-label="Main">
    <button id="menu-toggle">Menu</button>
  </nav>
  <ul id="primary-nav" class="primary-nav">...</ul>
</header>
```

But the requirement says "Inside the nav: ... a `<ul id="primary-nav">`". So the ul must be inside the nav. OK, the ul must be inside nav.

So the structure must be:
```html
<header>
  <a class="site-name">...</a>
  <nav aria-label="Main">
    <button id="menu-toggle">Menu</button>
    <ul id="primary-nav">...</ul>
  </nav>
</header>
```

So nav contains both button and ul. 

On mobile, when open, the ul (stacked, full width) needs to display below the toggle. If nav is a flex item in the header, and ul is display:flex column width 100%, it might not render full width nicely because the header is a flex container and nav is a flex item with auto width.

Let me reconsider. Maybe the header shouldn't be `display: flex` with space-between in a way that constrains nav. 

Hmm, let me think. On mobile, the layout I want:
- Row 1: site-name (left), toggle (right)
- Row 2 (when open): links stacked full width

If I make the header a flex row with space-between, then site-name and nav are the two items. nav contains toggle (top) and ul (below, when open). For the ul to be full width, the nav needs to allow it. Since nav is a flex item in a flex row, its width is determined by content. The toggle is its content. When ul opens with width 100%, 100% of what? 100% of nav's width, which is roughly the toggle's width. That's not full width.

This is getting complicated. Let me use a different layout approach for the header.

Approach: Use CSS Grid or absolute positioning, or just let the nav stack.

Actually, simplest robust approach: Make the header a flex column on mobile, and use a wrapper for the top row.

Wait, but the structure is fixed: header > (site-name, nav). nav > (button, ul).

Let me make the header a flex row but handle the mobile nav specially.

Alternative approach: On mobile, I can make the nav `display: block` and the toggle `float: right` or `margin-left: auto`. Actually, let me think about using margin.

Let me try: On mobile, header is `display: flex; align-items: center;`. site-name has `margin-right: auto` (pushes nav to the right). nav contains toggle and ul. The toggle is inline-block. When ul opens, it's `position: relative` or just flows below.

Hmm, actually if nav is `display: block` on mobile, then toggle (inline-flex) and ul (block) stack vertically within nav. But I want toggle on the right aligned. 

Let me use: on mobile, `nav { margin-left: auto; }` to push it right. Then toggle and ul stack within nav, right-aligned naturally (block). The ul when open is full width of nav. But nav width = just the toggle width (block, content-based)? No, block-level nav takes full available width by default. Wait, nav is a block element inside a flex container. A block-level flex item... its width is determined by flex. With flex: 1 1 auto, it would grow. Hmm.

This is getting complicated. Let me step back and use a cleaner layout.

Cleanest approach: Use CSS Grid for the header with named areas, or just use a simple approach where I don't fight flexbox.

Let me reconsider. Actually, the simplest reliable approach:

On mobile:
- Header is a flex row: site-name (left), then a spacer, then nav (right).
- Actually, let me make the nav a flex row too (toggle + ul side by side)? No, ul stacks.

OK here's another idea. Let me NOT make the whole header a flex row. Instead:

```css
.site-header {
  position: relative;
  padding: 0.75rem 1.25rem;
  background: var(--header-bg);
  color: var(--header-text);
}

.site-name {
  display: block;
  font-weight: 700;
  font-size: 1.25rem;
  ...
}
```

Hmm, let me think about what's truly simplest.

Actually, let me just use a flex header and accept that on mobile the open menu list will be within the nav's flow. Let me make the nav a flex column on mobile:

```css
.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1.25rem;
}

/* nav is the right group */
nav {
  display: flex;
  align-items: center;
  gap: 1rem;
}

#menu-toggle {
  flex-shrink: 0;
}

.primary-nav {
  /* hidden on mobile */
}
```

On desktop, nav shows the ul as a row. Let me make the flex row work:

Desktop:
```css
nav {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}
#menu-toggle { display: none; }
.primary-nav {
  display: flex;
  flex-direction: row;
}
```

So on desktop, nav is a flex row containing hidden toggle + row of links. The links are in a row. Good.

On mobile, nav is a flex row containing toggle + (hidden ul). Since ul is hidden, nav shows just the toggle, right side. Good.

When mobile menu opens, ul becomes display:flex column. But it's a flex item within nav (flex row). So the ul would be laid out as a flex item in a row, meaning it appears to the right of the toggle, not below! That's the problem.

To make the ul stack below the toggle on mobile, I need the nav to be a flex COLUMN on mobile, or the ul to break out.

Hmm. Let me make nav a flex column on mobile:

```css
/* Mobile */
nav {
  display: flex;
  flex-direction: column;
  align-items: stretch; /* or flex-end */
  width: 100%;
}
```

But then on mobile, nav is a column taking full width, containing toggle and ul. But the header is `justify-content: space-between`, so nav (full width column) would take the full row, pushing site-name... hmm, with space-between and nav being full width, site-name and nav would both try to be full width. That breaks the left/right split.

I think the issue is combining `justify-content: space-between` on the header with a full-width nav.

Let me use a cleaner structure. I'll add an inner wrapper or use grid.

Actually, let me reconsider the whole layout with CSS Grid and grid-template-columns for the top bar, and handle the menu below.

New plan — use a grid header:

```css
.site-header {
  display: grid;
  grid-template-columns: auto 1fr;
  grid-template-areas:
    "brand nav";
  align-items: center;
  gap: 0.5rem 1rem;
  padding: 0.75rem 1.25rem;
}

.site-name { grid-area: brand; }
nav { grid-area: nav; display: flex; align-items: center; gap: 0.75rem; }
```

On mobile, this puts brand on left, nav (toggle) on right. Good. When ul opens... ul is inside nav which is a flex row. Same problem: ul would appear to the right of toggle.

The fundamental issue: the ul is nested inside nav, and on mobile I want it to drop below. 

Solution: Make the ul position absolute on mobile, or make nav a column when open.

Let me make nav a flex column on mobile and handle the brand/nav split differently.

Actually, simplest solution: On mobile, when the menu is closed, nav is a flex row (just toggle visible). When open, I could change nav to column. But the toggle position...

Let me just use absolute positioning for the mobile menu. When open on mobile, the ul is absolutely positioned below the toggle/full width.

```css
/* Mobile */
nav {
  position: relative;
}
.primary-nav {
  position: absolute;
  top: 100%;
  left: 0;
  right: 0;
  ...
}
```

But absolute positioning requires the nav to be positioned relative, and the ul would be positioned relative to nav. If nav is at the right (due to space-between), the ul would be at the right too. To make it full width, I set left:0; right:0 within nav... but nav's width is small (just toggle). Hmm.

This is getting complicated. Let me use a completely different, robust approach:

Approach: The header uses flex with brand and nav. The nav contains toggle and ul. On mobile:
- header: flex row, space-between
- brand: left
- nav: flex row, contains toggle (right side)
- ul: hidden (display none)

When open on mobile, I want the ul to appear below the entire header row, full width. 

I can achieve this by making the ul `position: absolute` with `inset: 0` relative to a full-width container. But the header isn't full width for the ul.

Alternatively: Make the header a flex COLUMN on mobile when menu is open. Like, when open, header becomes column layout: brand row, then nav row, then full-width ul.

Hmm, but brand and nav are siblings in header. If header is column, brand is on top, nav below. Within nav (column), toggle and ul stack. But I want toggle and ul side by side on the same row? No — on mobile open, I want:
- Row: brand (left), toggle (right)
- Below: full-width list

So brand and toggle on same row, list below full width.

If header is a column, brand is its own row, nav is its own row. That separates brand and toggle into different rows. Not ideal but acceptable? The requirement doesn't specify brand and toggle must be on the same row. But it's nicer if they are.

Let me reconsider. Maybe I'm overcomplicating. Let me just make the header a flex row always, and for the mobile menu, use absolute positioning relative to the header, full width.

```css
.site-header {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0.75rem 1.25rem;
}

/* ul absolutely positioned full width below header */
.primary-nav {
  position: absolute;
  top: 100%;
  left: 0;
  right: 0;
  display: none;
  flex-direction: column;
  background: var(--header-bg);
  z-index: 10;
}
.primary-nav.is-open {
  display: flex;
}
```

Wait, but the ul is inside nav which is inside header. If ul is `position: absolute; top: 100%`, it's positioned relative to the nearest positioned ancestor. If header is `position: relative`, then top: 100% is below the header. left: 0; right: 0 makes it full width of the header. 

But the ul is inside nav. Absolute positioning removes it from flow, so nav's layout isn't affected. nav just contains the toggle (visible). The ul floats below the header full width. 

On desktop, the ul is `display: flex; flex-direction: row` and NOT absolutely positioned (I'll reset position in the media query). Let me make sure the media query resets `position: static` and the absolute positioning doesn't interfere.

Let me write:

```css
.primary-nav {
  position: absolute;
  top: 100%;
  left: 0;
  right: 0;
  display: none;
  flex-direction: column;
  background: var(--header-bg);
  padding: 0.5rem 1.25rem;
  z-index: 10;
}
.primary-nav.is-open {
  display: flex;
}
```

Desktop:
```css
@media (min-width: 768px) {
  #menu-toggle { display: none; }
  .primary-nav {
    position: static;
    display: flex;
    flex-direction: row;
    background: transparent;
    padding: 0;
    inset: auto;
  }
}
```

Wait, but on desktop, the nav contains the toggle (hidden) and ul. If ul is static and display flex row, and toggle is display none, then nav shows the row of links. But nav is a flex item in the header (space-between). The ul is static within nav. Since toggle is display:none, nav's content is just the ul (row of links). Good.

But hold on — on desktop, is the ul's absolute positioning issue resolved? I set `position: static` in the media query. Good. And `display: flex` (overriding base `display: none`). And the `.is-open` class sets `display: flex` too but doesn't set position, so position stays static. Good.

Hmm wait, but there's still the specificity concern. `.primary-nav.is-open` (0,2,0) vs `.primary-nav` (0,1,0). On desktop, `.primary-nav` sets `display: flex; flex-direction: row; position: static`. `.primary-nav.is-open` sets `display: flex`. So display: flex from both (is-open wins but same value). flex-direction: row from `.primary-nav`. position: static from `.primary-nav`. Good. No conflict.

But actually, wait. On desktop, should the menu ever be "open"? The toggle is hidden on desktop. But if a user opens on mobile then resizes to desktop, the class might still be there. That's fine — it shows the row. The requirement says on desktop the 4 links are visible on a single row, which is satisfied.

OK so this absolute positioning approach works. But let me double-check the mobile layout:

Mobile (≤767px):
- Header: flex row, space-between, align-items center. brand on left, nav on right.
- nav: contains toggle (visible) and ul (absolute, hidden when closed). Since ul is absolute (out of flow), nav's width is just the toggle. Good, nav appears as just the toggle on the right.
- When open: ul appears below header full width, stacked links. 

But wait, there's a subtlety. When the ul is open and absolute, it overlaps the main content below. That's typical for mobile menus. To avoid overlap, I could add margin to main or min-height to the ul. Let me add a min-height or padding to ul so it takes some space. Actually, absolute positioned elements don't take space, so main content would move up under the menu. Let me add a bottom margin to the header or min-height to the open menu. A common approach: give the open menu a min-height. Or add margin-bottom to header. Let me add `min-height` to the ul when open, or better, add padding-bottom to header. Actually, let me just let it overlap for simplicity, or add a small margin. Hmm, for a clean look, let me add margin to main-top or min-height to menu.

Actually, let me reconsider. Instead of absolute positioning, maybe a cleaner approach that avoids overlap: use flex column on the header when open.

Let me try yet another approach that's clean:

Header is flex row (brand + nav) always. On mobile, nav is flex row (toggle). The ul, when open on mobile, I make it a block that appears below by... no.

OK you know what, the absolute positioning is fine and standard. Let me just handle overlap by adding a min-height to the open menu and maybe a margin. Actually, many real-world headers use absolute positioning and accept overlap or add margin. Let me add `margin-top` handling.

Actually, simplest: I'll make the header not overlap by giving the main content a top margin equal to menu height, OR give the open ul a min-height. Let me give the ul a min-height when open. But if there are few short links, min-height might be too tall. Let me not overthink; I'll add a small `padding-bottom` and let it be. Actually, let me just add margin to main or a spacer.

Hmm, let me reconsider the whole thing. Let me use a cleaner, non-absolute approach that handles the layout naturally:

Approach using flexbox with the nav as a flex column on mobile:

```html
<header class="site-header">
  <a class="site-name" href="#home">Site Name</a>
  <nav aria-label="Main">
    <button id="menu-toggle">Menu</button>
    <ul id="primary-nav" class="primary-nav">...</ul>
  </nav>
</header>
```

```css
.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1.25rem;
  background: var(--header-bg);
  color: var(--header-text);
}

/* On mobile, nav is a column so toggle and menu stack */
nav {
  display: flex;
  flex-direction: column;
  align-items: stretch;
  width: 100%;
}
```

Wait, but if nav is width 100% and a column, then with header space-between, brand (auto width) and nav (100% width) — nav would take full width and brand would be on its own line above? No. In a flex row, if nav has width: 100%, it tries to take full width. With space-between, brand is first item (its content width), nav is second item forced to 100%. This would wrap or overflow. Not good.

The problem remains: I can't have brand and nav side-by-side AND have nav be full-width for the menu.

The absolute positioning approach solves this cleanly. Let me go with it and handle overlap with a min-height or margin.

Let me reconsider: Actually, a very clean approach is to make the header a flex row for the top bar (brand + toggle), and put the nav list as a full-width element below that's controlled by JS (show/hide). But the ul must be inside nav per requirements.

Let me just go with absolute positioning for the mobile menu. For overlap, I'll add a min-height to the open menu OR add margin-bottom to header. Let me add a small spacer by giving the open menu some content and a margin. Actually, I'll add `margin-top` isn't needed. Let me just give the ul a min-height when open so it pushes content down... but absolute positioning means it won't push content down regardless of min-height.

To push content down with absolute positioning, I'd need to set the header's min-height when open, or add margin to main. Let me add a class to the header or body when open and add margin to main. Or simpler: don't use absolute positioning; use a different technique.

Let me use this technique: The ul is `position: relative` normally hidden, and when open it's displayed. But to make it appear below the toggle (not to the right), I make the nav a flex column on mobile.

The layout challenge is only about brand and toggle being on the same row. Let me reconsider whether they need to be on the same row. The requirement doesn't explicitly say. But a nice header has them on the same row.

Alternative clean approach: Make the header a flex row where brand has `margin-right: auto`, and nav is a flex column. Then:
- brand: margin-right: auto pushes nav to the right.
- nav: flex column, right-aligned content.

But nav being a column means toggle and ul stack. When closed, ul hidden, so nav shows just toggle at the top-right. When open, ul appears below toggle, full width (since nav column stretches). And brand is on the left of the toggle (same row as toggle). 

Let me check: header is flex row. brand (margin-right: auto), nav (flex column, align-items: stretch or flex-end). 

- brand: content width, pushes nav right via margin-right: auto.
- nav: flex column. First child: toggle. Second child: ul (hidden when closed).

On mobile closed: nav shows toggle at top-right. brand at left. Same row. 
On mobile open: nav column shows toggle (top) and ul (below, full width since nav stretches to full width? nav width in a flex row with margin-right:auto on brand... nav would take remaining space). ul width 100% of nav. Hmm, nav might not be full width because brand takes some and nav takes the rest. Let me set nav width appropriately.

Actually, this could work but the ul width would be nav's width (remaining space after brand), not full header width. That's acceptable — the menu would be as wide as the right portion. Not full width but reasonable.

Hmm, but I'd prefer full width. Let me use absolute positioning after all, and handle overlap by adding margin to main when open via JS, or adding a min-height to the header.

Actually, the cleanest for full-width + no overlap: absolute positioned ul with the header having a min-height that expands when open. But JS would need to set min-height.

Alternatively, simplest of all: Let the menu overlap content (common in many mobile headers) but give it enough padding and a background so text is readable. Many real mobile menus do overlap. But it's not ideal.

Let me reconsider using a block-based approach without flex for the header on mobile:

```css
.site-header {
  padding: 0.75rem 1.25rem;
  background: var(--header-bg);
  color: var(--header-text);
}

.site-name {
  display: block;
  font-weight: 700;
  font-size: 1.25rem;
  margin-bottom: 0.5rem;
}
```

Hmm, this puts brand on top and nav below. Not the same row.

You know, let me just go with the flex row + absolute positioned ul approach, and add a bottom margin to the header so the open menu doesn't overlap main content. Wait, absolute positioned ul extends below the header's bottom. If header has `padding-bottom`, the ul starts at header's content-box bottom (top:100% is based on padding box? No, top:100% is relative to the height of the containing block including padding). Let me think.

`position: absolute; top: 100%`: top is measured from the top of the padding box of the containing block. So top:100% places the element's top edge at the bottom of the padding box, i.e., at the border-box bottom (if no border). So the ul starts right at the bottom edge of the header. If header has padding-bottom, the ul still starts at the very bottom (border edge), overlapping content below. To create a gap, I'd add margin to the ul or main.

Let me just add a margin-bottom to the header and set the ul to start below. Actually, let me add `margin-bottom` to the header and position ul at `top: 100%`... the margin doesn't affect absolute positioning. 

Simplest: add margin to the main content or a spacer div. But I can't easily add a spacer without changing structure. I can add margin-top to main via CSS always (small), but that looks odd when menu closed.

Alternatively, give the ul a `margin-top` isn't relevant since it's at the bottom.

Let me just accept a tiny overlap or add a min-height to the header that JS toggles. Actually, let me add a class to the header when open and add margin to main.

Hmm, I think I'm overcomplicating this. Let me reconsider.

Cleanest robust solution: Use flexbox, make the header a flex column on mobile when menu open. Actually, let me reconsider the flex-column approach where brand and toggle are NOT on the same row. Is that acceptable? The requirement doesn't forbid it. But it's less nice.

Actually, let me reconsider the flex-row + nav-flex-column approach more carefully, because I think it can work well:

```css
.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1.25rem;
}

.site-name {
  margin-right: auto; /* push nav to the right */
  ...
}

nav {
  display: flex;
  flex-direction: column;
  align-items: flex-end; /* align toggle to right */
  gap: 0.5rem;
  min-width: 0;
}
```

Wait, but with `justify-content: space-between` and `margin-right: auto` on brand, they conflict. Let me not use space-between. Let me use:

```css
.site-header {
  display: flex;
  align-items: center;
  justify-content: flex-end; /* or space-between */
  gap: 1rem;
}
.site-name {
  margin-right: auto;
}
```

Hmm, if I use margin-right: auto on brand, brand pushes everything after it to the right. Then nav is at the right. nav is flex column. But nav's width — in a flex row, nav is a flex item. With brand taking auto and pushing nav right, nav's width is its content width (flex-basis auto). nav content is toggle (flex column, but ul hidden). So nav width ≈ toggle width. ul inside nav, when open, width 100% of nav = toggle width. Not full width.

To make ul full width, I'd set ul width to something like `calc(100vw - ...)` which is hacky.

OK, let me just go with absolute positioning and add a margin to main via a toggled class, OR give the open ul a min-height and let it overlap minimally, OR add a bottom border/spacer.

Decision: I'll use absolute positioning for the mobile menu, and I'll add a bottom margin to the header that only applies... no.

Final decision: I'll make the header a flex row (brand left, nav right with toggle). The mobile menu ul is absolutely positioned full-width below the header. To prevent overlap with main content, I'll add a `min-height` to the open menu AND set the main content to have some top spacing. Actually, the cleanest non-hacky way: when the menu is open, add a class to the `<body>` or `<header>` and add `margin-top` to main. But margin on main would always be there if I set it in the media-independent CSS. 

Let me just add a small constant top margin to main? No.

Alternatively — and this is clean — I can make the header's height grow when the menu is open by NOT using absolute positioning for the ul, but instead using a max-height/overflow technique or flex order.

Hmm, let me reconsider flex order technique:
- In the DOM, order: brand, nav(button), ul.
- On mobile, when closed: brand and toggle on top row, ul hidden.
- When open: I want brand+toggle on top, ul below full width.

If I make the header a flex column when open:
- brand (row 1)
- nav: contains toggle and ul. If nav is flex row: toggle (right). ul below? No, ul is in nav.

Ugh, the nesting is the issue.

Let me just go with absolute positioning + accept that I'll add margin to main when open via JS by toggling a class on body. This is clean and common.

Actually, wait. Let me reconsider. I can add the margin to main always with a small value, OR I can make the menu NOT overlap by giving the header a `padding-bottom` and the ul a negative... no.

Let me just do this: absolute positioned ul, and add `margin-bottom` to the header equal to... no, ul is outside header's padding.

OK, cleanest: I'll wrap the mobile menu behavior so that when open, I add a margin to the `<main>` element. I'll toggle a class `menu-open` on `<body>`. Then CSS:

```css
body.menu-open main {
  margin-top: ...;
}
```

But the menu height varies. Let me just add a fixed reasonable margin, like the menu has a min-height. Actually, let me give the open menu a fixed min-height based on content. With 4 links at ~2.5rem each = 10rem. But border-top on each... Let me compute. Actually, let me just add margin to main when open that's generous enough, or better, use `scroll-margin`. 

Hmm, actually, you know what? Let me reconsider and just NOT overlap by using a simpler approach: I'll give the header a min-height and let the menu push content. 

Let me try the approach where the ul is NOT absolute but the header becomes a flex column when open:

I'll add a class `open` to the `<nav>` (or header) when open. On mobile:

```css
/* Base mobile */
.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0.75rem 1.25rem;
}
nav.primary {
  display: flex;
  align-items: center;
  gap: 1rem;
}
.primary-nav {
  display: none;
}
.primary-nav.is-open {
  display: flex;
  flex-direction: column;
  position: absolute;
  ...
}
```

I keep coming back to absolute. Let me just commit to absolute positioning and handle the overlap by adding margin to main via a body class. It's clean enough.

Wait, actually, here's a genuinely clean solution that avoids overlap and absolute positioning:

Make the `<nav>` a flex row normally. When the menu opens on mobile, the ul is displayed. To make it stack below the toggle AND be full-width AND push content down, I make the `<nav>` itself a flex column when open, and make the ul full viewport-relative width using `position: absolute` but with the nav being full width...

No. Let me just go with absolute + body class margin. Final.

Actually, let me reconsider — maybe the simplest clean solution is to just let the header be a flex row, and on mobile when open, the ul appears below using `position: absolute` relative to header, full width, and I add a small `padding-bottom` to the header content area so there's natural spacing, and accept minor overlap or add margin to main.

Let me just add margin to main via JS class. Here's my final plan:

HTML:
```html
<body>
  <header class="site-header">
    <a class="site-name" href="#home">Acme Co</a>
    <nav aria-label="Main">
      <button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">Menu</button>
      <ul id="primary-nav" class="primary-nav">
        <li><a href="#home">Home</a></li>
        <li><a href="#about">About</a></li>
        <li><a href="#pricing">Pricing</a></li>
        <li><a href="#contact">Contact</a></li>
      </ul>
    </nav>
  </header>
  <main>
    <h1>Welcome to Acme Co</h1>
    <p>...</p>
  </main>
  <script src="app.js"></script>
</body>
```

CSS:
```css
:root {
  --header-bg: #1f2430;
  --header-text: #ffffff;
  --accent: #ffd166;
  --focus: #ffd166;
}

*, *::before, *::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
  color: #1a1a1a;
  background: #fff;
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
  color: var(--header-text);
  font-weight: 700;
  font-size: 1.25rem;
  text-decoration: none;
}
.site-name:hover,
.site-name:focus-visible {
  color: var(--accent);
}

#menu-toggle {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.4rem;
  padding: 0.5rem 0.85rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--header-text);
  background: transparent;
  border: 2px solid var(--accent);
  border-radius: 6px;
  cursor: pointer;
}
#menu-toggle:hover,
#menu-toggle:focus-visible {
  background: var(--accent);
  color: #1f2430;
}

.primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
}

/* Mobile: hidden until toggled */
.primary-nav {
  position: absolute;
  inset-inline: 0;
  top: 100%;
  display: none;
  flex-direction: column;
  background: var(--header-bg);
  border-top: 1px solid rgba(255,255,255,0.15);
  z-index: 10;
}
.primary-nav.is-open {
  display: flex;
}
.primary-nav li {
  border-bottom: 1px solid rgba(255,255,255,0.12);
}
.primary-nav li:last-child {
  border-bottom: none;
}
.primary-nav a {
  display: block;
  padding: 0.85rem 1.25rem;
  color: var(--header-text);
  text-decoration: none;
}
.primary-nav a:hover,
.primary-nav a:focus-visible {
  color: var(--accent);
  background: rgba(255,255,255,0.08);
}

/* Focus visibility */
:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

/* Overlap handling: push main down when menu open */
body.menu-open main {
  margin-top: 0;
}

/* Desktop */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }
  .primary-nav {
    position: static;
    inset: auto;
    display: flex;
    flex-direction: row;
    background: transparent;
    border-top: none;
    gap: 0.25rem;
  }
  .primary-nav li {
    border-bottom: none;
  }
  .primary-nav a {
    padding: 0.5rem 0.75rem;
    border-radius: 6px;
  }
}

main {
  padding: 2rem 1.25rem;
}
```

Wait, the overlap handling: `body.menu-open main { margin-top: 0; }` does nothing useful. Let me instead add margin to main when open. But the menu height is variable. Let me give the open menu a min-height so I can set a fixed margin. Or, let me add margin to main equal to the menu's natural height.

Actually, simpler: instead of absolute positioning, let me NOT use absolute and instead let the menu push content down. To do that on mobile, I make the header a flex column when open.

Let me reconsider the flex column approach but keep brand and toggle on the same row using a different structure. What if I restructure so brand and toggle are siblings and the ul is also a direct consideration...

Actually, the requirement fixes the structure: header > (site-name-link, nav). nav > (button, ul). So I can't restructure.

Let me handle the overlap with absolute positioning + a computed margin. Actually, the easiest: give the open menu a min-height and add a matching margin to main. But min-height for 4 links... let me just make the menu have enough padding and add a fixed margin to main when open, say `margin-top: 8rem`? That's hacky.

Alternatively, let me reconsider: does the overlap actually matter for the task? The task requirements don't mention content layout or overlap. The main requirement is the header behavior. Overlap is a cosmetic concern. But for a good result, I'd like to avoid major overlap.

Let me use a cleaner approach: position the menu absolutely but add `margin-bottom` to the header... no.

Hmm, let me use this: when open on mobile, add a class to the header that sets `padding-bottom` larger, so the header grows and pushes content down. But the ul is absolutely positioned (out of flow), so header padding won't contain it. Unless I make the ul NOT absolute.

OK let me make a final clean decision: I'll use absolute positioning for the mobile menu (clean full-width behavior), and for the overlap, I'll add a `margin-top` to `<main>` that's controlled by JS. Since the menu has 4 links each ~2.9rem (0.85rem padding top+bottom + line-height ~1.4rem + borders), total ~12-14rem. Let me give the menu a min-height and set main margin accordingly. Or, I'll just add a generous margin.

Actually, the cleanest: let me add the margin to main via CSS based on the open state, using a fixed value that matches the menu. But menu height depends on viewport (font size). 

Let me step back. I'll make the mobile menu push content down naturally by NOT using absolute positioning, and I'll accept that brand and toggle are on the same row by using a clever flex setup.

Here's the trick: Make the header a flex row. brand has `margin-right: auto`. nav is a flex column with `align-items: stretch` and takes the remaining width. The toggle is at the top-right. The ul, when open, is displayed as a flex column. Since it's inside nav (which has remaining width), and I want it full width... 

What if the ul, when open, uses `position: absolute` relative to the header (not nav) to be full width? I can do that: `position: absolute` positions relative to nearest positioned ancestor. If I make the header `position: relative`, and the ul `position: absolute; left: 0; right: 0; top: 100%`, the ul is full-width of the header regardless of nav's position. The ul being inside nav doesn't matter for absolute positioning (it looks up the ancestor chain for the nearest positioned ancestor, which would be the header).

So:
```css
.site-header {
  position: relative;
  display: flex;
  ...
}
.primary-nav {
  position: absolute;
  top: 100%;
  left: 0;
  right: 0;
  ...
}
```

This gives full-width menu below the header. The overlap issue remains (absolute = out of flow).

For overlap: Let me just add a bottom padding to the header content and let the menu overlap slightly, OR add margin to main. 

You know what, let me just add margin to main when the menu is open, using a class on body. I'll compute a reasonable margin. Actually, let me make the menu have a fixed, predictable height by controlling link sizes, then set main margin-top to that. But font-size can change with viewport.

Alternative clean approach to overlap: Add `padding-bottom` to the header, and position the menu at `top: calc(100% + somegap)`. The gap can be the padding. But the menu still overlaps main.

Let me just add margin to main. I'll set it in JS when toggling: `main.style.marginTop = menuHeight + 'px'` and reset on close. That's clean and precise! JS can measure the menu height and apply margin. But that's more JS.

Actually, even simpler: I can add the margin via CSS using the body class and a min-height on the menu. Let me give the open menu a min-height and set main margin-top to match via the body class. But min-height might not equal content height.

Hmm, let me reconsider. Maybe I'm overthinking the overlap. Let me just give the header a `padding-bottom` and let the menu overlap the main content with a background (it has one). Since the menu has a solid background and the links are readable, minor overlap is acceptable and common. But to be safe and clean, let me add a small margin to main always? No.

Let me just do the JS measurement approach — it's clean and precise:

In JS, when opening, measure the ul's scrollHeight and set `main.style.marginTop`. When closing, reset. Actually, that might cause a layout shift/jank. 

Alternatively, the simplest robust CSS-only approach: give the open menu a min-height and add margin to main via body class with the same min-height value. Let me set the menu items to a fixed height so the total is predictable.

Actually, let me reconsider — I'll just NOT worry about overlap much. Many accessible mobile headers use absolute positioning and the menu overlaps content; users scroll to see content. But since this is a demo, let me add a modest margin to main when open via a body class, using a value that works for typical content. I'll set the menu to have a reasonable min-height.

Hmm, let me just go with the JS approach of setting margin-top on main based on menu height. It's the most correct. Let me write it cleanly:

```js
function openMenu() {
  nav.classList.add('is-open');
  toggle.setAttribute('aria-expanded', 'true');
  document.body.classList.add('menu-open');
}
function closeMenu() {
  nav.classList.remove('is-open');
  toggle.setAttribute('aria-expanded', 'false');
  document.body.classList.remove('menu-open');
  toggle.focus();
}
```

And CSS:
```css
body.menu-open main {
  margin-top: 0;
}
```

This doesn't do anything. Let me instead not use margin-top approach.

OK final decision: I'll use absolute positioning and add a `margin-bottom` to the header that creates spacing, and position the menu starting below that. Wait, absolute positioning ignores margins.

Let me just accept a small overlap. Actually, let me reconsider the entire layout one more time with fresh eyes, aiming for the SIMPLEST correct solution.

SIMPLEST SOLUTION:
- Header is a flex row: brand (left) + nav (right).
- nav contains toggle and ul.
- On mobile: toggle visible, ul hidden.
- When open on mobile: ul displayed below. To make it stack below and be full-width without overlap, make the header a flex COLUMN when open.

For the header to be a column when open while keeping brand and toggle on the same row... they can't be if header is column. Unless brand and toggle are grouped.

What if I make brand and toggle siblings, and the ul a sibling too, all directly in header? No, ul must be in nav.

What if nav contains both toggle and ul, and I make nav a flex row normally (toggle + ul side by side), but on mobile ul is hidden. When open, I want ul below toggle. If nav is a flex column when open, toggle and ul stack. And brand is separate in header. With header flex row and space-between: brand (auto), nav (flex column, its width = toggle width when closed). When open, nav column has toggle + ul. ul width = nav width = toggle width. Not full width. And brand/nav split with space-between: brand left, nav (narrow) right. When open, ul is narrow (toggle width) below toggle. That works layout-wise (no overlap, content pushed down) but ul is narrow, not full width.

To make ul full width, set ul width: 100vw? That could cause horizontal scroll. Set `width: 100vw; margin-left: ...`? Hacky.

Alternatively, make nav `align-self: stretch` so it takes full width when open? If nav is a flex item with `align-self: stretch` and becomes a column when open, it would take full header width. But when closed, nav is a flex row (toggle), and align-self: stretch makes it full height (fine). When open, nav column full width, ul full width. And brand is above or to the left?

With header flex row + space-between: brand first, nav second. If nav has `align-self: stretch` (full height) but width auto, it takes content width (toggle). space-between pushes it right. Opening the menu (nav becomes column) doesn't change nav's width (still content-based = toggle width) unless I force it.

I could set nav `width: 100%` only when open via the is-open class:
```css
nav {
  display: flex;
  flex-direction: row;
}
nav.is-open {
  flex-direction: column;
  width: 100%;
}
```
But with space-between on header and nav width 100%, brand and nav both full width → wraps. Because space-between with a 100%-width second item.

Ugh, the fundamental tension: space-between needs nav to be narrow, but full-width menu needs nav to be wide.

Resolution: Remove space-between. Use `margin-right: auto` on brand to push nav right. Then nav can be width 100% when open without conflict (since there's no space-between forcing two items apart; brand takes its width and pushes nav to the far right, and nav being 100% wide would extend beyond... hmm).

Let me think: header flex row, no justify-content (default flex-start). brand has margin-right: auto. So brand is at left, and everything after (nav) is pushed to the right edge. nav's width: if nav is width: 100% (of header), it would try to take full header width, but it's pushed to the right by the auto margin, so it would overflow the right edge. Not good.

If nav width is auto (content-based), nav = toggle width, at the right. When open, nav column with toggle + ul. ul width = nav width = toggle width. Narrow menu. 

To make ul full width while nav stays at the right, I'd absolutely position the ul relative to header. Back to absolute.

OK, I've thoroughly convinced myself that absolute positioning is the cleanest for full-width mobile menus. Let me just handle the overlap with a pragmatic approach: add a margin to main when open, computed in JS, OR give the menu a min-height and a matching fixed margin.

Let me just give the menu a min-height and add margin to main via body class. I'll make the menu items a consistent height. Let me set link height explicitly. With 4 links at 3rem each + borders, ~12rem. Let me set menu min-height: 12rem and main margin-top: 12rem when open. But on desktop the menu is a row (short), and the body.menu-open class might persist if resized from mobile. On desktop, margin-top: 12rem on main would be wrong.

I need to scope the margin to mobile only:
```css
body.menu-open main {
  margin-top: 12rem;
}
@media (max-width: 767px) {
  body.menu-open main {
    margin-top: 12rem;
  }
}
@media (min-width: 768px) {
  body.menu-open main {
    margin-top: 0;
  }
}
```

Hmm, this is getting complicated but workable. But the fixed 12rem might not match content height exactly (if font-size differs). 

Let me reconsider using JS to set the margin precisely. Actually, the cleanest is JS measurement. Let me do that:

```js
function openMenu() {
  nav.classList.add('is-open');
  toggle.setAttribute('aria-expanded', 'true');
  applyMenuSpacing();
}
function closeMenu() {
  nav.classList.remove('is-open');
  toggle.setAttribute('aria-expanded', 'false');
  main.style.marginTop = '';
  toggle.focus();
}
function applyMenuSpacing() {
  if (window.matchMedia('(max-width: 767px)').matches) {
    main.style.marginTop = nav.scrollHeight + 'px';
  } else {
    main.style.marginTop = '';
  }
}
```

Wait, but nav contains the toggle too, so nav.scrollHeight includes toggle height. I want the ul's height. Let me measure the ul instead. Let me get `ul` element and use its scrollHeight when open.

Hmm, but when the ul is display:none (closed), scrollHeight is 0. When open (display:flex), scrollHeight is the content height. So I measure after adding is-open class. Let me measure the ul.

Actually, this is getting complex. Let me simplify by just using a CSS approach with a reasonable fixed value, scoped to mobile. The exact pixel match isn't critical for the task. Let me use a min-height on the menu and a margin.

Actually, let me reconsider whether overlap even matters. Let me re-read the task:

"3. Viewport width up to 767px: the toggle is visible and the list is hidden until the toggle is clicked. Clicking the toggle opens the list (aria-expanded="true", links visible and stacked vertically); clicking again closes it. Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle."

No mention of overlap. So overlap is not a requirement. I'll make it look reasonable but won't stress about exact overlap. Let me just add a small bottom padding to the header and let the menu overlap main content minimally, OR add a fixed margin.

Let me just add a margin to main when open via body class with a fixed value scoped to mobile. I'll set the menu min-height to match. Let me compute a comfortable value.

Actually, simplest clean solution that looks good: Let me make the menu NOT overlap by adding `margin-bottom` to the header and positioning the menu within that. If I give the header `padding-bottom: 1rem` and the menu is `position: absolute; bottom: auto; top: 100%`... the menu starts at the border bottom, overlapping. 

Let me just add `margin-top` to main when open, fixed value, mobile-only. I'll use a value like `10rem` and make the menu items tall enough. Let me set menu link padding to make each link ~2.5rem, 4 links = 10rem + borders ~10.5rem. margin-top: 11rem. Close enough.

Hmm, but if content is short, the margin creates empty space even when menu closed? No, margin only applies when body has menu-open class (only when open). When closed, no margin. Good.

Wait, but there's a subtlety: when the menu is open on mobile and I add margin to main, then the user closes it, margin removed. Good. When resized to desktop with menu "open" (class present), I reset margin to 0 via the desktop media query. Good.

Let me finalize this approach. Actually, let me simplify even further and just not add margin, letting the menu overlap. Many production sites do this. But for a polished result, margin is nicer. Let me add the margin via body class, mobile-scoped, fixed value.

Hmm, wait. Actually, I realize there's an even simpler approach that avoids all this: DON'T use absolute positioning. Instead, make the header a flex row, and when the menu opens on mobile, the ul appears below the header by making the header a flex column. But to keep brand and toggle on the same row, I can use CSS to reorder... no.

Let me reconsider: what if brand and toggle are NOT required to be on the same row? Let me just make the header a flex column on mobile when open:
- When closed: header flex row (brand left, toggle right via space-between).
- When open: header flex column. brand row, then nav (toggle + ul stacked). But then brand and toggle are on different rows. And ul is full width (nav column stretches). No overlap (column layout pushes content down).

But the transition from row to column when opening means brand drops to its own row. Visually: closed → brand|toggle on top row. Open → brand on row 1, toggle on row 2 left, ul on row 2 (full width below toggle). Hmm, that's a bit odd (toggle moves down).

Actually, if header is flex column when open:
Row 1: brand (full width)
Row 2: nav (flex row: toggle + ul? no, ul is the menu)

Wait, nav contains toggle and ul. If nav is flex row: toggle then ul side by side. But ul is the full-width menu. So ul can't be side by side with toggle if it's full width.

This nesting problem persists. The ul needs to be full width but it's inside nav which also contains the toggle.

If nav is a flex COLUMN when open: toggle (top), ul (below, full width since nav column stretches to full header width). And brand is on its own row above. So:
Row 1: brand
Row 2: toggle (left)
Row 3: ul (full width)

That works without overlap (column layout). But brand and toggle are on separate rows, and there's a gap where the toggle is alone. Not the prettiest but functional and no overlap.

Alternatively, nav flex row when open: toggle + ul side by side. ul is full width? No, if nav is flex row, ul shares the row with toggle. ul would be narrow.

I think absolute positioning with a margin is the cleanest for the "brand and toggle on same row, full-width menu below, no overlap" goal. Let me go with that.

Let me finalize:

CSS for overlap: I'll add margin to main when open, mobile-only, fixed value. Let me set menu link height to make it predictable.

Actually, let me just measure in JS. It's the most correct. Let me write clean JS:

```js
const toggle = document.getElementById('menu-toggle');
const nav = document.getElementById('primary-nav');
const main = document.querySelector('main');

function isMobile() {
  return window.matchMedia('(max-width: 767px)').matches;
}

function openMenu() {
  nav.classList.add('is-open');
  toggle.setAttribute('aria-expanded', 'true');
  adjustMainMargin();
}

function closeMenu() {
  nav.classList.remove('is-open');
  toggle.setAttribute('aria-expanded', 'false');
  adjustMainMargin();
}

function adjustMain

Time is up. Stop thinking and write the final answer now.