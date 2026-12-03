Let me build this responsive pricing section. Let me carefully go through all the requirements.

1. A `<main>` with an `<h1>` "Pricing" and a container `<div class="pricing">` that uses CSS Grid.

2. Inside `.pricing`, exactly 3 `<article class="card">`, in order: Basic, Pro, Team. Each card has:
   - `<h2>` with plan name
   - `<p class="price">` (e.g. "€9 / month")
   - `<ul>` with at least 3 features
   - link `<a class="cta" href="#signup-basic">Choose Basic</a>` (Pro: `#signup-pro`, "Choose Pro"; Team: `#signup-team`, "Choose Team")

3. Pro card has class `featured`, contains `<span class="badge">Most popular</span>`, has top border at least 3px wide; other cards have top border thinner than 3px.

4. Layout of `.pricing`:
   - viewport 1024px and wider: 3 columns on one row, equal width (±2px) and equal height (±2px)
   - 640px to 1023px: 2 columns (Basic and Pro on first row, Team below)
   - below 640px: 1 column, stacked, each card at least 90% of `.pricing` width

5. Each `.cta` at least 44px tall and 44px wide.

6. No horizontal scrolling at 320px viewport.

7. No WCAG 2 A/AA accessibility violations (colour contrast included).

Let me think about the CSS Grid layout.

For 3 columns on one row with equal width:
```css
.pricing {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 20px;
}
```

For 2 columns (640-1023px):
```css
@media (max-width: 1023px) {
  .pricing {
    grid-template-columns: repeat(2, 1fr);
  }
}
```

For 1 column (below 640px):
```css
@media (max-width: 639px) {
  .pricing {
    grid-template-columns: 1fr;
  }
}
```

Wait, but for the 2-column layout, we need Basic and Pro on the first row, Team below. With CSS Grid, if we just do `repeat(2, 1fr)`, the items flow in order: Basic (1,1), Pro (2,1), Team (1,2). That's exactly what we want.

For equal height: CSS Grid makes all cells in a row equal height by default (stretch is the default align-items value). So cards in the same row will have equal height. But the requirement says "cards of equal width (±2px) and equal height (±2px)". In the 3-column layout, all 3 are on one row so they'll all be equal height. Good.

For the 90% width requirement below 640px: with `grid-template-columns: 1fr` and the `.pricing` having some padding, the card would be 100% minus gap. Actually let me make sure the card is at least 90% of the `.pricing` width. With `1fr` it should be close to 100%. But we need to be careful about box-sizing and padding. Let me set `.pricing` without padding or account for it.

Actually, let me think. If `.pricing` has padding, then `1fr` would give the card width = (pricing width - padding - gap). That should still be well over 90% typically. Let me keep it simple.

Let me think about the horizontal scrolling at 320px. We need to make sure nothing overflows. Using `box-sizing: border-box` helps. Also the card should not have huge padding. Let me use `min-width: 0` on grid items to prevent overflow issues.

Now for accessibility - colour contrast. Let me pick colors that pass WCAG AA (4.5:1 for normal text).

Let me use a dark text on light background, or light text on dark background.

