Let me build this responsive, accessible site header. I need to edit all three files: `index.html`, `style.css`, and `app.js`.

Let me think through the requirements carefully:

1. A `<header>` containing a site-name link and a `<nav aria-label="Main">`.
2. Inside the nav: a `<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">` whose accessible name is "Menu", and a `<ul id="primary-nav">` with exactly 4 links: Home (`#home`), About (`#about`), Pricing (`#pricing`), Contact (`#contact`).
3. Viewport up to 767px: toggle visible, list hidden until toggle clicked. Click opens (aria-expanded=true, links visible stacked vertically), click closes. Escape closes and moves focus back to toggle.
4. Viewport 768px and wider: toggle not visible, 4 links visible on single horizontal row.
5. Page has `<main>` with `<h1>`.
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
    <p>Content goes here.</p>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Now the CSS. I need to think about the responsive behavior. The toggle should be hidden at 768px and wider, and the nav should be a horizontal row. Below 768px, the toggle is visible and the nav is hidden until toggled.

The cleanest approach is to use CSS to control visibility based on media queries, and use JS only for the toggle state (aria-expanded) and to add a class or use the aria-expanded attribute to show/hide the list on mobile.

Let me use the `aria-expanded` attribute in CSS to control visibility. Actually, a common accessible pattern is to use a class like `.is-open` on the nav or to toggle visibility based on `aria-expanded`.

Let me structure the CSS:

```css
:root {
  --bg: #ffffff;
  --fg: #1a1a1a;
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
  background: var(--accent);
  color: var(--accent-fg);
}

.site-name {
  color: var(--accent-fg);
  font-weight: 700;
  font-size: 1.25rem;
  text-decoration: none;
}

.site-name:hover,
.site-name:focus-visible {
  text-decoration: underline;
}

nav {
  display: flex;
  align-items: center;
  gap: 1rem;
}

#menu-toggle {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  padding: 0.5rem 0.9rem;
  font-size: 1rem;
  color: var(--accent-fg);
  background: rgba(255, 255, 255, 0.15);
  border: 2px solid transparent;
  border-radius: 6px;
  cursor: pointer;
}

#menu-toggle:hover {
  background: rgba(255, 255, 255, 0.25);
}

#menu-toggle:focus-visible {
  outline: 3px solid #ffffff;
  outline-offset: 2px;
}

#primary-nav {
  display: flex;
  list-style: none;
  margin: 0;
  padding: 0;
  gap: 1rem;
}

#primary-nav a {
  color: var(--accent-fg);
  font-weight: 600;
  text-decoration: none;
  padding: 0.5rem 0.25rem;
  display: inline-block;
}

#primary-nav a:hover {
  text-decoration: underline;
}

#primary-nav a:focus-visible {
  outline: 3px solid #ffffff;
  outline-offset: 2px;
  border-radius: 2px;
}

main {
  padding: 2rem 1rem;
}

/* Mobile-first: below 768px, nav is hidden unless open */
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
    left: 0;
    background: var(--accent);
    padding: 0.5rem 1rem;
    gap: 0;
    border-top: 1px solid rgba(255, 255, 255, 0.2);
  }

  #primary-nav.is-open {
    display: flex;
  }

  #primary-nav li {
    border-bottom: 1px solid rgba(255, 255, 255, 0.15);
  }

  #primary-nav a {
    display: block;
    padding: 0.75rem 0.25rem;
  }
}

/* Desktop: 768px and wider */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  #primary-nav {
    display: flex;
  }
}
```

Wait, there's an issue with using both `aria-expanded` in CSS and `is-open` class. Let me decide on one approach. Using `aria-expanded` in CSS is actually a nice accessible pattern because it means the state is reflected in the DOM attribute. But some prefer a class. Let me use the `aria-expanded` attribute directly in CSS to avoid needing a class, since the requirement explicitly mentions toggling `aria-expanded`.

Actually, let me reconsider. The requirement says clicking the toggle sets `aria-expanded="true"` and links become visible. I can drive the visibility off the `aria-expanded` attribute in CSS:

```css
@media (max-width: 767px) {
  #primary-nav {
    display: none;
  }
  #primary-nav[aria-hidden="true"] {
    display: none;
  }
  #primary-nav[aria-expanded="true"] {
    display: flex;
  }
}
```

Hmm, but I also want to set `aria-hidden` on the list when closed for screen readers. Actually, that's a nice touch for accessibility. Let me think.

