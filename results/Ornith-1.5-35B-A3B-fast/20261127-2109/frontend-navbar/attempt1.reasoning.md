Let me build this responsive, accessible site header. Let me carefully go through all the requirements.

1. A `<header>` containing a site-name link and a `<nav aria-label="Main">`.
2. Inside the nav: a `<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false">` whose accessible name is "Menu", and a `<ul id="primary-nav">` with exactly 4 links, in this order: Home (`#home`), About (`#about`), Pricing (`#pricing`), Contact (`#contact`).
3. Viewport width up to 767px: the toggle is visible and the list is hidden until the toggle is clicked. Clicking the toggle opens the list (`aria-expanded="true"`, links visible and stacked vertically); clicking again closes it. Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle.
4. Viewport width 768px and wider: the toggle is not visible and the 4 links are visible on a single horizontal row.
5. The page has a `<main>` with an `<h1>`.
6. No WCAG 2 A/AA accessibility violations (colour contrast included).

Let me think about the accessibility aspect. The toggle button's accessible name is "Menu". I'll use `aria-label="Menu"` on the button.

For the Escape key handling, I need to add a keydown listener.

Let me think about the CSS approach. I'll use a media query at 768px. Below 768px (up to 767px), the toggle is visible and nav hidden. At 768px and up, toggle hidden and nav shown horizontally.

Let me write clean code.

For the color contrast, I'll use dark text on light background or light text on dark background. Let me use a dark header with light text, ensuring contrast ratio is at least 4.5:1.

Let me pick colors:
- Header background: #1a1a1a (very dark gray)
- Text: #ffffff (white) - contrast ratio is very high
- Links: I want them visible. Let me use a light color like #e0e0e0 or a blue. For links, WCAG requires them to be distinguishable. Let me use #93c5fd (light blue) on dark background - need to check contrast. Actually, let me keep it simple and accessible.

Let me use:
- Header background: #222222
- Site name and links text: #ffffff
- Links hover: #ffd54f or similar

Actually for links, a common accessible choice on dark background is a light blue like #8ab4f8. Let me check contrast of #8ab4f8 on #222222.

#222222 luminance: Let me compute. Relative luminance formula:
For each channel, divide by 255, if <= 0.03928 then /12.92 else ((x+0.055)/1.055)^2.4.

#222222 = 34,34,34. 34/255 = 0.1333. (0.1333+0.055)/1.055 = 0.1783. 0.1783^2.4 ≈ ?
ln(0.1783) = -1.724. *2.4 = -4.138. e^-4.138 = 0.0160.
L = 0.2126*0.016 + 0.7152*0.016 + 0.0722*0.016 = 0.016. 
Actually all channels equal so L = 0.016.

White #ffffff = 1.0.
Contrast = (1.0 + 0.05)/(0.016 + 0.05) = 1.05/0.066 = 15.9. Very good.

#8ab4f8 = 138, 180, 248.
138/255 = 0.541. (0.541+0.055)/1.055 = 0.565. 0.565^2.4 = ?
ln(0.565) = -0.571. *2.4 = -1.370. e^-1.370 = 0.254.
180/255 = 0.706. (0.706+0.055)/1.055 = 0.721. 0.721^2.4 = ?
ln(0.721) = -0.327. *2.4 = -0.785. e^-0.785 = 0.456.
248/255 = 0.973. (0.973+0.055)/1.055 = 0.974. 0.974^2.4 = ?
ln(0.974) = -0.0263. *2.4 = -0.0631. e^-0.0631 = 0.939.
L = 0.2126*0.254 + 0.7152*0.456 + 0.0722*0.939 = 0.054 + 0.326 + 0.0678 = 0.448.
Contrast with #222222 (L=0.016): (0.448+0.05)/(0.016+0.05) = 0.498/0.066 = 7.55. Good, passes AA.

But let me just use white for links to be safe and simple, or a light gray. Actually, links should look like links. Let me use a light blue for links and white for site name. That's fine.

Actually, let me reconsider. To keep it clean and clearly accessible, I'll use white text for everything and use underline / color for links. Let me use links in a light blue #9ec5ff or just keep white with underline.

