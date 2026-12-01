Let me build a responsive, accessible site header. I'll edit all three files.

Let me think through the requirements carefully:

1. A `<header>` containing a site-name link and a `<nav aria-label="Main">`.
2. Inside the nav: a `<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">` whose accessible name is "Menu", and a `<ul id="primary-nav">` with exactly 4 links, in this order: Home (`#home`), About (`#about`), Pricing (`#pricing`), Contact (`#contact`).
3. Viewport width up to 767px: toggle visible, list hidden until toggle clicked. Clicking opens list (`aria-expanded="true"`, links visible stacked vertically). Escape closes and moves focus back to toggle.
4. Viewport width 768px+ : toggle not visible, 4 links on single horizontal row.
5. Page has `<main>` with `<h1>`.
6. No WCAG 2 A/AA violations (colour contrast included).

Let me write the HTML.

For accessibility, the button's accessible name should be "Menu". I can use `aria-label="Menu"` or wrap text. Let me use aria-label or just put text inside.

Let me write clean code.

index.html:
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
    <div class="header-inner">
      <a class="site-name" href="#home">Example Site</a>
      <nav aria-label="Main">
        <button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">Menu</button>
        <ul id="primary-nav" class="primary-nav">
          <li><a href="#home">Home</a></li>
          <li><a href="#about">About</a></li>
          <li><a href="#pricing">Pricing</a></li>
          <li><a href="#contact">Contact</a></li>
        </ul>
      </nav>
    </div>
  </header>
  <main>
    <h1>Welcome to Example Site</h1>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Now CSS. I need good color contrast. Let me use dark text on light background, or light text on dark background.

Let me use a dark header with light text. For WCAG AA, need 4.5:1 contrast for normal text.

Let me pick colors:
- Header background: #1a1a1a (very dark gray)
- Text: #ffffff (white) — contrast against #1a1a1a is very high.

Actually let me compute. #1a1a1a = rgb(26,26,26). White = rgb(255,255,255). Contrast ratio is high (~18:1). Good.

Let me design:

```css
:root {
  --header-bg: #1a1a2e;
  --header-text: #f5f5f5;
  --accent: #4da3ff;
}

* { box-sizing: border-box; }

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  line-height: 1.5;
  color: #f5f5f5;
  background: #12121c;
}

.site-header {
  background: var(--header-bg);
  border-bottom: 1px solid rgba(255,255,255,0.1);
  position: sticky;
  top: 0;
  z-index: 100;
}

.header-inner {
  max-width: 1200px;
  margin: 0 auto;
  padding: 0.75rem 1rem;
  display: flex;
  align-items: center;
  gap: 1rem;
}

.site-name {
  color: var(--header-text);
  font-size: 1.25rem;
  font-weight: 700;
  text-decoration: none;
}

.site-name:hover,
.site-name:focus-visible {
  text-decoration: underline;
}

/* Toggle button - hidden by default on desktop */
#menu-toggle {
  display: none;
  background: #ffffff;
  color: #1a1a2e;
  border: none;
  border-radius: 6px;
  padding: 0.5rem 1rem;
  font-size: 1rem;
  font-weight: 600;
  cursor: pointer;
}

#menu-toggle:hover,
#menu-toggle:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

.primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  gap: 1.5rem;
}

.primary-nav a {
  color: var(--header-text);
  text-decoration: none;
  font-weight: 500;
}

.primary-nav a:hover,
.primary-nav a:focus-visible {
  text-decoration: underline;
  outline: none;
}

main {
  padding: 2rem 1rem;
  max-width: 1200px;
  margin: 0 auto;
}

/* Mobile: up to 767px */
@media (max-width: 767px) {
  #menu-toggle {
    display: block;
    margin-left: auto;
  }

  .primary-nav {
    flex-direction: column;
    width: 100%;
    margin-top: 0.75rem;
    gap: 0;
  }

  .primary-nav[hidden] {
    display: none;
  }

  .primary-nav {
    display: flex; /* default visible? No - hidden until toggle */
  }
}
```

Wait, I need to be careful. On mobile, the list is hidden until toggle clicked. I'll use a `[hidden]` attribute on the ul, controlled by JS. That's the cleanest approach.

Let me reconsider. I'll hide the ul on mobile using `[hidden]` attribute. The CSS for `.primary-nav` default (desktop) is `display: flex`. On mobile, when hidden attribute present, `display: none`.

Actually, let me structure the CSS so:
- Desktop (default): `.primary-nav { display: flex; }`
- Mobile: `.primary-nav[hidden] { display: none; }`

