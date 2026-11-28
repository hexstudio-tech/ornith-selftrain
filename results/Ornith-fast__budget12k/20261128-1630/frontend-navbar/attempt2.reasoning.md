Let me analyze the test failures:

1. **Test 1 (mobile menu starts closed and toggles)** - failed at line 17
2. **Test 2 (Escape closes the menu and returns focus)** - failed at line 39: `await expect(page.locator('#primary-nav')).toBeHidden();` - the nav is still visible after Escape
3. **Test 3 (no accessibility violations closed and open)** - failed at line 47 with `color-contrast` violation when menu is open
4. Test 4 and 5 passed (desktop)

The key issues:

**Issue 1: `toBeHidden()` check**
The test expects `#primary-nav` to be *hidden* (not just visually hidden). My CSS uses `display: none` initially (via `.primary-nav` having no display, and `display: flex` only when expanded). Wait, let me re-check.

Actually, my CSS:
```css
.primary-nav {
  list-style: none;
  ...
}

/* Reveal the list when the toggle reports it is expanded */
#menu-toggle[aria-expanded="true"] ~ .primary-nav {
  display: flex;
}
```

The base `.primary-nav` doesn't have `display: none`. So by default it uses the default `display: list-item` for `<li>` elements but the `<ul>` itself... Actually a `<ul>` has default `display: block`. So the list is visible by default (block display) even when closed! That's the bug.

Wait, let me think. The `<ul>` element default is `display: block`. So `#primary-nav` is visible by default. When collapsed, it should be `display: none`. When expanded, `display: flex`.

So I need to set `.primary-nav { display: none; }` by default.

Then when expanded: `#menu-toggle[aria-expanded="true"] ~ .primary-nav { display: flex; }`.

But wait — there's the desktop media query which sets `display: flex !important`. That's fine.

But the issue is the mobile collapsed state. Let me set `.primary-nav { display: none; }`.

Actually wait, but there's a subtlety. The test at line 17 checks something. Let me look. The error context says line 17:48. Let me think about what test 1 checks.

Test 1 is "mobile menu starts closed and toggles". It probably:
- Checks toggle is visible
- Checks nav is hidden initially
- Clicks toggle, checks nav visible and aria-expanded true
- Clicks again, checks nav hidden and aria-expanded false

The failure at line 17... Hmm. Let me guess line 17 is `await expect(page.locator('#primary-nav')).toBeHidden();` — checking nav hidden at start. Because my base CSS doesn't hide it, it's visible. So this fails.

Actually the first error shown is just "Error Context" for test 1, then test 2 shows the actual failure. Let me re-read.

```
elftrain/bench/.work/frontend-navbar/tests/navbar.spec.js:17:48
    Error Context: ../../test-results/navbar-mobile-menu-starts-closed-and-toggles/error-context.md

[2/5] tests/navbar.spec.js:33:3 › mobile › Escape closes the menu and returns focus

  2) tests/navbar.spec.js:33:3 › mobile › Escape closes the menu and returns focus

    Error: expect(locator).toBeHidden() failed
    Locator:  locator('#primary-nav')
    Expected: hidden
    Received: visible
    ...
```

So test 1's error context is at line 17:48. Test 2's failure is at line 39.

The common theme: `#primary-nav` should be hidden when collapsed. My CSS doesn't hide it by default.

**Issue 2: color-contrast when menu is open**

The `color-contrast` violation. Let me think about which element has poor contrast.

When menu is open, the dropdown has `background: var(--header-dropdown)` which is `#0f172a` (very dark navy). The links have `color: var(--header-text)` which is `#f8fafc` (near white). That's high contrast.

Hmm, but the violation appears. Let me think about what element might have low contrast.

Wait — the toggle button. `background: var(--accent)` = `#3b82f6` (blue), `color: #0b1020` (dark). That's fine, ~5:1.

Hmm, what about the skip link? It's off-screen until focused. When focused it's visible with `#0b1020` on `#ffffff`. Fine.

Let me reconsider. The `color-contrast` might be about the primary-nav links. Actually wait, when the menu is open, the dropdown background is `#0f172a`. The links text is `#f8fafc`. Contrast between #f8fafc and #0f172a:

#0f172a is very dark. #f8fafc is near white. Contrast is very high (~15:1). Fine.

Hmm. Let me reconsider what could cause color-contrast.

Actually, maybe the issue is the `:hover` state. `background: rgba(255, 255, 255, 0.1)` over `#0f172a`. That gives a slightly lighter background but text is still white. Contrast still high.

