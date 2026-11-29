Let me build a complete, accessible, responsive site header using plain HTML, CSS, and JavaScript.

Let me think through the requirements carefully:

1. A `<header>` containing a site-name link and a `<nav aria-label="Main">`.
2. Inside the nav: a `<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">` whose accessible name is "Menu", and a `<ul id="primary-nav">` with exactly 4 links: Home (`#home`), About (`#about`), Pricing (`#pricing`), Contact (`#contact`).
3. Viewport width up to 767px: toggle visible, list hidden until toggle clicked. Clicking opens the list (`aria-expanded="true"`, links visible and stacked vertically); clicking again closes it. Escape while open closes it and moves focus back to toggle.
4. Viewport width 768px+ : toggle not visible, 4 links visible on single horizontal row.
5. Page has `<main>` with `<h1>`.
6. No WCAG 2 A/AA accessibility violations (colour contrast included).

Let me design this.

For accessibility:
- The toggle button has accessible name "Menu". I'll use `aria-label="Menu"` or put text "Menu" inside the button. Let me use text content "Menu" with maybe an icon. Actually, let me just use text "Menu" for simplicity, or use aria-label. I'll use both text and aria-label to be safe. Actually, if I put "Menu" text inside, that's the accessible name. Let me use aria-label="Menu" to be explicit and also include a hamburger icon with aria-hidden.

Actually, let me keep it simple and robust: button contains text "Menu" and a hamburger icon (span with aria-hidden="true"). The accessible name will be "Menu".

- aria-controls="primary-nav" points to the ul.
- aria-expanded toggles.

For the color contrast, I need to ensure good contrast ratios (4.5:1 for normal text, 3:1 for large text and UI components).

