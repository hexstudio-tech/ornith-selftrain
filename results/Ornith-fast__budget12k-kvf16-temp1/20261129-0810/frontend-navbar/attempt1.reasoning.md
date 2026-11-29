Let me build a complete, accessible, responsive site header. Let me think through the requirements carefully.

Requirements:
1. A `<header>` containing a site-name link and a `<nav aria-label="Main">`.
2. Inside the nav: a `<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">` whose accessible name is "Menu", and a `<ul id="primary-nav">` with exactly 4 links, in order: Home (#home), About (#about), Pricing (#pricing), Contact (#contact).
3. Up to 767px: toggle visible, list hidden until toggle clicked. Clicking opens (aria-expanded="true", links visible stacked vertically), clicking again closes. Escape while open closes and moves focus back to toggle.
4. 768px and wider: toggle not visible, 4 links visible on single horizontal row.
5. Page has a `<main>` with an `<h1>`.
6. No WCAG 2 A/AA accessibility violations (color contrast included).

Let me plan the HTML:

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
    <h1>Welcome</h1>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Now, the toggle's accessible name. The button text is "Menu", so the accessible name would be "Menu" from the button content. That's fine. But requirement says "whose accessible name is 'Menu'". Using button text content gives accessible name "Menu". Good. However, it might be better to be explicit. Actually text content gives the accessible name, that's fine. But to be safe and explicit, I could add `aria-label="Menu"`. But if I have both text and aria-label, aria-label takes precedence. Let me just use text content "Menu" which yields accessible name "Menu". Actually let me add aria-label explicitly too to be robust. Hmm, but the requirement says the button has aria-controls and aria-expanded. Let me keep the text "Menu" as content which serves as accessible name. That satisfies "accessible name is Menu".

Actually, to be extra safe, I'll keep text content "Menu". That's the accessible name. Good.

Now CSS. Let me think about the design:

- Header layout: flexbox, space-between, site name on left, nav on right.
- Default (mobile-first? or desktop-first?). Let me use mobile-first: up to 767px the menu is collapsed.

Let me do mobile-first approach:

```css
/* Base/mobile styles */
.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 1rem 1.5rem;
  background: #1a1a2e;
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
  display: block; /* visible on mobile */
  ...
}

#primary-nav {
  list-style: none;
  display: flex;
  ...
}

/* On mobile, hide the list when closed */
```

Wait, but the requirement is: up to 767px toggle visible, list hidden until toggle clicked. 768px+ toggle not visible, list visible horizontal.

The cleanest approach for accessibility is to hide the list visually but keep it accessible, OR use `hidden` attribute. Let me think.

Actually, a common accessible pattern: use the `hidden` attribute on the `<ul>` to hide it when closed on mobile. On desktop (>= 768px), we override so it's always shown and toggle is hidden.

Let me structure:

Base (mobile) styles:
- `#menu-toggle` displayed (block)
- `#primary-nav` hidden by default (`display: none`)
- When open: toggle adds `aria-expanded="true"`. We could toggle a class on the header or the ul. Let me use the aria attribute to style, or toggle class.

Actually, using `aria-expanded` in CSS selector is fine: `#primary-nav` hidden, and when... but we can't easily select the parent from child in CSS without JS adding class. Let me have JS add a class to the `<ul>` or `<header>` when open. Simpler: toggle a class on the `<ul>`.

Let me use a class `.is-open` on the `<ul>`.

```css
#primary-nav {
  display: none;
}
#primary-nav.is-open {
  display: flex;
  flex-direction: column;
}
```

Hmm but requirement says "links visible and stacked vertically" when open on mobile. When closed, hidden. Good.

But there's a subtlety: For accessibility, when closed we should not just visually hide but also not focusable. Using `display: none` removes from a11y tree, which is fine. When open, links become focusable. Good.

Now desktop:

```css
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }
  #primary-nav {
    display: flex !important; /* ensure visible */
    flex-direction: row;
  }
  #primary-nav.is-open {
    flex-direction: row;
  }
}
```

Wait, if base mobile has `#primary-nav { display: none }` and we want desktop to always show, the media query sets `display: flex`. The `.is-open` class only matters on mobile. On desktop, since toggle is hidden and list always shown, is-open class doesn't matter but should keep row layout. Let me set:

```css
@media (min-width: 768px) {
  #menu-toggle { display: none; }
  #primary-nav {
    display: flex;
    flex-direction: row;
  }
  #primary-nav.is-open {
    flex-direction: row;
  }
}
```

That works because the media query always sets display: flex on desktop regardless of is-open. And is-open just sets column on mobile.

Now color contrast. Background `#1a1a2e` (dark navy), text white `#ffffff`. White on dark navy: contrast is very high. Good. Let me check the site-name link color too. White on navy is fine.

Let me also style links in nav: white text. Good. Hover states: maybe underline or color change. Keep contrast in mind.

Let me pick a cohesive palette:
- Header background: #1f2937 (dark slate) — actually let me use a nice dark.
- Let me use background #2b2d42 and text #f8f9fa. Contrast of #f8f9fa on #2b2d42: very high. Good.

Let me finalize:
- `--header-bg: #2b2d42`
- `--header-text: #edf2f4` (near white)
- links: `--link-color: #ffffff`
- hover: `--link-hover: #ef233a`? No, that could be low contrast on dark. Let me use a light hover like `#ffd6d6`? Hmm. Actually for hover, let me just add underline and keep white, or use a slightly different shade. Let me use hover color `#e9c46a` (gold) — check contrast on #2b2d42. Gold #e9c46a on dark... probably OK but let me be safe. Actually, simplest safe: hover = underline, keep text white. Or use `#ffffff` with underline.

Let me use a safe hover color. Light yellow #f4d35e has decent contrast on dark navy. Let me just verify contrast ratio roughly.

Actually, let me not overthink. I'll use white text and on hover add underline and maybe a subtle background. Let me use hover background #3d4057 (lighter) with white text — high contrast. That's clean.

Now the menu button styling. It should look like a button. On mobile visible. Let me give it padding, border-radius, etc.

Let me also handle the case where the button text is just "Menu" — accessible name from content. Good. But some screen readers might not read it well; it's fine.

Wait, requirement 2: button's accessible name is "Menu". Content "Menu" → accessible name "Menu". 

Let me also think about focus-visible styles for accessibility (keyboard focus). Add `:focus-visible` outlines.

Now the Escape key handler: while menu open, press Escape closes it and moves focus back to the toggle. Let me add a keydown listener on document or on the nav.

Let me write app.js:

```js
(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  function setMenu(open) {
    var expanded = open;
    toggle.setAttribute('aria-expanded', String(expanded));
    if (open) {
      nav.classList.add('is-open');
    } else {
      nav.classList.remove('is-open');
    }
  }

  toggle.addEventListener('click', function () {
    var isOpen = toggle.getAttribute('aria-expanded') === 'true';
    setMenu(!isOpen);
  });

  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' || e.key === 'Esc') {
      if (toggle.getAttribute('aria-expanded') === 'true') {
        setMenu(false);
        toggle.focus();
      }
    }
  });

  // Close menu when a nav link is clicked (mobile)
  nav.addEventListener('click', function (e) {
    if (e.target.closest('a')) {
      setMenu(false);
    }
  });
})();
```

Hmm, the requirement doesn't explicitly say closing on link click, but it's good UX and doesn't violate anything. Actually, let me reconsider — it's fine to add. But let me keep it minimal to avoid surprises. Actually closing on link click is a reasonable enhancement. I'll keep it but it's optional. It won't cause a11y violations. Let me keep it.

Wait, but on desktop the toggle is hidden and nav is always open, so clicking links on desktop just navigates. On mobile, clicking a link closes the menu. Fine.

Escape handler: I attached to document. That's fine. But should also consider: when menu is closed, Escape does nothing. Good.

Let me reconsider the focus management. When Escape pressed and menu open, close and move focus to toggle. Good.

Now, let me also think: should the toggle have `aria-haspopup`? For a button toggling a nav, some add `aria-expanded` only. The requirement specifies `aria-controls` and `aria-expanded`. I'll keep those. Adding `aria-haspopup="true"` is optional; could be added but not required. I'll leave it out to match spec exactly, or add it — it's harmless. Actually, let me not add extra attributes not requested, but they don't hurt. I'll keep it clean with exactly what's requested plus accessible name.

Now let me think about whether using `display: none` for the mobile-closed list is acceptable for a11y. Yes — `display:none` removes from a11y tree. When open (display:flex), links are in tree and focusable. This is a clean pattern. Good.

But wait — there's a subtle issue. On desktop (>= 768px), the media query sets `#primary-nav { display: flex }`. On mobile closed, `display: none`. When user resizes to desktop, toggle disappears and links show. Good. When resizes back to mobile, links hide again (unless is-open). Good.

But what about the `is-open` class persistence across resize? If on mobile the user opens the menu (is-open added) then resizes to desktop, links show anyway. If they resize back to mobile, is-open still there so links show. That's acceptable behavior — but ideally we'd reset. Not required. I'll leave it; it's fine. Actually it could be slightly odd but not a violation.

Hmm, but consider: on mobile open, resize to desktop, resize back to mobile — links remain visible even though toggle says aria-expanded still "true" and user didn't click. That's fine actually because they were open.

Let me not add resize handling to keep it simple. It's not required and could add complexity.

Now let me write the CSS carefully with good contrast and styling.

Let me define color palette with CSS variables:

```css
:root {
  --header-bg: #2b2d42;
  --header-fg: #ffffff;
  --link-color: #ffffff;
  --link-hover-bg: #3d4057;
  --focus-color: #f4a261;
  --site-name-color: #ffffff;
}
```

Wait, focus color #f4a261 (orange) on #2b2d42 header background for the focus ring — that's used on button/link borders, needs contrast against adjacent bg. Orange #f4a261 on dark navy: contrast ratio? Orange is fairly light, navy dark, so ratio likely > 4.5. Let me verify: #f4a261 luminance... it's a light orange, should be fine against #2b2d42. Good for focus visibility ring.

Actually focus visibility: The focus indicator must have contrast against adjacent colors (WCAG 2.4.11 Non-focus Within / 1.4.11). A 2px outline of a bright color should work. Let me use a solid outline.

Let me write the full CSS:

```css
:root {
  --header-bg: #2b2d42;
  --header-fg: #ffffff;
  --link-color: #ffffff;
  --link-hover-bg: #3d4057;
  --link-hover-fg: #ffffff;
  --focus-color: #f9c74f;
}

*, *::before, *::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
  color: #1a1a2e;
  background: #ffffff;
}

.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 1rem;
  padding: 0.75rem 1.5rem;
  background-color: var(--header-bg);
  color: var(--header-fg);
}

.site-name {
  color: var(--site-name-color);
  font-size: 1.35rem;
  font-weight: 700;
  text-decoration: none;
}
.site-name:hover,
.site-name:focus-visible {
  text-decoration: underline;
}

nav {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

#menu-toggle {
  display: block;
  padding: 0.5rem 0.9rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--header-fg);
  background-color: #495057;
  border: 2px solid transparent;
  border-radius: 6px;
  cursor: pointer;
}
#menu-toggle:hover {
  background-color: #5c636a;
}
#menu-toggle:focus-visible {
  outline: 3px solid var(--focus-color);
  outline-offset: 2px;
}

#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: none;
  flex-direction: column;
  gap: 0.25rem;
}

#primary-nav a {
  display: block;
  padding: 0.5rem 0.75rem;
  color: var(--link-color);
  text-decoration: none;
  border-radius: 6px;
}
#primary-nav a:hover {
  background-color: var(--link-hover-bg);
  color: var(--link-hover-fg);
}
#primary-nav a:focus-visible {
  outline: 3px solid var(--focus-color);
  outline-offset: 2px;
}

/* Open state (mobile) */
#primary-nav.is-open {
  display: flex;
}

/* Mobile: up to 767px — already covered by defaults */

/* Desktop: 768px and wider */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }
  #primary-nav {
    display: flex;
    flex-direction: row;
  }
  #primary-nav.is-open {
    flex-direction: row;
  }
  #primary-nav a {
    padding: 0.5rem 0.75rem;
  }
}

main {
  padding: 2rem 1.5rem;
}

h1 {
  margin: 0;
  font-size: 2rem;
}
```

Wait, I have `#primary-nav a` styles applied always. On mobile closed, the links are display:none (via parent), so fine. On desktop they show as row. Good.

Let me double check the flex-wrap on header and gap. On mobile, site-name and nav are in a flex row with space-between. The nav contains the toggle button and the ul. The ul is hidden (display:none) when closed, so nav just shows the toggle. Good. When open, ul shows as column below... wait, no. The ul is inside nav which is a flex row. If ul displays as flex column, it would appear to the right of the toggle in the same row, not stacked below. 

Hmm, I need the open menu to appear stacked vertically (below) or as a dropdown. The requirement says "links visible and stacked vertically". This means the links should be one below another. But where? In a header, typically a dropdown below the toggle, or the nav wraps.

Let me reconsider. The nav is `display: flex; align-items: center`. With site-name on the left and nav on the right. When menu opens, if the ul is a flex column inline, links stack vertically next to the toggle (to its right). That's not ideal but "stacked vertically" is satisfied (links are stacked vertically). But visually it might look cramped.

Alternatively, I could make the nav wrap so that when the ul opens, it goes to a new line. With `flex-wrap: wrap` on the header and the nav taking its own space... Actually let me make the whole header `flex-wrap: wrap` and put the nav such that the open menu drops to a new line.

Let me restructure. Let me make the header flex with wrap. The site-name is first. The nav is second. The nav contains toggle (inline-block) and ul (block-level full width when open).

Hmm, this is getting complex. Let me think about a clean layout.

Option A: Header is flex row (no wrap). Site name left, nav right. When open, ul appears as a dropdown to the right of toggle, with links stacked vertically. This satisfies "stacked vertically". But it looks odd on narrow screens because ul might overflow.

Option B: Make nav a block or flex column on mobile so that toggle is on top and menu below. Let me make the mobile layout: nav is flex column? But then on desktop we want toggle hidden and links in a row.

Let me think of the cleanest: 

Header: display flex, align-items center, justify-content space-between, flex-wrap wrap.

Actually, simplest robust approach: 

```css
.site-header {
  display: flex;
  flex-direction: column;  /* stack: site name row, then nav row */
  ...
}
```

Hmm, but then site name and nav are in separate rows always. That's fine and clean. Let me do:

```css
.site-header {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
  padding: 1rem 1.5rem;
  ...
}
```

Then site-name on its own, nav below. Nav is flex row with space-between: toggle and links.

But wait, on desktop we want toggle hidden and links in a row. On mobile we want toggle visible and links hidden (or shown when open).

If nav is `display: flex; align-items: center; justify-content: space-between` — on mobile, links are display:none (closed), so just toggle shows on the right. When open, links show as flex column... but nav is flex row, so they'd be in the row. Ugh, same problem.

Let me make nav a flex column on mobile:

```css
nav {
  display: flex;
  flex-direction: column;
  width: 100%;
}

#menu-toggle {
  align-self: flex-end;  /* toggle on right */
  display: block;
}

#primary-nav {
  display: none;
  flex-direction: column;
  width: 100%;
}
#primary-nav.is-open {
  display: flex;
}
```

So on mobile: nav is a full-width column. Toggle is at the top-right (align-self flex-end). When open, ul appears below toggle as a full-width column of stacked links. That's clean! Links stack vertically, full width. 

On desktop:

```css
@media (min-width: 768px) {
  nav {
    flex-direction: row;
  }
  #menu-toggle {
    display: none;
  }
  #primary-nav {
    display: flex;
    flex-direction: row;
    width: auto;
  }
}
```

On desktop: nav is flex row. Toggle hidden. ul shows as flex row (links horizontal). 

But wait, there's an issue with the header layout. If header is flex-direction: column, and nav contains toggle + ul, that works. But let me reconsider: do we want the site name to be a link and nav separate. Yes.

Let me reconsider the header structure. The requirement: `<header>` containing a site-name link and a `<nav aria-label="Main">`. So both are children of header. Layout between them is up to me.

Let me use:
```css
.site-header {
  display: flex;
  flex-direction: column;
  gap: 1rem;
  ...
}
```

Hmm, but that stacks site name and nav vertically even on desktop. That's fine actually — it's a common header. But maybe nicer to have them on same row on desktop. But requirement doesn't mandate that. Let me keep it clean and simple: column layout. Actually, let me reconsider.

Actually, to make it look like a proper header on desktop, I'd want site name left and nav right on the same row. But the requirement only says nav links on a single horizontal row on desktop. It doesn't say site name must be on the same row as nav. But typically yes.

Let me use a layout where:
- Header is flex, direction column on mobile, but on desktop... hmm.

Let me just use flex-direction: column always for the header, with site-name and nav. This is clean and works. On desktop the nav becomes a horizontal row. The site name sits above. That's acceptable and looks fine.

Actually, I realize there might be a cleaner approach that keeps site-name and nav on the same row on desktop. Let me use:

```css
.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 1rem;
}
```

And nav:
```css
nav {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}
```

On mobile, nav contains toggle + hidden ul. So nav shows just the toggle. site-name and toggle on same row, space-between. When toggle clicked, ul opens. But ul is inside nav which is a flex row — ul would extend to the right of toggle, as a vertical column. This could overflow narrow screens.

To handle overflow, I could make the ul position absolutely as a dropdown. But that adds complexity.

Alternatively, put the toggle and ul such that ul drops below. Hmm.

I think the column approach for the header is simplest and cleanest. Let me go with header flex-direction column. But then on desktop, site name is above nav, which is a horizontal row. That's totally fine visually. Let me verify it meets "the 4 links are visible on a single horizontal row" — yes, nav is flex row on desktop.

Wait, but actually there's a subtlety: with header flex-direction column, the site name and nav stack. On desktop the nav is a horizontal row of links. Site name above-left. That's clean.

Hmm, but I slightly prefer same-row on desktop. Let me reconsider with flex-wrap and absolute positioning for mobile menu.

Actually, let me reconsider the whole thing. The cleanest accessible pattern:

Header (position relative):
- site-name (left)
- nav (right): toggle button + ul

On mobile (<=767):
- toggle visible
- ul hidden by default; when open, shown as a stacked vertical list. To place it nicely, I can make ul position: absolute, full width dropdown below the header. Or I can use flex-wrap to wrap.

On desktop (>=768):
- toggle hidden
- ul shown as horizontal row.

Let me use the flex-wrap approach where when the menu opens, the ul naturally flows to a new line. But flex flow with a nav containing both toggle and ul...

OK here's a clean trick. Let me NOT wrap toggle and ul inside a flex nav on mobile. Instead:

Header: flex, direction column, wrap is off. 
Row 1: site-name (with margin-left auto to push nav to right? no).

Ugh. Let me just go with the column layout. It's the simplest and fully meets requirements. Let me finalize.

Actually, you know what, let me reconsider. I want it to look professional. Let me do this:

```css
.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 1rem 1.5rem;
  background: var(--header-bg);
  color: var(--header-fg);
}

/* On mobile, we want nav items to stack under. Let me handle with the nav being a column when open... */
```

Hmm. Let me think about using `flex-wrap` and making the toggle + ul as separate flow.

New idea: Put the toggle and the `<ul>` such that the `<ul>` is a block-level element that takes full width when open, and the toggle sits above it. On mobile, wrap the toggle+ul in a structure so ul drops below.

Actually, the nav itself: on mobile, let me make nav `display: block` (or flex column). Let me do:

```css
nav {
  display: flex;
  align-items: center;
}
```

Wait, if nav is inline with site-name (space-between) and I want the open menu to drop below the whole header, I'd need the ul to be outside the nav's flex context or the nav to wrap.

I think the robust, clean solution is:

Header: `display: flex; flex-direction: column;` — two rows: site name row, nav row.

Wait no. Let me reconsider once more and just commit. I'll make:

- `.site-header`: flex, column direction, gap. Contains `.site-name` and `nav`.

Hold on, if header is column direction, then within the "nav row" we have toggle (left or right) and ul. Let me put toggle on the right using justify-content space-between within nav, and ul is display:none until open.

Let me write:

```css
.site-header {
  display: flex;
  flex-direction: column;
  gap: 1rem;
  padding: 1rem 1.5rem;
  background: var(--header-bg);
  color: var(--header-fg);
}

.site-name {
  color: var(--header-fg);
  font-size: 1.35rem;
  font-weight: 700;
  text-decoration: none;
  align-self: flex-start;
}

nav {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
}

#menu-toggle {
  display: block;
  ...
}

#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: none;
  flex-direction: column;
  gap: 0.25rem;
  width: 100%;
}

#primary-nav.is-open {
  display: flex;
}
```

Wait, there's a problem. If nav is `justify-content: space-between` and contains a toggle and a hidden ul, then when ul is hidden, nav shows just the toggle pushed to the right. Good. When ul is open, ul is display:flex column width 100%. But now nav has toggle (right) and ul (full width below). With space-between and ul being width 100%, the layout gets weird because ul takes full width.

Let me reconsider. On mobile, the toggle should be at top-right, and the open menu should appear below, full width. So the nav should be a column on mobile:

```css
nav {
  display: flex;
  flex-direction: column;
  width: 100%;
}
#menu-toggle {
  align-self: flex-end;  /* right side */
}
#primary-nav {
  width: 100%;
}
```

On mobile: nav is a column. Toggle on top-right. ul below, full width, hidden until open. When open, ul shows as full-width column of links stacked vertically. 

On desktop:
```css
@media (min-width: 768px) {
  nav {
    flex-direction: row;
    width: auto;
    align-items: center;
  }
  #menu-toggle {
    display: none;
  }
  #primary-nav {
    display: flex;
    flex-direction: row;
    width: auto;
  }
  #primary-nav.is-open {
    flex-direction: row;
  }
}
```

On desktop: nav is a row, toggle hidden, ul is a row of links. 

But there's still the header layout question: site name is in the header's column, then nav below. On desktop, site name is on its own row above the nav row. That's acceptable but let me consider making them on the same row on desktop for a nicer look.

To get site name and nav on the same row on desktop, I'd need the header to be a row on desktop. But on mobile I want them stacked (or at least the menu to drop below). Hmm.

Actually, let me reconsider using header `flex-direction: row` on both, with `flex-wrap: wrap`, and handle mobile menu drop via the nav structure.

Let me try: Header is flex row, space-between, wrap. On mobile, site name takes left, nav takes right but with the toggle and ul. The issue is making ul drop below on open.

Alternative clean approach: Use `flex-wrap: wrap` on header. Site name is `flex: 0 0 auto`. Nav is `flex: 1 1 100%` on mobile (takes full width, wraps to next line), and `flex: 0 0 auto` on desktop. Wait, that would put nav below site name always on mobile. Hmm, but I want toggle on the right of site name maybe.

This is getting complicated. Let me simplify and just accept the column header (site name above nav). It's clean, accessible, and meets all requirements. Many real sites do this.

Actually, wait. Let me reconsider — I think a nicer and still-simple approach: header flex row, and the nav contains the toggle and ul, and when open the ul is absolutely positioned as a dropdown. Absolute positioning avoids all the flex flow issues. Let me do that:

```css
.site-header {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 1rem 1.5rem;
  background: var(--header-bg);
  color: var(--header-fg);
}

nav {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

#menu-toggle {
  display: block;
  ...
}

#primary-nav {
  position: absolute;
  top: 100%;
  right: 0;
  list-style: none;
  margin: 0.5rem 0;
  padding: 0.5rem;
  background: var(--header-bg);
  display: none;
  flex-direction: column;
  min-width: 12rem;
  border-radius: 6px;
}
#primary-nav.is-open {
  display: flex;
}
#primary-nav a {
  display: block;
  padding: 0.5rem 0.75rem;
  color: var(--link-color);
  border-radius: 6px;
}
```

On mobile, ul is absolutely positioned as a dropdown below the toggle, with links stacked vertically. This is clean and doesn't disrupt layout.

On desktop:
```css
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }
  #primary-nav {
    position: static;
    display: flex;
    flex-direction: row;
    min-width: auto;
    background: transparent;
    margin: 0;
    padding: 0;
  }
  #primary-nav a {
    padding: 0.5rem 0.5rem;
  }
}
```

On desktop, ul is static (part of flex flow), shown as a horizontal row, toggle hidden. 

This absolute positioning approach is clean. But absolute positioning dropdown has a concern: it's positioned relative to the header (position: relative). Good. The dropdown appears below the toggle on the right side. Links stack vertically. 

But one concern: the dropdown background matches header so it blends. That's fine.

Hmm, but is there a concern that the dropdown content is visually separated from the toggle? For accessibility it's fine since aria-controls links them. Visually a dropdown under the toggle is standard.

Actually, I realize there could be a subtle issue: on mobile, when the menu is closed, the ul is display:none (absolutely positioned but hidden). Good. When open, display:flex. Good.

I think either the column-header approach or the absolute-dropdown approach works. The absolute dropdown is more "header-like" and keeps site name and nav on the same row. Let me go with the absolute dropdown approach for a cleaner desktop look.

But wait — with site name and nav on the same row (space-between), on mobile the toggle is on the right and dropdown appears below it. Good.

Let me also make sure the header has enough height so the dropdown doesn't overlap main content. The dropdown is out of flow, so it might overlap the main content. I should add bottom padding to header or margin to main. Let me add some bottom padding to header so when dropdown opens it doesn't overlap too much. Actually the dropdown will overlap the main content below. To avoid visual overlap, I can add padding-bottom to the header. But it will still overlap the main content area. That's typical for dropdowns (they overlay). It's fine. But let me add a box-shadow to the dropdown for clarity and maybe a slight margin so it visually lifts above content.

Let me add:
```css
#primary-nav {
  box-shadow: 0 4px 12px rgba(0,0,0,0.25);
}
```

That gives it a floating look.

OK let me also reconsider: requirement 3 says "Clicking the toggle opens the list (aria-expanded="true", links visible and stacked vertically)". Absolute dropdown with flex-direction column = stacked vertically. Good.

Now let me reconsider the focus/keyboard. Escape closes and focuses toggle. Good. Also maybe clicking outside closes? Not required. I'll add click-outside-to-close for better UX? It's optional and adds complexity/risk. Let me keep it minimal but maybe add clicking a link to close (helpful). Actually, let me add: clicking a link closes the mobile menu. That's nice UX and harmless.

Hmm, but on desktop clicking links should just navigate (menu always open). The click handler closing the menu on desktop: menu is always open on desktop, closing it sets display:none which would hide links on desktop → bad. So I must not hide on desktop. Let me guard: only close if the toggle is visible (mobile). I can check `window.innerWidth < 768` or check if toggle is display. Let me check the toggle's visibility via `getComputedStyle`. Simpler: check `window.innerWidth < 768`.

Actually, to keep it simple and avoid bugs, let me NOT add the click-to-close-on-link feature, OR add it guarded. Let me add it guarded by checking toggle visibility:

```js
nav.addEventListener('click', function (e) {
  var link = e.target.closest('a');
  if (!link) return;
  var toggleStyle = getComputedStyle(toggle);
  if (toggleStyle.display !== 'none') {
    setMenu(false);
  }
});
```

On desktop, toggle display is 'none', so we don't close. Good.

Hmm, but there's subtlety: at exactly 768px, toggle is display none. Below 768, toggle visible. Good.

Let me include this. Actually, let me reconsider whether to include it at all. It's an enhancement that improves UX. It doesn't violate any requirement. I'll include it but keep it simple.

Actually, let me reconsider — the task says nothing about closing on link click. Adding it is fine but introduces a small risk. I'll include it since it's beneficial and safe.

Now let me finalize color choices for contrast.

Header background: #2b2d42. Let me compute contrast with white #ffffff.
Relative luminance: 
- #ffffff: L = 1.0
- #2b2d42: RGB = (43, 45, 66). 
  - R: 43/255 = 0.1686 → linear: ((0.1686+0.055)/1.055)^2.4 = (0.2129/... let me compute: 0.1686 → sRGB to linear. 
    c = 0.1686; if c <= 0.03928 → c/12.92 else ((c+0.055)/1.055)^2.4.
    (0.1686+0.055)/1.055 = 0.2236/1.055... wait 0.1686+0.055 = 0.2236; /1.055 = 0.2119; ^2.4: ln(0.2119) = -1.551; *2.4 = -3.722; e^-3.722 = 0.0242.
  - G: 45/255 = 0.1765; (0.1765+0.055)/1.055 = 0.2315/1.055 = 0.2194; ^2.4: ln(0.2194)=-1.516; *2.4=-3.639; e^-3.639=0.0263.
  - B: 66/255 = 0.2588; (0.2588+0.055)/1.055 = 0.3138/1.055 = 0.2974; ^2.4: ln(0.2974) = -1.213; *2.4 = -2.911; e^-2.911 = 0.0545.
  - L = 0.2126*0.0242 + 0.7152*0.0263 + 0.0722*0.0545 = 0.005145 + 0.018810 + 0.003935 = 0.02789.
- Contrast = (1.0 + 0.05)/(0.02789 + 0.05) = 1.05/0.07789 = 13.48. 

White on #2b2d42 = ~13.5:1. Way above 4.5. 

Body text: I set body color #1a1a2e on white background. #1a1a2e is very dark. Contrast on white: 
- #1a1a2e: RGB (26,26,46). L: 
  - 26/255 = 0.102; (0.102+0.055)/1.055 = 0.1488; ^2.4: ln(0.1488)=-1.905;*2.4=-4.572;e^-4.572=0.01034. Both R and G same = 0.01034.
  - 46/255=0.1804; (0.1804+0.055)/1.055=0.2231;/1.055... 0.2354/1.055=0.2231;^2.4: ln(0.2231)=-1.501;*2.4=-3.602;e^-3.602=0.0273.
  - L = 0.2126*0.01034 + 0.7152*0.01034 + 0.0722*0.0273 = 0.002198 + 0.007395 + 0.001971 = 0.011564.
  - Contrast on white = (1.05)/(0.011564+0.05) = 1.05/0.061564 = 17.05. 

Dark navy text on white = ~17:1. 

Focus color #f9c74f (gold) on header bg #2b2d42:
- #f9c74f: RGB (249,199,79). 
  - 249/255=0.9765; (0.9765+0.055)/1.055=0.9777;^2.4: ln(0.9777)=-0.02256;*2.4=-0.0541;e^-0.0541=0.9473.
  - 199/255=0.7804; (0.7804+0.055)/1.055=0.7918;^2.4: ln(0.7918)=-0.2336;*2.4=-0.5607;e^-0.5607=0.5706.
  - 79/255=0.3098;(0.3098+0.055)/1.055=0.3458;^2.4: ln(0.3458)=-1.062;*2.4=-2.549;e^-2.549=0.0782.
  - L = 0.2126*0.9473 + 0.7152*0.5706 + 0.0722*0.0782 = 0.2014 + 0.4081 + 0.005646 = 0.6152.
  - Contrast vs #2b2d42 (L=0.02789): (0.6152+0.05)/(0.02789+0.05) = 0.6652/0.07789 = 8.54. 

Gold on header bg = 8.5:1. Good for focus ring (needs 3:1 against adjacent). 

Focus ring on links: links have white text; the outline is gold. Against the link hover bg (#3d4057) or header bg (#2b2d42), gold has good contrast. Good.

Now the toggle button: background #495057 (a medium gray-blue), text white. Contrast white on #495057:
- #495057: RGB (73,80,87). 
  - 73/255=0.2863;(0.2863+0.055)/1.055=0.3235;^2.4: ln(0.3235)=-1.129;*2.4=-2.710;e^-2.710=0.0666.
  - 80/255=0.3137;(0.3137+0.055)/1.055=0.3495;^2.4: ln(0.3495)=-1.051;*2.4=-2.522;e^-2.522=0.0802.
  - 87/255=0.3412;(0.3412+0.055)/1.055=0.3755;^2.4: ln(0.3755)=-0.9795;*2.4=-2.351;e^-2.351=0.0953.
  - L = 0.2126*0.0666 + 0.7152*0.0802 + 0.0722*0.0953 = 0.01416 + 0.05736 + 0.006881 = 0.0784.
  - Contrast white on #495057 = 1.05/(0.0784+0.05) = 1.05/0.1284 = 8.18. 

White on #495057 = 8.18:1. Good.

Toggle hover background #5c636a: lighter, white on it slightly lower contrast but still fine (~7:1).

Now, the button when open — should I change its appearance to indicate state? Not required. I could add a class. Optional. I'll leave the button styling constant. But maybe add a subtle change when expanded for better UX (e.g., different background). Not required; I'll keep simple. Actually, let me add a small visual cue: when aria-expanded true, maybe underline or different bg. Let me add a hover-like bg when expanded. Minor. I'll add:

```css
#menu-toggle[aria-expanded="true"] {
  background-color: #5c636a;
}
```

Fine.

Now let me also ensure the `<a>` links have visible focus. Good.

Let me also add `:focus-visible` for site-name. Good.

Let me reconsider requirement 6: "No WCAG 2 A/AA accessibility violations (colour contrast included)." Let me double check all text:
- Site name: white on header bg. Good.
- Nav links: white on header bg (when closed dropdown is over header bg; when open, links on dropdown which is header bg). Good. Hover bg #3d4057, white text, contrast good.
- Toggle: white on #495057. Good.
- Body h1: dark navy on white. Good.

Also need a language attribute — `<html lang="en">` present. Good. Title present. Good.

Viewport meta present. Good.

I should also make sure the toggle has a clear focus outline and that there's a skip... no skip nav required.

Also, aria-label="Main" on nav. Good. Button accessible name "Menu" from text content. Good. aria-controls and aria-expanded on button. Good.

One more: the button's aria-expanded initial state "false". Good. And ul initially display:none. Good.

Let me also consider: should I include `aria-haspopup`? For a toggle controlling a nav list, some recommend `aria-haspopup="true"` but it's optional and not required. I'll leave it out to match spec exactly. Actually, adding aria-haspopup might be slightly misleading since it's not a menu widget. I'll leave it out.

Now, let me also handle the case: on desktop, the toggle is display:none. The Escape handler checks aria-expanded. On desktop the menu is always "open" (links visible) but aria-expanded might still be "false" (since we never toggled it). If user presses Escape on desktop, our handler checks aria-expanded === 'true'; if it's false, does nothing. That's fine — we don't want to hide the desktop menu anyway. Good, no bug.

But wait, is there a scenario where aria-expanded is true on desktop and Escape does something bad? On desktop, if user opened on mobile then resized to desktop, aria-expanded could be true. Pressing Escape would call setMenu(false) → sets aria-expanded false and removes is-open. On desktop, is-open removal: the media query sets `#primary-nav { display: flex }` regardless of is-open, but also `#primary-nav.is-open { flex-direction: row }` — without is-open, does the ul remain flex row? Let me check: base has `#primary-nav { display: none; flex-direction: column }`. Media query `min-width:768px` sets `#primary-nav { display: flex; flex-direction: row }`. So on desktop, without is-open, ul is display:flex flex-direction row (from the general media query rule). With is-open, `#primary-nav.is-open { flex-direction: row }` keeps it row. So either way row on desktop. Good. So setMenu(false) on desktop: aria-expanded false, is-open removed, but ul still display flex row on desktop. So links remain visible. 

But now aria-expanded is false while links are visible on desktop. Is that a problem? For a11y, aria-expanded should reflect actual state. On desktop, there's no toggle to expand, so aria-expanded state is somewhat moot. But it'd be more correct to set it to true when the desktop nav is shown. Hmm. This is an edge case (resize after mobile open). 

To be safe and correct, let me

Time is up. Stop thinking and write the final answer now.