Hmm, let me make links a distinct color so they're clearly clickable. I'll use #a4c8f5 or similar. Let me just go with white links and add underline styling, plus a hover background. Actually to distinguish links from the site name, color matters. Let me use light blue for links.

Let me finalize:
- Header bg: #1f1f1f
- Text (site name): #ffffff
- Links: #b0c4de (light steel blue) — let me check contrast. Actually let me use #93c5fd which I calculated ~7.5. Good.

Let me use:
- links: #93c5fd
- focus outline: 3px solid #ffd54f or yellow for visible focus

For focus states, I need a visible focus indicator. Let me add `:focus-visible` styles.

Now let me think about the mobile menu implementation. I'll use a class like `.is-open` on the nav or a data attribute on the button.

Approach: The `<ul id="primary-nav">` is hidden by default on mobile (display: none or hidden). When the button is clicked, toggle aria-expanded and add a class to show the list.

Let me use CSS:
```css
#primary-nav {
  display: none;
}
#primary-nav.is-open {
  display: flex;
  flex-direction: column;
}

@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }
  #primary-nav {
    display: flex;
    flex-direction: row;
  }
  #primary-nav.is-open {
    /* doesn't matter, but keep it visible */
  }
}
```

Wait, but requirement 3 says "the list is hidden until the toggle is clicked. Clicking the toggle opens the list (`aria-expanded="true"`, links visible and stacked vertically)". So on mobile, hidden by default, shown when open.

Requirement 4: "768px and wider: the toggle is not visible and the 4 links are visible on a single horizontal row." So on desktop, always visible, row layout, toggle hidden.

Let me make the CSS clean. I'll use a media query approach where below 768px the nav is hidden unless open.

Let me structure:

```css
header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  background: #1f1f1f;
  padding: 1rem;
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
  background: #333333;
  color: #ffffff;
  border: 1px solid #555555;
  padding: 0.5rem 0.75rem;
  border-radius: 4px;
  cursor: pointer;
}

#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: none;
  flex-direction: column;
}

#primary-nav a {
  color: #93c5fd;
  text-decoration: none;
  padding: 0.5rem 0.75rem;
  display: block;
}

#primary-nav a:hover,
#primary-nav a:focus {
  background: #333333;
}

@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }
  #primary-nav {
    display: flex;
    flex-direction: row;
  }
  #primary-nav a {
    display: inline;
    padding: 0.5rem;
  }
}
```

For the mobile open state, I'll toggle a class on the nav element or the button. Let me toggle on the button and use adjacent selector, or toggle on the ul. I'll toggle a class on the `<ul>` itself: `#primary-nav.is-open { display: flex; }`.

Actually, let me toggle on the `<nav>` element for cleaner selectors, or just on the ul. Let me toggle on the ul.

Let me write the JS:

```js
(function () {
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
    if (e.key === 'Escape' && isOpen()) {
      closeMenu();
      toggle.focus();
    }
  });
})();
```

This is good. Let me also consider: when the viewport is resized to desktop while menu is open, the nav shows anyway (display flex in media query), so it's fine. The aria-expanded might still be true but that's okay.

Actually, there might be an issue: on desktop the nav is always displayed via CSS regardless of the class. So even if we leave aria-expanded="true", it's fine. But to be safe, I could reset it on resize. Not strictly required. Let me keep it simple but maybe add a resize handler to close if resized to desktop. Actually, it's not required and could add complexity. Let me keep it minimal but correct.

Hmm, but consider accessibility: if someone is on mobile, opens the menu, then resizes to desktop — the menu is visible anyway. aria-expanded=true is still accurate (content is visible). Fine.

Let me also think about whether the button needs an accessible name. Requirement says "whose accessible name is 'Menu'". I'll use `aria-label="Menu"`. But I could also put text "Menu" inside. Using aria-label is cleaner and ensures the name is exactly "Menu". Let me use aria-label="Menu" and maybe add a hidden span or just text. Actually, if I put text inside AND aria-label, aria-label wins. Let me just use aria-label="Menu" with no inner text, or inner text "Menu". 