The toggle button:
- Desktop: `display: none`
- Mobile: `display: block`

Let me write it cleanly:

```css
/* Default (desktop 768px+): nav row visible, toggle hidden */
.primary-nav {
  display: flex;
}

#menu-toggle {
  display: none;
}

@media (max-width: 767px) {
  #menu-toggle {
    display: inline-block;
  }

  .primary-nav[hidden] {
    display: none;
  }
}
```

Wait but `.primary-nav` default is `display: flex`. On mobile, the flex is still applied (column direction), and `[hidden]` overrides to `none`. Good.

But I need the mobile nav to be column. Let me add in the media query:

```css
@media (max-width: 767px) {
  #menu-toggle {
    display: inline-block;
    margin-left: auto;
  }

  .primary-nav {
    flex-direction: column;
    width: 100%;
    margin-top: 0.75rem;
  }

  .primary-nav[hidden] {
    display: none;
  }
}
```

Hmm, but `.primary-nav` default has `display: flex`. On mobile the flex-direction: column applies, and when hidden, display:none. Good.

Now, one concern: the `[hidden]` attribute default styling. The browser default for `[hidden]` is `display: none`, so I don't even strictly need `.primary-nav[hidden] { display: none }`, but it's fine to include for clarity and to override any flex.

Actually there's a subtle issue. On desktop, the nav should always be visible (row). The `[hidden]` attribute should never be applied on desktop. I'll handle that in JS with a resize handler.

Now JS:

```js
(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');
  var MQ = window.matchMedia('(max-width: 767px)');

  function isOpen() {
    return toggle.getAttribute('aria-expanded') === 'true';
  }

  function openMenu() {
    toggle.setAttribute('aria-expanded', 'true');
    nav.removeAttribute('hidden');
  }

  function closeMenu(restoreFocus) {
    toggle.setAttribute('aria-expanded', 'false');
    nav.setAttribute('hidden', '');
    if (restoreFocus) {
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

  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' && isOpen()) {
      closeMenu(true);
    }
  });

  // Reset state when crossing breakpoint to desktop
  function handleResize() {
    if (MQ.matches) {
      // mobile: keep state as-is
    } else {
      // desktop: ensure nav visible, toggle hidden, aria collapsed
      toggle.setAttribute('aria-expanded', 'false');
      nav.removeAttribute('hidden');
    }
  }

  // Use matchMedia listener for efficiency, fallback to resize
  if (typeof MQ.addEventListener === 'function') {
    MQ.addEventListener('change', handleResize);
  } else {
    window.addEventListener('resize', handleResize);
  }

  handleResize();
})();
```

Wait, there's an issue. On desktop, the nav is always visible via CSS (display: flex), regardless of hidden attribute. Actually, on desktop I removed `[hidden]` handling, so `[hidden]` won't hide it on desktop. But to be safe, let me make sure the desktop CSS doesn't respect hidden. Actually the browser default `[hidden] { display: none }` would apply on desktop too unless overridden. So I need to override on desktop.

Hmm, let me think. The default UA style `[hidden] { display: none }`. On desktop, if the ul has `hidden` attribute, it would be hidden. But in my JS, on desktop resize handler I remove the hidden attribute, so it won't be hidden. But to be robust, let me add an explicit desktop rule:

```css
@media (min-width: 768px) {
  .primary-nav[hidden] {
    display: flex;
  }
}
```

Actually that's a bit hacky. Let me instead just ensure JS removes hidden on desktop. But relying on JS timing could cause a flash. Better to have CSS handle it. Let me use the min-width media query to force display:flex even with hidden.

Actually, cleaner approach: Use CSS to control visibility based on media query and a class, rather than the hidden attribute. But the task says "the list is hidden until the toggle is clicked". Using `hidden` attribute is semantically fine and accessible.

Let me combine: 
- Mobile: `.primary-nav[hidden] { display: none }`
- Desktop: `.primary-nav[hidden] { display: flex }` (overrides UA hidden)

This way, even if hidden is present on desktop, it shows. And JS also cleans up.

Actually, having both media queries with `.primary-nav[hidden]` is fine since they're mutually exclusive.

Let me also reconsider: Should I use `hidden` attribute or a class? The `hidden` attribute is clean and the toggle controls it. I'll go with `hidden`.

Let me also make sure the toggle has a clear accessible name "Menu". Since I put text "Menu" inside the button, its accessible name is "Menu". Good. I could also add aria-label but text content already provides it. I'll keep text and maybe add aria-label for clarity/robustness. Actually, having both text and aria-label — aria-label wins. Let me just use text content "Menu" and add an aria-label too for safety. Actually simpler: just text "Menu". The accessible name computes from text content.