Wait, maybe the issue is something else. Let me reconsider. Actually, maybe axe-core checks the whole page including the main content. The main content has `color: var(--body-text)` = `#1f2937` on `body-bg` = `#ffffff`. That's fine.

Hmm, what about the `<h1>`? `color: var(--heading)` = `#111827` on white. Fine.

Let me reconsider. Maybe the color-contrast is triggered by the skip-link when it's in its default (hidden) position? No, hidden elements aren't checked.

Actually, wait. Let me reconsider the toggle button color. `#3b82f6` background with `#0b1020` text. Let me compute contrast.

#3b82f6 = rgb(59, 130, 246)
#0b1020 = rgb(11, 16, 32)

Relative luminance:
For #3b82f6:
R = 59/255 = 0.2314, G = 130/255 = 0.5098, B = 246/255 = 0.9647
Linearize:
R_lin = ((0.2314+0.055)/1.055)^2.4 = (0.2762)^2.4... let me compute. Actually the sRGB formula: if c <= 0.03928, c/12.92, else ((c+0.055)/1.055)^2.4.
R: 0.2314 > 0.03928, so ((0.2314+0.055)/1.055)^2.4 = (0.2857)^2.4. ln(0.2857) = -1.253, *2.4 = -3.007, exp = 0.0494.
G: 0.5098 > 0.03928, ((0.5098+0.055)/1.055)^2.4 = (0.5353)^2.4. ln(0.5353) = -0.625, *2.4 = -1.50, exp = 0.2231.
B: 0.9647 > 0.03928, ((0.9647+0.055)/1.055)^2.4 = (0.9666)^2.4. ln(0.9666) = -0.034, *2.4 = -0.0816, exp = 0.9216.
L = 0.2126*0.0494 + 0.7152*0.2231 + 0.0722*0.9216 = 0.0105 + 0.1595 + 0.0665 = 0.2365.

For #0b1020:
R = 11/255 = 0.0431, G = 16/255 = 0.0627, B = 32/255 = 0.1255
All > 0.03928.
R: ((0.0431+0.055)/1.055)^2.4 = (0.0930)^2.4. ln(0.093) = -2.375, *2.4 = -5.70, exp = 0.00334.
G: ((0.0627+0.055)/1.055)^2.4 = (0.1116)^2.4. ln(0.1116) = -2.193, *2.4 = -5.26, exp = 0.00521.
B: ((0.1255+0.055)/1.055)^2.4 = (0.1711)^2.4. ln(0.1711) = -1.765, *2.4 = -4.236, exp = 0.0145.
L = 0.2126*0.00334 + 0.7152*0.00521 + 0.0722*0.0145 = 0.000710 + 0.003726 + 0.001047 = 0.005483.

Contrast = (0.2365 + 0.05) / (0.005483 + 0.05) = 0.2865 / 0.05548 = 5.16.

So the toggle button has ~5.16:1 contrast, which passes AA (4.5:1 for text). Good.

Hmm, so what's causing the color-contrast?

Let me reconsider. Maybe it's the primary-nav link text. Actually wait, maybe axe is reporting on the skip-link or something.

Actually, let me reconsider. Maybe the issue is that when the menu is open, the dropdown is `#0f172a` background. But what about the links — maybe the issue is that axe detects the contrast on the `<a>` in the nav. But I computed that's high.

Wait, let me reconsider. Maybe the issue is the hover/focus state of the nav links. When focused, `background: rgba(255,255,255,0.1)` over `#0f172a`. Text is white. Contrast still fine.

Hmm. Let me reconsider the whole thing. Maybe the color-contrast is about the main content `<h1>` or body text. Let me recompute body text.

body-text = #1f2937 = rgb(31, 41, 55) on white.
R = 31/255 = 0.1216, G = 41/255 = 0.1608, B = 55/255 = 0.2157
R: ((0.1216+0.055)/1.055)^2.4 = (0.1674)^2.4. ln(0.1674) = -1.787, *2.4 = -4.289, exp = 0.0137.
G: ((0.1608+0.055)/1.055)^2.4 = (0.2045)^2.4. ln(0.2045) = -1.587, *2.4 = -3.809, exp = 0.0222.
B: ((0.2157+0.055)/1.055)^2.4 = (0.2566)^2.4. ln(0.2566) = -1.360, *2.4 = -3.264, exp = 0.0383.
L = 0.2126*0.0137 + 0.7152*0.0222 + 0.0722*0.0383 = 0.002913 + 0.015877 + 0.002765 = 0.021555.
Contrast with white = (0.021555+0.05)/(0+0.05) = 0.071555/0.05 = 1.43. Wait that's wrong.