When the menu is closed on mobile, the links are not visible, so we should set `aria-hidden="true"` on the `ul` so screen readers don't announce them. When open, remove `aria-hidden`. Actually, this can get complicated. Let me keep it simpler but still accessible.

Let me use the `aria-expanded` attribute to drive visibility in CSS. That's clean:

```css
@media (max-width: 767px) {
  #menu-toggle { display: inline-flex; }
  #primary-nav {
    display: none;
    flex-direction: column;
    ...
  }
  #primary-nav[aria-expanded="true"] {
    display: flex;
  }
}
```

This way, the JS just toggles `aria-expanded` and the CSS handles visibility. 

But wait — I should consider whether to also set `aria-hidden`. For maximum accessibility, when the nav is hidden, setting `aria-hidden="true"` prevents screen reader users from accessing the links. But since it's display:none, many screen readers will already ignore it. However, some may still read it. To be safe and follow best practices, I'll set `aria-hidden` based on the state in JS.

Actually, let me reconsider the whole approach. There's a subtle issue: on desktop, the nav is always visible, so `aria-hidden` should never be true there. On mobile when closed, `aria-hidden="true"`, when open `aria-hidden="false"`.

Let me have JS manage `aria-expanded` and `aria-hidden` together. But the CSS visibility is driven by `aria-expanded`. That works.

Let me also handle the Escape key and focus management.

