Let me build this responsive, accessible site header. I need to edit three files: index.html, style.css, and app.js.

Let me think through the requirements carefully:

1. A `<header>` containing a site-name link and a `<nav aria-label="Main">`.
2. Inside the nav: a `<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">` whose accessible name is "Menu", and a `<ul id="primary-nav">` with exactly 4 links in order: Home (`#home`), About (`#about`), Pricing (`#pricing`), Contact (`#contact`).
3. Viewport up to 767px: toggle visible, list hidden until toggle clicked. Clicking opens (aria-expanded="true", links stacked vertically), clicking again closes. Escape while open closes and moves focus back to toggle.
4. Viewport 768px and wider: toggle hidden, 4 links on single horizontal row.
5. Page has `<main>` with `<h1>`.
6. No WCAG 2 A/AA violations including colour contrast.

Let me write the HTML.

For the accessible name of the button, I'll use text content "Menu". I could add an aria-label too but text content provides the accessible name.

Let me write index.html:

```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Site Header</title>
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
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Now the CSS. I need to think about colour contrast. Let me use dark text on light background or light text on dark background.

For WCAG 2 AA, I need a contrast ratio of at least 4.5:1 for normal text and 3:1 for large text.

Let me pick colors:
- Header background: #1a1a2e (dark navy)
- Text: #ffffff (white) - contrast against #1a1a2e is very high
- Links: I'll use a light color

Actually, let me think about the design more carefully.

Header: dark background #1f2937 (dark slate), text white.
Site name: white, bold.
Nav links: light gray/white.
Toggle button: white on dark, or a button style.

Let me use:
- Header background: #1f2937
- Text color: #f9fafb (near white)
- Links: #e5e7eb

For contrast: #1f2937 has luminance... Let me compute. Actually white (#ffffff) on #1f2937 has contrast ratio around 13:1, which passes.

Let me write the CSS.

```css
:root {
  --header-bg: #1f2937;
  --header-text: #f9fafb;
  --link-color: #e5e7eb;
  --link-hover: #ffffff;
  --focus: #fbbf24;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  color: #111827;
  background: #ffffff;
}

.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 1rem 1.5rem;
  background: var(--header-bg);
  color: var(--header-text);
}

.site-name {
  color: var(--header-text);
  font-size: 1.4rem;
  font-weight: 700;
  text-decoration: none;
}

.site-name:hover,
.site-name:focus-visible {
  color: var(--link-hover);
}

nav {
  display: flex;
  align-items: center;
}

#menu-toggle {
  display: none; /* hidden on large screens, shown via media query */
  background: transparent;
  color: var(--header-text);
  border: 2px solid var(--focus);
  border-radius: 6px;
  padding: 0.5rem 1rem;
  font-size: 1rem;
  font-weight: 600;
  cursor: pointer;
}

#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  gap: 1.5rem;
}

#primary-nav a {
  color: var(--link-color);
  text-decoration: none;
  font-weight: 600;
  padding: 0.5rem 0.25rem;
}

#primary-nav a:hover,
#primary-nav a:focus-visible {
  color: var(--link-hover);
  outline: none;
}

