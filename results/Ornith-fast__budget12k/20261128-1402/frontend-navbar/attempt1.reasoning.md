Let me build a responsive, accessible site header using plain HTML, CSS, and JavaScript.

Let me plan out the requirements:

1. A `<header>` containing a site-name link and a `<nav aria-label="Main">`.
2. Inside the nav: a `<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">` whose accessible name is "Menu", and a `<ul id="primary-nav">` with exactly 4 links, in this order: Home (`#home`), About (`#about`), Pricing (`#pricing`), Contact (`#contact`).
3. Viewport width up to 767px: the toggle is visible and the list is hidden until the toggle is clicked. Clicking the toggle opens the list (`aria-expanded="true"`, links visible and stacked vertically); clicking again closes it. Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle.
4. Viewport width 768px and wider: the toggle is not visible and the 4 links are visible on a single horizontal row.
5. The page has a `<main>` with an `<h1>`.
6. No WCAG 2 A/AA accessibility violations (colour contrast included).

Let me write the HTML:

```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Accessible Responsive Header</title>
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

Now the CSS. I need to make sure color contrast is WCAG 2 A/AA compliant (at least 4.5:1 for normal text).

Let me pick colors:
- Header background: dark navy (#1a2b45)
- Text: light (#f5f5f5) - good contrast

Let me compute contrast. #1a2b45 is dark. #f5f5f5 is near white. That's high contrast.

Let me design:

```css
:root {
  --header-bg: #1a2b45;
  --header-text: #f5f5f5;
  --accent: #4c9aff;
  --link-hover: #ffffff;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  line-height: 1.5;
}

.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1.5rem;
  background-color: var(--header-bg);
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

nav {
  display: flex;
  align-items: center;
  gap: 1rem;
}

#menu-toggle {
  display: none; /* hidden on large screens */
  background-color: transparent;
  color: var(--header-text);
  border: 2px solid var(--accent);
  border-radius: 4px;
  padding: 0.4rem 0.75rem;
  font-size: 1rem;
  cursor: pointer;
}

#menu-toggle:hover,
#menu-toggle:focus-visible {
  background-color: var(--accent);
  color: var(--header-bg);
}

#primary-nav {
  display: flex;
  list-style: none;
  margin: 0;
  padding: 0;
  gap: 1.25rem;
}

#primary-nav a {
  color: var(--header-text);
  text-decoration: none;
  font-weight: 500;
}

#primary-nav a:hover,
#primary-nav a:focus-visible {
  color: var(--accent);
  text-decoration: underline;
}

main {
  padding: 2rem 1.5rem;
}

/* Mobile styles: up to 767px */
@media (max-width: 767px) {
  #menu-toggle {
    display: inline-block;
  }

  #primary-nav {
    display: none;
    flex-direction: column;
    width: 100%;
    position: absolute;
    top: 100%;
    left: 0;
    background-color: var(--header-bg);
    padding: 0.5rem 1.5rem;
    border-top: 1px solid rgba(255,255,255,0.1);
  }

  #primary-nav.is-open {
    display: flex;
  }

  .site-header {
    position: relative;
    flex-wrap: wrap;
  }
}
```

Wait, I need to think about the toggle visibility logic. On mobile, the toggle is visible and list hidden. On desktop, toggle hidden and list visible in a row.

I could handle this purely with CSS (toggle display based on media queries), and use JS only for the `is-open` class on mobile. That's a clean approach.

But there's a subtlety: the `aria-expanded` state needs to be managed by JS. And the "list hidden until toggle is clicked" on mobile is handled by CSS `display: none` + `is-open` toggling.

Let me reconsider. On desktop (768px+), the list should always be visible in a row, and toggle hidden. On mobile (up to 767px), toggle visible, list hidden by default, shown when `is-open`.

CSS approach:
- Default (desktop first or mobile first?). Let me use mobile-first or desktop-first. Let me use a base style that's desktop, then override for mobile. Actually, let me think about which is cleaner.

Let me do desktop-first for the nav since the default state (row) is desktop.

Actually, let me reconsider the approach. I'll set up:

Base CSS (applies everywhere, desktop default):
- `#menu-toggle { display: none; }` — hidden by default
- `#primary-nav { display: flex; flex-direction: row; }` — visible row