Now for the color contrast. The header background is `#0b5cad` (a medium blue) with white text. Let me check contrast. White (#ffffff) on #0b5cad:
- #0b5cad = rgb(11, 92, 173)
- Relative luminance of #0b5cad: 
  - R = 11/255 = 0.0431, G = 92/255 = 0.3608, B = 173/255 = 0.6784
  - Linearize: 
    - R: ((0.0431 + 0.055)/1.055)^2.4 = (0.0976/1.055)^2.4 = (0.0925)^2.4... let me compute. Actually the sRGB to linear: if c <= 0.03928, use c/12.92, else ((c+0.055)/1.055)^2.4.
    - R = 0.0431 > 0.03928, so ((0.0431+0.055)/1.055)^2.4 = (0.0981/1.055)^2.4 = (0.0930)^2.4
      - ln(0.0930) = -2.375, ×2.4 = -5.70, e^-5.70 = 0.00334
    - G = 0.3608 > 0.03928, ((0.3608+0.055)/1.055)^2.4 = (0.4158/1.055)^2.4 = (0.3941)^2.4
      - ln(0.3941) = -0.931, ×2.4 = -2.234, e^-2.234 = 0.1072
    - B = 0.6784 > 0.03928, ((0.6784+0.055)/1.055)^2.4 = (0.7334/1.055)^2.4 = (0.6952)^2.4
      - ln(0.6952) = -0.3636, ×2.4 = -0.8726, e^-0.8726 = 0.4178
  - L = 0.2126×0.00334 + 0.7152×0.1072 + 0.0722×0.4178 = 0.00071 + 0.07667 + 0.03017 = 0.10755
- White luminance = 1.0
- Contrast ratio = (1.0 + 0.05) / (0.10755 + 0.05) = 1.05 / 0.15755 = 6.67

That's 6.67:1, which passes AA for normal text (requires 4.5:1) and even large text. Good.

For the button with rgba(255,255,255,0.15) background over #0b5cad — the text is white, and the button background is mostly the blue underneath (only 15% white), so effectively still close to #0b5cad. White text on that passes. Good.

The body text: #1a1a1a on #ffffff. That's very dark gray on white, contrast is high (~18:1). Passes.

Let me verify the button text contrast more carefully. rgba(255,255,255,0.15) over #0b5cad. The composite: 0.15×255 + 0.85×11 = 38.25 + 9.35 = 47.6 for R. G: 0.15×255 + 0.85×92 = 38.25 + 78.2 = 116.45. B: 0.15×255 + 0.85×173 = 38.25 + 147.05 = 185.3. So composite ≈ rgb(48, 116, 185). White text on this:
- This is a lighter blue, contrast will be lower. Let me compute.
- R = 48/255 = 0.188, G = 116/255 = 0.455, B = 185/255 = 0.725
- Linearize:
  - R: ((0.188+0.055)/1.055)^2.4 = (0.243/1.055)^2.4 = (0.2303)^2.4; ln(0.2303)=-1.468,×2.4=-3.523,e^-3.523=0.0295
  - G: ((0.455+0.055)/1.055)^2.4 = (0.51/1.055)^2.4 = (0.4834)^2.4; ln(0.4834)=-0.727,×2.4=-1.745,e^-1.745=0.1746
  - B: ((0.725+0.055)/1.055)^2.4 = (0.78/1.055)^2.4 = (0.7393)^2.4; ln(0.7393)=-0.302,×2.4=-0.725,e^-0.725=0.4844
  - L = 0.2126×0.0295 + 0.7152×0.1746 + 0.0722×0.4844 = 0.00627 + 0.1249 + 0.03498 = 0.16615
- Contrast = (1.05)/(0.16615+0.05) = 1.05/0.21615 = 4.86

4.86:1, passes AA for normal text. Good, but a bit close. Let me increase the opacity slightly or just make the button background solid to be safe. Actually, let me make the button have a distinct darker background to ensure good contrast. Let me use a darker blue for the button, like rgba(0,0,0,0.2) over the blue, or just a solid darker shade.

Actually, to be safe, let me use a slightly darker accent or give the button its own background. Let me use a background of rgba(0, 0, 0, 0.18) over #0b5cad to darken it:
- Composite: R = 0.82×11 = 9.02, G = 0.82×92 = 75.44, B = 0.82×173 = 141.86 → rgb(9, 75, 142). That's darker, higher contrast with white. 
- Actually simpler: let me just make the button background a solid darker blue, e.g., #094a8d or similar. Let me compute contrast of white on #094a8d:
  - #094a8d = rgb(9, 74, 141)
  - R = 9/255 = 0.0353 < 0.03928 → 0.0353/12.92 = 0.00273
  - G = 74/255 = 0.2902 → ((0.2902+0.055)/1.055)^2.4 = (0.3452/1.055)^2.4 = (0.3272)^2.4; ln(0.3272)=-1.117,×2.4=-2.681,e^-2.681=0.0685
  - B = 141/255 = 0.5529 → ((0.5529+0.055)/1.055)^2.4 = (0.6079/1.055)^2.4 = (0.5762)^2.4; ln(0.5762)=-0.5513,×2.4=-1.323,e^-1.323=0.2663
  - L = 0.2126×0.00273 + 0.7152×0.0685 + 0.0722×0.2663 = 0.00058 + 0.0490 + 0.01923 = 0.0688
  - Contrast = 1.05/(0.0688+0.05) = 1.05/0.1188 = 8.84

That's great contrast. Let me use a darker button background. Actually, let me just use a semi-transparent black overlay which gives a nice hover effect too.

Let me reconsider the design to be clean. I'll use:
- Header background: #0b5cad (blue)
- Site name + links + button text: white
- Button: background rgba(0,0,0,0.18), hover rgba(0,0,0,0.28)
- Focus outline: white 3px

Actually, let me reconsider — maybe I want the links to have an underline on hover but that's fine.

Let me also make sure the toggle button has a clear accessible name "Menu". The text content is "Menu", so the accessible name is "Menu" automatically. Good.

Now, one consideration: on desktop, the toggle is `display:none`, so it won't be focusable or announced. Good. On mobile, it's visible.

Let me also think about whether the nav should have `aria-expanded` on the nav or the button. The requirement says the button has `aria-controls="primary-nav"` and `aria-expanded`. So the button controls the list. Good.

Now let me write the JS:

```js
(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  if (!toggle || !nav) return;

  function openMenu() {
    toggle.setAttribute('aria-expanded', 'true');
    nav.setAttribute('aria-hidden', 'false');
  }

  function closeMenu() {
    toggle.setAttribute('aria-expanded', 'false');
    nav.setAttribute('aria-hidden', 'true');
  }

  toggle.addEventListener('click', function () {
    var isOpen = toggle.getAttribute('aria-expanded') === 'true';
    if (isOpen) {
      closeMenu();
    } else {
      openMenu();
    }
  });

  // Escape closes menu and returns focus to toggle
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' || event.key === 'Esc') {
      if (toggle.getAttribute('aria-expanded') === 'true') {
        closeMenu();
        toggle.focus();
      }
    }
  });
})();
```

Wait, I need to initialize `aria-hidden` on the nav. On desktop it should be visible and not aria-hidden. On mobile when closed, aria-hidden=true. Since CSS controls visibility via `aria-expanded`, I need to be careful.

Actually, let me reconsider the aria-hidden approach. If I set `aria-hidden="true"` on the nav when closed, but the CSS `display:none` is also applied when `aria-expanded="false"` on mobile... that's redundant but fine. When open, `aria-expanded="true"` makes CSS `display:flex`, and `aria-hidden="false"` lets screen readers read it.

But there's a subtlety: on desktop, the nav is always `display:flex` regardless of aria-expanded, and I should NOT set aria-hidden on desktop. Since I only set aria-hidden in the open/close functions which are triggered by the toggle button (only present on mobile), and initially I should set it appropriately.

Let me set the initial state. On page load, the menu is closed, so `aria-expanded="false"` (as given in HTML) and `aria-hidden="true"`. But wait — on desktop, aria-hidden="true" would hide it from screen readers even though it's visually visible. That's a problem.

Hmm. Let me think. On desktop, the toggle button is display:none. The nav is always visible. If I set aria-hidden="true" on the nav, screen readers won't read the links even though they're visible. That's bad.

Options:
1. Don't use aria-hidden at all, rely on CSS display:none on mobile to hide from screen readers.
2. Use JS to set aria-hidden only on mobile (check viewport width).
3. Only manage aria-hidden based on the toggle state, and since the toggle is only interactive on mobile, this is fine — but the initial state matters.

Actually, the cleanest: rely on CSS `display:none` to hide the list from screen readers when closed on mobile. When `display:none`, assistive tech typically doesn't announce the element. So I don't strictly need `aria-hidden`. But best practice for a widget is to use `aria-hidden` on the controlled element when closed. However, given the responsive complexity, let me handle it carefully.

Let me reconsider. The requirement doesn't explicitly ask for `aria-hidden`. It asks for `aria-expanded` toggling. Let me keep it simpler and robust:

- Drive visibility purely with CSS based on `aria-expanded` (mobile) and media query (desktop).
- Add `aria-hidden` management but scoped correctly.

Actually, let me reconsider using a class instead of relying on aria-expanded for CSS display. Using a class like `nav-open` is more robust because aria-expanded in CSS selectors can be slightly less common but is perfectly valid. Let me use aria-expanded since the requirement emphasizes it, and it's a valid approach.

For aria-hidden: Let me only add aria-hidden management. When the menu is closed (mobile), set aria-hidden="true". When open, aria-hidden="false". On desktop, the toggle isn't there so these functions aren't triggered by clicks, but they could be triggered by Escape... but Escape only closes if aria-expanded="true", which on desktop would only be true if... well on desktop the toggle is hidden, so it doesn't really matter. But to be safe, on desktop I should ensure aria-hidden is not "true".

Let me just initialize based on the fact that the toggle only exists meaningfully on mobile. Actually, the toggle is always in the DOM (just display:none on desktop). So Escape could theoretically fire on desktop. But if aria-expanded is false on desktop (initial), Escape does nothing. Good.

The real concern is the initial state. Let me set the initial aria-hidden in JS based on... hmm, but I want it to be correct even before JS loads (graceful degradation). 

Let me think about graceful degradation. Without JS, the nav should still work. On mobile without JS, the list would be... based on CSS, if I use `aria-expanded` to control display, then without JS the aria-expanded is false (from HTML), so the list is hidden on mobile and there's no way to open it (no JS to toggle). That's a graceful degradation issue but acceptable since the task requires JS for the toggle.

Alternatively, without JS, I could make the mobile nav always visible (stacked). That would be better graceful degradation. Let me use a class-based approach where the default CSS shows the list, and JS adds a class to hide it. Hmm, but that complicates.

Let me go with the clean approach and accept that without JS the mobile menu is closed (but visible links are still accessible via... no, they'd be hidden). 

Actually, let me reconsider. A common robust pattern:
- CSS: mobile nav hidden by default (`display:none`), shown when `.is-open` class present OR when `aria-expanded="true"`.
- Actually simplest robust: use a class `is-open` toggled by JS, and CSS shows/hides based on that class. Plus keep aria-expanded in sync for accessibility.

But the requirement explicitly says clicking sets aria-expanded="true" and "links visible". This implies the visibility is tied to aria-expanded. I'll drive CSS visibility off aria-expanded.

For graceful degradation without JS: Hmm. Let me add a fallback. Actually, I think it's fine to require JS for the mobile toggle — that's inherent to the task. But I want the desktop view to work without JS, which it does (media query shows links, hides toggle).

Let me also make sure that even without JS, on mobile, users can still see some navigation. Actually, let me reconsider: maybe I should make the mobile list visible by default without JS, and JS hides it and manages the toggle. 

Pattern:
- Base CSS (mobile): nav list is `display:none` when closed. But to allow graceful degradation, hmm.

You know what, let me keep it clean and driven by aria-expanded. Without JS:
- Desktop (≥768px): links visible, toggle hidden. Works without JS. 
- Mobile (<768px): toggle visible, links hidden (display:none due to aria-expanded=false). User can't open without JS.

This is acceptable. The task is fundamentally about a JS-driven toggle. But let me improve graceful degradation slightly: I could add a `<noscript>` note, but that's overkill.

Actually, wait. Let me reconsider. There might be a cleaner way that also degrades gracefully. What if on mobile, without the open state, the links are still visible but stacked (not hidden)? No — the requirement explicitly says "the list is hidden until the toggle is clicked" on mobile. So it must be hidden by default on mobile. OK.

Let me finalize. I'll drive visibility via aria-expanded in CSS. For aria-hidden, I'll manage it in JS but set it correctly.

For the initial aria-hidden: Let me set it to "true" initially in the HTML? No, on desktop that's bad. 

Hmm, let me think about this differently. The `aria-hidden` on the list:
- Desktop: list is visible and should be readable → aria-hidden should be false/absent.
- Mobile closed: list hidden → aria-hidden true.
- Mobile open: list visible → aria-hidden false.

Since the toggle button is only visible/interactive on mobile, and the JS open/close functions are triggered by the toggle, the only way to trigger these on desktop would be Escape. And Escape only acts if aria-expanded="true". On desktop, aria-expanded starts as "false", so Escape does nothing on desktop. So on desktop, aria-hidden stays at its initial value.

So I need the initial aria-hidden to be "false" (or absent) for desktop correctness, but "true" for mobile closed correctness. Conflict!

Resolution: Set initial aria-hidden based on viewport width in JS. Or, don't use aria-hidden at all and rely on CSS display:none.

Let me just rely on CSS display:none for hiding from screen readers on mobile. This is actually fine and common. When an element is `display:none`, most screen readers won't announce it. So I'll skip aria-hidden to avoid the conflict. This keeps things clean.

But wait, is `display:none` sufficient for accessibility? Generally yes, screen readers respect display:none. But some argue that for a proper widget you should use aria-hidden. However, given the responsive conflict, using display:none is a reasonable and common approach. Many real-world headers do this.

Actually, let me reconsider. I can handle aria-hidden cleanly:

In JS, on load, check `window.matchMedia('(min-width: 768px)')`. If desktop, don't set aria-hidden (leave it false/absent). If mobile, set aria-hidden="true" initially. And in open(), set aria-hidden="false"; in close(), set aria-hidden="true".

But close() would be called on Escape. On desktop, Escape does nothing (since aria-expanded is false). So close() is only meaningfully called on mobile. Good. So:
- Initial: mobile → aria-hidden="true"; desktop → aria-hidden absent/false.
- open(): aria-hidden="false".
- close(): aria-hidden="true".

On desktop, none of these fire (toggle hidden, Escape no-op), so aria-hidden stays absent on desktop. 

Let me implement with matchMedia for the initial state. Actually, simpler: I can just not touch aria-hidden and rely on display:none. But let me do the matchMedia approach for best practice. Hmm, but it adds complexity. Let me weigh.

Actually, you know what, let me reconsider whether display:none alone is "no WCAG violations". WCAG 2.x doesn't strictly require aria-hidden on hidden elements; display:none is acceptable. The main WCAG concerns are contrast, focus visibility, accessible names, keyboard operability, etc. display:none satisfies "content that is hidden is not available to assistive tech" implicitly. So I'll go with display:none and skip aria-hidden to keep it clean and avoid the responsive conflict.

Hmm, but actually there's a subtle point. Let me reconsider. Some accessibility checkers (like axe) may flag that when you have aria-expanded on a button controlling a region, and the region is hidden, you should manage aria-hidden. But axe typically doesn't flag display:none. Let me not overthink — display:none is fine.

Wait, actually, I realize there might be an even cleaner approach that avoids the whole issue: I'll keep the list always with proper visibility via CSS, and NOT set aria-hidden. The requirement only mentions aria-expanded. Let me stick to exactly what's required plus good focus/contrast/keyboard practices.

Let me reconsider the focus management for keyboard users. When the menu opens on mobile, should focus move? Not required. The requirement only says Escape moves focus back to toggle. So I'll keep focus where it is when opening (on the toggle, since the toggle was clicked). That's fine — focus stays on the toggle. Good.

Actually, when you click the toggle, focus is on the toggle. When it opens, focus stays on toggle. That's fine. When Escape is pressed, focus returns to toggle (it's already there, but re-focusing is harmless and handles cases where focus moved into the menu via keyboard). Good.

Let me also consider: should I prevent body scroll or trap focus? Not required. Keep it simple.

Now let me also double check the requirement: "Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle." Yes, I handle that.

Let me also make sure the toggle is only visible on mobile and hidden on desktop via CSS. Yes.

Let me also reconsider the media query boundaries:
- Up to 767px: mobile (toggle visible, list hidden until toggled).
- 768px and wider: desktop (toggle hidden, list horizontal row).

`@media (max-width: 767px)` for mobile, `@media (min-width: 768px)` for desktop. Good. There's no gap or overlap.

Let me also add a base (mobile-first) style and then the desktop override, OR desktop-first then mobile override. Let me do mobile-first: base styles apply to all, then `@media (min-width: 768px)` overrides for desktop. This is cleaner.

Mobile-first plan:
- Base: nav is flex (toggle + list in a row). List is... hmm. On mobile, the list should be hidden by default (display:none) and shown when aria-expanded=true. But base style would apply the display:none. Then desktop override makes it always flex and shows links.

Let me structure:
- Base (applies to all, including mobile): 
  - `.site-header` flex row.
  - `nav` flex row.
  - `#menu-toggle` — visible by default (so it shows on mobile).
  - `#primary-nav` — `display:none` (hidden on mobile by default).
- `@media (min-width: 768px)`:
  - `#menu-toggle` → `display:none`.
  - `#primary-nav` → `display:flex` (always visible), row.
- For mobile open state: `#primary-nav[aria-expanded="true"]` → `display:flex; flex-direction:column; position:absolute; ...`.

Wait, but if base has `#primary-nav { display:none }` and mobile-open has `display:flex`, and desktop has `display:flex`, that works. On desktop, the `aria-expanded` selector also matches but `display:flex` is what we want anyway.

Let me make sure the mobile-open styles are scoped to mobile so they don't apply weirdly on desktop. I'll put the `#primary-nav[aria-expanded="true"]` absolute positioning inside the mobile media query. On desktop, the list is a flex row anyway (display:flex from the desktop query), and aria-expanded=true would also set display:flex (same). The absolute positioning would only be in the mobile query, so it won't apply on desktop. Good.

Let me write it:

```css
/* Base / mobile-first */
.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1rem;
  background: var(--header-bg);
  color: var(--header-fg);
}

.site-header nav {
  display: flex;
  align-items: center;
  gap: 1rem;
}

.site-name {
  color: var(--header-fg);
  font-weight: 700;
  font-size: 1.25rem;
  text-decoration: none;
}

#menu-toggle {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  padding: 0.5rem 0.9rem;
  font: inherit;
  font-weight: 600;
  color: var(--header-fg);
  background: var(--btn-bg);
  border: 2px solid transparent;
  border-radius: 6px;
  cursor: pointer;
}

#menu-toggle:hover { background: var(--btn-bg-hover); }
#menu-toggle:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#primary-nav {
  display: none;   /* hidden on mobile by default */
  margin: 0;
  padding: 0;
  list-style: none;
}

#primary-nav a {
  color: var(--header-fg);
  font-weight: 600;
  text-decoration: none;
  display: block;
  padding: 0.5rem 0.25rem;
}
#primary-nav a:hover { text-decoration: underline; }
#primary-nav a:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
  border-radius: 2px;
}

/* Mobile open state */
@media (max-width: 767px) {
  #primary-nav[aria-expanded="true"] {
    display: flex;
    flex-direction: column;
    position: absolute;
    top: 100%;
    left: 0;
    right: 0;
    background: var(--header-bg);
    border-top: 1px solid var(--divider);
    padding: 0.25rem 0.75rem 0.75rem;
  }
  #primary-nav[aria-expanded="true"] a {
    padding: 0.75rem 0.25rem;
    border-bottom: 1px solid var(--divider);
  }
}

/* Desktop */
@media (min-width: 768px) {
  #menu-toggle { display: none; }
  #primary-nav {
    display: flex;
    flex-direction: row;
    gap: 1.25rem;
  }
  #primary-nav li { display: block; }
  #primary-nav a {
    display: inline;
    padding: 0.25rem 0;
  }
}
```

Hmm, the `#primary-nav[aria-expanded="true"]` absolute positioning with `left:0; right:0` makes it full width, which is good for a mobile dropdown. But the nav is inside the header which should be `position: relative` so the absolute positioning is relative to the header. Let me add `position: relative` to `.site-header`.

Let me add that.

Also, I should double-check: on desktop, `#primary-nav[aria-expanded="true"]` — the mobile media query won't apply (min-width 768), so the absolute positioning won't apply on desktop. Good. On desktop, the desktop query sets `display:flex; flex-direction:row`. Good.

Now, the button background. Let me define:
- `--header-bg: #0b5cad;`
- `--header-fg: #ffffff;`
- `--btn-bg: rgba(0, 0, 0, 0.18);`
- `--btn-bg-hover: rgba(0, 0, 0, 0.30);`
- `--focus: #ffffff;` (or a bright color)
- `--divider: rgba(255, 255, 255, 0.2);`

Wait, focus outline white on the blue button — white outline on white text? The outline is around the button which has a dark-ish background, so white outline is visible. But the button text is white too. The outline is offset by 2px and drawn outside the button border, so it's on the header blue background. White outline on blue #0b5cad — is that visible? Blue #0b5cad and white... contrast is 6.67:1, so yes visible. Good. Actually, let me use a more visible focus color. Maybe a yellow or a darker outline. Let me use a focus outline that's clearly visible. White works but let me consider #ffd166 (a bright yellow) for maximum visibility. Actually, white with offset is fine and clean. Let me keep white but maybe make it thicker. 3px white with 2px offset is good.

Hmm, actually for the nav links focus, white outline on blue background is fine.

Let me reconsider the button text contrast once more with btn-bg rgba(0,0,0,0.18) over #0b5cad:
- Composite R = 0.82×11 = 9.02, G = 0.82×92 = 75.44, B = 0.82×173 = 141.86 → rgb(9, 75, 142). 
- I computed earlier white on rgb(9,74,141) ≈ 8.84:1. Great, passes.

For hover rgba(0,0,0,0.30): R = 0.7×11 = 7.7, G = 0.7×92 = 64.4, B = 0.7×173 = 121.1 → rgb(8, 64, 121). Even darker, higher contrast. Good.

Now the body content. Let me make the h1 and some paragraph. Body bg white, text #1a1a1a. Good contrast.

Let me also add a bit of content to main so it's not empty, but keep h1 as required.

Let me reconsider the accessible name of the toggle. The button text is "Menu". That's the accessible name. Good. But on desktop, the button is display:none, so it's not announced. That's fine.

Wait, one concern: the requirement says the button's accessible name is "Menu". If I put text "Menu" inside, the accessible name is "Menu". Good. But maybe I should add an icon? No, keep it simple with just text "Menu". Actually, some designs use a hamburger icon + "Menu" text. But plain "Menu" text is cleanest and guarantees the accessible name. Let me keep just "Menu".

Now let me also think about whether the nav needs `aria-label="Main"`. Yes, requirement says `<nav aria-label="Main">`. I have that.

Let me also reconsider: should the header have a class or id? Requirement says "A `<header>` containing a site-name link and a `<nav aria-label="Main">`." It doesn't specify the header needs an id. I'll add a class `site-header` for styling. That's fine.

Let me reconsider the site-name link. It should link to `#home` (Home). Actually, requirement says the nav links are Home (#home), etc. The site-name link — where does it go? Typically to the homepage. Let me make it `href="#home"` to be consistent, or `href="/"`. The requirement doesn't specify. Let me make it `#home` — no wait, that might be confusing with the Home link. Let me just make the site name link to `#home` as the homepage. Actually, it's common for the site name to go to the home page. Let me use `#home`. Hmm, but then there are two links to #home (site name and Home nav link). That's fine and common.

Actually, let me reconsider. The requirement only specifies the 4 nav links. The site-name link destination is up to me. I'll use `#home` for the site name (homepage). That's reasonable.

Let me now also handle the case where Escape should only close when the menu is actually open. I check aria-expanded === 'true'. Good.

Let me also consider: when Escape closes, I call closeMenu() then toggle.focus(). Since focus is likely already on the toggle (if opened by click), re-focusing is harmless. If focus moved into the nav via tab, Escape returns it to toggle. Good.

Let me also consider window resize. If user opens menu on mobile then resizes to desktop, the menu becomes a horizontal row (display:flex from desktop query) regardless of aria-expanded. The aria-expanded would still be "true" but that's harmless on desktop since the desktop query sets display:flex. When they resize back to mobile, aria-expanded="true" means the list shows. That's acceptable behavior. If they resize to desktop and back, the state persists, which is fine. Not a big deal for this task.

Actually, to be safe, I could reset the menu state on resize, but it's not required. Let me keep it simple.

Let me also double check the focus-visible styles work. `:focus-visible` is supported in modern browsers. Good. For the toggle and links. Good.

Let me reconsider whether I need `aria-haspopup` on the toggle. Since it controls a nav list (not a menu widget per se), `aria-haspopup="true"` could be added but isn't required. The requirement doesn't mention it. I'll leave it out to match the spec exactly. Actually, `aria-haspopup` is typically for menus/dialogs. For a nav toggle, it's optional. I'll omit it.

Now, let me reconsider the requirement point 3 more carefully: "Clicking the toggle opens the list (aria-expanded="true", links visible and stacked vertically)". So on mobile open, links stacked vertically. My mobile-open style uses flex-direction:column. Good. "clicking again closes it." Toggle. Good.

Point 4: "the toggle is not visible and the 4 links are visible on a single horizontal row." Desktop: toggle display:none, links display:flex row. Good.

Let me finalize all the code.

Let me write the HTML:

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
      <button
        id="menu-toggle"
        type="button"
        aria-controls="primary-nav"
        aria-expanded="false">
        Menu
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
    <p>This page demonstrates a responsive, accessible site header. Resize the browser window (or view on a narrow screen) to see the menu toggle appear, and try opening the menu with the keyboard.</p>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

I added `type="button"` to the button to prevent it from acting as a submit button if inside a form (good practice).

Now the CSS. Let me refine and finalize.

```css
:root {
  --header-bg: #0b5cad;
  --header-fg: #ffffff;
  --btn-bg: rgba(0, 0, 0, 0.18);
  --btn-bg-hover: rgba(0, 0, 0, 0.30);
  --focus: #ffffff;
  --divider: rgba(255, 255, 255, 0.22);
  --page-bg: #ffffff;
  --page-fg: #191919;
}

*,
*::before,
*::after {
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
  position: relative;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1rem;
  background: var(--header-bg);
  color: var(--header-fg);
}

.site-header nav {
  display: flex;
  align-items: center;
  gap: 1rem;
}

.site-name {
  color: var(--header-fg);
  font-weight: 700;
  font-size: 1.25rem;
  text-decoration: none;
}

.site-name:hover,
.site-name:focus-visible {
  text-decoration: underline;
}

#menu-toggle {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 2.5rem;
  padding: 0.5rem 0.9rem;
  font: inherit;
  font-weight: 600;
  color: var(--header-fg);
  background: var(--btn-bg);
  border: 2px solid transparent;
  border-radius: 6px;
  cursor: pointer;
}

#menu-toggle:hover {
  background: var(--btn-bg-hover);
}

#menu-toggle:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

#primary-nav {
  display: none;
  margin: 0;
  padding: 0;
  list-style: none;
}

#primary-nav a {
  color: var(--header-fg);
  font-weight: 600;
  text-decoration: none;
  display: block;
  padding: 0.6rem 0.35rem;
}

#primary-nav a:hover {
  text-decoration: underline;
}

#primary-nav a:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
  border-radius: 2px;
}

/* Mobile: list shown only when the toggle has aria-expanded="true" */
@media (max-width: 767px) {
  #primary-nav[aria-expanded="true"] {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    position: absolute;
    top: 100%;
    left: 0;
    right: 0;
    background: var(--header-bg);
    border-top: 1px solid var(--divider);
    padding: 0.25rem 0.5rem 0.75rem;
  }

  #primary-nav[aria-expanded="true"] a {
    padding: 0.8rem 0.35rem;
    border-bottom: 1px solid var(--divider);
  }

  #primary-nav[aria-expanded="true"] li:last-child a {
    border-bottom: 0;
  }
}

/* Desktop (768px and wider) */
@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  #primary-nav {
    display: flex;
    flex-direction: row;
    align-items: center;
    gap: 1.25rem;
  }

  #primary-nav a {
    display: inline;
    padding: 0.25rem 0;
  }
}

main {
  max-width: 48rem;
  margin: 0 auto;
  padding: 2rem 1rem;
}

h1 {
  margin-top: 0;
}
```

Wait, I have `#primary-nav[aria-expanded="true"]` in the mobile query. But on desktop, this selector doesn't apply (it's inside max-width:767px). On desktop, the desktop query sets `#primary-nav { display:flex }`. But there's a specificity consideration: `#primary-nav[aria-expanded="true"]` in mobile vs `#primary-nav` in desktop — different media queries so no conflict. Good.

But wait, there's a subtle issue. The base `#primary-nav { display:none }` applies to all. On desktop, the

Time is up. Stop thinking and write the final answer now.