Let me double check requirement: "a `<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">` whose accessible name is 'Menu'". I'll set aria-expanded="false" initially and aria-controls="primary-nav". Text content "Menu".

Now let me verify color contrast:
- Header bg #1a1a2e, text #f5f5f5. 
  - #1a1a2e = rgb(26, 26, 46). 
  - White-ish #f5f5f5 = rgb(245,245,245).
  - Contrast ratio: luminance of #1a1a2e and #f5f5f5. This is very high, ~15:1. Good, passes AA.
- Toggle button: white bg #ffffff with dark text #1a1a2e. Contrast ~15:1. Good.

Let me also add a focus-visible outline for accessibility.

For the nav links on mobile, when open, they stack vertically. Good.

Let me also ensure the header is a proper landmark. `<header>` is a banner landmark, `<nav aria-label="Main">` is a navigation landmark.

Let me also think about whether the toggle should be inside the nav or before it. Requirement says "Inside the nav: a `<button...>` ... and a `<ul...>`". So both inside nav. Good.

Now, one concern about the layout: the site-name link and nav. In the flex container `.header-inner`, I have site-name, then nav. The nav contains toggle and ul. On mobile, toggle has margin-left: auto to push it right. The ul is below. But the ul is inside nav which is inside header-inner flex. Hmm, the nav element itself is a flex item. The ul width:100% would be relative to nav's content width, not full header width. Let me reconsider layout.

Actually, let me restructure. Maybe put the nav outside the flex or make header-inner a column on mobile.

Let me reconsider the structure:

```html
<header class="site-header">
  <div class="header-inner">
    <a class="site-name" href="#home">Example Site</a>
    <nav aria-label="Main">
      <button ...>Menu</button>
      <ul id="primary-nav">...</ul>
    </nav>
  </div>
</header>
```

On desktop: header-inner is flex row. site-name, then nav (which contains toggle[hidden] and ul[row]). Good.

On mobile: I want site-name on left, toggle on right, and nav list below spanning full width. 

The nav is a flex item. If I set `.primary-nav { width: 100% }`, it's 100% of nav's width. But nav width on mobile... the nav contains a hidden toggle and the ul. If toggle is display:block with margin-left:auto, it takes its own width. The nav would shrink to content. Hmm.

Let me make header-inner a column on mobile, or make nav take full width.

Option: On mobile, set `.header-inner { flex-wrap: wrap }` and nav `flex-basis: 100%`. Then toggle aligns right within nav, ul below.

Actually, simpler: Let me make the nav a flex container itself on mobile with the toggle and ul, and let the ul drop to next line.

Let me restructure nav as flex on mobile:

```css
@media (max-width: 767px) {
  .header-inner {
    flex-wrap: wrap;
  }
  nav {
    width: 100%;
    display: flex;
    align-items: center;
  }
  #menu-toggle {
    display: inline-block;
    margin-left: auto;
  }
  .primary-nav {
    flex-direction: column;
    width: 100%;
    margin-top: 0.75rem;
  }
  .primary-nav[hidden] { display: none; }
}
```

Wait, if nav is flex row with toggle and ul, and ul is width 100%... the ul would be on the same row as toggle but take full width, pushing toggle... no.

Let me think again. On mobile I want:
Row 1: [Site Name] ............ [Menu toggle]
Row 2: [Home]
Row 3: [About]
...

So the toggle and the list are on different rows. The nav contains both toggle and ul. If nav is a flex column on mobile:

```css
nav {
  display: flex;
  flex-direction: column;
  width: 100%;
}
#menu-toggle {
  align-self: flex-end;
}
```

But on desktop, nav needs toggle (hidden) and ul (row). If nav is flex column on desktop, the ul would be column too, which is wrong.

Hmm. Let me not make nav flex. Instead:

Desktop:
- header-inner: flex row
- site-name: flex item
- nav: flex item containing toggle (display none) and ul (flex row)

Mobile:
- header-inner: flex row (site-name, nav)
- toggle: display block, margin-left auto (so it pushes to right within nav, but nav width?)
- ul: column, full width, below

The issue is nav width. Let me set nav to flex-basis: 100% on mobile so it takes full row, then toggle aligns right within it, ul below.

```css
@media (max-width: 767px) {
  nav {
    width: 100%;
    margin-top: 0.75rem;
  }
  #menu-toggle {
    display: inline-block;
    margin-left: auto;
  }
  .primary-nav {
    flex-direction: column;
  }
  .primary-nav[hidden] { display: none; }
}
```

But nav is a flex child of header-inner. If nav has width 100%, it takes full width of header-inner. Inside nav, toggle is block with margin-left auto → pushes right. ul is block below (it's a block element, display flex column). 

Wait, but nav itself is a flex item in header-inner. nav's default display is block (it's a flow content). Inside nav, toggle (block) and ul (block). Toggle with margin-left:auto... but nav is not a flex container, so margin-left:auto won't work as expected. margin auto only works in flex/grid contexts.

Let me make nav a flex container but handle both cases.

Actually, the cleanest: make nav a flex container. On desktop, flex-direction row (toggle hidden, ul row). On mobile, flex-direction column.

```css
nav {
  display: flex;
  align-items: center;
}