I'll use `aria-label="Menu"` and leave inner text empty, OR add a visible "Menu" text. A visible menu button is nicer. Let me put text "Menu" inside and rely on it, but to guarantee accessible name "Menu" exactly, aria-label is safest. Let me use aria-label="Menu" with visible text too — but that would be redundant. Let me just use aria-label="Menu" and put a visible "Menu" text but then the accessible name via aria-label overrides. Actually if I have visible text "Menu" and aria-label="Menu", the accessible name is "Menu". Good. But having both is redundant/confusing for some tools. Let me just use aria-label="Menu" with an icon-like empty button, OR visible text only.

Simplest: `<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false" aria-label="Menu">Menu</button>`. The aria-label "Menu" makes accessible name "Menu". The visible text is also "Menu". This is fine and common. Actually, when aria-label is present it takes precedence, so visible text is ignored for accessible name but still shown. That's fine.

Hmm, but some might consider having both redundant. It's acceptable. Let me just do aria-label="Menu" and visible text "Menu". Actually, to be cleanest, let me just use visible text "Menu" and it'll be the accessible name automatically. But the requirement explicitly mentions aria-controls and aria-expanded, and says accessible name is "Menu". Using visible text "Menu" gives accessible name "Menu" automatically. That's clean. But to be extra safe and explicit, I'll add aria-label="Menu". 

Let me go with aria-label="Menu" and visible text "Menu". Wait, that's redundant but harmless. Actually let me reconsider — having both aria-label and text: the accessible name comes from aria-label. The text is still rendered. Some screen readers might announce "Menu button" — fine.

I'll just keep it simple: `<button ... aria-label="Menu">Menu</button>`.

Now let me also think about the site-name link. `<a href="#home" class="site-name">SiteName</a>`. The requirement says "a site-name link". I'll use href="#home" or "#". Let me use "#home" to link to main content, or just a site name. I'll use href="#home".

Actually the nav links are Home (#home), etc. The site-name link — let me make it link to #home too, or to "#". I'll use "#home".

Let me write the full HTML:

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
    <a href="#home" class="site-name">Acme Co</a>
    <nav aria-label="Main">
      <button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false" aria-label="Menu">Menu</button>
      <ul id="primary-nav">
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
</html>
```

Now the CSS. Let me make it complete and polished. I want good contrast, focus indicators, responsive behavior.

Let me also add focus-visible styles for all interactive elements.

```css
*, *::before, *::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  color: #1a1a1a;
  background: #ffffff;
  line-height: 1.5;
}

.site-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.75rem 1rem;
  background: #1f1f1f;
}

.site-header .site-name {
  color: #ffffff;
  font-weight: 700;
  font-size: 1.25rem;
  text-decoration: none;
}

.site-header .site-name:focus-visible,
#menu-toggle:focus-visible,
#primary-nav a:focus-visible {
  outline: 3px solid #ffd54f;
  outline-offset: 2px;
}

#menu-toggle {
  display: inline-flex;
  align-items: center;
  gap: 0.35rem;
  font: inherit;
  color: #ffffff;
  background: #3a3a3a;
  border: 1px solid #5a5a5a;
  border-radius: 4px;
  padding: 0.5rem 0.75rem;
  cursor: pointer;
}

#menu-toggle:hover {
  background: #4a4a4a;
}

#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: none;
  flex-direction: column;
  position: relative;
}

#primary-nav.is-open {
  display: flex;
}

#primary-nav a {
  color: #93c5fd;
  text-decoration: none;
  padding: 0.6rem 0.75rem;
  display: block;
  border-radius: 4px;
}

#primary-nav a:hover,
#primary-nav a:focus {
  background: #3a3a3a;
  color: #ffffff;
  outline: none;
}

main {
  padding: 2rem 1rem;
}

