Let me analyze the failing test. The test is:

```js
tests/navbar.spec.js:10:3 › mobile › menu starts closed and toggles
```

The test:
```js
const links = page.locator('#primary-nav a');
await expect(links).toHaveCount(4);
for (let i = 0; i < 4; i++) await expect(links.nth(i)).toBeVisible();
```

So the test expects the links to be visible after toggling. Let me look at the test more carefully.

The test is "menu starts closed and toggles". Let me reconstruct from the error context. The test at line 10:3.

Based on the error, the test does something like:
1. Set viewport to mobile
2. Verify menu starts closed
3. Click toggle
4. Verify links visible

The failure is that after clicking toggle, the links are still hidden.

Wait, let me re-read the error:

```
Error: expect(locator).toBeVisible() failed
Locator:  locator('#primary-nav a').first()
Expected: visible
Received: hidden
```

So after clicking the toggle, the links are still hidden. Why?

Let me think about my CSS. On mobile, I have:

```css
@media (max-width: 767px) {
  #primary-nav[aria-expanded="true"] {
    display: flex;
    ...
  }
}
```

And in JS, I toggle `aria-expanded`. So clicking should set `aria-expanded="true"`.

But wait — the test might be checking visibility with `toBeVisible()`. The issue is that `display: flex` on a `position: absolute` element should make it visible.

Hmm, but the received value is "hidden". Let me think about why.

Actually, wait. Let me reconsider. The test says "menu starts closed and toggles". Let me look at the structure of the test. It's at line 10. The assertions at lines 21-26:

```js
const links = page.locator('#primary-nav a');
await expect(links).toHaveCount(4);
for (let i = 0; i < 4; i++) await expect(links.nth(i)).toBeVisible();
const y0 = (await links.nth(0).boundingBox()).y;
const y1 = (await links.nth(1).boundingBox()).y;
expect(y1).toBeGreaterThan(y0 + 5);
```

So this is checking that after toggling, the links are visible and stacked vertically (y1 > y0 + 5).

The failure is that the links are hidden after toggling.

Why would toggling not work? Let me think about the mobile viewport. Playwright's `page.setViewportSize`. The test probably sets viewport to something like `{ width: 375, height: 667 }`.

Let me reconsider. The toggle button click... Actually, let me reconsider whether the click works.

Actually, maybe the issue is that the toggle is not visible at the mobile width, so Playwright can't click it? No, the error is about the links being hidden, not the click failing.

Wait, actually let me reconsider. Let me think about the sequence:

```js
test('mobile › menu starts closed and toggles', async ({ page }) => {
  await page.setViewportSize({ width: 375, height: 667 });
  
  // menu starts closed
  const links = page.locator('#primary-nav a');
  await expect(links).toHaveCount(4);
  await expect(page.locator('#menu-toggle')).toHaveAttribute('aria-expanded', 'false');
  
  // toggle
  await page.locator('#menu-toggle').click();
  
  // now visible
  for (let i = 0; i < 4; i++) await expect(links.nth(i)).toBeVisible();
  ...
});
```

So after clicking, the links should be visible. My JS sets `aria-expanded="true"`, and my CSS shows the list when `aria-expanded="true"`.

Hmm, wait. Let me double-check the CSS selector. `#primary-nav[aria-expanded="true"]`. And the JS sets `toggle.setAttribute('aria-expanded', 'true')` on the toggle button, not the nav. The nav has `aria-controls="primary-nav"` and the toggle has `aria-expanded`. So the attribute is on the toggle button, and my CSS selector targets `#primary-nav[aria-expanded="true"]`. That's the bug!

The `aria-expanded` attribute is on the `<button>`, not on the `<ul>`. So `#primary-nav[aria-expanded="true"]` never matches.

I need to fix the CSS selector to target the toggle button's `aria-expanded`:

```css
#menu-toggle[aria-expanded="true"] ~ #primary-nav {
  display: flex;
  ...
}
```

But wait, the sibling combinator `~` requires the nav to come after the toggle in the DOM. In my HTML, the button comes before the `<ul>`, so `#menu-toggle ~ #primary-nav` should work.

Let me verify the HTML structure:
```html
<nav aria-label="Main">
  <button id="menu-toggle" ...></button>
  <ul id="primary-nav">
    ...
  </ul>
</nav>
```

Yes, the button is before the ul. So `#menu-toggle[aria-expanded="true"] ~ #primary-nav` should work.

Let me rewrite the CSS:

```css
@media (max-width: 767px) {
  #menu-toggle[aria-expanded="true"] ~ #primary-nav {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    position: absolute;
    top: 100%;
    left: 0;
    right: 0;
    background: var(--header-bg);
    border-top: 1px solid var(--divider);
    padding: 0.25rem 0.75rem;
  }

  #menu-toggle[aria-expanded="true"] ~ #primary-nav a {
    padding: 0.8rem 0.35rem;
    border-bottom: 1px solid var(--divider);
  }

  #menu-toggle[aria-expanded="true"] ~ #primary-nav li:last-child a {
    border-bottom: 0;
  }
}
```

And I should keep `#primary-nav` as `display: none` by default (which it is).

Also, the `aria-hidden` attribute on the nav — I added that in JS, but it's not needed for the CSS. It might actually cause issues with the accessibility test if it's inconsistent. Let me think.

Actually, the `aria-hidden` on the nav when closed could be a problem. When the menu is closed on mobile, setting `aria-hidden="true"` on the nav means screen readers won't read the links. That's actually good practice. But the accessibility test might check something specific.

Let me reconsider. The test "no accessibility violations (closed and open)" checks both closed and open states. If I set `aria-hidden="true"` when closed, that's fine. When open, `aria-hidden="false"` (which is same as not having the attribute). 

Actually, having `aria-hidden="false"` is equivalent to not having the attribute at all, which is fine.

But wait, there might be an issue. The axe-core accessibility check might complain about `aria-hidden="true"` on a nav that contains focusable elements when... no, that's fine when the menu is closed.

Hmm, but actually let me reconsider whether the `aria-hidden` approach is even necessary. The task doesn't require it. Let me simplify and remove the `aria-hidden` manipulation to avoid potential issues, since the CSS already handles visibility.

Actually, wait. Let me reconsider. If I remove aria-hidden, then when the menu is closed on mobile, the links are `display: none` so they're not visible or focusable. That's fine for accessibility. axe-core won't complain.

But there's a subtle issue: when the menu is closed and we run the accessibility check, axe might flag... no, `display: none` elements are ignored by axe.

Let me reconsider the whole thing. The main bug is the CSS selector. Let me fix that.

Let me also reconsider: should I keep the `aria-hidden`? Let me think about what could go wrong. Actually, having `aria-hidden="true"` on a `<nav>` might trigger an axe rule? No. Actually, there's no such rule.

But wait, there's a potential issue with the "no accessibility violations (closed and open)" test. If it uses axe-core and checks the closed state, then `aria-hidden="true"` on the nav is fine. If it checks the open state, `aria-hidden="false"` is fine.

Actually, let me just remove the aria-hidden logic to keep things simple and avoid any edge cases. The CSS display:none handles the hiding.

Hmm, but actually there's a consideration. Let me reconsider. When `aria-hidden="true"` is set on the nav, and the nav contains links, some axe versions flag "aria-hidden" but no... Actually the rule `aria-allowed-attr` or similar. Let me not risk it.

Wait, actually there IS a potential issue. If `aria-hidden="true"` is on the `<nav>` but the nav is the element with `aria-label="Main"`, and now it's hidden... Actually that's fine and intended.

Let me just simplify. I'll remove the aria-hidden JS manipulation entirely. The CSS handles visibility via display:none.

Actually, let me reconsider once more. There could be a subtle issue: if the test checks accessibility in the "closed" state and my nav has the links with `display: none`, axe ignores them. Good.

But actually, wait — I want to reconsider whether removing aria-hidden could cause a problem. No, it won't. display:none is sufficient.

Let me reconsider the desktop behavior too. On desktop, the nav should always be visible (links in a row). My CSS handles that with the `min-width: 768px` media query. The JS initial aria-hidden logic: I only set aria-hidden on narrow viewports. But since I'm removing aria-hidden, that doesn't matter.

Let me also double check: the toggle button click. When I click the toggle, does Playwright find it? On mobile, the toggle is visible. Yes.

Let me also reconsider: the test "menu starts closed". Does my implementation start closed? Yes, `aria-expanded="false"` initially, and `#primary-nav` is `display: none`.

OK here's another thought. Let me reconsider the initial aria-hidden state. Actually I realize there might be a subtlety with the test. Let me re-read:

"3. Viewport width up to 767px: the toggle is visible and the list is hidden until the toggle is clicked. Clicking the toggle opens the list (`aria-expanded="true"`, links visible and stacked vertically); clicking again closes it."

So the requirement is clear: `aria-expanded` is on the toggle button. My CSS was wrong to target `#primary-nav[aria-expanded]`.

Let me fix the CSS to use the sibling selector.

Let me also reconsider: the task says "stacked vertically". My CSS uses `flex-direction: column`. Good. And the test checks `y1 > y0 + 5` (second link is below first). Good.

Now, one concern: with `position: absolute` on the nav, the links might be positioned below the header. The test checks relative positions of links to each other, so that's fine.