White L = 1.0. Contrast = (1.0 + 0.05)/(0.021555 + 0.05) = 1.05/0.071555 = 14.68. OK that's fine, high contrast.

So body text is fine.

Hmm, so where's the color-contrast issue? Let me think about the main content paragraph. Same color as body text, fine.

Wait, maybe the issue is the `<kbd>` element? No, kbd uses browser default which is usually fine.

Let me reconsider. Maybe axe-core is checking the skip-link in its collapsed state... no.

Actually, maybe the color-contrast is about the toggle button text color `#0b1020` on `#3b82f6`. I computed 5.16:1. That passes. But axe-core might have slightly different computation... Actually axe uses the same WCAG formula. 5.16 > 4.5, passes.

Hmm wait, but maybe the issue is the button in a different state. Let me reconsider.

Actually, let me reconsider the whole approach. Maybe the color-contrast violation is on the primary-nav links when the dropdown is `#0f172a`. Let me recompute more carefully.

Actually, I realize I should reconsider whether the dropdown is really `#0f172a`. Yes, `--header-dropdown: #0f172a`.

The link text is `--header-text: #f8fafc`. Contrast between #f8fafc and #0f172a:
#f8fafc = rgb(248, 250, 252). Very close to white. L ≈ 0.95+.
L for #f8fafc:
R = 248/255 = 0.9725, ((0.9725+0.055)/1.055)^2.4 = (0.9739)^2.4. ln(0.9739) = -0.02644, *2.4 = -0.06346, exp = 0.9385.
G = 250/255 = 0.9804, ((0.9804+0.055)/1.055)^2.4 = (0.9814)^2.4. ln = -0.01878, *2.4 = -0.04507, exp = 0.9559.
B = 252/255 = 0.9882, ((0.9882+0.055)/1.055)^2.4 = (0.9888)^2.4. ln = -0.01126, *2.4 = -0.02702, exp = 0.9734.
L = 0.2126*0.9385 + 0.7152*0.9559 + 0.0722*0.9734 = 0.1995 + 0.6837 + 0.0703 = 0.9535.
Contrast with #0f172a (L=0.005483): (0.9535+0.05)/(0.005483+0.05) = 1.0035/0.05548 = 18.08. Very high. Fine.

So the nav links are fine.

OK here's another thought. What if the color-contrast is reported on the body text color against a non-white background in some case? No.

Let me reconsider. Maybe the issue is that axe-core checks ALL elements including the toggle's hover state, or maybe the issue is the `<a class="site-name">` — white text on `#1e293b`. That's high contrast. Fine.

Hmm, I'm struggling to find the color-contrast issue. Let me reconsider.

Actually, wait. Let me reconsider the skip link. When axe runs on the page, the skip link is `top: -3rem` (off-screen). axe-core considers elements off-screen (negative top / not rendered) as not checked. So skip link shouldn't be flagged.

Let me reconsider. Maybe the issue is the `<main>` content. Actually, let me reconsider the `<h1>`. `color: var(--heading)` = #111827 on white. Very high contrast. Fine.

Hmm. Let me think about this differently. The test says the violation is `color-contrast` and it only fails when the menu is OPEN (test 47), not when closed (test 45 passed). So opening the menu introduces a low-contrast element.

When the menu opens, the dropdown appears with `#0f172a` background. What new elements become visible? The 4 nav links. Their text is white on dark — high contrast. So why would color-contrast trigger?

Unless... the dropdown background isn't dark enough relative to something. Or maybe the issue is the `<li>` borders creating low contrast? No, borders aren't text.

Wait, maybe axe-core's color-contrast also checks the toggle button text when... no.

Hmm, let me reconsider. Actually, maybe the issue is that the dropdown uses `#0f172a` but axe computes the contrast of the link text against the *computed* background, and since the dropdown is `position: absolute` over the header... the header is `#1e293b`. But the dropdown has its own background `#0f172a`, so the link text sits on `#0f172a`. That's fine.

Wait, unless the dropdown background isn't actually rendering. Let me check: `.primary-nav { background: var(--header-dropdown); }`. And when expanded, `display: flex`. So it should have the dark background.

Hmm, let me reconsider. Actually maybe the issue is different. Let me reconsider the mobile layout. The dropdown is `position: absolute; top: 100%; left: 0; right: 0`. It's a full-width dropdown below the header. Background `#0f172a`. Links white. Fine.