@media (min-width: 768px) {
  #menu-toggle {
    display: none;
  }

  #primary-nav {
    display: flex;
    flex-direction: row;
    gap: 0.25rem;
  }

  #primary-nav a {
    display: inline;
    padding: 0.5rem 0.75rem;
  }
}
```

Wait, there's an issue with the mobile nav positioning. When the nav is a flex row by default (header is flex with justify-content space-between), the nav contains both the button and the ul. On mobile, button is visible, ul is hidden (display none). When open, ul becomes flex column. But the ul would appear inline after the button in the header's flow. That's fine — it'll appear to the right of the button or wrap. Actually with justify-content space-between, the header has site-name on left, and nav (button + ul) on right. When ul opens as column, it'll stack. But it might look a bit odd. Let me make the mobile dropdown appear below. 

Hmm, for a cleaner mobile menu, I might want the ul to be position: absolute so it drops down. But that adds complexity. The requirement just says "links visible and stacked vertically". So a simple column layout is fine. Let me keep it simple but maybe make it drop down nicely.

Actually, let me reconsider the layout. On mobile, when the menu opens, ideally the links appear in a dropdown below the header or below the toggle. With the current flex layout, the ul will appear inline to the right of the toggle within the header row, which could overflow. Let me make the ul position absolute on mobile so it drops down.

Let me adjust: on mobile, give #primary-nav position absolute, top: 100%, so it drops below the header. And make it full width or width fit.

```css
#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: none;
  flex-direction: column;
  position: absolute;
  top: 100%;
  right: 0;
  background: #1f1f1f;
  min-width: 160px;
  z-index: 10;
}

#primary-nav.is-open {
  display: flex;
}
```

But wait, if ul is position absolute, it's removed from flow, so the header's space-between still works. Good. And it drops down from the right side. Let me add a border-top to separate.

Actually, since the header is the flex container and the ul is absolutely positioned relative to the nearest positioned ancestor. The header has no position set, so the ul positions relative to the initial containing block (viewport) unless an ancestor is positioned. I should set position: relative on the header or nav. Let me set position: relative on nav.

Let me set `nav { position: relative; }` and `#primary-nav { position: absolute; top: 100%; ... }`.

Let me refine. Actually for simplicity and to avoid overflow issues, absolute positioning is good. Let me do that.

Let me reconsider the whole mobile UX. On mobile:
- Header shows site-name (left) and toggle (right).
- Toggle hidden nav list.
- Click toggle → list appears as dropdown below, stacked vertically.

That's a standard pattern. Good.

Let me also ensure the dropdown has a background so text is readable. Yes, #1f1f1f background with #93c5fd text.

Let me finalize the CSS.

Now, one concern: the `:focus` inside `#primary-nav a:hover, #primary-nav a:focus { outline: none; }` — I set outline none but I have a separate `:focus-visible` rule that sets outline. Since focus-visible is more specific and only applies when using keyboard, outline:none on :focus is okay (mouse click focus won't show outline but that's fine, keyboard focus will). Actually, let me not set outline:none on :focus to avoid confusion. Let me just use :focus-visible for the outline. But then :focus (mouse) would have default outline which is fine too. Let me keep it clean:

```css
#primary-nav a:focus-visible {
  outline: 3px solid #ffd54f;
  outline-offset: 2px;
}
```

And remove the :focus rule, keep :hover. Actually let me combine. Let me just have :hover and :focus-visible.

Let me simplify the focus handling. I'll define focus-visible globally.

Let me write final files.

For app.js, I'll keep the IIFE. Let me also handle the case where elements might not exist (defensive). Not necessary but fine.

Let me also think: should I add tabindex or anything? No.