Mobile (`@media (max-width: 767px)`):
- `#menu-toggle { display: inline-block; }` — visible
- `#primary-nav { display: none; flex-direction: column; }` — hidden
- `#primary-nav.is-open { display: flex; }` — shown when open

This is clean. The JS just toggles `is-open` and `aria-expanded` on mobile.

But wait — should the JS also handle the case? On desktop, clicking doesn't happen because toggle is hidden. So JS toggle only matters on mobile. That's fine.

However, there's a concern: if someone resizes from mobile to desktop while menu is open, the `is-open` class remains but CSS makes it display flex in row anyway. And toggle becomes hidden. That's acceptable. But to be safe, maybe reset `is-open` when going to desktop. Actually, let me keep it simple but robust. I could use a resize handler to reset state when crossing the breakpoint. But that might be over-engineering. Let me consider the requirement carefully.

The requirements don't mention resize behavior explicitly. But for robustness, I'll add a check. Actually, let me keep it clean and handle resize to reset the menu when on desktop. Hmm, but if I reset on resize to desktop, then when user goes back to mobile they'd have to reopen. That's fine and expected.

Actually, let me not over-complicate. Let me just handle the toggle click and Escape key. The CSS media queries handle the visual state. I'll add a small resize handler that closes the menu if it becomes open and we're on desktop, to keep things consistent. Actually, this is a nice touch for accessibility. Let me include it but keep it minimal.

Let me think about the Escape key requirement: "Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle."

So:
```js
document.addEventListener('keydown', (e) => {
  if (e.key === 'Escape' && isOpen && window.innerWidth <= 767) {
    closeMenu();
    toggleButton.focus();
  }
});
```

Actually, should Escape work only on mobile? The menu is only openable on mobile. On desktop it's always visible. So Escape handling when open makes sense. Since isOpen can only be true on mobile (toggle hidden on desktop), let me just check isOpen. But to be safe with resize, I'll gate on mobile width too. Actually, let me just gate on isOpen since that's the actual state. But if I close on resize to desktop, isOpen becomes false, so Escape won't do anything. Good.

Hmm, but what if the menu is open on mobile and user presses Escape — close and focus toggle. Good.

Let me write the JS:

```js
(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');
  var MOBILE_BREAKPOINT = 768; // 768px and wider = desktop

  function isMobile() {
    return window.innerWidth < MOBILE_BREAKPOINT;
  }

  function openMenu() {
    nav.classList.add('is-open');
    toggle.setAttribute('aria-expanded', 'true');
  }

  function closeMenu() {
    nav.classList.remove('is-open');
    toggle.setAttribute('aria-expanded', 'false');
  }

  function toggleMenu() {
    if (nav.classList.contains('is-open')) {
      closeMenu();
    } else {
      openMenu();
    }
  }

  toggle.addEventListener('click', function () {
    if (isMobile()) {
      toggleMenu();
    }
  });

  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' && nav.classList.contains('is-open')) {
      closeMenu();
      toggle.focus();
    }
  });

  // Reset menu state when crossing the breakpoint to desktop
  window.addEventListener('resize', function () {
    if (!isMobile() && nav.classList.contains('is-open')) {
      closeMenu();
    }
  });
})();
```

This is clean. Let me double-check the breakpoint logic. Requirement 3: "Viewport width up to 767px" → mobile. Requirement 4: "Viewport width 768px and wider" → desktop. So mobile is `< 768`, i.e., `innerWidth < 768`. And CSS `max-width: 767px`. These align: at exactly 767px it's mobile, at 768px desktop. `innerWidth < 768` means 767 and below is mobile. Good.

Now let me verify color contrast.

Header background: #1a2b45. Let me compute its relative luminance.
- R = 0x1a = 26, G = 0x2b = 43, B = 0x45 = 69.
- Normalize: r = 26/255 = 0.102, g = 43/255 = 0.169, b = 69/255 = 0.271.
- sRGB to linear: for each, if <= 0.03928, divide by 12.92; else ((x+0.055)/1.055)^2.4.
  - r: (0.102+0.055)/1.055 = 0.1585/1.055 = 0.1502; ^2.4 = ? ln(0.1502) = -1.896, *2.4 = -4.55, e^-4.55 = 0.01056. So r_lin ≈ 0.0106.
  - g: (0.169+0.055)/1.055 = 0.224/1.055 = 0.2123; ^2.4: ln(0.2123) = -1.549, *2.4 = -3.718, e^-3.718 = 0.0243. g_lin ≈ 0.0243.
  - b: (0.271+0.055)/1.055 = 0.326/1.055 = 0.309; ^2.4: ln(0.309) = -1.174, *2.4 = -2.818, e^-2.818 = 0.0597. b_lin ≈ 0.0597.