/* Desktop: row, ul visible, toggle hidden */
.primary-nav {
  display: flex;
}
#menu-toggle {
  display: none;
}

/* Mobile */
@media (max-width: 767px) {
  nav {
    flex-direction: column;
    align-items: stretch;
    width: 100%;
    margin-top: 0.75rem;
  }
  #menu-toggle {
    display: inline-block;
    align-self: flex-end;
    margin-top: 0;
  }
  .primary-nav {
    flex-direction: column;
    width: 100%;
  }
  .primary-nav[hidden] { display: none; }
}
```

Wait, but on desktop, nav is flex row with site-name being a sibling? No—site-name is a sibling of nav in header-inner. nav contains toggle and ul.

Header-inner: flex row → [site-name] [nav].
nav: flex row → [toggle(hidden)] [ul(row)].

On mobile:
header-inner: flex row → [site-name][nav]. But I want site-name on left and toggle on right with ul below.

If nav is flex column width 100%, nav takes full row. But site-name is a separate flex item before nav in header-inner row. So row 1 would be: [site-name][nav-content]. nav-content is column: toggle, ul. So row 1 = site-name + toggle (side by side), row 2 = ul. That works if nav width allows.

But nav width 100% inside a flex row with site-name... flex items don't wrap unless flex-wrap. If header-inner is flex-wrap: wrap, then nav with flex-basis 100% wraps to next line. But then site-name and toggle won't be on same row.

Hmm, let me reconsider what layout I actually want. The requirement doesn't specify exact mobile layout beyond "links visible and stacked vertically". So I have freedom.

Simplest robust mobile layout:
- Row 1: site-name (left), toggle (right)
- Below: list stacked

To achieve this, header-inner should be flex row on mobile with site-name and nav as items, nav taking remaining space, toggle inside nav pushed right, ul below.

Let me make header-inner flex on mobile still (nowrap), and nav flex-grow with flex-direction column:

```css
@media (max-width: 767px) {
  nav {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: stretch;
  }
  #menu-toggle {
    display: inline-block;
    align-self: flex-end;
    margin-left: auto;
  }
  .primary-nav {
    flex-direction: column;
  }
  .primary-nav[hidden] { display: none; }
}
```

Now header-inner is flex row (nowrap default). Items: site-name (auto width), nav (flex:1). nav is flex column: toggle (align-self flex-end, pushes right), ul (full width, column). 

Row 1: site-name | toggle (right). Row 2: ul stacked. 

But wait, nav is flex column, so its children (toggle, ul) stack. toggle align-self flex-end puts it at the end (right) of the row (cross axis is horizontal since direction is column). Actually in a column flex, the main axis is vertical, cross axis is horizontal. align-self: flex-end on toggle → aligns to end of cross axis = right. Good. margin-left:auto also helps.

ul is width: auto by default, fills nav's content width (full width of nav). Good.

Let me finalize.

Actually, I realize there might be an issue with the toggle being display:inline-block and then ul below. Let me just test mentally:

header-inner (flex row):
- .site-name: block, width auto
- nav (flex:1, flex column):
  - #menu-toggle (inline-block, align-self flex-end)
  - ul.primary-nav (flex column)

On mobile, nav flex:1 fills remaining horizontal space after site-name. nav is column, so toggle is on top-right, ul below spanning full nav width. 

Now the ul default is display:flex (from `.primary-nav { display: flex }`). On mobile flex-direction column. Good. When hidden, display none.

Let me also double-check: on desktop, `.primary-nav { display: flex }` (row). nav is flex row. toggle display none. Good.

Let me also add min-width 768 explicit for desktop rules? The default (no media) is desktop. Media query is max-width 767. So 768+ uses defaults. Good.

Let me write final CSS with good structure.

Let me also add a subtle hover/focus states and ensure focus-visible outlines.

Let me also consider: the `<main>` with `<h1>`. I'll add placeholder content.

Let me also make sure colors pass AA. Let me use:
- Header bg: #1b1b2f (dark navy)
- Text: #f4f4f4
- Links: #f4f4f4 (or a slightly different but must be ≥4.5:1). White-ish on dark is fine.

Actually for links, using the same light color on dark bg gives high contrast. Good.

Let me compute contrast for #1b1b2f vs #f4f4f4:
#1b1b2f = rgb(27,27,47). Relative luminance:
R: 27/255 = 0.1059 → linearize: ((0.1059+0.055)/1.055)^2.4 = (0.1521)^2.4. 
0.1521^2.4: ln(0.1521) = -1.883, *2.4 = -4.519, exp = 0.0109.
G same = 0.0109.
B: 47/255 = 0.1843 → ((0.1843+0.055)/1.055)^2.4 = (0.2269)^2.4. ln(0.2269)=-1.483,*2.4=-3.559,exp=0.0285.
L = (0.2126*0.0109 + 0.7152*0.0109 + 0.0722*0.0285) = 0.002317 + 0.007796 + 0.002058 = 0.01217.
White #f4f4f4 ≈ luminance ~0.90 (close to white). Let me compute f4 = 244/255 = 0.9569 → ((0.9569+0.055)/1.055)^2.4 = (0.9592)^2.4. ln(0.9592)=-0.0417,*2.4=-0.100,exp=0.9047. So L_white ≈ 0.9047.
Contrast = (0.9047+0.05)/(0.01217+0.05) = 0.9547/0.06217 = 15.35:1. 

Toggle button white bg with dark text #1b1b2f: contrast ~15.35:1. Good.

Great, all pass AA (need 4.5 for normal text, 3 for large).

Now let me finalize all files.

One more: I should ensure the toggle's aria-expanded updates and hidden attribute toggles. And Escape handling with focus restoration.

Also, I should consider: when menu is open on mobile and user resizes to desktop, the JS resize handler resets aria-expanded to false and removes hidden. On desktop, CSS shows the row regardless. Good.

Also when resizing from desktop to mobile, the state should be: nav visible (it is via CSS), toggle hidden (it is via CSS), aria-expanded... I set to false in handleResize for desktop. For mobile transition, I should ensure aria-expanded reflects the list visibility. Actually when going to mobile, the list is hidden via CSS on desktop but the ul might have hidden attribute removed. Let me just set aria-expanded based on whether hidden is present.

Let me simplify handleResize: 
```js
function handleResize() {
  if (!MQ.matches) {
    // desktop: always show row, collapse toggle state
    toggle.setAttribute('aria-expanded', 'false');
    nav.removeAttribute('hidden');
  }
}
```
For mobile transition, do nothing special — the ul state persists. When we enter mobile with list visible (hidden removed), aria-expanded should be true. Let me set aria-expanded to match hidden state:

Actually, let me make handleResize sync aria-expanded with hidden:
```js
function handleResize() {
  if (!MQ.matches) {
    nav.removeAttribute('hidden');
  }
  toggle.setAttribute('aria-expanded', String(!nav.hasAttribute('hidden')));
}
```
Wait, when hidden present → closed → aria-expanded false. When hidden absent → open → true. So aria-expanded = !hasAttribute('hidden'). On desktop, hidden removed → open true. But on desktop the toggle isn't shown, so aria-expanded doesn't matter much, but keep consistent. Actually for desktop, "open" is the default visible state, aria-expanded true is fine (nav visible). Good.

Hmm, but there's a subtlety: on desktop the nav is always visible (row), so aria-expanded true makes sense. On mobile with list hidden, aria-expanded false. Good.

Let me write it that way.

Let me also guard: initial HTML has aria-expanded="false" and no hidden attribute. On load, handleResize runs. If mobile, MQ.matches true, so we skip the removeAttribute, then set aria-expanded = !hasAttribute('hidden') = !false = true. But initially the list should be hidden on mobile! 

I need to add `hidden` attribute to the ul in HTML for mobile default. But on desktop it should be visible. Since desktop CSS overrides `[hidden]` to display flex, having hidden in HTML is fine for desktop (CSS shows it) and mobile (CSS hides it).

So HTML: `<ul id="primary-nav" class="primary-nav" hidden>`. Then:
- Desktop: CSS `.primary-nav[hidden] { display: flex }` shows it.
- Mobile: CSS `.primary-nav[hidden] { display: none }` hides it.

And handleResize:
```js
function handleResize() {
  if (!MQ.matches) {
    nav.removeAttribute('hidden');
  }
  toggle.setAttribute('aria-expanded', String(!nav.hasAttribute('hidden')));
}
```
On load mobile: hidden present → aria-expanded false. Good, matches requirement (hidden until toggle clicked).
On load desktop: removeAttribute hidden → aria-expanded true. Good.

I need CSS:
```css
@media (min-width: 768px) {
  .primary-nav[hidden] {
    display: flex;
  }
}
```
And mobile:
```css
@media (max-width: 767px) {
  .primary-nav[hidden] { display: none; }
}
```

But wait, default `.primary-nav { display: flex }`. On desktop with hidden attribute, the media query min-width 768 sets `.primary-nav[hidden] { display: flex }` — same as default, fine. Actually I don't even need it since default is flex and hidden UA rule is display none... wait UA rule `[hidden] { display: none }` applies. So on desktop, hidden ul would be display:none unless overridden. So I DO need the min-width override. Good, keep it.

Let me make sure the order: default `.primary-nav { display: flex }`, then media queries. The `.primary-nav[hidden]` selectors have higher specificity than `.primary-nav`, so they win within their media query context.

Default (no hidden): `.primary-nav { display: flex }` → flex.
Desktop + hidden: `.primary-nav[hidden] { display: flex }` → flex (overrides UA none).
Mobile + hidden: `.primary-nav[hidden] { display: none }` → none.
Mobile + no hidden: `.primary-nav { display: flex }` → flex.



Now let me also make sure the toggle button display:
Default: `#menu-toggle { display: none }`.
Mobile: `#menu-toggle { display: inline-block }`.
Good.