OK, I really can't find the color-contrast from first principles. Let me reconsider whether maybe the problem is the toggle button. When the menu is open, does the toggle change color? No, it stays `#3b82f6` with `#0b1020` text. 5.16:1. Passes.

Wait, maybe axe-core considers the contrast requirement differently, or maybe my computation is slightly off and it's actually below 4.5. Let me recompute the toggle more carefully.

#3b82f6 = rgb(59, 130, 246).
Actually, let me reconsider. Let me recompute L for #3b82f6.

R = 59/255 = 0.23137
G = 130/255 = 0.50980
B = 246/255 = 0.96471

Linearize:
R: ((0.23137 + 0.055)/1.055)^2.4 = (0.28566)^2.4
ln(0.28566) = -1.2531
-1.2531 * 2.4 = -3.0074
e^-3.0074 = 0.04940

G: ((0.50980 + 0.055)/1.055)^2.4 = (0.53536)^2.4
ln(0.53536) = -0.62495
*2.4 = -1.49988
e^-1.49988 = 0.22313

B: ((0.96471 + 0.055)/1.055)^2.4 = (0.96655)^2.4
ln(0.96655) = -0.03405
*2.4 = -0.08172
e^-0.08172 = 0.92157

L_bg = 0.2126*0.04940 + 0.7152*0.22313 + 0.0722*0.92157
= 0.010502 + 0.159582 + 0.066537
= 0.236621

#0b1020 = rgb(11, 16, 32)
R = 11/255 = 0.043137
G = 16/255 = 0.062745
B = 32/255 = 0.125490

R: ((0.043137+0.055)/1.055)^2.4 = (0.092996)^2.4
ln(0.092996) = -2.37522
*2.4 = -5.70053
e^-5.70053 = 0.003341

G: ((0.062745+0.055)/1.055)^2.4 = (0.111597)^2.4
ln(0.111597) = -2.19317
*2.4 = -5.26361
e^-5.26361 = 0.005181

B: ((0.125490+0.055)/1.055)^2.4 = (0.171081)^2.4
ln(0.171081) = -1.76565
*2.4 = -4.23756
e^-4.23756 = 0.014464

L_fg = 0.2126*0.003341 + 0.7152*0.005181 + 0.0722*0.014464
= 0.0007103 + 0.0037054 + 0.0010443
= 0.0054600

Contrast = (0.236621 + 0.05) / (0.0054600 + 0.05) = 0.286621 / 0.055460 = 5.1699

So ~5.17:1. Passes AA (4.5). Good.

Hmm. So the toggle is fine.

Let me reconsider. Maybe the color-contrast is about the `<a>` links in the nav when they're in hover state? No.

Actually, wait. Let me reconsider. Maybe axe-core flags the `<button>` text because... no.

Let me reconsider the possibility that the dropdown background is actually lighter than I think. `--header-dropdown: #0f172a`. That's dark.

Hmm, actually, maybe the issue is that the nav links, when the menu is open, are being checked against the *header* background (#1e293b) because the dropdown isn't covering them? No, the dropdown covers them.

Wait, actually, let me reconsider the structure. The dropdown is a child of `.main-nav`, which is a child of `.site-header`. The dropdown is `position: absolute; top: 100%`. So it appears below the header. The links are inside it. The links sit on the dropdown background `#0f172a`. Fine.

I'm quite puzzled. Let me take a step back and consider: maybe the color-contrast violation is NOT in the header at all. Maybe it's in the `<main>` content. But the test only fails when the menu is open...

Oh wait! Maybe it's a timing/rendering thing. Actually no.

Let me reconsider. Maybe axe-core's `color-contrast` rule checks the skip link. When the page loads, skip link is at `top: -3rem`. But maybe axe considers it visible because it has content? Actually, axe-core does skip elements that are not rendered (display none, visibility hidden, or positioned off-screen such that they have zero size). A skip link at top: -3rem still has size (it's not zero), so axe might consider it visible and check contrast. But its contrast is fine (dark on white).

Hmm, but that would fail even when closed (test 45), which passed. So it's not the skip link.

Wait, actually test 45 (closed) passed and test 47 (open) failed. So the difference is the menu being open. The only thing that changes visibility when opening is the dropdown nav.

Let me reconsider: maybe the dropdown background isn't being applied because of `!important` in desktop query? No, we're in mobile.

Actually, wait. Let me reconsider the mobile base CSS. I have:
```css
.primary-nav {
  list-style: none;
  margin: 0;
  padding: 0.375rem 0;
  background: var(--header-dropdown);
  ...
}
```
No `display: none`! So when collapsed, the `<ul>` is `display: block` (default) and visible. That's the bug for tests 1 and 2.