- L = 0.2126*r + 0.7152*g + 0.0722*b = 0.2126*0.0106 + 0.7152*0.0243 + 0.0722*0.0597
  = 0.00225 + 0.01738 + 0.00431 = 0.02394.

Text #f5f5f5:
- R=G=B=245. 245/255 = 0.9608. (0.9608+0.055)/1.055 = 1.0158/1.055 = 0.9629; ^2.4: ln(0.9629) = -0.0378, *2.4 = -0.0907, e^-0.0907 = 0.9133. So L ≈ 0.9133 (same for all channels).

Contrast ratio = (L1 + 0.05)/(L2 + 0.05) = (0.9133 + 0.05)/(0.02394 + 0.05) = 0.9633/0.07394 = 13.03.

That's well above 4.5:1. 

For the accent #4c9aff on #1a2b45 (used for button hover and link hover):
- #4c9aff: R=0x4c=76, G=0x9a=154, B=0xff=255.
  - r = 76/255 = 0.298; (0.298+0.055)/1.055 = 0.353/1.055 = 0.3346; ^2.4: ln(0.3346) = -1.095, *2.4 = -2.628, e^-2.628 = 0.0721. r_lin ≈ 0.0721.
  - g = 154/255 = 0.604; (0.604+0.055)/1.055 = 0.659/1.055 = 0.6246; ^2.4: ln(0.6246) = -0.4707, *2.4 = -1.130, e^-1.130 = 0.3230. g_lin ≈ 0.3230.
  - b = 255/255 = 1.0; (1.0+0.055)/1.055 = 1.0; ^2.4 = 1.0. b_lin = 1.0.
  - L = 0.2126*0.0721 + 0.7152*0.3230 + 0.0722*1.0 = 0.01533 + 0.2310 + 0.0722 = 0.3185.
- Contrast with header bg L=0.02394: (0.3185+0.05)/(0.02394+0.05) = 0.3685/0.07394 = 4.98. 

That's above 4.5:1, good for the button hover state. But it's close. For normal text it should be fine, but let me double check the button text. The button default text is #f5f5f5 on #1a2b45 which is 13:1. Good. The hover state is #1a2b45 text on #4c9aff background = 4.98:1. That passes AA for normal text (4.5:1). Good, but it's borderline. Let me make the accent a bit darker to be safe, or just keep it. Actually 4.98 is fine for AA normal text. But let me consider making it safer. Let me use a slightly darker blue for accent, like #3a86ff or #2b7de9. Actually, let me reconsider.