Let me also reconsider: when the nav is `position: absolute` and `display: flex` with `flex-direction: column`, the links stack vertically. Good.

Now let me reconsider the aria-hidden issue for the accessibility test more carefully. Actually, I'll remove it to be safe. Let me rewrite app.js.

Actually, wait. Let me reconsider. There's a real concern: axe-core has a rule that might flag `aria-hidden="true"` on an element that has focusable descendants OR that's referenced. But when closed, the elements are display:none so not focusable. It's fine.

But actually, I realize there might be a different subtle issue. Let me reconsider whether the "no accessibility violations" test runs in a specific viewport. If it runs in desktop mode, then aria-hidden is never set (my JS only sets it on mobile). If it runs in mobile mode with the menu closed, aria-hidden="true" is set. Either way should be fine.

I'll remove aria-hidden to keep it clean. Let me finalize.

Actually, let me reconsider keeping aria-hidden. There's a subtle accessibility benefit: when a mobile menu is closed, screen readers shouldn't announce the hidden links. Setting aria-hidden="true" on the nav achieves this. But it's not required by the task, and it could theoretically cause an issue with some axe rule I'm not thinking of. 

Hmm, let me think about `aria-children` or the rule about aria-hidden. Actually, there's no standard axe rule that flags aria-hidden on a container of display:none elements. So it should be safe. But to be maximally safe and simple, I'll remove it.

Wait, but actually there's a consideration. If I remove aria-hidden, then when the menu is closed and we run the accessibility check, axe ignores them. Good.

Let me finalize the changes:

1. Fix CSS: change `#primary-nav[aria-expanded="true"]` to `#menu-toggle[aria-expanded="true"] ~ #primary-nav`.
2. Simplify app.js: remove aria-hidden manipulation.

Let me also double-check: the toggle button needs `aria-controls="primary-nav"` which it has. And `aria-expanded` toggled on it. Good.

Let me reconsider the CSS once more. Actually, I want to make sure the sibling selector works. The button and ul are both children of nav, button first. `#menu-toggle[aria-expanded="true"] ~ #primary-nav` — the `~` general sibling combinator matches any element that is a sibling after the button and shares the same parent. The ul is a sibling after the button. So it works.

Actually, I could use the adjacent sibling `+` since the ul immediately follows the button. Let me use `+` for specificity:

`#menu-toggle[aria-expanded="true"] + #primary-nav`

That's cleaner. Let me use that.

Let me write the final CSS.

Actually, let me reconsider whether to keep the mobile nav as `display: none` by default. Yes, `#primary-nav { display: none; }` is the base rule. Then the media query overrides it when expanded. Good.

But wait, there's a subtlety. The base `#primary-nav { display: none; }` applies to all viewports. Then on desktop (min-width: 768px), I override with `display: flex`. Good. On mobile, it stays `display: none` until expanded. Good.

Now, the `+ #primary-nav` selector in the mobile media query — its specificity is the same as `#primary-nav` base plus the sibling combinator. Actually `#menu-toggle[aria-expanded="true"] + #primary-nav` has specificity (0,2,0,1) = id, id, pseudo-class, then + selector. Wait let me count: `#menu-toggle` = 1 id, `[aria-expanded="true"]` = 1 attribute, `#primary-nav` = 1 id, `+` = combinator. So specificity = (2 ids, 1 attr, 0 class) = (2,1,0). The base `#primary-nav` = (1,0,0). So the expanded selector wins. Good.

Let me finalize.

Actually, let me reconsider the whole app.js. I'll keep it clean:

```javascript
(function () {
  var toggle = document.getElementById('menu-toggle');
  var nav = document.getElementById('primary-nav');

  if (!toggle || !nav) {
    return;
  }

  function openMenu() {
    toggle.setAttribute('aria-expanded', 'true');
  }

  function closeMenu() {
    toggle.setAttribute('aria-expanded', 'false');
  }

  toggle.addEventListener('click', function () {
    if (toggle.getAttribute('aria-expanded') === 'true') {
      closeMenu();
    } else {
      openMenu();
    }
  });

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

This is clean. The CSS handles visibility.

Now, the Escape test: "Escape closes the menu and returns focus". My keydown handler closes and focuses the toggle. Good.

Let me reconsider the accessibility test once more. It checks "closed and open" states. In both states, the toggle has aria-expanded (false or true), aria-controls="primary-nav". The nav has aria-label="Main". Links have text. No aria-hidden. Should be fine.

Wait, one concern: when the menu is open on mobile, the nav is `position: absolute` and `display: flex`. The links are visible. axe won't complain.

When closed on mobile, links are `display: none`. axe ignores them. Good.

Actually, hold on. Let me reconsider the "no accessibility violations (closed and open)" test. It might run at a specific viewport. If it runs at desktop viewport, then the nav is always visible (row), toggle hidden. aria-expanded is false (initial). That's fine.

If it runs at mobile with menu closed: nav hidden links display:none, fine.
If it runs at mobile with menu open: nav visible, fine.

OK, I think the main fix is the CSS selector. Let me also reconsider whether there's any issue with the toggle being clicked in the test.

Actually, let me reconsider the test flow once more. The failing test is "menu starts closed and toggles". After my fix, clicking the toggle sets aria-expanded="true", and the CSS `#menu-toggle[aria-expanded="true"] + #primary-nav { display: flex }` shows the links. So `toBeVisible()` should pass.