Let me write everything out now.

Let me reconsider the mobile nav layout once more with nav as flex column. On mobile:

header-inner (flex row, nowrap):
- .site-name (flex: none, width auto)
- nav (flex: 1, flex-direction column):
  - #menu-toggle (inline-block, align-self flex-end)
  - ul.primary-nav (flex column, width auto→fills)

Toggle at top-right, ul below. Looks good.

But there's a concern: nav flex:1 means nav takes remaining width after site-name. Toggle align-self flex-end → right edge of nav. ul full width of nav. Good.

Let me also ensure the toggle has enough padding and looks clickable.

Alright, let me also add a max-width container and padding.

Let me write final files.

For app.js, I'll wrap in an IIFE and use addEventListener. I'll also handle the case where elements might not exist (defensive).

Let me also think about focus management on Escape: move focus back to toggle. I do toggle.focus(). Good.

Also, should I close on outside click or click on a link? Not required, but clicking a link when open would navigate. I'll leave it. Actually, it might be nice to close when a link is clicked on mobile, but not required. I'll add it as a nice touch? The task doesn't require it. I'll keep it minimal but could add. Let me add closing on link click for good UX, but it's optional. Actually, to avoid over-engineering and potential issues, I'll keep it simple but add the link-click-close since it's common and harmless. Hmm, but if I close on link click, that's fine. Let me add it.