a:focus-visible,
button:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}
```

Wait, I need to handle the responsive behavior.

For mobile (up to 767px):
- Toggle visible
- List hidden (display: none) when closed
- List shown stacked when open (via a class or via aria-expanded attribute selector)

I'll use a `.is-open` class on the toggle or the nav to control visibility. Actually, I'll toggle the aria-expanded attribute and use a class on the body or the toggle.

Let me use a class on the toggle button: `open`. Or I'll add a class to the ul. Let me add a class to the toggle button and style based on that.

Actually, let me use the attribute selector approach combined with a class. I'll toggle `aria-expanded` in JS and also add/remove a class.

Let me use a class `is-active` on the nav or toggle.

For mobile:

```css
@media (max-width: 767px) {
  .site-header {
    flex-wrap: wrap;
  }

  #menu-toggle {
    display: inline-block;
  }

  #primary-nav {
    flex-direction: column;
    width: 100%;
    margin-top: 0.75rem;
    display: none; /* hidden by default */
  }

  #primary-nav.is-open {
    display: flex;
  }

  #primary-nav a {
    padding: 0.75rem 0;
    border-bottom: 1px solid rgba(255,255,255,0.1);
  }
}
```

Hmm, but I want the list to be shown when open. I'll toggle a class `is-open` on the ul.

Let me reconsider. I'll manage state in JS:
- Toggle button click: toggle `aria-expanded` and add/remove class `is-open` on the ul.
- Escape key: if menu open, close it and focus the toggle.

Let me also handle the case where viewport is large - the toggle should be hidden and list always visible. The CSS handles that with the media query.

But wait - there's a subtlety. On large screens, the toggle is `display: none`, so Escape won't matter. On small screens, the toggle controls the list.

Let me also make sure that when the menu opens on mobile, links are stacked vertically. That's handled by `flex-direction: column`.

Now, one thing about accessibility: I should make sure the toggle has a proper accessible name. Text content "Menu" works. I could also add aria-label="Menu" for clarity.

Let me also add a visually-hidden consideration - actually the button text "Menu" is fine.

Let me also think about the focus styles - I have `:focus-visible` for links and button.

Let me refine.

For the escape handler, I need to check if the menu is open (aria-expanded === "true") and close it.

```js
(function () {
  'use strict';
  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  function isOpen() {
    return toggle.getAttribute('aria-expanded') === 'true';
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
    if (isOpen()) {
      closeMenu();
    } else {
      openMenu();
    }
  });

  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' || e.key === 'Esc') {
      if (isOpen()) {
        closeMenu();
        toggle.focus();
      }
    }
  });
})();
```

This is good. Let me also consider: should the toggle be hidden on large screens via CSS? Yes, `display: none` by default, shown in media query.

Now let me double check the contrast.

Header bg #1f2937. Let me compute its relative luminance.
#1f2937 = rgb(31, 41, 55).

Normalize:
R = 31/255 = 0.1216
G = 41/255 = 0.1608
B = 55/255 = 0.2157

sRGB to linear:
if c <= 0.03928: c/12.92 else ((c+0.055)/1.055)^2.4

R: (0.1216+0.055)/1.055 = 0.1670; ^2.4 = ?
0.1670^2.4. ln(0.1670) = -1.790; *2.4 = -4.296; exp = 0.01364.
G: (0.1608+0.055)/1.055 = 0.2045; ^2.4. ln(0.2045) = -1.587; *2.4 = -3.809; exp = 0.02217.
B: (0.2157+0.055)/1.055 = 0.2566; ^2.4. ln(0.2566) = -1.360; *2.4 = -3.264; exp = 0.03827.

L = 0.2126*0.01364 + 0.7152*0.02217 + 0.0722*0.03827
= 0.002899 + 0.015857 + 0.002763
= 0.021519

White L = 1.0.

Contrast = (1.0 + 0.05) / (0.021519 + 0.05) = 1.05 / 0.071519 = 14.68.

Great, ~14.7:1 for white on #1f2937. Passes.

Link color #e5e7eb on #1f2937.
#e5e7eb = rgb(229, 231, 235).
R = 229/255 = 0.898; linear: ((0.898+0.055)/1.055)^2.4 = (0.9033)^2.4. ln(0.9033) = -0.1017; *2.4 = -0.244; exp = 0.7834.
G = 231/255 = 0.9059; (0.9609/1.055)... wait (0.9059+0.055)/1.055 = 0.9061; ^2.4. ln(0.9061) = -0.0986; *2.4 = -0.2367; exp = 0.7892.
B = 235/255 = 0.9216; (0.9766/1.055) = 0.9257; ^2.4. ln(0.9257) = -0.0772; *2.4 = -0.1853; exp = 0.8309.

L = 0.2126*0.7834 + 0.7152*0.7892 + 0.0722*0.8309
= 0.16655 + 0.56451 + 0.05999
= 0.79105

Contrast with #1f2937 (L=0.021519):
(0.79105 + 0.05) / (0.021519 + 0.05) = 0.84105 / 0.071519 = 11.76.

~11.8:1. Passes.

Focus color #fbbf24 (amber) on #1f2937. That's an outline, not text, so it just needs to be visible. Amber on dark is fine. But for the outline to be visible, offset helps.

Actually, let me reconsider the focus outline color. A bright amber #fbbf24 on dark navy is visible. Good.

For the main content, I have dark text #111827 on white. That's high contrast.

Let me also add some spacing for main content.

Let me finalize.

Actually, I want to reconsider whether to use `display: none` on the nav list for mobile. This is the standard approach. When closed, `display: none`. When open (class is-open), `display: flex` with column direction.

But there's a concern: when I set `display: none` in the base mobile query and override with `.is-open`, that works.

Let me make sure the ordering of CSS is correct. Base styles define `#primary-nav { display: flex }` (for desktop). Then mobile query overrides to `display: none` and `.is-open` to `display: flex`.

Wait, but the base `#primary-nav` is `display: flex` (row). For desktop, that's what we want. For mobile, I override. Good.

Let me write the final CSS.

Let me also add a subtle hover and focus for the toggle button.

One more consideration: The task says "Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle." My JS handles that.

Let me also consider: should I handle Escape only when the menu is open? Yes.

Let me also think about whether the toggle should be a proper button - yes, it's a `<button>`.

Let me also add `type="button"` to prevent form submission behavior (good practice).

Now let me finalize all files.

Actually, let me reconsider the accessible name. The button has text "Menu" which provides the accessible name. I'll keep it simple. I could add aria-label="Menu" but it's redundant. I'll keep just the text. Actually, to be safe and explicit, I'll keep text content "Menu".

Let me also think about whether I should include a decorative menu icon. I could add a hamburger icon with aria-hidden. But the accessible name is "Menu" from text. Adding an icon with aria-hidden="true" is nice but optional. Let me add a simple hamburger using spans with aria-hidden. Actually, to keep it clean and avoid contrast issues, I'll keep text "Menu" and maybe add a small icon. Let me add an icon for polish.

Actually, let me keep it clean with just text to avoid any issues, but add a hamburger icon that's decorative.