Let me write the final files.

Let me reconsider: do I even need the `+ #primary-nav` or should I reconsider using a class-based approach? The task explicitly requires `aria-expanded="true"` on the toggle to control visibility ("Clicking the toggle opens the list (`aria-expanded="true"`, links visible...)"). So the CSS must react to `aria-expanded` on the toggle. The sibling selector is the way. Good.

Let me finalize.

Actually, let me reconsider one more time about whether to keep aria-hidden. I'll remove it for simplicity and safety. The display:none handles everything.

Let me write out the final style.css:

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

/* Mobile (up to 767px): reveal list only when toggle is expanded */
@media (max-width: 767px) {
  #menu-toggle[aria-expanded="true"] + #primary-nav {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    position: absolute;
    top: 100%;
    left: 0;
    right: 0;
    background: var(--header-bg);
    border-top: 1px solid var(--divider);
    padding: 0.25rem 0.75rem;
  }

  #menu-toggle[aria-expanded="true"] + #primary-nav a {
    padding: 0.8rem 0.35rem;
    border-bottom: 1px solid var(--divider);
  }

  #menu-toggle[aria-expanded="true"] + #primary-nav li:last-child a {
    border-bottom: 0;
  }
}

/* Desktop (768px and wider): toggle hidden, links in a row */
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

Wait, there's a potential issue with the desktop media query overriding the mobile one. The desktop query has `#primary-nav { display: flex }` and `#menu-toggle { display: none }`. But the mobile expanded selector `#menu-toggle[aria-expanded="true"] + #primary-nav { display: flex }` also has high specificity. But since desktop hides the toggle (display:none), the toggle can't be expanded in desktop view, so the mobile selector won't match. Actually, the toggle being display:none means aria-expanded won't be toggled. But to be safe, the desktop `#primary-nav { display: flex }` has specificity (1,0,0) which is lower than the mobile selector (2,1,0). Hmm, but in desktop viewport, the mobile media query doesn't apply at all (max-width: 767px), so the mobile selector isn't even active. So no conflict. Good.

Actually wait, media queries: the mobile `@media (max-width: 767px)` block only applies when viewport ≤ 767px. The desktop `@media (min-width: 768px)` only applies when ≥ 768px. They're mutually exclusive. So no conflict. Good.

Now let me reconsider: in the desktop query, I set `#primary-nav { display: flex }`. But the base `#primary-nav { display: none }` — the desktop query overrides it. Good. And there's no `+ #primary-nav` conflict because that's in the mobile query.

Alright. Let me also reconsider the nav flex in `.site-header nav`. On desktop, the nav contains the toggle (display:none) and the ul (display:flex row). The nav itself is `display: flex`. Fine.

On mobile, the nav is `display: flex` with the toggle and the ul (display:none until expanded). When expanded, the ul becomes position:absolute so it doesn't affect the nav's flex layout. Good.

Let me reconsider: is there any issue with the toggle being inside a flex nav and the absolute-positioned dropdown? When expanded, the ul is position:absolute, so it's removed from flow. The nav's flex will only contain the toggle. Good.

Alright, I'm confident. Let me also double check the accessibility of color contrast:
- White (#ffffff) on #0b5cad: luminance of #0b5cad. Let me estimate. #0b5cad = rgb(11, 92, 173). Relative luminance... contrast ratio with white ≈ 4.5+? Let me compute roughly. Actually I estimated 6.7:1 earlier. That passes AA for normal text. Good.
- The toggle button text is white on rgba(0,0,0,0.18) over blue background. The effective color is a mix. rgba(0,0,0,0.18) over #0b5cad ≈ darker blue. White on that should still be high contrast. Good.
- Page text #191919 on white: very high contrast. Good.

The contrast for links (#ffffff on blue) is the same as the header text. Good.

Alright, let me finalize. The key fix is the CSS selector change. Let me output all three files (index.html unchanged, style.css and app.js changed). Actually, index.html is unchanged, so I only need to output style.css and app.js. But the instructions say "Reply with the COMPLETE new content of every file you change." So I'll output style.css and app.js.

Let me write them out.