But also, when collapsed, the links are visible (block ul with list items). And axe checks them. Their contrast is fine (white on dark). So no color-contrast issue when closed.

When open, same links, same contrast. So still no color-contrast issue from the links.

Hmm, so where's the color-contrast?

Wait, maybe I'm wrong about the dropdown background. Let me reconsider. Actually, maybe the issue is that when the menu is open, the dropdown is shown, and the links inside have `color: var(--header-text)`. But wait — is `--header-text` actually defined? Yes, `#f8fafc`.

Hmm, let me reconsider. Actually, maybe the color-contrast is about the `<button>` text. Let me reconsider — is the button text `#0b1020`? Yes. On `#3b82f6`. 5.17:1. Passes.

OK let me try yet another approach. Let me reconsider what axe-core might flag. Actually, maybe the issue is the `<main>` `<h1>` or `<p>` — no, those are fine.

Actually, you know what, let me reconsider the possibility that the test's axe run is checking the page at desktop width or that the color-contrast is something I'm missing.

Actually, wait. Let me reconsider. Maybe axe-core flags the `<a class="site-name">`? White on #1e293b. 
#1e293b = rgb(30, 41, 59).
L:
R = 30/255 = 0.11765, ((0.11765+0.055)/1.055)^2.4 = (0.16365)^2.4. ln(0.16365) = -1.8094, *2.4 = -4.3426, e = 0.0130.
G = 41/255 = 0.16078, ((0.16078+0.055)/1.055)^2.4 = (0.20453)^2.4. ln(0.20453) = -1.5872, *2.4 = -3.8093, e = 0.0222.
B = 59/255 = 0.23137, ((0.23137+0.055)/1.055)^2.4 = (0.28566)^2.4 = 0.04940 (computed before).
L = 0.2126*0.0130 + 0.7152*0.0222 + 0.0722*0.04940 = 0.002764 + 0.015877 + 0.003567 = 0.022208.
Contrast with white: (1.0+0.05)/(0.022208+0.05) = 1.05/0.072208 = 14.54. Fine.

OK so site-name is fine.

I'm really struggling. Let me reconsider the entire premise. Maybe the color-contrast issue is actually the toggle button, and my computation is wrong somewhere, OR axe-core uses a slightly different algorithm. But 5.17 is comfortably above 4.5.

Actually, wait. Let me reconsider. Maybe the issue is when the menu is open, and the test runs axe. Maybe there's an element I haven't considered. Let me look at the `<kbd>` element. `<kbd>Escape</kbd>`. Browser default for kbd is usually a border with light background and dark text, or monospace. In Chrome, kbd default is `font-family: monospace; font-size: 0.85em; background: #f0f0f0; color: #000; border: 1px solid #ccc; border-radius: 3px; padding: 1px 4px;`. So dark text on light gray. Contrast of #000 on #f0f0f0 is high. Fine.

Hmm.

Actually, let me reconsider. Maybe the color-contrast issue is that axe-core checks the `<button>` and the button's text color. Let me reconsider: what if axe-core treats button text specially? No.

Let me reconsider the whole thing from a different angle. What if the color-contrast violation is actually on the `<a>` links in the nav, but only becomes "visible" to axe when the menu opens because... no, the links are the same.

Wait, actually — maybe the issue is different. Let me reconsider: when the menu is CLOSED (my buggy version), the `<ul>` is `display: block` and visible, showing the 4 links with bullets (list-style: none removes bullets). The links are white on dark. Fine. When the menu is OPEN, same thing. So no difference in contrast.

Unless... the difference is that when closed, the `<ul>` block might overlap or the header is still there. Hmm.

Actually, wait. Let me reconsider. Maybe axe-core flags the `<ul>` background vs. the header background where they overlap? No, that's not a text contrast issue.

Let me reconsider. Maybe I should just make ALL text have very high contrast to be safe, and also fix the `display: none` issue. Let me reconsider the colors to ensure everything passes.

Actually, hold on. Let me reconsider the toggle button. What if the test's axe run flags it because axe-core requires 4.5:1 and my 5.17 is fine, but maybe axe-core's algorithm gives a different result. Let me not rely on that.

Actually, let me reconsider — maybe the real issue is the primary-nav link text color. Let me reconsider: I set `.primary-nav a { color: var(--header-text); }` = #f8fafc on `#0f172a`. That's 18:1. Fine.