I'll add:
```html
<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">
  <span class="icon" aria-hidden="true"></span>
  <span class="label">Menu</span>
</button>
```

Hmm, but the icon needs styling. Let me keep it simple. Actually, I'll just use text "Menu" with the button styled nicely. That's sufficient and clean.

Let me reconsider - I'll keep it minimal and robust.

Final HTML:

```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Site Header</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <header class="site-header">
    <a class="site-name" href="#home">Acme Co.</a>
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
    <h1>Welcome to Acme Co.</h1>
    <p>Resize the browser window to see the responsive header behaviour.</p>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Now CSS:

```css
:root {
  --header-bg: #1f2937;
  --header-text: #f9fafb;
  --link-color: #e5e7eb;
  --link-hover: #ffffff;
  --focus: #fbbf24;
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
  color: #111827;
  background: #ffffff;
}

.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 1rem 1.5rem;
  background-color: var(--header-bg);
  color: var(--header-text);
}

.site-name {
  color: var(--header-text);
  font-size: 1.4rem;
  font-weight: 700;
  text-decoration: none;
}

.site-name:hover {
  color: var(--link-hover);
}

nav {
  display: flex;
  align-items: center;
}

#menu-toggle {
  display: none;
  align-items: center;
  gap: 0.5rem;
  background: transparent;
  color: var(--header-text);
  border: 2px solid var(--focus);
  border-radius: 6px;
  padding: 0.5rem 1rem;
  font-size: 1rem;
  font-weight: 600;
  cursor: pointer;
}

#menu-toggle:hover {
  background: rgba(255, 255, 255, 0.08);
}

#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  align-items: center;
  gap: 1.5rem;
}

#primary-nav a {
  color: var(--link-color);
  text-decoration: none;
  font-weight: 600;
  padding: 0.5rem 0.25rem;
  border-radius: 4px;
}

#primary-nav a:hover {
  color: var(--link-hover);
}

a:focus-visible,
button:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 3px;
}

/* Mobile (up to 767px) */
@media (max-width: 767px) {
  .site-header {
    flex-direction: column;
    align-items: stretch;
    gap: 0.75rem;
  }

  #menu-toggle {
    display: flex;
    justify-content: center;
    align-self: flex-end;
  }

  #primary-nav {
    flex-direction: column;
    gap: 0;
    width: 100%;
    margin-top: 0.5rem;
    display: none;
  }

  #primary-nav.is-open {
    display: flex;
  }

  #primary-nav a {
    display: block;
    padding: 0.85rem 0.25rem;
    border-bottom: 1px solid rgba(255, 255, 255, 0.12);
  }

  #primary-nav li:last-child a {
    border-bottom: none;
  }
}

main {
  max-width: 72rem;
  margin: 0 auto;
  padding: 2.5rem 1.5rem;
}

main h1 {
  margin-top: 0;
}
```

Wait, there's an issue. The base `#primary-nav` is `display: flex` (row) for desktop. But the mobile query sets `display: none` and `.is-open` sets `display: flex`. Good.

But wait, on desktop, the toggle is `display: none` (from base). On mobile, it's `display: flex`. Good.

Now, there's a subtle issue: the `:focus-visible` rule applies to all links and buttons globally. That's fine.

Let me double check the mobile layout. On mobile:
- Header is column, so site-name on top, nav below.
- Nav is flex row containing toggle and ul. Toggle is flex-end aligned.
- When closed, ul is display none.
- When open, ul is flex column.

Hmm, but the nav flex row with toggle and ul - when ul is hidden, only toggle shows. Good. When ul is open, toggle and stacked links show in a row. That's fine.

Actually, let me reconsider - on mobile, the toggle and the nav links are in a flex row. When the menu is open, the links stack vertically below. The toggle stays on the right. That works.

Let me verify the contrast for the focus outline. Amber #fbbf24 on dark navy. The outline is 3px with 3px offset. It's visible. Good.

Now let me reconsider: should the focus outline also show on the toggle and links in mobile? Yes, the global rule handles it.

Let me also make sure the `<main>` and `<h1>` are present. Yes.

I think this is complete. Let me write the final files.

Actually, let me reconsider one thing about the Escape key and focus. The requirement says "moves keyboard focus back to the toggle." My JS does `toggle.focus()`. Good.

Let me also make sure I handle the case where Escape is pressed but menu is closed - do nothing. Yes, guarded by `if (isOpen())`.

Let me also think about whether I should use `e.key === 'Escape'`. Some older browsers use 'Esc', but modern ones use 'Escape'. I'll check both.

Let me finalize.

One more thing: I want to make sure the accessible name is "Menu". The button text is "Menu". The accessible name computed from text content is "Menu". Good. I won't add aria-label to avoid redundancy, but it wouldn't hurt. I'll keep text only.

Actually, I realize I should double-check: the requirement says the button's accessible name is "Menu". With text content "Menu", the accessible name is "Menu". 

Let me write the final answer.

Let me reconsider the main content - the task just says "The page has a `<main>` with an `<h1>`." I'll add an h1 and a brief paragraph.

Final files below.