Actually, let me keep it focused on requirements to avoid bugs. I'll add the link-close as it improves accessibility (screen reader announces). But careful: it shouldn't break anything. I'll add it.

Let me finalize.

Let me write the CSS completely:

```css
:root {
  --header-bg: #1b1b2f;
  --header-text: #f4f4f4;
  --accent: #6ea8fe;
  --container-max: 1200px;
  --gap: 1rem;
}

*,
::before,
::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
  color: var(--header-text);
  background: #12121f;
}

.site-header {
  position: sticky;
  top: 0;
  z-index: 100;
  background: var(--header-bg);
  border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}

.header-inner {
  display: flex;
  align-items: center;
  gap: var(--gap);
  max-width: var(--container-max);
  margin-inline: auto;
  padding: 0.75rem 1rem;
}

.site-name {
  color: var(--header-text);
  font-size: 1.25rem;
  font-weight: 700;
  text-decoration: none;
  white-space: nowrap;
}

.site-name:hover,
.site-name:focus-visible {
  text-decoration: underline;
}

nav {
  display: flex;
  align-items: center;
  flex: 1 1 auto;
}

/* Desktop default: nav links in a horizontal row, toggle hidden */
.primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  gap: 1.5rem;
}

#menu-toggle {
  display: none;
  background: #ffffff;
  color: #1b1b2f;
  border: 0;
  border-radius: 6px;
  padding: 0.5rem 1rem;
  font: inherit;
  font-weight: 600;
  cursor: pointer;
}

#menu-toggle:hover,
#menu-toggle:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

.primary-nav a {
  color: var(--header-text);
  text-decoration: none;
  font-weight: 500;
  padding: 0.25rem 0;
  display: inline-block;
}

.primary-nav a:hover,
.primary-nav a:focus-visible {
  text-decoration: underline;
  outline: 0;
}

main {
  max-width: var(--container-max);
  margin-inline: auto;
  padding: 2rem 1rem;
}

/* Visible focus for keyboard users across interactive elements */
a:focus-visible,
button:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

/* Mobile: up to 767px */
@media (max-width: 767px) {
  nav {
    flex-direction: column;
    align-items: stretch;
  }

  #menu-toggle {
    display: inline-block;
    align-self: flex-end;
    margin-top: 0.75rem;
  }

  .primary-nav {
    flex-direction: column;
    width: 100%;
    gap: 0.25rem;
    margin-top: 0.5rem;
  }

  .primary-nav[hidden] {
    display: none;
  }
}

/* Desktop: keep the row visible even when the hidden attribute is present */
@media (min-width: 768px) {
  .primary-nav[hidden] {
    display: flex;
  }
}
```