Let me pick colors:
- Header background: dark navy (#1a202c or similar)
- Text: light (#f7fafc) - high contrast

Let me use:
- Header background: #1f2937 (dark gray)
- Text color: #f9fafb (near white) - contrast ratio is very high
- Link color: when on dark bg, use a light color like #93c5fd (light blue) which has good contrast on dark.

Let me verify contrast. #1f2937 background with #f9fafb text: 
- #1f2937 = rgb(31, 41, 55)
- #f9fafb = rgb(249, 250, 251)
Luminance of background: 
Relative luminance formula:
For each channel, divide by 255, if <= 0.03928, result = c/16.0226, else ((c+0.055)/1.055)^2.4.

Background (31,41,55):
R: 31/255 = 0.1216 -> (0.1216+0.055)/1.055 = 0.1674 -> 0.1674^2.4. Let me compute. 0.1674^2.4. ln(0.1674) = -1.787, *2.4 = -4.289, exp = 0.0137.
G: 41/255 = 0.1608 -> (0.1608+0.055)/1.055 = 0.2045 -> 0.2045^2.4. ln(0.2045)=-1.587,*2.4=-3.809,exp=0.0222.
B: 55/255 = 0.2157 -> (0.2157+0.055)/1.055 = 0.2566 -> 0.2566^2.4. ln(0.2566)=-1.360,*2.4=-3.265,exp=0.0382.
L_bg = 0.2126*0.0137 + 0.7152*0.0222 + 0.0722*0.0382 = 0.00291 + 0.01588 + 0.00276 = 0.02155.

Text (249,250,251):
R: 249/255=0.9765 -> (0.9765+0.055)/1.055=0.9777 -> 0.9777^2.4 ≈ 0.944. Actually let me compute: ln(0.9777)=-0.02255,*2.4=-0.0541,exp=0.9473.
G: 250/255=0.9804 -> (0.9804+0.055)/1.055=0.9814 -> ln=-0.01877,*2.4=-0.04505,exp=0.9560.
B: 251/255=0.9843 -> (0.9843+0.055)/1.055=0.9851 -> ln=-0.01502,*2.4=-0.03605,exp=0.9646.
L_text = 0.2126*0.9473 + 0.7152*0.9560 + 0.0722*0.9646 = 0.2014 + 0.6837 + 0.06966 = 0.9548.

Contrast = (0.9548+0.05)/(0.02155+0.05) = 1.0048/0.07155 = 14.04. 

That's excellent contrast.

For links on dark bg, let me use a light blue. Let me pick #7dd3fc or #93c5fd.
#93c5fd = rgb(147,197,253):
R: 147/255=0.5765 -> (0.5765+0.055)/1.055=0.5986 -> 0.5986^2.4. ln(0.5986)=-0.5132,*2.4=-1.232,exp=0.2918.
G: 197/255=0.7725 -> (0.7725+0.055)/1.055=0.7844 -> ln=-0.2429,*2.4=-0.5830,exp=0.5584.
B: 253/255=0.9922 -> (0.9922+0.055)/1.055=0.9926 -> ln=-0.007412,*2.4=-0.01779,exp=0.9824.
L = 0.2126*0.2918 + 0.7152*0.5584 + 0.0722*0.9824 = 0.06204 + 0.3993 + 0.07093 = 0.5323.
Contrast with bg 0.02155: (0.5323+0.05)/(0.02155+0.05) = 0.5823/0.07155 = 8.14. 

Good, above 4.5.

For hover state, maybe brighter.

Now let me think about the focus ring for accessibility. I need a visible focus indicator. Let me use outline with a good contrast color, e.g., outline: 3px solid #fbbf24 (amber) or white.

Now the layout:

Header:
- display: flex, align-items: center, justify-content: space-between
- site-name link on left
- nav on right

Nav:
- contains toggle button and ul

At 768px+:
- toggle: display none
- ul: display flex, row, visible

Up to 767px:
- toggle: display block (visible)
- ul: hidden (display none) by default
- when [aria-expanded="true"], ul: display block, flex-direction column, links stacked

Wait, but requirement 4 says at 768px+ the toggle is not visible and links on single horizontal row. Requirement 3 says up to 767px toggle visible and list hidden until clicked.

I'll use CSS media queries to control visibility based on width, and JS to control the toggle behavior.

Important consideration: The toggle behavior should be based on viewport. When resizing past 768px, we should reset to the desktop state (toggle hidden, links visible, aria-expanded false). And when resizing below 768px, reset to mobile state (toggle visible, links hidden). I should handle resize to keep state consistent.

Let me structure the CSS:

```css
/* Base/reset */
* { box-sizing: border-box; }

:root {
  --header-bg: #1f2937;
  --header-text: #f9fafb;
  --link-color: #93c5fd;
  --link-hover: #bfdbfe;
  --focus-ring: #fbbf24;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  color: #111827;
  background: #ffffff;
}

header.site-header {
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
.site-name:hover, .site-name:focus { color: var(--link-hover); }

nav { display: flex; align-items: center; gap: 1rem; }

#menu-toggle {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.5rem 0.75rem;
  background: transparent;
  color: var(--header-text);
  border: 2px solid transparent;
  border-radius: 0.375rem;
  cursor: pointer;
  font-size: 1rem;
}

/* hamburger icon lines */
#menu-toggle .bar { ... }

ul#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  gap: 1rem;
}

ul#primary-nav a {
  color: var(--link-color);
  text-decoration: none;
  padding: 0.5rem 0.25rem;
  display: block;
}
ul#primary-nav a:hover, ul#primary-nav a:focus { color: var(--link-hover); text-decoration: underline; }

/* Focus ring */
a:focus-visible, button:focus-visible {
  outline: 3px solid var(--focus-ring);
  outline-offset: 2px;
}
```

Now the responsive behavior. Let me think about how to hide/show.

At base (mobile first? or desktop first?). Let me do mobile first approach:

Base (mobile, up to 767px):
- #menu-toggle: display inline-flex
- ul#primary-nav: display none (hidden until toggle)
- When #primary-nav[data-open="true"] or when aria-expanded true, show it.

Actually, I control visibility via JS setting aria-expanded and toggling a class. Let me use a class on the nav or on the ul.

Hmm, but I want to be careful: the requirement says "the list is hidden until the toggle is clicked" on mobile. On desktop, "the 4 links are visible on a single horizontal row" and toggle not visible.

Let me handle it with media queries primarily, and JS just toggles the mobile open state.

Base styles (mobile):
```css
#menu-toggle { display: inline-flex; }
ul#primary-nav { display: none; }
ul#primary-nav.is-open { display: flex; flex-direction: column; }
```

Wait, but on mobile when closed, display none. When open, flex column. Good.

Desktop media query:
```css
@media (min-width: 768px) {
  #menu-toggle { display: none !important; }
  ul#primary-nav { display: flex !important; }
  ul#primary-nav.is-open { } /* keep row */
}
```

Hmm, but the JS toggles is-open. On desktop we always want it visible as a row. Let me make the base ul always flex row, and when closed on mobile, display none.

Let me reconsider. Let me define:

Base (mobile):
```css
#menu-toggle { display: inline-flex; }
ul#primary-nav {
  display: none;
  flex-direction: column;
  width: 100%;
}
ul#primary-nav.is-open { display: flex; }
```

So on mobile: hidden by default, shown as column when is-open.

Desktop:
```css
@media (min-width: 768px) {
  #menu-toggle { display: none; }
  ul#primary-nav {
    display: flex !important;
    flex-direction: row;
    width: auto;
  }
  ul#primary-nav.is-open { } /* still row */
}
```

This works. On desktop, the ul is always flex row regardless of is-open. The toggle is hidden.

But wait, there's a subtlety. When JS sets is-open on desktop, it doesn't matter. But I should reset is-open when resizing to desktop to avoid confusion. Actually since desktop always shows flex row, is-open state is irrelevant visually. But for cleanliness, on resize to desktop I'll remove is-open and set aria-expanded false.

Now, the flex layout of the header: On mobile, when the menu is open, the ul takes full width. The header is display flex with justify-content space-between. When the ul opens with width 100%, it might push things around. Let me think.

Actually, on mobile, I might want the nav to be a block so the menu drops below. Let me restructure.

Option: header is flex. On mobile, the nav contains toggle and ul. When ul is open, it should stack below. 

Hmm, let me think about the structure. If header is `display:flex; justify-content:space-between`, the site-name and nav are on same row. The nav has toggle + ul in a flex row. When ul opens on mobile, if ul is width 100% it would overflow.

Better approach for mobile: Make the nav itself a flex column when the menu is open, or make the ul a block that appears below the toggle.

Let me make the header a flex row on desktop and handle mobile differently.

Actually, simplest: 
- header: display flex, align-items center, justify-content space-between.
- On mobile, when menu open, I want toggle and the menu list to stack vertically. 

Let me make `nav` a flex container with flex-direction: row by default. When menu is open on mobile, set nav flex-direction to column so toggle is on top and ul below. But on desktop nav should be row.

Hmm, this is getting complicated. Let me simplify by making the ul a full-width block that appears below everything on mobile.

Alternative clean approach: 
- header: flex row, space-between.
- nav: flex row, align-items center, gap.
- On mobile: toggle is visible, ul is hidden. When open, ul displays as block (not flex) full width, appearing below the nav row? No, it's inside nav which is inline-flex...

Let me reconsider the whole structure. I think the cleanest is:

header (flex, space-between)
  a.site-name
  nav (contains toggle + ul)

For mobile, I want:
Row 1: site-name ... toggle (right aligned)
Row 2 (when open): full-width list of links

For this, I can make the `nav` a flex column when open on mobile. Let me do:

```css
nav {
  display: flex;
  align-items: center;
  gap: 1rem;
}

@media (max-width: 767px) {
  nav.menu-open {
    flex-direction: column;
    align-items: stretch;
    width: 100%;
  }
  nav.menu-open #primary-nav {
    display: flex;
    flex-direction: column;
    width: 100%;
    margin-top: 0.5rem;
  }
  #primary-nav { display: none; }
  #menu-toggle { display: inline-flex; }
}
```

Hmm wait, but if nav becomes flex column and full width, then the header's space-between layout... The site-name stays on the left of the nav area. Let me think.

Actually, let me reconsider. Let me make the header itself stack on mobile.

Let me use this approach:
- header: display flex; align-items: center; justify-content: space-between.
- On desktop (768+): nav is flex row.
- On mobile: I'll make header a flex column when menu is open? No.

Let me just go with: nav contains toggle and ul. On mobile the ul is hidden (display:none) and shown as a full-width column below the toggle when open. To get the ul below the toggle, since nav is a flex row, when ul opens I set nav to flex-direction column.

Let me write it carefully:

```css
header.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  ...
}

nav {
  display: flex;
  align-items: center;
  gap: 1rem;
}

ul#primary-nav {
  display: flex;
  flex-direction: row;
  align-items: center;
  gap: 1rem;
  margin: 0;
  padding: 0;
  list-style: none;
}
```

Base (mobile):
```css
#menu-toggle { display: inline-flex; }
ul#primary-nav { display: none; }

/* when open on mobile, show as column full width */
nav.is-open {
  flex-direction: column;
  align-items: stretch;
}
nav.is-open #primary-nav {
  display: flex;
  flex-direction: column;
  width: 100%;
}
```

Wait, but nav.is-open should only apply on mobile. Since on desktop the toggle is hidden and we reset, nav won't have is-open on desktop. But to be safe, let me scope the open styles within the mobile media query.

Let me restructure with media queries for clarity:

```css
/* ---------- Mobile first (up to 767px) ---------- */
#menu-toggle {
  display: inline-flex;
}

ul#primary-nav {
  display: none;
  flex-direction: column;
  width: 100%;
  gap: 0.25rem;
}

ul#primary-nav.is-open {
  display: flex;
}

/* ---------- Desktop (768px and wider) ---------- */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  ul#primary-nav {
    display: flex !important;
    flex-direction: row;
    width: auto;
  }
}
```

This is clean. On mobile, ul is display:none unless is-open. When is-open, display:flex column. On desktop, always flex row, toggle hidden.

Now the header layout on mobile when menu opens: The ul is inside nav which is inside header (flex row, space-between). When ul becomes display:flex width 100%, it will sit in the nav's flex item space. Since nav is a flex item in header with justify-content space-between, and nav has toggle + ul...

Hmm, on mobile the nav contains the toggle (visible) and ul (hidden by default, so nav effectively just has the toggle when closed). When ul opens, it's a flex item in nav. nav is a flex row. So toggle and ul would be side by side, which is wrong for mobile (we want ul below toggle).

So I do need to change nav's flex-direction to column when open on mobile. Let me add:

```css
@media (max-width: 767px) {
  nav.is-open {
    flex-direction: column;
    align-items: stretch;
    width: 100%;
  }
}
```

And JS adds/removes `is-open` class on nav. But I'm also using is-open on the ul for display. Let me reconcile.

Let me use a single class approach. I'll add `is-open` to the `nav` element to indicate the menu is open. Then:

```css
ul#primary-nav {
  display: none;
  flex-direction: column;
  width: 100%;
}

nav.is-open ul#primary-nav {
  display: flex;
}

@media (max-width: 767px) {
  nav.is-open {
    flex-direction: column;
    align-items: stretch;
    width: 100%;
  }
}

@media (min-width: 768px) {
  #menu-toggle { display: none; }
  ul#primary-nav {
    display: flex !important;
    flex-direction: row;
    width: auto;
  }
}
```

Wait, but the desktop rule `display: flex !important` overrides the `nav.is-open ul#primary-nav { display: flex }`. That's fine since desktop is always flex.

But there's a conflict: on mobile, `ul#primary-nav { display: none }` and `nav.is-open ul#primary-nav { display: flex }`. The latter has higher specificity? Both are specificity (0,1,1) roughly. `ul#primary-nav` is (0,1,0)... wait. `ul#primary-nav` = one id + one element = (0,1,0)? No. ID counts as 0,1,0 (one ID). Element is (0,0,1). So `ul#primary-nav` = (0,1,1)? No wait.

Specificity: 
- `ul#primary-nav`: 1 ID (the #primary-nav) + 1 element (ul) = (0,1,1)? No. Let me recount. Specificity is (a, b, c) where a = IDs, b = classes/attributes/pseudo-classes, c = elements/pseudo-elements.
- `ul#primary-nav`: a=1 (id primary-nav), b=0, c=1 (ul). So (1,0,1).
- `nav.is-open ul#primary-nav`: a=2 (nav has no id... wait nav is element, is-open is class). Let me recompute. `nav.is-open ul#primary-nav`: 
  - `nav` element: c+1
  - `.is-open` class: b+1
  - `ul` element: c+1
  - `#primary-nav` id: a+1
  - So (1,1,2).
- `nav.is-open ul#primary-nav` = (1,1,2) vs `ul#primary-nav` = (1,0,1). (1,1,2) > (1,0,1). Good, the nested selector wins. 

Actually wait, I need to double check `ul#primary-nav` specificity. `ul` is an element (c), `#primary-nav` is an id (a). So (1,0,1). And `nav.is-open ul#primary-nav` is (1,1,2). Yes (1,1,2) > (1,0,1). Good.

But actually, to be safe and clear, let me just use the is-open class on the ul directly and also handle nav flex direction. Let me simplify by putting is-open on both or just being careful.

Let me reconsider — maybe simpler to put `is-open` only on the ul, and handle the nav column layout via a different mechanism.

Actually, the cleanest: Let me not make nav a column. Instead, let me restructure so the ul, when open on mobile, appears as a full-width block below the toggle.

Idea: Make the header a flex column on mobile when menu open. But the site-name and toggle are on the top row.

Hmm, let me think about what looks good. Typical mobile header:
```
[Site Name]                    [Menu button]
[ Home ]
[ About ]
[ Pricing ]
[ Contact ]
```

So when menu opens, links stack below. The site name stays top-left, menu button top-right, and links below in a column full width.

For this layout, I can make the header a flex column when open:
- Row 1: site-name + toggle (flex row, space-between)
- Row 2: links (flex column, full width)

So header becomes flex-direction: column when menu is open on mobile.

Let me do:
```css
header.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

@media (max-width: 767px) {
  header.site-header.menu-open {
    flex-direction: column;
    align-items: stretch;
  }
  header.site-header.menu-open .site-name {
    margin-bottom: 0.5rem;
  }
  header.site-header.menu-open nav {
    align-items: stretch;
  }
}
```

Hmm, this is getting complicated but should work. Let me just put is-open on the header or nav. Let me put it on nav and adjust.

Actually, let me reconsider. I'll keep it simpler. Let me put the `is-open` class on the `nav` element.

Structure:
```html
<header class="site-header">
  <a class="site-name" href="#home">MySite</a>
  <nav aria-label="Main">
    <button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">Menu</button>
    <ul id="primary-nav">
      <li><a href="#home">Home</a></li>
      ...
    </ul>
  </nav>
</header>
```

CSS:
```css
header.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1.25rem;
  background: #1f2937;
  color: #f9fafb;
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
  color: inherit;
  border: 2px solid currentColor;
  border-radius: 0.375rem;
  cursor: pointer;
  font: inherit;
}

ul#primary-nav {
  display: flex;
  flex-direction: row;
  align-items: center;
  gap: 1rem;
  margin: 0;
  padding: 0;
  list-style: none;
}

ul#primary-nav a {
  color: #93c5fd;
  text-decoration: none;
  padding: 0.5rem 0.25rem;
  display: block;
}
ul#primary-nav a:hover, ul#primary-nav a:focus-visible {
  color: #bfdbfe;
  text-decoration: underline;
}

/* ---------- Mobile (up to 767px) ---------- */
@media (max-width: 767px) {
  #menu-toggle {
    display: inline-flex;
  }

  ul#primary-nav {
    display: none;
    flex-direction: column;
    width: 100%;
    align-items: stretch;
    gap: 0.25rem;
    margin-top: 0.5rem;
  }

  nav.is-open ul#primary-nav {
    display: flex;
  }
}

/* ---------- Desktop (768px+) ---------- */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  ul#primary-nav {
    display: flex !important;
    flex-direction: row;
    width: auto;
    align-items: center;
    margin-top: 0;
  }
}
```

Wait, there's an issue. On mobile, the nav is a flex row with toggle + ul. When ul opens (display:flex column, width 100%), it's a flex item in the nav row, so it would appear to the right of the toggle, not below. Because nav is still display:flex row.

So I need nav to become column when open on mobile. Let me add:

```css
@media (max-width: 767px) {
  nav.is-open {
    flex-direction: column;
    align-items: stretch;
    width: 100%;
  }
}
```

Now nav is column: toggle on top, ul below (full width). 

But wait, when nav is column and the header is `justify-content: space-between`, the site-name and nav are flex items. nav now has column direction. The header still places site-name left and nav right-ish. With space-between, site-name at start, nav at end. nav is column with toggle at top and ul below. The ul is full width but it's positioned at the right portion of the header (since nav is a flex item aligned to the end). Hmm, that means the links would be right-aligned area but full width within that area. Since ul is width 100% of nav, and nav is at the right... Actually nav width would be determined by content. Let me set nav width to 100% in the is-open state so it stretches.

Actually with `align-items: stretch` on nav and nav being a flex item in header... the header's cross axis is vertical (row direction). Stretch would stretch nav vertically, not horizontally. To make nav full width horizontally, I need the header to be column direction so nav stretches to full width.

Ugh, this is getting complicated. Let me simplify by making the header a column when the menu is open on mobile.

Let me reconsider the whole mobile layout. When menu is closed on mobile:
```
[Site Name]                    [Menu]
```
header is flex row, space-between.

When menu is open on mobile, I want:
```
[Site Name]                    [Menu]
[ Home ]
[ About ]
[ Pricing ]
[ Contact ]
```

So the header needs to become a column where site-name row is on top and the nav (containing toggle and links) is below, with links stacked.

If header becomes flex column:
- Item 1: site-name (aligns left)
- Item 2: nav (contains toggle + links column)

But then the toggle and site-name wouldn't be on the same row. That changes the closed state too if I toggle the class. But I only add is-open when the menu is open, so closed state uses the default row layout.

Hmm, but if header is column when open, the site-name and toggle are on separate rows. That's acceptable but not the typical look. Actually many mobile menus do exactly this - the menu button stays and the links drop below.

But actually, keeping site-name and toggle on the same row and links below is nicer. Let me think if I can achieve that.

Option A: header row always. nav column when open.
- When nav is column (toggle top, links below full width), and header is space-between row, the nav flex item is at the end (right). With nav width auto, the links (width 100% of nav) would be within the right portion. Not full width across.

To fix: make nav width 100% and header not space-between when open? Or make header column.

Option B: header column when open.
- Cleaner for full-width links but site-name and toggle stack vertically.

I think for simplicity and correctness, let me go with making the links appear below and full-width. Let me use Option A but set nav to width 100% and align-items so it looks fine. Actually, let me reconsider.

Actually, you know what, let me reconsider using a simpler, robust approach. Many implementations just make the nav a block on mobile with the toggle, and the list drops below. Let me make the header a flex row normally, but when the menu is open on mobile, the list is displayed as a full-width block below the toggle by making the nav a column and the header... 

Let me just test mentally with header column approach:

```css
@media (max-width: 767px) {
  header.site-header.is-open {
    flex-direction: column;
    align-items: stretch;
  }
  header.site-header.is-open .site-name {
    margin-bottom: 0.75rem;
  }
  header.site-header.is-open nav {
    align-items: stretch;
  }
  nav.is-open ul#primary-nav {
    display: flex;
    flex-direction: column;
    width: 100%;
  }
  ul#primary-nav { display: none; }
  #menu-toggle { display: inline-flex; }
}
```

Here I put is-open on both header and nav (or just nav). If I put is-open on nav only:
- header stays row, space-between. site-name left, nav right.
- nav is column: toggle at top-right, links below.
- links width 100% of nav. But nav's width is auto (depends on toggle width when closed, but when open it's the links). Actually nav is a flex item; its width is determined by header's layout. In a row with space-between and align-items center, nav width = content width (shrink to content) unless it has flex-grow. So nav width ≈ toggle width when closed. When open, nav content is toggle + links column. nav would grow to fit links (which are width 100% of nav... circular).

This is the problem. Let me just set nav flex: 1 or width 100%.

If header is row and I want links full-width, I need nav to take full remaining width. Let me set:
```css
nav { flex: 1; }  /* nav takes remaining space */
```
But then on desktop, nav flex:1 would push things. Let me scope it.

Hmm, I'm overcomplicating. Let me step back and choose the cleanest solution that satisfies requirements without over-engineering the visual.

The requirements don't specify exact visual layout beyond:
- toggle visible/hidden
- list hidden/shown
- links stacked vertically (mobile) vs single horizontal row (desktop)

So I just need the links to stack vertically on mobile and be horizontal on desktop. The exact positioning (whether full-width or right-aligned) is up to me. Let me make it look reasonable.

Cleanest approach: Make the header a flex column when the menu is open on mobile. This gives full-width links below. Site-name and toggle stack, which is fine.

Actually, let me reconsider — I'll keep site-name and toggle on the same top row and put links below, by making the header a column and having a top row for site-name + toggle.

Hmm, but that requires nesting. Let me not over-engineer.

Decision: I'll make the header flex row normally. On mobile, when open, I'll make the ul a full-width block that appears below the toggle by making nav a flex column and giving nav flex-basis to fill. Let me just use:

```css
@media (max-width: 767px) {
  header.site-header {
    flex-wrap: wrap;
  }
  nav.is-open {
    width: 100%;
    flex-basis: 100%;
    flex-direction: column;
    align-items: stretch;
  }
}
```

Wait, if nav has flex-basis 100% and the header is space-between, then nav takes full width and site-name takes its own width, but space-between would push them apart... with nav at 100% basis, they'd overlap or the site-name would be on its own line due to wrapping.

Let me use flex-wrap: wrap on header. When nav flex-basis 100%, it wraps to its own line below site-name. Then nav is column: toggle (right-aligned within nav? no, nav is full width now). Hmm.

I think the truly cleanest is header column when open. Let me just go with that. The site-name and toggle will stack on mobile when open. It's acceptable and clean.

Wait, actually, let me reconsider once more. Let me keep site-name and toggle on the same row even when open, using this trick:

When open on mobile:
- header: flex column
- The site-name and toggle both need to be in the first "row". 

I could wrap site-name and toggle in a div, but the structure is specified: header contains site-name link and nav. nav contains toggle and ul. So I can't easily add a wrapper without changing structure (which is allowed as long as I keep the required elements). But adding a wrapper div is fine.

Actually, the requirement says: "A `<header>` containing a site-name link and a `<nav aria-label="Main">`." So header contains exactly a site-name link and a nav (at least). I can add a wrapper div if I want, but it's cleaner to not.

Let me just go with header becoming a column when open on mobile. Site-name on top, then nav below with toggle and links. Actually that puts toggle below site-name, not next to it. 

Alternatively, keep header as row always, and on mobile when open make nav a full-width column that wraps below. Let me carefully construct:

```css
header.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
}

@media (max-width: 767px) {
  header.site-header.is-open {
    flex-wrap: wrap;
    align-items: stretch;
  }
  header.site-header.is-open .site-name {
    flex: 0 0 auto;
  }
  header.site-header.is-open nav {
    flex: 1 1 100%;
    display: flex;
    flex-direction: column;
    align-items: stretch;
  }
  header.site-header.is-open #primary-nav {
    display: flex;
  }
}
```

Hmm, `flex: 1 1 100%` with flex-wrap means nav wants 100% basis, so it wraps to next line. Then within nav (column), toggle and links stack. Toggle aligns start (stretch width). Links below full width. This works! And site-name stays on first line, toggle+links on second line.

But wait, when nav wraps to its own line with flex-basis 100%, and site-name is flex 0 0 auto, the site-name is on line 1, nav on line 2. Good. The header justify-content space-between on line 2 with a single item (nav) - nav starts at left. Toggle at left, links below. That's fine.

Actually, let me simplify and just do the column header. It's the most robust. Let me go:

When open on mobile:
```css
header.site-header.is-open {
  flex-direction: column;
  align-items: stretch;
}
```
- site-name first (top)
- nav second (contains toggle + links column)

Toggle at top-left with site-name above. Links below toggle, full width.

This is clean and robust. Let me go with header column approach but I realize the toggle would be below site-name on the left. That's totally fine and common.

Hmm, but actually I'd prefer the menu button to stay top-right next to the logo. Let me do the flex-wrap approach to keep logo and button on the same row. Let me finalize that.

Let me write the final CSS carefully:

```css
:root {
  --header-bg: #1f2937;
  --header-text: #f9fafb;
  --link-color: #93c5fd;
  --link-hover: #bfdbfe;
  --focus: #fbbf24;
}

*, *::before, *::after { box-sizing: border-box; }

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  color: #111827;
  line-height: 1.5;
}

header.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1.25rem;
  background-color: var(--header-bg);
  color: var(--header-text);
}

.site-name {
  color: var(--header-text);
  font-weight: 700;
  font-size: 1.25rem;
  text-decoration: none;
  padding: 0.25rem;
}
.site-name:hover, .site-name:focus-visible { color: var(--link-hover); }

nav[aria-label="Main"] {
  display: flex;
  align-items: center;
  gap: 1rem;
}

#menu-toggle {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.5rem 0.75rem;
  font: inherit;
  font-weight: 600;
  color: var(--header-text);
  background-color: transparent;
  border: 2px solid currentColor;
  border-radius: 0.375rem;
  cursor: pointer;
}

/* hamburger icon */
#menu-toggle .icon,
#menu-toggle .icon::before,
#menu-toggle .icon::after {
  display: block;
  width: 1.25rem;
  height: 2px;
  background: currentColor;
  position: relative;
}
#menu-toggle .icon::before { content: ""; position: absolute; top: -6px; }
#menu-toggle .icon::after  { content: ""; position: absolute; top: 6px; }

ul#primary-nav {
  display: flex;
  flex-direction: row;
  align-items: center;
  gap: 0.5rem;
  margin: 0;
  padding: 0;
  list-style: none;
}

ul#primary-nav a {
  color: var(--link-color);
  text-decoration: none;
  padding: 0.5rem 0.5rem;
  display: block;
  border-radius: 0.25rem;
}
ul#primary-nav a:hover,
ul#primary-nav a:focus-visible {
  color: var(--link-hover);
  text-decoration: underline;
}

/* Focus visibility */
:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

/* ---------- Mobile (up to 767px) ---------- */
@media (max-width: 767px) {
  #menu-toggle { display: inline-flex; }

  ul#primary-nav {
    display: none;
    flex-direction: column;
    align-items: stretch;
    width: 100%;
    gap: 0.25rem;
    margin-top: 0.5rem;
  }

  /* When open: wrap nav to its own full-width row and stack */
  header.site-header.is-open { flex-wrap: wrap; align-items: stretch; }
  header.site-header.is-open nav {
    flex: 1 1 100%;
    flex-direction: column;
    align-items: stretch;
    gap: 0.5rem;
  }
  header.site-header.is-open ul#primary-nav { display: flex; }
}

/* ---------- Desktop (768px and wider) ---------- */
@media (min-width: 768px) {
  #menu-toggle { display: none; }

  ul#primary-nav {
    display: flex !important;
    flex-direction: row;
    align-items: center;
    width: auto;
    margin-top: 0;
  }
}
```

Wait, there's an issue with `header.site-header.is-open ul#primary-nav { display: flex }` on mobile and the base `ul#primary-nav { display: none }`. Specificity: `header.site-header.is-open ul#primary-nav` = (0,3,2)? Let me count: header (el), .site-header (class), .is-open (class), ul (el), #primary-nav (id) = a=1, b=2, c=3 → (1,2,3). `ul#primary-nav` = (1,0,1). (1,2,3) > (1,0,1). Good.

But also `ul#primary-nav { display: none }` is a base rule (1,0,1). And the mobile query has `ul#primary-nav { display: none; ... }` and `header.site-header.is-open ul#primary-nav { display: flex }`. The is-open one wins. Good.

On desktop, `ul#primary-nav { display: flex !important }` forces it regardless. Good.

Now, there's a subtle issue: on mobile, when the menu is closed, `ul#primary-nav` is display:none. The nav contains only the toggle. nav is flex row, so it's just the toggle. Fine.

When open, header is-open → flex-wrap wrap, nav flex 1 1 100% → nav goes to its own line. nav is column: toggle (top), ul below (flex column, full width). 

But wait, the toggle is inside nav. When nav is column and flex 1 1 100%, the toggle is at top of nav (align-items stretch means toggle stretches to full nav width). Then ul below. The site-name is on the first flex line (before nav wraps). Good.

Hold on, with flex-wrap and nav flex-basis 100%, will nav actually wrap to a new line even though there might be room? flex-basis 100% means it wants the full container width, so yes it wraps. But the site-name is also there. With space-between on the first line... Actually when nav has flex-basis 100% and wraps, the first line just has site-name. Then nav on second line. justify-content space-between on second line with one item → item at start. Fine.

Actually, I realize there might be an issue: does the site-name stay on line 1? With flex-wrap, items flow left to right, wrapping when they exceed width. site-name is flex 0 0 auto (default), takes its content width. Then nav flex 1 1 100% wants 100% width. Since site-name already took some space on line 1, nav can't fit on line 1 (it needs 100%), so it wraps to line 2. Good.

Hmm, but actually there's subtlety: nav flex-basis is 100% of the container, but the container also has padding. Close enough. It'll wrap. Good.

This should work. But let me double check the desktop: nav is flex row, toggle display:none, ul flex row. All 4 links in a row. Good.

Now, one concern: the `header.site-header.is-open` class persists on desktop. On desktop, nav flex 1 1 100% doesn't apply because that's in the mobile media query. And ul is display:flex !important. So on desktop the is-open class has no visual effect. Good. But I should still reset the is-open class on resize to desktop for cleanliness and to avoid the toggle being referenced. Actually it doesn't matter visually. But for aria-expanded, I'll set it false on desktop. Let me handle resize in JS.

Now the JS:

```js
(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.querySelector('nav[aria-label="Main"]');
  var list = document.getElementById('primary-nav');
  var header = document.querySelector('header.site-header');

  function isDesktop() {
    return window.matchMedia('(min-width: 768px)').matches;
  }

  function openMenu() {
    toggle.setAttribute('aria-expanded', 'true');
    nav.classList.add('is-open');
  }

  function closeMenu(restoreFocus) {
    toggle.setAttribute('aria-expanded', 'false');
    nav.classList.remove('is-open');
    if (restoreFocus) {
      toggle.focus();
    }
  }

  toggle.addEventListener('click', function () {
    var expanded = toggle.getAttribute('aria-expanded') === 'true';
    if (expanded) {
      closeMenu(false);
    } else {
      openMenu();
    }
  });

  // Escape closes and refocuses toggle (only relevant on mobile)
  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' && toggle.getAttribute('aria-expanded') === 'true') {
      e.preventDefault();
      closeMenu(true);
    }
  });

  // On resize to desktop, reset to desktop state
  window.addEventListener('resize', function () {
    if (isDesktop()) {
      toggle.setAttribute('aria-expanded', 'false');
      nav.classList.remove('is-open');
    }
  });
})();
```

Wait, I'm adding is-open to nav, and CSS uses `header.site-header.is-open` and `nav.is-open`. Let me be consistent. I'll add is-open to nav only and use `nav.is-open` in CSS. Let me fix the CSS to use nav.is-open instead of header.site-header.is-open.

Let me revise CSS to use nav.is-open:

```css
@media (max-width: 767px) {
  #menu-toggle { display: inline-flex; }

  ul#primary-nav {
    display: none;
    flex-direction: column;
    align-items: stretch;
    width: 100%;
    margin-top: 0.5rem;
  }

  nav.is-open {
    flex: 1 1 100%;
    flex-direction: column;
    align-items: stretch;
    gap: 0.5rem;
  }
  nav.is-open ul#primary-nav { display: flex; }
  /* allow header to wrap */
  header.site-header { flex-wrap: wrap; }
}
```

Hmm, but flex-wrap: wrap on header always (in mobile query) might affect the closed state. When closed, nav is flex 0 1 auto (default, since nav.is-open not present). With header flex-wrap wrap and space-between, site-name and toggle on same line normally. That's fine. When open, nav flex 1 1 100% wraps. Good.

Wait, but I set `header.site-header { flex-wrap: wrap }` inside the mobile media query, which applies always on mobile. In closed state, that's fine. Let me keep it.

Actually, let me reconsider: do I even need flex-wrap? If I use header column approach it's simpler. But I wanted logo+toggle on same row. Let me keep flex-wrap approach.

Hmm, wait. Let me reconsider whether nav flex 1 1 100% will wrap properly. In a flex container with flex-wrap, an item with flex-basis 100% will always wrap to its own line (since it can't share with other items that have nonzero size). Actually, flex-basis 100% means the item's main size is 100% of container. It won't fit alongside site-name, so it wraps. Yes.

But there's a catch: the container width includes padding. 100% basis is 100% of content box. site-name has some width. So nav (100%) + site-name can't fit → nav wraps. Good.

Let me also double-check: on mobile closed state, the nav (just toggle) — header space-between puts site-name left, nav right. Toggle at right. Good, that's the typical look.

Now let me reconsider the is-open on nav and the flex. When nav.is-open, nav is flex 1 1 100% column. The toggle inside is at top. But the toggle was originally at the right (space-between). Now nav is full width, toggle at left (align-items stretch on nav, toggle inline-flex so it's not stretched, it's at start). Toggle at top-left of nav. Links below, full width. That's fine.

Actually, wait — I want the toggle to remain visible and clickable. Yes it's there.

Let me also make sure the toggle's accessible name is "Menu". The button has text "Menu" and an icon span with aria-hidden. The accessible name = "Menu". Good. Actually, let me put aria-label="Menu" too? If I have both text "Menu" and aria-label, aria-label wins and accessible name is "Menu". Either way it's "Menu". Let me just use text content "Menu" and hide the icon with aria-hidden. Actually simpler: button text "Menu". Let me include a hamburger icon for visual but mark it aria-hidden. The accessible name comes from text "Menu".

Wait, but if I include the icon span (not aria-hidden), it might add to accessible name. Let me mark the icon span aria-hidden="true". Then accessible name = "Menu". Good. Or I can just not include an icon and have text "Menu". The task says accessible name is "Menu". Text content "Menu" gives that. Let me keep a simple text button "Menu" plus an optional icon. I'll include the icon with aria-hidden to be nice, but it's optional. Let me keep it minimal and robust: just text "Menu". Actually a hamburger icon is nice for UX. Let me include it but ensure aria-hidden.

Let me finalize the button:
```html
<button id="menu-toggle" type="button" aria-controls="primary-nav" aria-expanded="false">
  <span class="icon" aria-hidden="true"></span>
  <span class="visually-hidden">Menu</span>
</button>
```

Hmm, if I hide "Menu" text with visually-hidden, the accessible name is still "Menu" (visually-hidden text still in accessible name). And the icon is aria-hidden. That works and looks like a hamburger only. But visually-hidden needs a class. Let me just put visible text "Menu" to keep it simple and avoid needing visually-hidden. Actually, let me do both: show "Menu" text. It's clearer. Let me do:

```html
<button id="menu-toggle" type="button" aria-controls="primary-nav" aria-expanded="false">
  <span class="icon" aria-hidden="true"></span>
  Menu
</button>
```

Accessible name = "Menu" (icon is aria-hidden). Good. The button shows hamburger + "Menu" text.

Actually, having both an icon and text "Menu" is a bit redundant but fine. Let me keep it. Or I could drop the icon. Let me keep the icon for visual clarity but it's optional. I'll keep it.

Now let me also add a visually-hidden utility just in case, but not needed.

Let me reconsider the focus-visible. The `:focus-visible` global rule sets outline. But for the hamburger icon pseudo-elements, outline won't apply to them, only to the button. Good.

Now, requirement 6: No WCAG 2 A/AA accessibility violations (colour contrast included). Let me verify all text contrasts:
- Header text (#f9fafb on #1f2937): ~14:1. 
- Links (#93c5fd on #1f2937): ~8:1. 
- Toggle text (#f9fafb on transparent, but border currentColor): The toggle has transparent background, so text is on whatever's behind (header bg #1f2937). ~14:1. Border currentColor = #f9fafb on #1f2937, also fine.
- Body text (#111827 on #ffffff): very dark on white, ~17:1.
- h1: I'll use dark color.

Let me make sure the body content has some text. The main has an h1. Let me add some placeholder content.

Let me also ensure the focus ring is visible. On the toggle, outline-offset 2px, color amber. Good.

Now let me also think: should the header be sticky? Not required. I'll leave it static. Maybe position sticky for nice UX. Let me add position: sticky; top: 0; so it stays. Not required but nice. Actually, let me keep it simple and not sticky to avoid complications. I'll leave it static. Hmm, sticky is fine and common. Let me add it. Actually, let me not, to keep it minimal and avoid z-index concerns. I'll leave static.

Let me reconsider requirement 3 more carefully: "Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle." My JS handles Escape. Good. But I should make sure Escape only triggers when the menu is open (aria-expanded true). Yes.

Also, "Clicking the toggle opens the list (aria-expanded="true", links visible and stacked vertically); clicking again closes it." Handled.

Now, there's a question: on desktop, is the toggle ever open? No, it's display:none and we reset. The Escape handler checks aria-expanded which is false on desktop. Good.

Let me also consider: when the menu is open on mobile and user clicks a link, should it close? Not required, but nice. I'll leave it open (or could close). The requirement doesn't specify. I'll leave it as is (don't auto-close) to keep behavior predictable. Actually, closing on navigation is common. But not required. Let me not add it to avoid over-engineering. Hmm, but it might be expected. The task doesn't mention it. I'll leave it open. Actually, let me not overthink; leave as is.

Now let me write the final files.

Let me reconsider the title. The title is "TODO". Let me set it to something like "Responsive Accessible Header".

Let me write index.html:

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
    <a class="site-name" href="#home">Acme Co.</a>
    <nav aria-label="Main">
      <button id="menu-toggle" type="button" aria-controls="primary-nav" aria-expanded="false">
        <span class="icon" aria-hidden="true"></span>
        <span>Menu</span>
      </button>
      <ul id="primary-nav">
        <li><a href="#home">Home</a></li>
        <li><a href="#about">About</a></li>
        <li><a href="#pricing">Pricing</a></li>
        <li><a href="#contact">Contact</a></li>
      </ul>
    </nav>
  </header>

  <main>
    <h1>Welcome to Acme Co.</h1>
    <p>Resize the browser window to see the header adapt. On narrow viewports (up to 767px), use the Menu button to reveal the navigation links.</p>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

Wait, the site-name link href="#home" — requirement 1 says "a site-name link". It doesn't specify href. I'll use "#home" or "#". Let me use "#home" to be sensible. Actually, the nav links are #home etc. The site-name link can be "#home" too. Fine.

Now the CSS. Let me finalize. Let me reconsider the `nav.is-open` flex and whether the header needs flex-wrap. Let me test the wrapping logic once more.

Header: display flex, flex-direction row, justify-content space-between, align-items center, flex-wrap wrap (set in mobile query).
Items: site-name (flex: 0 1 auto), nav (flex: 0 1 auto normally, or flex 1 1 100% when is-open).

Closed (mobile): site-name and nav (just toggle) on same line, space-between. Good.

Open (mobile): nav flex 1 1 100%. It wraps to next line. site-name on line 1, nav on line 2. On line 2, justify-content space-between with single item → item at start. nav is column: toggle top, ul below. Good.

But wait, there's a subtle issue: when nav wraps to line 2 and is the only item, but the header's align-items is center (from base) — with flex-wrap, align-items applies per line. Line 2 has only nav, so nav is centered vertically in its line. nav is column with toggle and ul. Fine.

Also, when nav.is-open, I set align-items: stretch on nav so toggle stretches full width. Toggle is inline-flex, so it won't stretch (stays its size) but is aligned to start (flex-start) within nav's cross axis... wait nav flex-direction column, cross axis is horizontal. align-items: stretch makes items stretch horizontally to full nav width. But toggle is inline-flex with content, so it has intrinsic width; stretch would make it full width unless it has a width. With align-items stretch and no explicit width, the toggle stretches to full width. Hmm, that makes the toggle full width. That's acceptable (a full-width menu button). Or I could set align-items: flex-start on nav so toggle is left-aligned at its natural width. Let me use flex-start for the toggle to keep it compact, and the ul links are display:block full width anyway.

Actually for mobile menu, full-width buttons look good. But let me use align-items: stretch and make links full-width blocks (they already are display block). The toggle being full width is fine. Actually, let me keep toggle at natural width (flex-start) to look like a typical menu button. Let me set nav.is-open align-items: flex-start. Then toggle at left. ul links are display:flex stretch (align-items stretch on ul) so they're full width. Good.

Hmm, wait, ul has align-items: stretch (I set it in mobile). ul is flex column, cross axis horizontal, stretch makes each li full width. Good.

Let me set nav.is-open align-items: flex-start. And ul align-items: stretch.

Let me also reconsider: the gap. nav.is-open gap 0.5rem between toggle and ul. Good.

Let me also double check the base ul on desktop: flex row, align-items center, gap 0.5rem. Links in a row. Good.

Alright, let me also add a small style so the body has padding and the h1 is visible.

Let me write it all out.

One more consideration: the `:focus-visible` outline should not be overridden. I have it global. Good. But I should make sure it doesn't accidentally get removed. Fine.

Also, I should ensure the toggle has a clear focus state. The global :focus-visible handles it.

Let me also reconsider: the requirement says the toggle's accessible name is "Menu". With `<span>Menu</span>` inside, accessible name is "Menu". Good. The icon span is aria-hidden. Good.

Now, let me reconsider whether I need `type="button"` on the toggle. Buttons default to type="submit" in forms, but there's no form here. Still, good practice to set type="button". I'll add it.

Let me also think about whether the Escape handler should preventDefault. When Escape closes and focuses toggle, preventDefault is fine. Actually, preventDefault on Escape might prevent other default behaviors, but there aren't any here. It's fine.

Let me also handle the case where focus is inside the menu and Escape is pressed — document-level keydown handles it regardless of where focus is. Good. But requirement says "Pressing Escape while the menu is open" — global listener works.

Let me also consider: should clicking outside the menu close it? Not required. Skip.

Let me finalize.

Actually, let me reconsider the desktop resize reset. When resizing from mobile (menu open) to desktop, I reset aria-expanded to false and remove is-open. On desktop, ul is display:flex !important so links show. Toggle display:none. Good. When resizing from desktop to mobile, the is-open is already removed and aria-expanded false, so ul is display:none (mobile base), toggle visible. Good. The menu starts closed on mobile. Good.

Now let me write the final code.

Let me reconsider the color for links hover and active to ensure contrast. Hover #bfdbfe on #1f2937:
#bfdbfe = rgb(191,219,254). This is lighter, higher contrast. Good.

Let me also add an active/visited state. Links default color #93c5fd. Visited would be same (no :visited styling). Fine.

Let me write everything.

Actually, let me reconsider the header flex-wrap approach once more for a potential bug: On mobile, I set `header.site-header { flex-wrap: wrap }` unconditionally in the mobile query. In the closed state, site-name (0 1 auto) and nav (0 1 auto, containing only toggle) — both fit on one line normally (they're small). space-between separates them. Good. When open, nav flex 1 1 100% wraps. Good.

But what if the viewport is very narrow and even site-name + toggle don't fit? Then they'd wrap. That's an edge case; acceptable.

Let me also make sure that on mobile, when closed, the nav doesn't accidentally have flex 1 1 100%. It only has that when nav.is-open. Good.

Alright. Let me also double check specificity conflict: base `ul#primary-nav { display: flex; ... }` (desktop row) vs mobile `ul#primary-nav { display: none }` and `nav.is-open ul#primary-nav { display: flex }`. On desktop, the min-width query's `display: flex !important` wins. On mobile, the mobile query applies. Within mobile, base `ul#primary-nav { display: flex }` (from top, no media) has specificity (1,0,1). Mobile `ul#primary-nav { display: none }` (1,0,1) — same specificity, but appears later in source? The base rule is outside media query (top of file), the mobile `display:none` is inside the media query (later in file). Later wins for equal specificity. So mobile display:none wins over base display:flex. Good. Then `nav.is-open ul#primary-nav { display: flex }` (1,2,3) wins over display:none (1,0,1). Good.

Wait, I need to make sure the base `ul#primary-nav { display: flex }` doesn't conflict. Let me just not set display:flex in base and only in desktop. Let me structure CSS so base has no display for ul, mobile sets display:none, mobile is-open sets flex, desktop sets flex !important. Cleaner.

Let me restructure:

Base:
```css
ul#primary-nav {
  flex-direction: column;
  align-items: stretch;
  width: 100%;
  margin-top: 0.5rem;
  gap: 0.25rem;
}
```
No display here. Then:

Mobile:
```css
@media (max-width: 767px) {
  #menu-toggle { display: inline-flex; }
  ul#primary-nav { display: none; }
  nav.is-open { flex: 1 1 100%; flex-direction: column; align-items: flex-start; gap: 0.5rem; }
  nav.is-open ul#primary-nav { display: flex; }
  header.site-header { flex-wrap: wrap; }
}
```

Desktop:
```css
@media (min-width: 768px) {
  #menu-toggle { display: none; }
  ul#primary-nav {
    display: flex !important;
    flex-direction: row;
    align-items: center;
    width: auto;
    margin-top: 0;
    gap: 0.5rem;
  }
}
```

This is clean. Base just sets some properties (harmless on desktop since overridden). Actually base flex-direction column etc. would apply on desktop too but desktop overrides with !important. Fine. Actually to avoid confusion, let me put the mobile-specific ul properties (width 100%, margin-top) in base and desktop overrides them. It's fine.

Hmm, but base `ul#primary-nav { flex-direction: column }` without display — on desktop, desktop sets display:flex !important and flex-direction row !important? I set flex-direction: row without !important in desktop. Base has flex-direction column (specificity 1,0,1) and desktop has flex-direction row (1,0,1). Equal specificity, later wins → desktop row wins. Good. But to be safe let me add !important to desktop flex-direction too. Or just rely on order. Since desktop query is after base, it wins. Let me add !important to be safe: `flex-direction: row !important`. Actually I'll just rely on order but add !important to display to be safe. Let me add !important to both display and flex-direction in desktop. Fine.

Let me finalize and write the files.

Let me reconsider: I want to be careful that on desktop, `nav.is-open` doesn't cause issues. On desktop, nav.is-open would set flex 1 1 100% and flex-direction column — but that's inside the mobile media query! So on desktop, nav.is-open rules don't apply. Good, I put them in the mobile query. So on desktop, nav.is-open class has no CSS effect. Good.

But wait, I add/remove is-open on nav via JS on resize. On desktop, is-open is removed anyway. Fine.

Let me write the final files now.

Let me reconsider the visually-hidden approach — I decided to show "Menu" text. Good.

Let me also add min-width to the icon so it doesn't collapse. The icon is a 1.25rem wide bar with ::before and ::after above/below. Height 2px each, spaced 6px. Looks like a hamburger. Good.

Let me write it.

Actually, let me reconsider: the toggle shows both a hamburger icon AND "Menu" text. That's a bit unusual (usually one or the other). But it's fine and clearly communicates. Alternatively, I could show just the hamburger icon with aria-label. But then accessible name from aria-label="Menu". Let me do that instead — cleaner look: just hamburger icon, aria-label="Menu". But the task says button accessible name is "Menu" — aria-label="Menu" achieves that. However, having visible text "Menu" is also fine and more robust. Let me keep visible "Menu" text plus icon. It's clear.

Hmm, actually, let me reconsider. If I include both icon and text, and the icon span is not aria-hidden, the accessible name would be "Menu" plus icon content (empty, aria-hidden). With aria-hidden on icon, accessible name = "Menu". Good.

Let me keep it.

Final JS — let me also make sure I query the nav correctly. `document.querySelector('nav[aria-label="Main"]')`. Good. Or I could give nav an id. The task says nav has aria-label="Main". Let me query by that. Fine.

Let me write everything out now.

Let me also double-check: requirement says "exactly 4 links, in this order: Home (#home), About (#about), Pricing (#pricing), Contact (#contact)". My ul has 4 li with links to #home, #about, #pricing, #contact. Good.

Let me write the final answer.

Let me reconsider the body content — I'll add a bit of padding to main and some paragraph so the page isn't empty and contrast of body text is checkable.

Let me also ensure the h1 has good contrast. Default body color #111827 on white. h1 same color. Contrast ~17:1. Good.

Let me write.

Actually, one more: I should ensure the header text and links meet 3:1 for UI components (the border of the toggle, etc.). Toggle border currentColor #f9fafb on #1f2937 = 14:1. Good.

Also the focus outline amber #fbbf24 — need contrast against header bg for the outline to be visible. #fbbf24 on #1f2937: 
#fbbf24 = rgb(251,191,36).
R: 251/255=0.9843 -> (0.9843+0.055)/1.055=0.9851 -> ^2.4 ≈ 0.9646.
G: 191/255=0.749 -> (0.749+0.055)/1.055=0.7621 -> ln(0.7621)=-0.2717,*2.4=-0.652,exp=0.521.
B: 36/255=0.141 -> (0.141+0.055)/1.055=0.1858 -> ln=-1.683,*2.4=-4.04,exp=0.0176.
L = 0.2126*0.9646 + 0.7152*0.521 + 0.0722*0.0176 = 0.2051 + 0.3726 + 0.00127 = 0.579.
Contrast with bg 0.02155: (0.579+0.05)/(0.02155+0.05) = 0.629/0.07155 = 8.79. Good, visible.

Alright, writing final.

Let me reconsider whether to include the hamburger icon given potential contrast issues with the icon lines. The icon lines are currentColor (#f9fafb) on header bg, 14:1. Good.

Let me write the three files.

For app.js, let me also guard against null elements (in case). Not necessary but fine.

Let me write clean code.

Final index.html, style.css, app.js.

Let me reconsider the `header.site-header { flex-wrap: wrap }` in mobile. Actually I realize there might be an issue: with flex-wrap wrap and justify-content space-between, when nav is not open (closed), site-name and nav(toggle) are on one line separated. Good. When open, nav flex 1 1 100% wraps. But does the site-name stay on line 1? Yes.

But actually, I realize with flex-wrap, the nav flex-basis 100% might not wrap if the container has enough width considering the site-name is small. No — flex-basis 100% means it needs the full container width regardless. It can't share with site-name. So it wraps. Confirmed.

Let me also add `min-width: 0` somewhere? Not needed.

OK writing now.

Let me reconsider: should I use `aria-expanded` toggle correctly. On click, read current, toggle. Good.

Also, I want the menu to be usable: when open on mobile and user clicks a link, maybe close. Let me add closing on link click for better UX. Actually, the task doesn't require it. But it's a nice touch and doesn't violate anything. Let me add it: clicking a link closes the menu (and resets aria-expanded). But should focus move? Not necessary. Let me add a simple close on link click. Actually, to keep things minimal and avoid unexpected behavior, let me NOT auto-close. The task is specific about behaviors; adding extra might be fine but let me keep focused. I'll leave it open. Hmm. Let me add closing on link click since it's common and harmless. Actually, I'll leave it — keep minimal. Decision: leave open. No, let me add it because a menu that stays open after navigating is odd. But then again, these are # anchors (in-page), so staying open is fine. I'll leave it open to keep behavior simple and predictable. Final: don't auto-close.

Wait, but if it stays open after clicking, and user resizes to desktop, it resets. Fine.

OK, final code.

Let me write app.js with a clean structure.

Actually, let me reconsider the resize handler using matchMedia addListener vs resize event. A resize event listener checking isDesktop() is fine. Let me keep it simple with resize event.

Let me finalize.

I'll also make the header sticky for a nicer touch? Let me add `position: sticky; top: 0; z-index: 10;`. It's a common header behavior and doesn't hurt. Actually, sticky requires the header to be in flow and could overlap content on scroll. With z-index 10 it's fine. Let me add it for polish. Hmm, but it might cause issues if content is short. Sticky just means it sticks when scrolling; if content is short,

Time is up. Stop thinking and write the final answer now.