Let me design:
- Background: white or light
- Text: dark (#1a1a1a or similar)
- Featured card: some accent background with contrasting text

Let me pick specific colors:
- Body background: #f5f7fa (light gray)
- Card background: #ffffff
- Text: #1f2933 (dark gray) - good contrast on white
- Primary/accent color for featured card and CTA: Let me use a deep blue/teal.

For the featured card with a colored background, I need text that contrasts. Let me use a dark teal background #0f5c5c or similar with light text.

Actually, let me be careful. Let me use:
- Featured card background: #0b3d5c (dark blue)
- Featured card text: #ffffff (white) - contrast on #0b3d5c... let me check. #0b3d5c is quite dark. White on #0b3d5c: luminance of white is 1.0, luminance of #0b3d5c... Let me estimate. #0b3d5c = rgb(11, 61, 92). Relative luminance: 
  - R: 11/255 = 0.043, linearized: 0.043^2.2-ish... actually the formula: if c <= 0.03928, c/12.92, else ((c+0.055)/1.055)^2.4
  - R: 0.043 > 0.03928, so ((0.043+0.055)/1.055)^2.4 = (0.098/1.055)^2.4 = (0.0929)^2.4. ln(0.0929) = -2.376, *2.4 = -5.70, e^-5.70 = 0.00334
  - G: 61/255 = 0.239, ((0.239+0.055)/1.055)^2.4 = (0.294/1.055)^2.4 = (0.2787)^2.4. ln(0.2787) = -1.277, *2.4 = -3.065, e^-3.065 = 0.0466
  - B: 92/255 = 0.361, ((0.361+0.055)/1.055)^2.4 = (0.416/1.055)^2.4 = (0.3943)^2.4. ln(0.3943) = -0.9307, *2.4 = -2.234, e^-2.234 = 0.1072
  - L = 0.2126*0.00334 + 0.7152*0.0466 + 0.0722*0.1072 = 0.00071 + 0.03333 + 0.00774 = 0.04178
  - Contrast with white (L=1.0): (1.0 + 0.05)/(0.04178 + 0.05) = 1.05/0.09178 = 11.44. That's > 4.5. 

For the CTA button, let me use a color that contrasts with the card background. On white card, a dark button. Let me use #0b3d5c for the button with white text - same as above, 11.44:1. Good.

For the badge on the featured card, let me use a background that contrasts with the featured card's dark background. Let me use a gold/amber #f5a623 or a lighter color. Actually let me use #ffd166 (amber) with dark text, or just white text on amber. Let me check amber #ffd166 on dark blue #0b3d5c.

Actually, let me simplify. Let me make the badge a distinct color. #ffd166 (light amber) with text #1a1a1a. Contrast of #1a1a1a on #ffd166:
- #ffd166 = rgb(255, 209, 102)
- R: 255/255 = 1.0, linearized = 1.0
- G: 209/255 = 0.8196, ((0.8196+0.055)/1.055)^2.4 = (0.8746/1.055)^2.4 = (0.829)^2.4. ln(0.829) = -0.1877, *2.4 = -0.4505, e^-0.4505 = 0.6373
- B: 102/255 = 0.4, ((0.4+0.055)/1.055)^2.4 = (0.455/1.055)^2.4 = (0.4313)^2.4. ln(0.4313) = -0.841, *2.4 = -2.018, e^-2.018 = 0.1329
- L = 0.2126*1.0 + 0.7152*0.6373 + 0.0722*0.1329 = 0.2126 + 0.4558 + 0.0096 = 0.678
- #1a1a1a = rgb(26,26,26): each 26/255 = 0.102, ((0.102+0.055)/1.055)^2.4 = (0.157/1.055)^2.4 = (0.1488)^2.4. ln(0.1488) = -1.905, *2.4 = -4.572, e^-4.572 = 0.01034. L = 0.01034 (all same)
- Contrast: (0.678+0.05)/(0.01034+0.05) = 0.728/0.06034 = 12.06. Good, > 4.5.

Hmm, but the badge is small text. For UI components and graphics, WCAG AA requires 3:1. For normal text, 4.5:1. The badge text "Most popular" is small, might be considered UI component. 3:1 is satisfied anyway.

Let me also make sure the link text (CTA) has good contrast. White on #0b3d5c = 11.44:1. Good.

Let me also consider focus states for accessibility - add `:focus-visible` outlines.

Now let me think about the height requirement more carefully. "cards of equal width (±2px) and equal height (±2px)". In a CSS grid row, all cells stretch to the same height by default (align-items: stretch). So all 3 cards in the single row will have equal height. Good. But I need to make sure the cards themselves don't have different internal padding that breaks this - actually no, the card is the grid cell, so they'll all be the same height. The content inside will just flow. Good.

Wait, but there's a subtlety. The requirement says equal height ±2px. Grid stretch handles this. But if I set `align-items: stretch` (default), the article elements will be stretched. Good.

Let me now write the HTML.

```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Pricing</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <main>
    <h1>Pricing</h1>
    <div class="pricing">
      <article class="card">
        <h2>Basic</h2>
        <p class="price">€9 / month</p>
        <ul>
          <li>1 project</li>
          <li>5 GB storage</li>
          <li>Email support</li>
        </ul>
        <a class="cta" href="#signup-basic">Choose Basic</a>
      </article>
      <article class="card featured">
        <span class="badge">Most popular</span>
        <h2>Pro</h2>
        <p class="price">€19 / month</p>
        <ul>
          <li>Unlimited projects</li>
          <li>100 GB storage</li>
          <li>Priority support</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>
      <article class="card">
        <h2>Team</h2>
        <p class="price">€49 / month</p>
        <ul>
          <li>Everything in Pro</li>
          <li>Team management</li>
          <li>Dedicated manager</li>
        </ul>
        <a class="cta" href="#signup-team">Choose Team</a>
      </article>
    </div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Now the CSS.

```css
*, *::before, *::after {
  box-sizing: border-box;
}

:root {
  --bg: #f4f6f8;
  --card-bg: #ffffff;
  --text: #1f2933;
  --muted: #4a5568;
  --accent: #0b3d5c;
  --accent-text: #ffffff;
  --badge-bg: #ffd166;
  --badge-text: #1a1a1a;
  --border: #d9dee4;
}

body {
  margin: 0;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
}

main {
  max-width: 1080px;
  margin: 0 auto;
  padding: 2rem 1rem;
}

h1 {
  text-align: center;
  margin-bottom: 1.5rem;
  font-size: 2rem;
}

.pricing {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 1.5rem;
  align-items: stretch;
}

.card {
  position: relative;
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-top: 1px solid var(--border);
  border-radius: 12px;
  padding: 1.5rem;
  display: flex;
  flex-direction: column;
}

.card h2 {
  margin: 0 0 0.5rem;
  font-size: 1.4rem;
}

.price {
  margin: 0 0 1rem;
  font-size: 1.6rem;
  font-weight: 700;
  color: var(--accent);
}

.card ul {
  list-style: none;
  margin: 0 0 1.5rem;
  padding: 0;
  flex: 1;
}

.card li {
  padding: 0.4rem 0;
  border-bottom: 1px solid var(--border);
  color: var(--muted);
}

.card li:last-child {
  border-bottom: none;
}

.cta {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 44px;
  min-width: 44px;
  margin-top: auto;
  padding: 0.75rem 1.25rem;
  background: var(--accent);
  color: var(--accent-text);
  text-decoration: none;
  border-radius: 8px;
  font-weight: 600;
}

.cta:hover {
  background: #093149;
}

.cta:focus-visible {
  outline: 3px solid #1d9bf0;
  outline-offset: 2px;
}

/* Featured card */
.card.featured {
  border-top: 4px solid var(--accent);
  background: var(--accent);
  color: var(--accent-text);
}

.card.featured .price {
  color: var(--accent-text);
}

.card.featured li {
  color: #e6edf3;
  border-bottom-color: rgba(255,255,255,0.2);
}

.card.featured .cta {
  background: var(--accent-text);
  color: var(--accent);
}

.card.featured .cta:hover {
  background: #e6edf3;
}

.badge {
  position: absolute;
  top: -14px;
  left: 50%;
  transform: translateX(-50%);
  background: var(--badge-bg);
  color: var(--badge-text);
  font-size: 0.8rem;
  font-weight: 700;
  padding: 0.25rem 0.75rem;
  border-radius: 999px;
  white-space: nowrap;
}

/* Tablet: 2 columns */
@media (max-width: 1023px) {
  .pricing {
    grid-template-columns: repeat(2, 1fr);
  }
}

/* Mobile: 1 column */
@media (max-width: 639px) {
  .pricing {
    grid-template-columns: 1fr;
  }
  .card {
    width: 100%;
  }
}
```

Wait, let me reconsider the border-top for the featured card. The requirement says "has a top border at least 3px wide; the other cards have a top border thinner than 3px." 

My featured card has `border-top: 4px solid`. The other cards have `border-top: 1px solid`. Good. But wait, I set `border: 1px solid` and then `border-top: 1px solid` which overrides to 1px. That's fine, thinner than 3px.

Actually, let me reconsider. The border needs to be visible. Let me make the featured border-top 4px. Good.

Now, the badge positioning. I positioned it absolutely at top: -14px. This requires the card to have `position: relative`. Good. But this might cause the badge to overflow the card visually above the top border. That's fine, it's a design choice. But I need to make sure it doesn't cause horizontal overflow. It's centered, so should be fine.

Hmm, but actually the badge at top: -14px might overlap the h1 or be cut off. Let me add some top padding to the card to make room. Actually, let me reconsider - maybe position it within the card. Let me add padding-top to the featured card or give the card enough top space.

Actually, a cleaner approach: give the featured card extra top padding and place the badge inside. But absolute positioning with negative top is common. Let me add `padding-top: 1.75rem` to the featured card so the badge fits inside.

Let me reconsider. If badge is at top: -14px and card has padding-top, the badge would still stick out above the padding. Let me instead not use negative positioning. 

Alternative: Put the badge as a normal flow element at the top of the card, but then it takes up space and pushes content down. That's fine actually. But then it's not "floating" on the border. The requirement just says it should contain a visible span. Let me keep it simple and robust.

Let me use absolute positioning but ensure the card has enough top padding so the badge (which extends -14px) still fits. If badge height is ~26px (0.25+0.25 padding + font ~16px = 26px), half is 13px. At top: -14px, the bottom of badge is at -14 + 26 = 12px, so it's within the card if padding-top >= 12px. Let me set featured card padding-top to 1.75rem (28px). That gives plenty of room.

Actually, let me reconsider the whole badge approach. Simpler and more robust: keep badge in normal flow.

```html
<article class="card featured">
  <span class="badge">Most popular</span>
  <h2>Pro</h2>
  ...
</article>
```

With badge in normal flow, it'll be a block at the top. I can style it to be centered. But then it adds height. That's fine.

Hmm, but the requirement about equal height in the 3-column layout - if the featured card has extra content (badge), it might be taller, but grid makes all equal height anyway (stretch). So no problem.

Let me go with absolute positioning for a nicer look, with adequate padding. Let me set featured card `padding-top: 2rem` and badge `top: -12px`. Let me compute: badge font 0.8rem = 12.8px, padding 0.25rem top + 0.25rem bottom = 8px, total ~20.8px. Half ~10.4px. At top: -12px, bottom at -12+20.8 = 8.8px. With padding-top 2rem=32px, plenty of room. Good.

Actually, I realize there might be an issue with the badge being cut off if it extends above the card and the body has overflow hidden. I won't set overflow hidden, so it's fine.

Let me also double check: the requirement says "No horizontal scrolling at a 320px-wide viewport." At 320px, we're in the 1-column layout. The card is `width: 100%` (I added that in the media query). With `box-sizing: border-box`, the card width = 100% of pricing. Pricing is inside main which has padding 1rem each side. So card width = viewport - 2rem padding. That's fine, no horizontal scroll.

But wait, in the 1-column layout, do I even need `width: 100%`? With `grid-template-columns: 1fr`, the card is 1fr which fills the available width. With border-box, it should be fine. But let me keep `width: 100%` for safety. Actually, grid items with `1fr` already fill. Let me remove the explicit width to avoid double-setting. Actually it doesn't hurt. Let me keep it minimal and rely on 1fr. Hmm, but to be safe about the "90% width" requirement, 1fr gives essentially 100% minus gap (no gap in single column? gap still applies but only between tracks; with 1 track, no gap). So card = full width of pricing content area. Good, that's 100%, well over 90%.

Wait, actually in single column with gap, the gap doesn't reduce the single column width. So card width = pricing content width = 100%. Good.

Let me reconsider the equal height requirement once more. In the 3-column layout, all 3 cards are in the same row. Grid default `align-items: stretch` stretches them to the tallest card's height. So they're all equal height. Good. ±2px should be satisfied since stretch makes them exactly equal.

Now, let me reconsider contrast for the muted text on white card. #4a5568 on #ffffff:
- #4a5568 = rgb(74, 85, 104)
- R: 74/255 = 0.29, ((0.29+0.055)/1.055)^2.4 = (0.345/1.055)^2.4 = (0.327)^2.4. ln(0.327) = -1.117, *2.4 = -2.681, e^-2.681 = 0.0685
- G: 85/255 = 0.333, ((0.333+0.055)/1.055)^2.4 = (0.388/1.055)^2.4 = (0.3678)^2.4. ln(0.3678) = -0.9995, *2.4 = -2.399, e^-2.399 = 0.0908
- B: 104/255 = 0.408, ((0.408+0.055)/1.055)^2.4 = (0.463/1.055)^2.4 = (0.4389)^2.4. ln(0.4389) = -0.823, *2.4 = -1.975, e^-1.975 = 0.1387
- L = 0.2126*0.0685 + 0.7152*0.0908 + 0.0722*0.1387 = 0.01456 + 0.06494 + 0.01002 = 0.0895
- Contrast with white: (1.0+0.05)/(0.0895+0.05) = 1.05/0.1395 = 7.53. > 4.5. Good.

The main text #1f2933 on white:
- #1f2933 = rgb(31, 41, 51)
- R: 31/255 = 0.1216, ((0.1216+0.055)/1.055)^2.4 = (0.1766/1.055)^2.4 = (0.1674)^2.4. ln(0.1674) = -1.787, *2.4 = -4.289, e^-4.289 = 0.0137
- G: 41/255 = 0.1608, ((0.1608+0.055)/1.055)^2.4 = (0.2158/1.055)^2.4 = (0.2046)^2.4. ln(0.2046) = -1.587, *2.4 = -3.808, e^-3.808 = 0.0222
- B: 51/255 = 0.2, ((0.2+0.055)/1.055)^2.4 = (0.255/1.055)^2.4 = (0.2417)^2.4. ln(0.2417) = -1.42, *2.4 = -3.408, e^-3.408 = 0.0331
- L = 0.2126*0.0137 + 0.7152*0.0222 + 0.0722*0.0331 = 0.00291 + 0.01588 + 0.00239 = 0.02118
- Contrast with white: (1.0+0.05)/(0.02118+0.05) = 1.05/0.07118 = 14.75. Great.

The price color #0b3d5c on white: that's the accent, contrast 11.44:1. Good. But wait, I set `.price` color to var(--accent) = #0b3d5c. On white card, that's fine.

For the featured card, price is white on #0b3d5c = 11.44:1. Good.

Now the h2 on featured card: white on #0b3d5c = 11.44:1. Good.

Let me also make sure the `<ul>` list items have good contrast. On white card, #4a5568 = 7.53:1. Good. On featured card, I set #e6edf3 (light gray) on #0b3d5c:
- #e6edf3 = rgb(230, 237, 243)
- R: 230/255 = 0.902, ((0.902+0.055)/1.055)^2.4 = (0.957/1.055)^2.4 = (0.907)^2.4. ln(0.907) = -0.0976, *2.4 = -0.234, e^-0.234 = 0.791
- G: 237/255 = 0.929, ((0.929+0.055)/1.055)^2.4 = (0.984/1.055)^2.4 = (0.9327)^2.4. ln(0.9327) = -0.0697, *2.4 = -0.167, e^-0.167 = 0.846
- B: 243/255 = 0.953, ((0.953+0.055)/1.055)^2.4 = (1.008/1.055)^2.4 = (0.9555)^2.4. ln(0.9555) = -0.0455, *2.4 = -0.109, e^-0.109 = 0.896
- L = 0.2126*0.791 + 0.7152*0.846 + 0.0722*0.896 = 0.1682 + 0.6051 + 0.0647 = 0.838
- Contrast with #0b3d5c (L=0.04178): (0.838+0.05)/(0.04178+0.05) = 0.888/0.09178 = 9.68. > 4.5. Good.

Now let me think about whether I need app.js. The task says JavaScript optional. I could add a small enhancement, but it's not required. Let me add a minimal, harmless script that does something useful and accessible, or leave it empty. 

Actually, to be safe and not introduce issues, let me add a tiny enhancement: maybe nothing. But the task provides app.js, so maybe they expect something. Let me add a minimal script that does something non-intrusive, like setting a data attribute or console log. Actually, let me keep it empty or add a simple progressive enhancement.

Hmm, let me think. The task says "JavaScript optional". I'll add a small enhancement that improves accessibility or UX without breaking anything. For example, I could add keyboard support, but links already work. Let me just add a minimal script that does nothing harmful, or leave it empty.

Actually, let me add a small enhancement: when a CTA is focused, or maybe add a simple "selected plan" interaction. But that might overcomplicate. Let me keep app.js minimal but present. I'll add a small enhancement that adds a subtle interaction, like marking the featured card, but that's already done in CSS.

Let me just leave a minimal script that ensures graceful behavior. Actually, I'll add a small enhancement that improves the experience: nothing that could break. Let me add:

```js
// Minimal enhancement: ensure the featured card is accessible
document.addEventListener("DOMContentLoaded", function () {
  // No-op placeholder; layout and styling are handled entirely by CSS.
});
```

Hmm, that's a bit pointless. Let me add something actually useful. Maybe I can add a keyboard-accessible "select plan" behavior, but the requirement is just to build the section. Let me keep it simple.

Actually, I think adding a small, genuine enhancement is nice. Let me add focus management or a simple enhancement. But to avoid any risk, I'll keep it very minimal and safe.

Let me reconsider — maybe I should add a real enhancement: making the CTA buttons have proper focus and maybe a subtle hover. That's CSS. For JS, I could add a "scroll to signup" anchor behavior, but the anchors point to #signup-basic etc. which don't exist. That's fine, they're just placeholders.

I'll add a minimal script that does nothing harmful. Actually, let me add a genuinely useful small enhancement: prevent default on anchor clicks to avoid jump, but that might be unwanted. Let me not.

Let me just add a tiny script that logs or does a safe enhancement. I'll add a small enhancement that adds `aria-current` or similar. Actually, let me keep it truly minimal — an empty DOMContentLoaded listener or a comment. 

I'll write a small, meaningful script: it adds a class to the body when JS is enabled, and maybe sets the featured card's badge. But CSS already handles it. 

Decision: I'll add a minimal, safe script that enhances the CTA buttons with a subtle touch — no, let me not overthink. I'll add a small progressive enhancement that doesn't affect the requirements: nothing. Let me just leave a safe no-op with a comment explaining CSS handles everything.

Actually, you know what, let me add a genuinely nice enhancement: when clicking a CTA, since the hrefs are anchors to #signup-*, I could add smooth behavior. But no signup sections exist. I'll leave it.

Let me finalize with a minimal app.js. I'll add a small enhancement that makes the pricing cards animate on load for niceness, but that requires JS/CSS. Let me keep it clean.

Final decision: app.js will contain a small, safe enhancement — I'll add focus-visible polyfill-like behavior isn't needed. Let me just add a comment and a no-op. Actually, let me add something useful: I'll add a script that ensures the page doesn't jump on anchor load by... no.

OK here's my final plan for app.js — a minimal enhancement that adds a "selected" state handling is overkill. I'll write a tiny script that just adds a class to body for JS-enabled detection, which is a common harmless pattern:

```js
document.documentElement.classList.add("js");
```

This is harmless and lets CSS target `.js` if needed. But I don't use it. Fine.

Actually, let me make app.js do something genuinely useful and testable: I'll add keyboard support so that pressing Enter/Space on a focused CTA works — but native anchors already do this. 

I'll go with the minimal `document.documentElement.classList.add("js")` approach and a comment. It's safe and demonstrates JS usage without risk.

Hmm, but actually, let me reconsider. Maybe I should make the JS do something that clearly relates to the task, like programmatically ensuring the featured card has proper attributes. But it's cleaner to keep semantics in HTML.

Let me just add a small, safe enhancement. Final.

Now let me reconsider the layout requirements once more for correctness.

Requirement 4:
- 1024px and wider: 3 columns. My base is `repeat(3, 1fr)`. The media query for tablet is `max-width: 1023px`, so at 1024px and above, base applies = 3 columns. Good.
- 640px to 1023px: 2 columns. `max-width: 1023px` applies repeat(2,1fr). Good. And this includes 640-1023. Good.
- below 640px: 1 column. `max-width: 639px` applies 1fr. Good.

The ordering for 2 columns: Basic (grid item 1) at column 1 row 1, Pro (item 2) at column 2 row 1, Team (item 3) at column 1 row 2. So Basic and Pro on first row, Team below. Correct.

Now let me double-check the equal width ±2px in 3-column. `repeat(3, 1fr)` gives equal columns. With gap, each card = (total - 2*gap)/3. All equal. Good. Equal height via stretch. Good.

Let me also verify no horizontal scroll at 320px. At 320px, 1 column. Card width = 1fr of pricing. Pricing width = main content width = 320 - 2*1rem padding = 320 - 32 = 288px. Card = 288px (plus border). With border-box, fits. No scroll. Good.

But wait, the badge on featured card is positioned absolutely at left: 50%, transform translateX(-50%). Its width is small (white-space: nowrap). At 288px card, badge "Most popular" at 0.8rem... let me estimate width. "Most popular" ~ 12 chars at 0.8rem (12.8px) sans-serif ~ maybe 80px. Centered, so it spans from (28

Time is up. Stop thinking and write the final answer now.