Wait, I set `#menu-toggle { margin-top: 0.75rem }` in mobile but the nav is column so toggle then ul. Actually the toggle is above ul in DOM. On mobile nav column: toggle first (top-right), ul below. margin-top on toggle adds space above toggle. Fine.

Hmm, but the toggle is the first child of nav, and ul is second. In column, toggle on top, ul below. Good.

Actually wait, I want the toggle at top-right and the list below. With nav column, toggle is first (top), ul second (below). Toggle align-self flex-end → right. Good.

But there's a subtle thing: I put margin-top on toggle. That's fine.

Let me reconsider: should the list be directly under the toggle or full width? Full width of nav. Good.

Now let me double check the desktop override. Default `.primary-nav { display: flex }`. UA `[hidden] { display: none }`. On desktop, ul has hidden attribute. Without override, it'd be none. The min-width media query sets `.primary-nav[hidden] { display: flex }`. Since media query matches on desktop, this applies. Specificity: `.primary-nav[hidden]` (0,2,0) beats `.primary-nav` (0,1,0) and UA `[hidden]` (0,0,1). So display flex. Good.

On mobile, `.primary-nav[hidden] { display: none }` (from max-width media) → none. Good.

Now, JS. Let me write:

```js
(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  if (!toggle || !nav) {
    return;
  }

  var mobileQuery = window.matchMedia('(max-width: 767px)');

  function setOpen(isOpen) {
    toggle.setAttribute('aria-expanded', isOpen ? 'true' : 'false');
    if (isOpen) {
      nav.removeAttribute('hidden');
    } else {
      nav.setAttribute('hidden', '');
    }
  }

  function isMenuOpen() {
    return toggle.getAttribute('aria-expanded') === 'true';
  }

  toggle.addEventListener('click', function () {
    setOpen(!isMenuOpen());
  });

  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' && isMenuOpen()) {
      setOpen(false);
      toggle.focus();
    }
  });

  // Close nav links on click while in mobile layout.
  nav.addEventListener('click', function (event) {
    if (mobileQuery.matches && event.target.closest && event.target.closest('a')) {
      setOpen(false);
    }
  });

  // Keep state consistent when crossing the breakpoint.
  function syncState() {
    if (!mobileQuery.matches) {
      // Desktop: always show the row; toggle is hidden by CSS.
      nav.removeAttribute('hidden');
    }
    setOpen(!nav.hasAttribute('hidden'));
  }

  if (typeof mobileQuery.addEventListener === 'function') {
    mobileQuery.addEventListener('change', syncState);
  } else {
    window.addEventListener('resize', syncState);
  }

  syncState();
})();
```

Wait, there's an issue with syncState and setOpen interplay. syncState calls setOpen(!hasAttribute('hidden')). 

On load:
- Mobile: ul has hidden (from HTML). mobileQuery.matches true. syncState: mobile, so skip removeAttribute. setOpen(!true) = setOpen(false). toggle aria-expanded false, nav hidden. Correct.
- Desktop: ul has hidden. mobileQuery.matches false. syncState: removeAttribute hidden. setOpen(!false)=setOpen(true). toggle aria-expanded true, nav no hidden. On desktop CSS shows row. Good.

Now toggle click on mobile: setOpen(!isMenuOpen()). Initially false → setOpen(true) → removes hidden, aria-expanded true. Links visible. Click again → setOpen(false). Good.

Escape: setOpen(false), focus toggle. Good.