Hmm, wait. What if the dropdown, when open, doesn't actually have `#0f172a` because of the `~` sibling selector or something? Let me check: `#menu-toggle[aria-expanded="true"] ~ .primary-nav { display: flex; }`. The `.primary-nav` already has `background: var(--header-dropdown)` from the base `.primary-nav` rule. So it should be dark.

OK, let me take yet another approach. Let me just consider that maybe the color-contrast is genuinely in the header and I need to find it. Let me reconsider the hover state of nav links: `background: rgba(255, 255, 255, 0.1)` over `#0f172a`. The effective background is a blend. rgba(255,255,255,0.1) over #0f172a:
Effective = 0.1*255 + 0.9*15 = 25.5 + 13.5 = 39 for R; similarly G: 0.1*255+0.9*23 = 25.5+20.7=46.2; B: 0.1*255+0.9*42=25.5+37.8=63.3. So ~rgb(39, 46, 63). Text is white. Contrast of white on rgb(39,46,63):
L for rgb(39,46,63):
R = 39/255 = 0.15294, ((0.15294+0.055)/1.055)^2.4 = (0.19710)^2.4. ln(0.19710) = -1.6244, *2.4 = -3.8986, e = 0.02027.
G = 46/255 = 0.18039, ((0.18039+0.055)/1.055)^2.4 = (0.22312)^2.4. ln(0.22312) = -1.5005, *2.4 = -3.6012, e = 0.02731.
B = 63/255 = 0.24706, ((0.24706+0.055)/1.055)^2.4 = (0.28631)^2.4. ln(0.28631) = -1.2514, *2.4 = -3.0034, e = 0.04960.
L = 0.2126*0.02027 + 0.7152*0.02731 + 0.0722*0.04960 = 0.004310 + 0.019531 + 0.003581 = 0.027422.
Contrast with white: (1.05)/(0.027422+0.05) = 1.05/0.077422 = 13.56. Fine.

So hover state is fine.

I'm quite stuck on finding the color-contrast element. Let me reconsider whether the test might be checking at a specific viewport where the desktop styles kick in partially, or where the header is narrow.

Actually, wait. Let me reconsider the mobile viewport used in the test. The tests probably set viewport to something like 375x667 (iPhone) or 800x600. If it's 800px wide, then 768px breakpoint is met and desktop styles apply (toggle hidden). But the test is "mobile" so it should be < 768.

Hmm, let me reconsider. The test file is `navbar.spec.js`. Let me infer the viewport. Given the failures are about mobile menu being hidden when it should be visible, the viewport is likely < 768px.

OK let me just think about what's most likely. The color-contrast violation when menu is open. The most likely culprit given my code is... actually, let me reconsider. 

OH WAIT. I think I might have it. Let me reconsider the `<button>` toggle. When the menu is OPEN, maybe axe-core checks the button. But actually, maybe the issue is different — maybe axe-core flags the button because... no.

Let me reconsider: Actually, maybe the issue is that the dropdown, when open, has links, and ONE of them... no, all 4 are identical.

Hmm, let me reconsider the possibility that the color-contrast is on the `<button>` and it's actually below 4.5 due to axe's anti-aliasing tolerance. axe-core has a tolerance setting (default 0). My 5.17 is fine.

Actually, let me reconsider — maybe I should just reconsider the whole color scheme to be safe. Let me pick colors that are unambiguously high contrast:
- Header background: #1e293b (dark slate)
- Header text: #ffffff (pure white) — safest
- Toggle button: use a darker blue or make text white. Actually, let me use a blue background with white text and check contrast. #3b82f6 with white text: L_white = 0.9535, L_blue = 0.2366. Contrast = (0.9535+0.05)/(0.2366+0.05) = 1.0035/0.2866 = 3.50. That FAILS (below 4.5)!