One more accessibility consideration: the toggle button with aria-label="Menu" — good. When open, some patterns change aria-label to "Close menu". The requirement says accessible name is "Menu" (doesn't require it to change). I'll keep it "Menu" always to match requirement. Actually, it might be nice to change to "Close menu" when open, but the requirement explicitly says the accessible name is "Menu". I'll keep it as "Menu" to be safe. Actually, changing it dynamically is good practice but the requirement says the button's accessible name is "Menu". Let me keep it "Menu" to strictly match. Hmm, but leaving it "Menu" when open is slightly less accessible. The requirement is explicit though: "whose accessible name is 'Menu'". I'll keep it static "Menu".

Let me also make sure Escape works. I have the keydown listener on document. Good.

Let me now also think about whether clicking Escape should only work when menu open — yes, I check isOpen().

Let me write everything out.

Actually, let me reconsider the color for links on the dropdown vs header. In the header row (desktop), links are #93c5fd on #1f1f1f — contrast 7.5, good. In dropdown same. Good.

Let me also double check the toggle button contrast: background #3a3a3a, text #ffffff. #3a3a3a = 58,58,58. 58/255=0.2275. (0.2275+0.055)/1.055 = 0.2678. 0.2678^2.4: ln(0.2678)=-1.317, *2.4=-3.16, e^-3.16=0.0424. L≈0.0424. Contrast white: (1.05)/(0.0424+0.05)=1.05/0.0924=11.4. Good.

Now let me write the files.

Let me reconsider the header layout for desktop. Header is flex, space-between. site-name on left, nav on right. Nav is flex row with button (hidden on desktop) and ul (flex row). So on desktop, only the ul shows as a horizontal row. Good.

But wait — the nav is a flex container with the button and ul as children. On desktop, button is display:none, so nav just shows the ul. Good. The ul is display:flex row. Good.

Let me make sure the ul on desktop doesn't have position absolute. In the media query I override position to static (default). Let me set `#primary-nav { position: static; }` in the media query, or just not set absolute in base and only in mobile. Let me restructure:

Base (mobile first):
```css
#primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: none;
  flex-direction: column;
  position: absolute;
  top: 100%;
  right: 0;
  background: #1f1f1f;
  border-top: 1px solid #4a4a4a;
  min-width: 180px;
  z-index: 10;
}
#primary-nav.is-open { display: flex; }
```

Desktop:
```css
@media (min-width: 768px) {
  #menu-toggle { display: none; }
  #primary-nav {
    position: static;
    display: flex;
    flex-direction: row;
    background: transparent;
    border-top: none;
    min-width: 0;
    gap: 0.25rem;
  }
  #primary-nav.is-open { display: flex; } /* still fine */
}
```

Good.

Now, the header needs position relative for the absolute ul to position correctly. Let me add `nav { position: relative; }`. Actually the ul is absolutely positioned relative to nearest positioned ancestor. The nav is not positioned, header not positioned. So it'd position relative to viewport. That would put the dropdown at the right edge of viewport, not under the toggle. Better to position the nav. Let me add position: relative to nav.

Let me add `nav { position: relative; display: flex; align-items: center; }`.

Now the ul top: 100% will be below the nav row. Good.

Let me finalize.

Let me write clean, well-commented code.

Final HTML: I'll keep the structure as given, filling in the TODO.

Let me write it all out now.

For the main content, I'll add an h1 and maybe some placeholder paragraphs to show it's a real page.

Let me produce the final answer.

Let me reconsider one thing about requirement 3: "Pressing Escape while the menu is open closes it and moves keyboard focus back to the toggle." My keydown handler does this. Good. But I should make sure it only triggers when the menu is open (mobile). On desktop the menu is always "open" visually but aria-expanded might be false. Since on desktop the toggle is hidden and menu always visible, Escape shouldn't do anything weird. My isOpen() checks aria-expanded. On desktop, if user never clicked, aria-expanded is false, so Escape does nothing. Good. If on desktop aria-expanded got set true somehow... it wouldn't because toggle is hidden on desktop and can't be clicked via keyboard (display:none removes from tab order). So fine.

Actually, display:none removes from a11y tree and tab order, so keyboard users can't reach it on desktop. Good.

Let me also consider: should Escape close even if focus isn't in nav? The requirement says "Pressing Escape while the menu is open" — so regardless of focus, if menu open, Escape closes. My handler checks isOpen() globally. Good.

Alright, writing final.

Let me double-check the accessible name requirement once more. Button: `<button id="menu-toggle" aria-controls="primary-nav" aria-expanded="false" aria-label="Menu">Menu</button>`. Accessible name = "Menu" (from aria-label). Good. aria-controls="primary-nav" points to the ul. Good.

Now finalize all three files.

Let me write the CSS carefully with good structure.

I think I'm ready. Let me also add a small note that I'm not adding new files.

Let me write the final code.