Hmm, actually the link hover uses accent on the header background (#1a2b45). That's #4c9aff on #1a2b45 = 4.98:1. Fine for normal text.

But wait, when the mobile menu is open, the links are on the same header background. So link hover accent on header bg = 4.98. Fine.

Let me keep #4c9aff but maybe darken slightly to be safe. Let me use #4d93ff... actually let me just compute a safer accent. Let me use #3f8bff.

Actually, let me reconsider the whole palette to ensure all states pass comfortably.

Let me use:
- Header bg: #12253f (darker navy) — even better contrast.
- Text: #f5f5f5.
- Accent: #5aa9ff (lighter, for hover accents) — but need to check contrast on bg.

Hmm, lighter accent on dark bg might drop below 4.5. Let me just verify.

Actually, the safest approach: use accent for hover states only, and ensure the resting state has full contrast. The resting link/text color is #f5f5f5 on #12253f (very high contrast). The hover accent on dark bg needs 4.5:1.

Let me compute #5aa9ff on #12253f:
- #12253f: R=18, G=37, B=63.
  - r=18/255=0.0706; <=0.03928? No, 0.0706>0.03928. (0.0706+0.055)/1.055=0.1256/1.055=0.1191; ^2.4: ln(0.1191)=-2.128, *2.4=-5.107, e^-5.107=0.00605. r_lin≈0.00605.
  - g=37/255=0.145; (0.145+0.055)/1.055=0.2/1.055=0.1896; ^2.4: ln(0.1896)=-1.663,*2.4=-3.991,e^-3.991=0.0185. g_lin≈0.0185.
  - b=63/255=0.247; (0.247+0.055)/1.055=0.302/1.055=0.2863; ^2.4: ln(0.2863)=-1.251,*2.4=-3.002,e^-3.002=0.0497. b_lin≈0.0497.
  - L=0.2126*0.00605+0.7152*0.0185+0.0722*0.0497=0.001286+0.01323+0.003589=0.0181.
- #5aa9ff: R=90,G=169,B=255.
  - r=90/255=0.353; (0.353+0.055)/1.055=0.408/1.055=0.3867; ^2.4: ln(0.3867)=-0.950,*2.4=-2.281,e^-2.281=0.1022. r_lin≈0.1022.
  - g=169/255=0.663; (0.663+0.055)/1.055=0.718/1.055=0.6806; ^2.4: ln(0.6806)=-0.3848,*2.4=-0.9235,e^-0.9235=0.3971. g_lin≈0.3971.
  - b=1.0; b_lin=1.0.
  - L=0.2126*0.1022+0.7152*0.3971+0.0722*1.0=0.02173+0.2840+0.0722=0.3779.
- Contrast (accent on bg): (0.3779+0.05)/(0.0181+0.05)=0.4279/0.0681=6.28. 

That's comfortably above 4.5:1. So #5aa9ff on #12253f gives 6.28:1. 

Let me use:
- Header bg: #12253f
- Text: #f5f5f5
- Accent: #5aa9ff

Actually wait, I should double-check the button border and text. The button default: text #f5f5f5 on transparent (shows header bg) with border #5aa9ff. The accessible name "Menu" is #f5f5f5 text on #12253f bg = high contrast. Good.

Button hover: I said background becomes accent #5aa9ff with text #12253f. Contrast #12253f on #5aa9ff = 6.28:1 (same ratio). Good.

Hmm, but actually let me reconsider — do I want the button border to be accent? If border is accent and text is white, that's fine. Let me simplify: button has text #f5f5f5, border 2px solid #5aa9ff. On hover, background #5aa9ff, text #12253f.

Actually, to keep it simpler and ensure contrast, let me not overthink. The resting button text is white on dark bg. Fine.

Let me also make sure focus-visible styles are clear for keyboard users.

Now, one more consideration: the `nav` flex layout. On mobile, when the menu is closed, the nav contains just the toggle (list is display:none). When open, the list appears below. But the nav is `display: flex; align-items: center`. The list, when open, is absolutely positioned (I added position: absolute in mobile). Let me make sure that works.

Actually, let me reconsider the mobile layout. When open, I want the links stacked vertically below the header. Using position: absolute with top: 100% and the header position: relative. That works. The list width 100%.

But there's a subtlety: when the list is display:none (closed), it doesn't take space. When open (display:flex), it's absolutely positioned so it floats over content. That's a common mobile pattern. Good.

Let me refine the CSS. Let me also add a max-width to the list so it doesn't stretch too wide, but width:100% with left:0 is fine.

Let me reconsider: should I use `display: none` for the closed list on mobile, or `max-height: 0`/visibility hidden? For accessibility, `display: none` removes from a11y tree when closed, which is good — the links shouldn't be focusable when hidden. And `aria-expanded` reflects state. When closed, links are not in the accessibility tree (display:none), so they're not focusable. Good.

Actually, there's a subtle point: with `display:none`, the links are removed from accessibility tree. When we open (display:flex), they reappear. The `aria-expanded` toggling keeps it in sync. This is a standard pattern. Good.

Let me also think: on desktop, the list is always display:flex (row), toggle display:none. So on desktop, the toggle isn't focusable (display:none). Good — no need to worry about it.

Now let me reconsider whether JS `toggle.click()` handler should be gated on isMobile(). Since the toggle is display:none on desktop, it's not focusable/clickable, so the handler won't fire. But defensively gating is fine. Actually, if display:none, click events won't fire on it. So gating is redundant but harmless. I'll keep it for clarity, or remove it. Let me keep it simple and just always toggle; since it can only be interacted with on mobile, it's fine. Actually, let me keep the gate to be safe and explicit. Hmm, but if I gate and someone has JS but the toggle somehow is visible on desktop... it won't be. Let me just always toggle on click. Simpler.

Wait, but there's a consideration: what if the page loads on desktop, user resizes to mobile — toggle becomes visible, list is display:none (closed), aria-expanded false. User clicks, menu opens. Good. What if loads on mobile, user opens menu, resizes to desktop — toggle hidden, but is-open class still there. CSS: on desktop, #primary-nav is display:flex row regardless of is-open. So it shows as row. Good. And I have a resize handler to close it, but even without, CSS handles display. The is-open class on desktop is harmless because CSS desktop rule sets display:flex. Actually, let me double check: my desktop rule is `#primary-nav { display: flex; }` (base). Mobile rule overrides to `display: none` and `is-open` → `display: flex`. So on desktop, regardless of is-open, it's display:flex. 

But wait, the resize handler closes the menu when going to desktop. That removes is-open. That's fine and clean. But is it necessary? Without it, on desktop the menu shows as a row (correct), is-open class lingers but harmless. When resizing back to mobile, is-open is gone, so menu shows closed. That's actually the desired behavior! If I DIDN'T have the resize handler, then: open on mobile → resize to desktop (row shows, is-open lingers) → resize back to mobile (is-open still there, so menu shows OPEN). That might be surprising but arguably fine. With the resize handler: open on mobile → resize to desktop (menu closes, is-open removed) → resize to mobile (menu shows closed). Both are acceptable. I'll keep the resize handler for cleaner state management.

Hmm, actually, let me reconsider. Removing is-open on resize to desktop means the menu closes. That's good UX. Keep it.

Let me also handle the case where Escape should restore focus. When Escape closes, focus goes to toggle. Good.

Now, let me also consider: should the toggle have an icon or just text "Menu"? Requirement says accessible name is "Menu". I'll just use text "Menu". Simple.

Let me also add a hamburger consideration? Not required. Just text "Menu" is fine and meets the accessible name requirement.

Let me finalize the files.

Actually, let me reconsider the CSS for the header on mobile. The header is `display: flex; justify-content: space-between`. On mobile, the site-name and nav (containing toggle) are on the same row, and the list is absolutely positioned below. That works.

But when the list is open on mobile, it's absolutely positioned below the header, covering content. That's fine.

Let me write final CSS:

```css
:root {
  --header-bg: #12253f;
  --header-text: #f5f5f5;
  --accent: #5aa9ff;
  --accent-text: #12253f;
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
  color: #1a1a1a;
  background: #ffffff;
}

.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1.5rem;
  background-color: var(--header-bg);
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

/* The nav row: toggle + list */
nav {
  display: flex;
  align-items: center;
  gap: 1rem;
}

#menu-toggle {
  display: none; /* hidden on desktop (768px+) */
  background-color: transparent;
  color: var(--header-text);
  border: 2px solid var(--accent);
  border-radius: 4px;
  padding: 0.4rem 0.75rem;
  font: inherit;
  font-size: 1rem;
  line-height: 1.2;
  cursor: pointer;
}

#menu-toggle:hover,
#menu-toggle:focus-visible {
  background-color: var(--accent);
  color: var(--accent-text);
  outline: none;
}

#menu-toggle:focus-visible {
  outline: 3px solid #fff;
  outline-offset: 2px;
}

#primary-nav {
  display: flex;
  list-style: none;
  margin: 0;
  padding: 0;
  gap: 1.25rem;
}

#primary-nav a {
  color: var(--header-text);
  text-decoration: none;
  font-weight: 500;
  padding: 0.25rem 0;
}

#primary-nav a:hover,
#primary-nav a:focus-visible {
  color: var(--accent);
  text-decoration: underline;
  outline: none;
}

#primary-nav a:focus-visible {
  outline: 3px solid #fff;
  outline-offset: 4px;
  border-radius: 2px;
}

main {
  padding: 2rem 1.5rem;
  max-width: 80rem;
  margin: 0 auto;
}

h1 {
  margin-top: 0;
}

/* Mobile: up to 767px */
@media (max-width: 767px) {
  .site-header {
    position: relative;
    flex-wrap: wrap;
  }

  #menu-toggle {
    display: inline-block;
  }

  #primary-nav {
    display: none;
    flex-direction: column;
    width: 100%;
    gap: 0;
    position: absolute;
    top: 100%;
    left: 0;
    background-color: var(--header-bg);
    padding: 0.5rem 1.5rem 1rem;
    border-top: 1px solid rgba(255, 255, 255, 0.15);
  }

  #primary-nav.is-open {
    display: flex;
  }

  #primary-nav li {
    width: 100%;
  }

  #primary-nav a {
    display: block;
    padding: 0.65rem 0.25rem;
    border-bottom: 1px solid rgba(255, 255, 255, 0.1);
  }
}
```

Wait, there's an issue with the focus-visible outline on the header links — the outline color is white (#fff) on the header which is fine, but on the main content links there are none. That's fine.

Hmm, but the `#primary-nav a:focus-visible` outline white on header bg — good visibility.

Let me reconsider the `#menu-toggle:focus-visible` — I set outline 3px solid #fff. On the header bg that's visible. Good. But I also set `outline: none` in the hover/focus block above it, then redefine below. Let me consolidate to avoid confusion. Let me remove the `outline: none` from hover block and just have focus-visible set outline. Actually the hover block sets `outline: none` which is fine because hover isn't focus. But then focus-visible re-adds outline. Let me clean up:

```css
#menu-toggle {
  ...
}

#menu-toggle:hover {
  background-color: var(--accent);
  color: var(--accent-text);
}

#menu-toggle:focus-visible {
  background-color: var(--accent);
  color: var(--accent-text);
  outline: 3px solid #fff;
  outline-offset: 2px;
}
```

That's cleaner.

Similarly for nav links:
```css
#primary-nav a:hover {
  color: var(--accent);
  text-decoration: underline;
}

#primary-nav a:focus-visible {
  color: var(--accent);
  text-decoration: underline;
  outline: 3px solid #fff;
  outline-offset: 4px;
  border-radius: 2px;
}
```

Good.

Now let me double check: requirement says "No WCAG 2 A/AA accessibility violations (colour contrast included)." Let me make sure all text has sufficient contrast.

- Site name: #f5f5f5 on #12253f. Very high contrast. ✓
- Toggle "Menu": #f5f5f5 on #12253f (transparent bg shows header). ✓
- Nav links: #f5f5f5 on #12253f. ✓
- Toggle hover: #12253f on #5aa9ff = 6.28:1. ✓
- Link hover: #5aa9ff on #12253f = 6.28:1. ✓
- h1: #1a1a1a on #ffffff. Very high contrast. ✓

All good.

Let me also verify the toggle border contrast — border is cosmetic, not text. The text "Menu" is white on dark. Fine.

Now, one thing about WCAG: the button's accessible name. The button has text "Menu", so its accessible name is "Menu". Good. And aria-controls points to primary-nav. aria-expanded toggles. Good.

Let me also add `type="button"` to the button to avoid form submission issues (good practice). Not required but good.

Let me also consider: should I add aria-label to nav? Requirement says `<nav aria-label="Main">`. Yes, I have that.

Now let me reconsider the JS for robustness. Let me also consider using matchMedia instead of innerWidth for consistency with CSS. But innerWidth is fine and matches the CSS breakpoint. Actually, using matchMedia('(max-width: 767px)') would be more robust and consistent with CSS. But then I'd need to listen to changes. Let me just use innerWidth for simplicity; it's fine.

Actually, let me reconsider: the requirement 3 says "Viewport width up to 767px: the toggle is visible and the list is hidden until the toggle is clicked." So on mobile, clicking toggles. My JS handles that. Good.

Let me also make sure that when the menu is open and user clicks a link, nothing special needed — it just navigates. Fine.

Let me also think about whether to close the menu on link click for mobile. Not required, but nice. I'll leave it open or could close it. Actually, closing on click is good UX. But not required. Let me add it to be nice? Hmm, it might interfere with testing. Let me not add it to keep behavior predictable. Actually, the requirements don't mention it, so I'll leave the menu as-is after clicking a link. Keep simple.

Wait, actually, let me reconsider. If I leave it open, that's fine. Let me not add link-click closing.

Let me finalize.

Actually, let me reconsider the resize handler. When resizing to desktop, I close the menu. But the CSS already forces display:flex on desktop regardless. So closing just removes is-open class, which on desktop has no visual effect (still flex). It's a state cleanup. Fine.

But there's a subtle issue: if I remove is-open on resize to desktop, and then the user resizes back to mobile, the menu is closed. That's the desired behavior. Good.

Let me write the final JS:

```js
(function () {
  'use strict';

  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  // 768px and wider is "desktop" (single row, toggle hidden).
  // Up to 767px is "mobile" (toggle shown, list hidden until opened).
  function isMobile() {
    return window.innerWidth < 768;
  }

  function openMenu() {
    nav.classList.add('is-open');
    toggle.setAttribute('aria-expanded', 'true');
  }

  function closeMenu() {
    nav.classList.remove('is-open');
    toggle.setAttribute('aria-expanded', 'false');
  }

  function toggleMenu() {
    if (nav.classList.contains('is-open')) {
      closeMenu();
    } else {
      openMenu();
    }
  }

  if (toggle) {
    toggle.addEventListener('click', toggleMenu);
  }

  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' && nav.classList.contains('is-open')) {
      closeMenu();
      if (toggle) {
        toggle.focus();
      }
    }
  });

  // Keep state consistent when crossing the breakpoint.
  window.addEventListener('resize', function () {
    if (!isMobile() && nav.classList.contains('is-open')) {
      closeMenu();
    }
  });
})();
```

This is clean and complete.

Let me reconsider: the toggle is display:none on desktop, so it can't be clicked or focused there. The click handler only effectively runs on mobile. Good. But actually, display:none elements can't receive click events, so it's fine.

Now, one concern: on desktop, the Escape handler checks `nav.classList.contains('is-open')`. On desktop, is-open should never be true (resize handler removes it, and toggle can't be clicked). So Escape does nothing on desktop. Good.

Let me also double-check: the requirement "Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle." My handler does exactly that. Good.

Now let me write out the final files.

Let me reconsider the title — "TODO" should be replaced with something meaningful. I'll use "Accessible Responsive Header".

Let me also add a bit of content in main so it's not empty. The requirement just needs `<main>` with `<h1>`. I'll add an h1 and a paragraph.

Let me write the final HTML:

```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Accessible Responsive Header</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <header class="site-header">
    <a class="site-name" href="#home">Acme Co.</a>
    <nav aria-label="Main">
      <button type="button" id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">Menu</button>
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
    <p>Resize the browser window to see the header adapt. Below 768px, use the "Menu" button to reveal the navigation.</p>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

Good.

Let me reconsider one more time the mobile menu positioning. When the list is open and absolutely positioned, it appears below the header. But the header has padding 0.75rem 1.5rem. The list has left:0, top:100%, so it starts right below the header's content box (which includes padding). Actually top:100% is relative to the header's height including padding. So the list appears right below the header. Good. And it has its own padding-top 0.5rem. Good.

The list width 100% — it spans the full header width. Since header is position:relative and the list is a child, width:100% refers to the header's content width? Actually, absolutely positioned element's width is relative to padding box of the nearest positioned ancestor. Header padding box. So width:100% = header inner width. That's fine, roughly full width minus nothing. Actually it'll be the header's inner width. Good enough.

Hmm, actually I want it to span full width. Let me set left:0 and width:100%. The positioned ancestor is the header (position:relative). The list's containing block is the header's padding box. With left:0 and width:100%, it spans the padding box width. That's the header content area. Close enough to full width. Fine.

Alternatively, I could give it a min-width. But it's fine.

Let me finalize.

Actually, let me reconsider whether I should also handle the scenario where the menu is open and the user clicks outside to close. Not required. Skip.

Let me also make sure the button has sufficient size for touch (min 44x44px per WCAG 2.5.5 target size, which is AA). My button padding 0.4rem 0.75rem with font 1rem — that might be smaller than 44px. Let me increase padding to ensure at least 44px height. 0.4rem padding + ~1.1rem line-height text ≈ 0.4+0.4+1.1 = 1.9rem ≈ 30px. That's below 44px. Let me increase padding. Let me use padding: 0.55rem 0.9rem. Height ≈ 0.55*2 + 1.1 = 2.2rem ≈ 35px. Still below 44. Let me use padding: 0.65rem 1rem. Height ≈ 0.65*2 + 1.1 = 2.4rem ≈ 38px. Hmm.

To be safe for target size (WCAG 2.5.5 AA requires 44x44 CSS px for interactive elements, though it's not strictly A/AA success criterion — 2.5.5 is AA but larger target size is AA level). Actually 2.5.5 Target Size (Minimum) is AA. To be safe, let me make the button at least 44px tall. Let me set min-height: 44px and min-width: 44px. That guarantees compliance.

```css
#menu-toggle {
  ...
  min-height: 44px;
  min-width: 44px;
  padding: 0.5rem 1rem;
  ...
}
```

Good. That ensures touch target compliance.

Let me also apply similar to nav links on mobile — they have padding 0.65rem 0.25rem, height ≈ 0.65*2 + 1.1 = 2.4rem ≈ 38px width 100% so width is fine but height < 44. Let me ensure mobile link height ≥ 44px. The mobile link has padding 0.65rem 0.25rem. Height ≈ 38px. Let me increase to padding: 0.7rem 0.5rem. Height ≈ 0.7*2+1.1 = 2.5rem ≈ 40px. Still borderline. Let me set min-height: 44px on mobile links too. Actually, the mobile link is display:block with width 100%. Let me add min-height: 44px.

Hmm, this is getting detailed. Let me add min-height: 44px to mobile links for safety.

Let me update the mobile CSS:
```css
#primary-nav a {
  display: block;
  min-height: 44px;
  padding: 0.5rem 0.5rem;
  ...
}
```

With min-height 44px and padding, height ≥ 44. Good.

OK let me finalize everything.

Let me reconsider the desktop nav links target size — they're on a single row. Their height might be small. But on desktop, touch targets are less critical (mouse). WCAG 2.5.5 exempts inline elements, parts of a glyph, and... actually it exempts when the control has equivalent content or is 24px+. Hmm. For mouse users, target size isn't as big a concern. Desktop nav links with hover are fine. I won't worry about desktop link height.

Actually, 2.5.5 has an exception: "A sufficient size is 44 x 44 CSS pixels except where the targeted control is in an inline element that contains other content, or the size is determined by the user agent." Desktop links contain text, so they're in inline context. It's a gray area. I'll not stress about desktop link size.

Alright, finalizing.

Let me write out all three files completely.

One more check on the JS — I reference `toggle` and `nav` with null checks. Good.

Let me also make sure I don't have any console errors. The IIFE is fine.

Let me also think: should I use `addEventListener` for resize on window — yes.

Final answer below.

Let me reconsider the color one more time for the accent on header for link hover. Actually, I realize I should double check that the resting nav link color (#f5f5f5) and hover (#5aa9ff) are distinguishable for colorblind users too, but that's a nice-to-have. The underline on hover provides a non-color cue. Good.

Also, the toggle button: resting is white text with blue border. Hover is blue bg with dark text. The change is both color and background — good non-color cue too.

Alright, I'm confident. Let me write the final files.

Actually, let me reconsider the focus outline color on the toggle and links. I use white outline (#fff) on the header. Since the header bg is dark, white outline is visible. But when focus moves to a link inside the open mobile menu (also on header bg), white outline is visible. Good. Consistent.

But wait — for the toggle, when focused, I set background to accent (blue) and text dark, plus white outline. That's fine.

Let me write it all out now.

Let me reconsider: in the `#menu-toggle:focus-visible` I set outline-offset: 2px. And the button has border-radius 4px. Fine.

Final files:

index.html, style.css, app.js.

Let me make sure the CSS media query and JS breakpoint are consistent: CSS `max-width: 767px` = mobile. JS `innerWidth < 768` = mobile. At 767.9px (rare), CSS max-width:767px would NOT apply (767.9 > 767), but JS innerWidth<768 would be true. Minor mismatch at fractional px. To be perfectly consistent, I could use `innerWidth <= 767` in JS. Let me use `window.innerWidth <= 767` to match CSS exactly. Actually, fractional viewport widths are rare and browsers usually report integer device-width. But to be safe, let me use `<= 767`. Hmm, but matchMedia('(max-width: 767px)') is the cleanest. Let me use innerWidth <= 767 for consistency.

Actually, let me just define the breakpoint as a constant and use it in both. I'll use 767 as the max mobile width. JS: `window.innerWidth <= 767`. CSS: `max-width: 767px`. Consistent.

Let me write:

```js
var MOBILE_MAX_WIDTH = 767;
function isMobile() {
  return window.innerWidth <= MOBILE_MAX_WIDTH;
}
```

Good.

Final answer coming up.