The nav link click close: on mobile, clicking a link closes nav. Good. (Won't interfere with desktop since mobileQuery.matches false.)

Edge: When desktop and user clicks toggle — toggle is display:none on desktop, so not clickable. Good.

Let me double check the `event.target.closest` check. If event.target is the <a>, closest('a') returns the a. If target is a child span... there are none, just text. So target is <a>. Good. I guard with `event.target.closest &&` to be safe.

Now, one concern: `setOpen(!nav.hasAttribute('hidden'))` in syncState — after removeAttribute on desktop, hasAttribute false, so setOpen(true). Inside setOpen(true), removes hidden (already removed) and sets aria-expanded true. Fine.

Everything checks out.

Let me reconsider the accessible name of the toggle. Text content "Menu". Good. I'll keep aria-controls and aria-expanded in HTML as specified.

Let me also add aria-label? Not needed since text provides it. But to be safe and explicit per requirement "whose accessible name is 'Menu'", text content suffices. I'll leave text.

Now the title and main content.

Title: "Example Site" or something. I'll use "Acme Co — Accessible Header".

main h1: "Welcome to Acme Co".

Let me write final index.html.

Let me reconsider whether to include `hidden` attribute on the ul in HTML. Yes, for mobile default. And desktop CSS overrides.

Final index.html:

```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Acme Co — Accessible Responsive Header</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <header class="site-header">
    <div class="header-inner">
      <a class="site-name" href="#home">Acme Co</a>
      <nav aria-label="Main">
        <button id="menu-toggle" type="button" aria-controls="primary-nav" aria-expanded="false">Menu</button>
        <ul id="primary-nav" class="primary-nav" hidden>
          <li><a href="#home">Home</a></li>
          <li><a href="#about">About</a></li>
          <li><a href="#pricing">Pricing</a></li>
          <li><a href="#contact">Contact</a></li>
        </ul>
      </nav>
    </div>
  </header>

  <main>
    <h1>Welcome to Acme Co</h1>
    <p>Resize the browser window to see the header adapt. Below 768px the links collapse behind the "Menu" button, which toggles a vertical list. Press <kbd>Escape</kbd> to close and return focus to the button.</p>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

I added type="button" to avoid default form submit behavior (good practice).

Let me double-check the requirement: "a `<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">`". I have that. Good.

Now let me verify no WCAG violations:
- Color contrast: header text #f4f4f4 on #1b1b2f ≈ 15:1 ✓. Toggle white bg #fff with text #1b1b2f ≈ 15:1 ✓. Links #f4f4f4 on header bg ✓.
- Focus visible: outline on focus-visible ✓.
- Language: html lang="en" ✓.
- Landmarks: header, nav aria-label, main ✓.
- Button accessible name "Menu" ✓.
- aria-expanded reflects state ✓.
- Heading: one h1 ✓.

I think this is complete. Let me also make sure I don't have any contrast issue with the accent outline — outlines aren't text, so no contrast requirement.

One more: the `<kbd>` element — fine.

Let me also verify the sticky header doesn't cause issues. It's fine.

I'm confident. Let me write the final answer.

Actually, let me reconsider the mobile layout once more. On mobile, nav is flex column. But nav is also a flex child of header-inner (flex row). nav flex: 1 1 auto. So nav takes remaining width. Inside nav column: toggle (align-self flex-end) then ul. 

But wait — the ul default is display flex (from .primary-nav). On mobile flex-direction column. The ul width: I set width: 100% in mobile. Good, fills nav content width.

Toggle: align-self flex-end. In a column flex, cross axis is horizontal; flex-end = right. Good.

Looks correct.

Let me also make sure there's no issue with `.primary-nav` having both `display: flex` (default) and being a flex column on mobile. The flex-direction: column in mobile overrides. Good.

Also, I should double check: on desktop, nav is flex row. Children: toggle (display none) and ul (display flex row). Since toggle is display none, ul takes the row. Good.

Alright, finalizing.

Let me reconsider: Is there any issue with `margin-inline: auto` for centering container? That's fine, supported in modern browsers.

Let me also ensure the body text color works on main background #12121f. #f4f4f4 on #12121f: very high contrast. Good.

Final answer below.

Actually, let me reconsider one thing about the Escape key and focus. The requirement: "Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle." My handler does setOpen(false) then toggle.focus(). Good.

But there's a subtlety: after setOpen(false), the ul gets hidden attribute → display none. Focus moves to toggle. Good.

Also, I should make sure Escape doesn't do anything when menu is closed (guarded by isMenuOpen()). Good.

Let me finalize.

I'll present the three files.