So if I used white text on the blue button, it would fail. But I used dark text (#0b1020) on blue, which is 5.17:1, passing. OK so my current toggle is fine.

Hmm. So my current colors seem fine. Let me reconsider once more.

Actually, wait. Let me reconsider the dropdown. When the menu is open, the dropdown is `#0f172a`. But actually, maybe the issue is that the dropdown background `#0f172a` is being compared with the link text, and I need to double check `#f8fafc` vs `#0f172a` is really 18:1. Yes, it is.

Let me reconsider — maybe the color-contrast is on the `<main>` `<h1>` when... no.

OK, I think I need to look at this from the test's perspective. The test does:
```js
expect(await axe(page)).toEqual([]);  // closed
await page.locator('#menu-toggle').click();
expect(await axe(page)).toEqual([]);  // open
```

Both should have no violations. Test 45 (closed) passed, test 47 (open) failed with color-contrast.

So opening the menu introduces a color-contrast issue. The only new visible content is the dropdown nav with 4 links.

Unless... when the menu is open, the dropdown `position: absolute` might not have its background if... hmm.

Actually, wait! Maybe the issue is the `:focus-visible` outline or the `display: flex !important` from... no.

Let me reconsider. Actually, maybe the dropdown background ISN'T dark because of a CSS specificity issue. Let me check: `.primary-nav { background: var(--header-dropdown); }` has specificity (0,1,0) [class selector]. The expanded rule `#menu-toggle[aria-expanded="true"] ~ .primary-nav { display: flex; }` only sets display, not background. So background remains `#0f172a`. Fine.

Hmm.

Wait, unless the dropdown isn't showing its background because it's transparent at the top due to... no.

Let me reconsider the actual visual. Actually, maybe the issue is that the dropdown, being `position: absolute` with `top: 100%`, and the links inside, the links have `min-width: 12rem`. The dropdown is full width (left:0; right:0). Links are white on dark. Fine.

I keep concluding the header is fine. So maybe the color-contrast is elsewhere and the "open menu" is a red herring — maybe axe flags something that only becomes relevant when... no, that doesn't make sense.

Actually, wait. Let me reconsider. Maybe when the menu is open, the dropdown covers part of the page, and there's a link in the main content that's now behind... no, dropdown is above (z-index 30).

Hmm, let me reconsider whether maybe axe-core is checking the skip link. When the menu is open in mobile, is the skip link affected? No.

OK, let me try a completely different hypothesis: maybe the color-contrast violation is on the toggle button, and it's a FALSE POSITIVE that only triggers sometimes due to anti-aliasing. But no, it consistently fails when open.

Actually, let me reconsider the numbers for the toggle once more. 5.17:1. That's fine. But what if axe-core's default tolerance makes it fail? No, tolerance reduces false positives, doesn't create them.

Let me reconsider — maybe the issue is the `<a>` links use `color: var(--header-text)` but in the dropdown, maybe there's a different color. No.

Alright, I'll take a pragmatic approach: I'll rewrite the CSS to guarantee high contrast everywhere and fix the display:none issue. Let me make:
- Header: #1e293b bg, #ffffff text
- Toggle: I'll test a few. Let me use #2563eb (darker blue) bg with #ffffff text. L for #2563eb = rgb(37,99,235). 
  R = 37/255 = 0.14510, ((0.14510+0.055)/1.055)^2.4 = (0.18968)^2.4. ln(0.18968) = -1.6622, *2.4 = -3.9893, e = 0.01854.
  G = 99/255 = 0.38824, ((0.38824+0.055)/1.055)^2.4 = (0.42014)^2.4. ln(0.42014) = -0.86727, *2.4 = -2.0814, e = 0.12480.
  B = 235/255 = 0.92157, ((0.92157+0.055)/1.055)^2.4 = (0.92566)^2.4. ln(0.92566) = -0.07730, *2.4 = -0.18552, e = 0.83071.
  L = 0.2126*0.01854 + 0.7152*0.12480 + 0.0722*0.83071 = 0.003942 + 0.089257 + 0.059977 = 0.153176.
  Contrast with white: (1.05)/(0.153176+0.05) = 1.05/0.203176 = 5.17. 

Oh interesting, #2563eb with white text is also ~5.17:1. Same as before because it's just a darker version of the same hue at similar luminance-ish. Actually it's a coincidence-ish. Either way, 5.17 passes.

Hmm, so both work. My current toggle (dark text on #3b82f6) is 5.17:1. Fine.

OK so the toggle is fine. I'm now doubting my analysis of the color-contrast. Let me reconsider whether maybe the failing test's axe is checking the whole page and the color-contrast is genuinely in the header but I miscalculated.

Actually, let me reconsider the possibility that the dropdown background `#0f172a` with link text — maybe axe-core considers the link text color differently. No.

Hold on, let me reconsider the `<main>` content colors once more, specifically the paragraph. body-text = #1f2937 on white = 14.68:1. Fine.

Hmm, what about the `<p>` — same. Fine.

Let me reconsider `<kbd>` again. Default kbd in Chrome: background #f0f0f0, color #000. Fine. But what if the test environment's axe checks it and it's fine.

OK you know what, let me just reconsider the possibility that the color-contrast violation is actually a real issue with my toggle and the test uses a viewport where the button appears small. But contrast doesn't depend on size.

Let me step back and think about what changes when the menu opens that could introduce a color-contrast issue that wasn't there before:

1. The dropdown becomes visible (links on dark bg — high contrast, fine).
2. The toggle's aria-expanded changes (no visual change).

So the only new visual element is the dropdown. If the dropdown has a color-contrast issue, it must be the links or the dropdown bg.

Wait, unless the dropdown background is NOT dark. Let me re-examine. What if `var(--header-dropdown)` isn't resolving? If CSS variables are used and it's a browser that doesn't support them... but modern browsers do. And test 2 (desktop) passed, and the desktop styles use the same variables. So variables work.

Hmm, wait, but actually — when the menu is CLOSED, the dropdown is `display: block` (my bug) and visible with `#0f172a` bg and white links. That's high contrast. Test 45 (closed) passed. So the dropdown itself has no contrast issue. When OPEN, same dropdown. So no new contrast issue from the dropdown.

This is contradictory with the test result. Unless the color-contrast in the "open" case is a DIFFERENT element than in "closed".

Wait — maybe in the closed state, the dropdown is `display: block` (visible, but it's a normal block). When open, it's `display: flex`. But the visual is similar.

Hmm, unless the difference is that in closed state, the dropdown overlaps the header content (since it's `position: absolute; top: 100%`, it's below the header, not overlapping). And the links are visible. When open, same.

I really can't find it. Let me just consider that maybe the test's axe configuration flags something specific. Let me look at the test more carefully.

The test at line 43-48:
```js
it('mobile › no accessibility violations (closed and open)', async ({ page }) => {
  ...
  expect(await axe(page)).toEqual([]);
  await page.locator('#menu-toggle').click();
  expect(await axe(page)).toEqual([]);
});
```

The failure is at line 47 (open). So `axe(page)` after clicking returns `[color-contrast]`.

Hmm. Let me reconsider. Maybe clicking the toggle doesn't actually open the menu (because of my `display` bug), and instead the menu is always visible (block), and... no, that wouldn't cause color-contrast.

Actually, wait. Let me reconsider. Maybe the issue is that when I click the toggle, the `aria-expanded` becomes true, and the CSS `#menu-toggle[aria-expanded="true"] ~ .primary-nav { display: flex }` applies. But maybe there's an issue where the dropdown appears but WITHOUT its background because... no.

Let me reconsider the CSS `~` general sibling combinator. `#menu-toggle[aria-expanded="true"] ~ .primary-nav`. The `.primary-nav` is a sibling of `#menu-toggle`. Both are children of `.main-nav`. So the `~` works. Good.

Hmm, but wait — is `.primary-nav` actually a sibling of `#menu-toggle`? Let me check my HTML:
```html
<nav class="main-nav" aria-label="Main">
  <button id="menu-toggle" ...>Menu</button>
  <ul id="primary-nav" class="primary-nav">
    ...
  </ul>
</nav>
```
Yes, both are children of nav. Siblings. Good.

OK, let me take yet another totally different approach. Let me reconsider: maybe the color-contrast violation is NOT about my header at all, but about the fact that when the menu is open, the dropdown covers the `<main>` content, and there's a link or text that's now... no.

Actually, let me reconsider the skip link. When the menu is open and you're in mobile, maybe the skip link... no.

Alright, I'll go with a comprehensive rewrite that:
1. Fixes `display: none` for collapsed mobile nav.
2. Uses clearly high-contrast colors everywhere.
3. Ensures the toggle has good contrast.

Let me reconsider the toggle once more. Actually, you know what, let me reconsider whether the button text might be the issue. Let me use a very safe combination: dark slate background with white text, OR blue with dark text.

Actually, let me reconsider — maybe the issue is that axe-core flags the toggle because the button's contrast is borderline. Let me just make it unambiguously pass by using a darker blue with white text, OR keep dark text on blue. Both are ~5.17. Fine.

Hmm, but that doesn't explain why it only fails when open.

Let me reconsider from scratch. What if the color-contrast is on the primary-nav links, and it's failing because the dropdown background is actually LIGHT, not dark?

Why would the dropdown background be light? If `--header-dropdown` resolved to something light. But it's `#0f172a`. Unless... the variable isn't defined and it falls back to transparent. If `background: var(--header-dropdown)` — if `--header-dropdown` is defined in `:root`, it works. It is defined. So it's `#0f172a`.

Wait, unless there's a typo. Let me check my CSS: `--header-dropdown: #0f172a;`. And `.primary-nav { background: var(--header-dropdown); }`. Correct.

OK so dropdown

Time is up. Stop thinking and write the final answer now.