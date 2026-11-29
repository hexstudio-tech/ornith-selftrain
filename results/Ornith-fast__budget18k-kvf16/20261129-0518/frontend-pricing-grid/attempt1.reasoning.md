Let me build this responsive pricing section. I need to edit three files: index.html, style.css, and app.js.

Let me think through the requirements carefully.

1. A `<main>` with an `<h1>` "Pricing" and a container `<div class="pricing">` that uses CSS Grid (`display: grid`).

2. Inside `.pricing`, exactly 3 `<article class="card">`, in order: Basic, Pro, Team. Each card has:
   - an `<h2>` with the plan name
   - a `<p class="price">` (e.g. "€9 / month")
   - a `<ul>` with at least 3 features
   - a link `<a class="cta" href="#signup-basic">Choose Basic</a>`

3. The Pro card also has the class `featured`, contains a visible `<span class="badge">Most popular</span>`, and has a top border at least 3px wide; the other cards have a top border thinner than 3px.

4. Layout of `.pricing`:
   - viewport 1024px and wider: 3 columns on one row, cards of equal width (±2px) and equal height (±2px);
   - 640px to 1023px: 2 columns (Basic and Pro on the first row, Team below);
   - below 640px: 1 column, cards stacked, each card at least 90% of the `.pricing` width.

5. Each `.cta` is at least 44px tall and 44px wide.

6. No horizontal scrolling at a 320px-wide viewport.

7. No WCAG 2 A/AA accessibility violations (colour contrast included).

Let me think about the CSS Grid layout to ensure equal widths and heights.

For 3 columns on one row, I'll use `grid-template-columns: repeat(3, 1fr)`. This ensures equal widths. For equal heights, grid items stretch by default (`align-items: stretch`), so all cards in a row will have equal height.

For 2 columns between 640px and 1023px, I'll use `grid-template-columns: repeat(2, 1fr)`. With 3 cards, the first two go on row 1, the third on row 2.

For below 640px, `grid-template-columns: 1fr` or `repeat(1, minmax(0, 1fr))`.

Each card should be at least 90% of the `.pricing` width. Since grid items stretch to fill the column, and the column is the full width (minus gaps), this should be fine. Let me make sure there's no issue with the gap reducing the width below 90%. With a small gap, the card width would be like `(100% - gap)/1` which is close to 100%, well above 90%.

Let me think about equal height. Cards have variable content, but with `align-items: stretch` (default), all cards in the same row stretch to the tallest. Good.

Now for accessibility and contrast. Let me pick colors carefully.

I want good contrast. Let me use:
- Background: white (#ffffff) or a light color
- Card background: white
- Text: dark (#1a1a1a or similar)
- Primary color: a dark blue or teal for the CTA

Let me use a dark blue primary: #1a3a5f or similar. Actually let me think about contrast ratios.

For WCAG AA, normal text needs 4.5:1, large text needs 3:1.

Let me choose:
- Body background: #f4f6fb (light gray-blue)
- Card background: #ffffff
- Headings text: #1f2933 (dark slate) - good contrast on white
- Body text: #374151 (dark gray) - good contrast on white
- Primary/CTA background: #1d4ed8 (a blue) with white text. Let me check contrast: white text on #1d4ed8. #1d4ed8 is a medium blue. Contrast ratio... white is #ffffff (relative luminance ~1.0). #1d4ed8: R=29, G=78, B=216. Let me compute.

Actually, let me use a darker blue for safety: #1e40af (blue-700). White text on #1e40af.

Let me compute luminance for #1e40af:
R=30, G=64, B=175
Convert to sRGB: 
r = 30/255 = 0.1176, g = 64/255 = 0.2510, b = 175/255 = 0.6863
Linearize:
r_lin = ((0.1176+0.055)/1.055)^2.4 = (0.1726/1.055)^2.4 = (0.1636)^2.4
ln(0.1636) = -1.810, *2.4 = -4.344, exp = 0.01297
g_lin = ((0.2510+0.055)/1.055)^2.4 = (0.3060/1.055)^2.4 = (0.2901)^2.4
ln(0.2901) = -1.237, *2.4 = -2.969, exp = 0.0513
b_lin = ((0.6863+0.055)/1.055)^2.4 = (0.7413/1.055)^2.4 = (0.7027)^2.4
ln(0.7027) = -0.3528, *2.4 = -0.8468, exp = 0.4287
L = 0.2126*0.01297 + 0.7152*0.0513 + 0.0722*0.4287
= 0.002757 + 0.03669 + 0.03095
= 0.0704

White luminance = 1.0
Contrast = (1.0 + 0.05)/(0.0704 + 0.05) = 1.05/0.1204 = 8.72:1. 

That's excellent contrast for white text on #1e40af.

For text color #1f2933 on white:
R=31, G=41, B=51
r = 31/255 = 0.1216
g = 41/255 = 0.1608
b = 51/255 = 0.2
r_lin = ((0.1216+0.055)/1.055)^2.4 = (0.1766/1.055)^2.4 = (0.1674)^2.4
ln(0.1674) = -1.787, *2.4 = -4.289, exp = 0.01371
g_lin = ((0.1608+0.055)/1.055)^2.4 = (0.2158/1.055)^2.4 = (0.2045)^2.4
ln(0.2045) = -1.587, *2.4 = -3.809, exp = 0.02218
b_lin = ((0.2+0.055)/1.055)^2.4 = (0.255/1.055)^2.4 = (0.2417)^2.4
ln(0.2417) = -1.420, *2.4 = -3.408, exp = 0.03311
L = 0.2126*0.01371 + 0.7152*0.02218 + 0.0722*0.03311
= 0.002915 + 0.01586 + 0.00239
= 0.02116
Contrast with white = (1.0+0.05)/(0.02116+0.05) = 1.05/0.07116 = 14.75:1. 

For #374151 on white:
R=55, G=65, B=81
r = 55/255 = 0.2157
g = 65/255 = 0.2549
b = 81/255 = 0.3176
r_lin = ((0.2157+0.055)/1.055)^2.4 = (0.2707/1.055)^2.4 = (0.2566)^2.4
ln(0.2566) = -1.360, *2.4 = -3.264, exp = 0.03825
g_lin = ((0.2549+0.055)/1.055)^2.4 = (0.3099/1.055)^2.4 = (0.2937)^2.4
ln(0.2937) = -1.225, *2.4 = -2.940, exp = 0.05282
b_lin = ((0.3176+0.055)/1.055)^2.4 = (0.3726/1.055)^2.4 = (0.3532)^2.4
ln(0.3532) = -1.041, *2.4 = -2.498, exp = 0.08223
L = 0.2126*0.03825 + 0.7152*0.05282 + 0.0722*0.08223
= 0.008132 + 0.03778 + 0.005937
= 0.05185
Contrast with white = (1.0+0.05)/(0.05185+0.05) = 1.05/0.10185 = 10.31:1. 

Now for the badge. "Most popular" - I want it visible. Let me put it with a contrasting background. If I use a solid background for the badge, I need good contrast. Let me use the same blue #1e40af for the badge background with white text, or maybe a different approach.

Actually, the featured card could have a slightly different background or a border. Let me make the featured card stand out with a border (top border at least 3px) and maybe a colored badge.

Let me make the badge: background #1e40af, white text. That has 8.72:1 contrast. Good.

For the top border of featured card: `border-top: 4px solid #1e40af`. That's at least 3px. Good. Other cards: `border-top: 1px solid #e5e7eb` (thinner than 3px). Good.

Now let me think about the CTA link. It needs to be at least 44x44px. I'll use `display: inline-block` or `display: block` with min-height 44px and min-width 44px. Since it's a full-width button, I'll make it display block with padding.

For the link's contrast - if it's white text on #1e40af, that's fine. But I should also make sure there's a visible focus state for accessibility (keyboard navigation). Let me add `:focus-visible` styles.

Let me also think about whether the CTA needs a hover state. Not required, but focus is important for accessibility.

Now, let me think about the `<main>` and heading structure. `<main>` with `<h1>Pricing</h1>`. Then the grid.

Let me also add a `<label>` or aria for the links? The links have text "Choose Basic" etc. which is descriptive enough. The href points to `#signup-basic` etc. which are fragment identifiers (no actual elements, but that's what the task wants).

Let me write the HTML.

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
  <main class="page">
    <h1 class="page__title">Pricing</h1>
    <div class="pricing" role="group" aria-label="Pricing plans">
      <article class="card">
        <h2 class="card__name">Basic</h2>
        <p class="price">€9 / month</p>
        <ul class="features">
          <li>1 project</li>
          <li>5 GB storage</li>
          <li>Email support</li>
        </ul>
        <a class="cta" href="#signup-basic">Choose Basic</a>
      </article>
      <article class="card featured">
        <span class="badge">Most popular</span>
        <h2 class="card__name">Pro</h2>
        <p class="price">€19 / month</p>
        <ul class="features">
          <li>Unlimited projects</li>
          <li>100 GB storage</li>
          <li>Priority support</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>
      <article class="card">
        <h2 class="card__name">Team</h2>
        <p class="price">€49 / month</p>
        <ul class="features">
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

Wait, I need to double check the order of the badge. The task says the Pro card "contains a visible `<span class="badge">Most popular</span>`". It doesn't specify position. I'll put it at the top of the card.

Now the CSS. Let me write it carefully.

```css
:root {
  --bg: #f4f6fb;
  --card-bg: #ffffff;
  --text: #1f2933;
  --muted: #374151;
  --accent: #1e40af;
  --accent-hover: #19328a;
  --border: #e5e7eb;
  --focus: #2563eb;
}

*, *::before, *::after {
  box-sizing: border-box;
}

html {
  -webkit-text-size-adjust: 100%;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--muted);
  line-height: 1.5;
}

.page {
  max-width: 1080px;
  margin: 0 auto;
  padding: 2.5rem 1.25rem 4rem;
}

.page__title {
  text-align: center;
  color: var(--text);
  font-size: clamp(1.75rem, 4vw, 2.5rem);
  margin: 0 0 2rem;
}

.pricing {
  display: grid;
  gap: 1.5rem;
  grid-template-columns: repeat(3, minmax(0, 1fr));
}

.card {
  position: relative;
  display: flex;
  flex-direction: column;
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-top: 1px solid var(--border);
  border-radius: 12px;
  padding: 1.5rem;
  min-height: 0;
}

.card.featured {
  border-top: 4px solid var(--accent);
}

.badge {
  position: absolute;
  top: -0.85rem;
  left: 1rem;
  display: inline-block;
  padding: 0.25rem 0.75rem;
  background: var(--accent);
  color: #ffffff;
  font-size: 0.8rem;
  font-weight: 700;
  border-radius: 999px;
}

.card__name {
  margin: 0.5rem 0 0.25rem;
  color: var(--text);
  font-size: 1.35rem;
}

.price {
  margin: 0 0 1rem;
  color: var(--text);
  font-size: 1.75rem;
  font-weight: 800;
}

.features {
  list-style: none;
  margin: 0 0 1.5rem;
  padding: 0;
  flex: 1 0 auto;
}

.features li {
  padding: 0.5rem 0;
  border-bottom: 1px solid var(--border);
}

.features li:last-child {
  border-bottom: 0;
}

.cta {
  display: inline-block;
  min-height: 44px;
  min-width: 44px;
  width: 100%;
  text-align: center;
  text-decoration: none;
  font-weight: 700;
  color: #ffffff;
  background: var(--accent);
  border: 2px solid transparent;
  border-radius: 8px;
  cursor: pointer;
  margin-top: auto;
}

.cta:hover {
  background: var(--accent-hover);
}

.cta:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

@media (max-width: 1023px) and (min-width: 640px) {
  .pricing {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

@media (max-width: 639px) {
  .pricing {
    grid-template-columns: minmax(0, 1fr);
  }
}

@media (prefers-reduced-motion: reduce) {
  * {
    animation-duration: 0.01ms !important;
  }
}
```

Wait, let me reconsider the equal height requirement. The task says "cards of equal width (±2px) and equal height (±2px)". With CSS grid and default `align-items: stretch`, all cards in a row stretch to the same height. But I set `min-height: 0` and the card is a flex column with `margin-top: auto` on the CTA. This should still stretch fine. Let me make sure the flex column doesn't prevent stretching. The card itself is a grid item that stretches vertically. Inside, it's a flex column. The flex column fills the card height. The CTA with `margin-top: auto` pushes it to the bottom. Good.

Actually, `min-height: 0` on the card isn't strictly necessary here since cards don't have content that would overflow to grow beyond the grid height. But it doesn't hurt. Actually, let me remove it to keep it simple, or keep it. It's fine to keep.

Hmm, wait. Let me reconsider. For equal height, grid stretch is default. Good.

Let me reconsider the "each card at least 90% of the `.pricing` width" for the below-640px case. With `grid-template-columns: minmax(0, 1fr)`, the single column takes the full width minus the gap. Since there's only one column and one item per row, the card width = 100% - gap. With gap 1.5rem = 24px, and pricing width maybe ~300px at 320px viewport (accounting for body padding), card width ≈ 300 - 24 = 276px, which is 92% of pricing. Hmm, that's cutting it close. Let me reduce the gap on mobile or ensure it's above 90%.

Actually wait, let me reconsider. At 320px viewport, body has padding. The `.page` has `padding: 2.5rem 1.25rem 4rem`. 1.25rem = 20px each side = 40px total. So pricing container width = 320 - 40 = 280px. Card width = 280 - gap. If gap is 1.5rem = 24px, card = 256px, which is 91.4% of 280. That's above 90%. OK good, but close.

Actually, let me reduce the gap to be safe, or remove the gap on mobile. Let me make the gap smaller on mobile. Or I could set the mobile grid to have no gap. Actually, let me just use a smaller gap. Let me use `gap: 1rem` (16px) which gives card = 280 - 16 = 264px = 94.3%. Safer.

Hmm, but actually I want to be careful. Let me think about whether "at least 90% of the .pricing width" means the card's width should be >= 90% of pricing's width. With a single column grid, the column is essentially the full width minus gap. So card = pricing width - gap. For card >= 0.9 * pricing, we need gap <= 0.1 * pricing. At 280px pricing, gap <= 28px. So 1rem (16px) works, 1.5rem (24px) works too (24 < 28). But to be safe with smaller viewports, let me use 1rem on mobile. Actually, let me just keep a consistent gap but ensure it's not too large. Let me use `gap: 1.25rem` globally and maybe reduce on mobile.

Actually, let me reconsider. Let me just make the gap 1.5rem for desktop and 1rem for mobile. That's clean.

Wait, actually there might be an issue. Let me reconsider whether the card should be exactly the column width. By default grid items fill the column. Yes. So card width = column width = (pricing width - gap) / 1 for single column. Good.

Let me also double check: no horizontal scroll at 320px. The body has no fixed width, everything is fluid. `box-sizing: border-box` ensures padding is included. The page max-width is 1080px but that's a max, so on small screens it's full width minus padding. No horizontal scroll. Good.

Now, one concern: the `.badge` is `position: absolute`. This takes it out of flow. The card is `position: relative` so the badge is positioned relative to the card. The badge is at top: -0.85rem, which overflows the top of the card. That's fine, it's a visual element. But does it affect the card height for equal-height purposes? Since badge is absolutely positioned, it doesn't affect the flex layout height. The card height is determined by content + stretch. Good. But wait, the badge overflowing the top might get clipped if the card has overflow hidden. I didn't set overflow hidden, so it's fine.

Actually, let me reconsider the badge position. It overlaps the top border. That's a common design. But let me make sure it's "visible". Yes, it has high contrast (white on blue). Good.

Hmm, but one issue: the badge being absolutely positioned and overflowing might look odd overlapping content. Let me position it a bit differently or just let it sit at the top. Actually the classic "Most popular" badge sits on the top edge. Let me keep it but maybe adjust. Alternatively, I could place it inside the flex flow at the very top. Let me keep absolute positioning as it's a nice touch, but ensure it's clearly visible.

Actually, let me reconsider. If the badge is absolutely positioned at top: -0.85rem, and the card has a top border of 4px (featured), the badge overlaps the top border area. That's fine visually.

But there's a subtle issue: on the Basic and Team cards, there's no badge, so their top content starts at h2. On Pro, the badge is at the top. But since cards stretch to equal height, and Pro has the badge taking visual space at top, the Pro h2 might start a bit lower. That's fine, heights are still equal due to stretch.

Let me reconsider: does the badge need to be inside the card? Yes, "The Pro card also has the class featured, contains a visible span.badge". So it's inside the Pro article. Good.

Now let me reconsider accessibility:
- Color contrast: all text has good contrast (computed above).
- Focus visibility: added `:focus-visible`.
- Semantic structure: main, h1, h2, ul/li, article, a. Good.
- The `<a>` links have descriptive text. Good.
- `lang="en"` on html. Good.
- viewport meta. Good.
- Title is set.

One more: the links point to `#signup-basic` etc. which don't exist on the page. This is fine per the task, but for accessibility, an anchor link to a non-existent target isn't a violation. It's just a dead link. The task explicitly requires these hrefs, so I'll keep them.

Let me also add `aria-label` to the pricing group? Optional. I'll add a role="group" with aria-label for clarity. Actually, a div with role=group is fine. But it might be redundant. Let me keep it simple but add it for clarity since it's a grouping of related cards. Actually, I'll add it.

Hmm, but adding role="group" on a div - is that appropriate? role="group" is for a set of related elements. Pricing plans are related. It's acceptable. But some argue it's better to not over-use roles. I'll keep it minimal and just leave the div as a container. Actually, let me add aria-label without role, or add role="list"? No. Let me just leave it as a plain div with aria-label for the group. Actually, an unlabeled div is fine. Let me add aria-label to make it accessible: `aria-label="Pricing plans"`. A div with aria-label is fine.

Now let me think about app.js. The task says JavaScript is optional. I can add a small enhancement, like smooth scrolling or nothing. Let me add a minimal, non-breaking enhancement. Actually, to be safe and not introduce issues, I could leave app.js empty or add a tiny enhancement. 

The task says "JavaScript optional". I'll add a small enhancement that doesn't break anything - perhaps a console log or a smooth scroll behavior. Actually, let me add something useful but minimal. I could add focus management or just leave it. 

Let me add a small enhancement: when a CTA is clicked, it could add a class or log. But since hrefs are fragments, clicking would jump to non-existent anchors. Let me not interfere with default behavior. 

I think the cleanest is to leave app.js essentially empty or add a harmless enhancement. Let me add a tiny enhancement that improves accessibility slightly - maybe ensuring reduced motion is respected, but that's CSS. 

Actually, I'll add a minimal JS that does nothing harmful but shows the file is used. Let me add a simple enhancement: a keyboard-accessible feature. Hmm.

Let me just add a small, safe enhancement: smooth scroll for in-page anchors, but since targets don't exist, it won't do much. Actually, I'll add a simple enhancement that adds a "back to top" or logs. 

Let me keep it clean: I'll add a small script that adds a subtle enhancement without breaking anything. For example:

```js
// Minimal enhancement: enable smooth scrolling for in-page navigation.
document.documentElement.style.scrollBehavior = 'smooth';
```

This is safe and harmless. But it might conflict with prefers-reduced-motion? Not really. Smooth scroll is fine.

Actually, let me reconsider. The task says app.js is editable and JS is optional. I'll add this minimal enhancement. It's harmless and demonstrates the file is used.

Hmm, but is smooth scroll a good idea? It could be considered a minor enhancement. Let me add it but also respect reduced motion. Actually, let me keep it really simple.

Let me reconsider - maybe I should add a small interactive enhancement that's genuinely useful. For instance, I could add a theme toggle, but that's over-engineering. Let me just do the smooth scroll or leave it minimal.

Actually, I'll add a small enhancement that's genuinely useful and accessible: I'll add a listener that ensures the featured card is announced properly, or just leave it. 

Let me keep app.js minimal and safe:

```js
// app.js
// Optional enhancement: smooth in-page scrolling for anchor links.
(function () {
  if ('scrollBehavior' in document.documentElement.style) {
    document.documentElement.style.scrollBehavior = 'smooth';
  }
})();
```

This is safe. Good.

Now let me reconsider the CSS once more for correctness.

Equal width and height in 3-column layout:
- `grid-template-columns: repeat(3, minmax(0, 1fr))` → 3 equal columns. Cards get equal width. ✓
- Default `align-items: stretch` → cards stretch to equal height. ✓

Wait, `minmax(0, 1fr)` — the `0` minimum prevents the column from overflowing. Good for text content. This ensures cards don't overflow.

For the 2-column layout, Basic and Pro on row 1, Team on row 2. With grid auto-placement, items fill row by row. So item 1 (Basic) → row 1 col 1, item 2 (Pro) → row 1 col 2, item 3 (Team) → row 2 col 1. ✓

For below 640px, single column, stacked. ✓

Now, the requirement "each card at least 90% of the .pricing width" for below 640px. Single column → card fills column = pricing width - gap. Need gap < 10% of pricing width. At 320px viewport, pricing width ≈ 280px. 10% = 28px. If gap is 1rem = 16px, card = 264px = 94.3%. ✓. Let me set gap to 1rem on mobile.

Actually, let me reconsider the global gap. Let me use `gap: 1.5rem` on desktop (plenty of space, cards equal) and `gap: 1rem` on mobile. Actually the gap doesn't need to differ for desktop since equal columns handle it. But for mobile 90% requirement, smaller gap is safer. Let me set:
- Base: `gap: 1.5rem`
- Mobile (max-width 639px): `gap: 1rem`

Let me verify mobile gap again. Pricing width at 320px = 320 - 2*20 (page padding) = 280px. Card = 280 - 16 = 264px. 264/280 = 0.943. ✓ Above 90%.

Actually, wait. Let me reconsider the page padding. `.page { padding: 2.5rem 1.25rem 4rem }`. 1.25rem = 20px. So horizontal padding = 40px total. At 320px, content width = 280px. Good.

Hmm, but what about the body having default margin? I set `margin: 0` on body. Good.

Let me also make sure the card border doesn't add width beyond the column. With `box-sizing: border-box`, border is included in the width. So card width = column width exactly. Good.

Now, the CTA width: `width: 100%` with box-sizing border-box. It includes the 2px border in the 100%. Good. Min-width 44px, min-height 44px. With width 100% and padding, it'll be wider than 44px on desktop. On mobile, if card is 264px, CTA is ~264px wide. Fine, >= 44px. Good.

Let me double-check the CTA is at least 44x44. min-height: 44px, min-width: 44px. With text and padding, it'll be taller than 44px. Good.

Now let me reconsider: the requirement says "Each `.cta` is at least 44px tall and 44px wide." min-height and min-width ensure this. But min-width: 44px with width: 100% — on narrow cards, width 100% > 44px anyway. Good.

Let me also verify the top border requirement: featured card border-top: 4px (>= 3px). Others: border-top: 1px (< 3px). ✓. But wait, I set `.card { border: 1px solid var(--border); border-top: 1px solid var(--border); }`. The `border-top: 1px` overrides the top of the `border` shorthand. So all cards have 1px top border. Featured overrides to 4px. ✓.

Actually, I can simplify: `.card { border: 1px solid var(--border); }` and the top is already 1px. Then `.card.featured { border-top: 4px solid var(--accent); }`. Let me simplify.

Let me reconsider the featured card's border color. Using accent blue for the top border makes it stand out. Good. The border is 4px. Good.

Now, let me reconsider the badge contrast and visibility. Badge: background #1e40af, text white. Contrast 8.72:1. ✓. It's visible. ✓.

Let me reconsider whether the badge might have contrast issues if placed over the card. It's on its own background, so no issue.

Now let me reconsider the overall color scheme for accessibility. The body background is #f4f6fb and body text is #374151. Let me check contrast of #374151 on #f4f6fb.

#f4f6fb: R=244, G=246, B=251
r = 244/255 = 0.9569
g = 246/255 = 0.9647
b = 251/255 = 0.9843
These are all > 0.03928, so linearize: ((x+0.055)/1.055)^2.4
r_lin = ((0.9569+0.055)/1.055)^2.4 = (1.0119/1.055)^2.4 = (0.9591)^2.4
ln(0.9591) = -0.0418, *2.4 = -0.1003, exp = 0.9046
g_lin = ((0.9647+0.055)/1.055)^2.4 = (1.0197/1.055)^2.4 = (0.9666)^2.4
ln(0.9666) = -0.034, *2.4 = -0.0816, exp = 0.9216
b_lin = ((0.9843+0.055)/1.055)^2.4 = (1.0393/1.055)^2.4 = (0.9851)^2.4
ln(0.9851) = -0.01502, *2.4 = -0.03605, exp = 0.9646
L_bg = 0.2126*0.9046 + 0.7152*0.9216 + 0.0722*0.9646
= 0.1923 + 0.6591 + 0.06965
= 0.9211

#374151 luminance was 0.05185.
Contrast = (0.9211 + 0.05)/(0.05185 + 0.05) = 0.9711/0.10185 = 9.53:1. ✓ Great.

But wait, most body text is inside cards with white background, not on the page background. The features text (#374151) is on white cards → 10.31:1. Good. The price and name are on white too. Good.

Actually, the body color #374151 is used for general text, but most text is on white cards. Fine.

Let me reconsider the h1 color #1f2933 on page bg #f4f6fb. Contrast: L(#1f2933) = 0.02116. Contrast = (0.9211+0.05)/(0.02116+0.05) = 0.9711/0.07116 = 13.65:1. ✓.

And h1 on white would be 14.75:1. Either way fine.

OK the colors are good.

Let me reconsider the focus-visible outline color #2563eb on white card. Outline is drawn over the element's background, not text. For a link with blue background (#1e40af), the outline #2563eb would be visible. For links, the outline should contrast with the link background. #2563eb on #1e40af - both blue-ish. Let me check they're distinguishable. #2563eb is brighter blue, #1e40af is darker. Should be visible enough. But to be safe, maybe use a lighter outline or add a white offset. Actually, outline-offset: 2px creates a gap, so the outline won't overlap the link background directly - it'll be on the surrounding area (card bg white or page bg). #2563eb on white = good contrast. Let me compute: #2563eb R=37,G=99,B=235. This is a bright blue. On white, contrast ~ 4.6:1. Let me verify.

#2563eb: R=37, G=99, B=235
r = 37/255 = 0.1451
g = 99/255 = 0.3882
b = 235/255 = 0.9216
r_lin = ((0.1451+0.055)/1.055)^2.4 = (0.2001/1.055)^2.4 = (0.1897)^2.4
ln(0.1897) = -1.662, *2.4 = -3.989, exp = 0.0185
g_lin = ((0.3882+0.055)/1.055)^2.4 = (0.4432/1.055)^2.4 = (0.4201)^2.4
ln(0.4201) = -0.8673, *2.4 = -2.081, exp = 0.1248
b_lin = ((0.9216+0.055)/1.055)^2.4 = (0.9766/1.055)^2.4 = (0.9257)^2.4
ln(0.9257) = -0.07724, *2.4 = -0.1854, exp = 0.8308
L = 0.2126*0.0185 + 0.7152*0.1248 + 0.0722*0.8308
= 0.003933 + 0.08926 + 0.05999
= 0.1532
Contrast with white = (1.0+0.05)/(0.1532+0.05) = 1.05/0.2032 = 5.17:1. ✓ Good contrast on white.

Since outline-offset: 2px means the outline is drawn 2px away from the element edge, on the card/page background (white/light). So it'll be ~5:1 contrast. Good.

Actually, wait. For the CTA, the outline at offset 2px would be around the button, drawn on the surrounding background. The surrounding background is the card (white) or page (light). Either way, #2563eb has good contrast. ✓.

Now, let me reconsider whether I should use `:focus` or `:focus-visible`. `:focus-visible` is preferred for accessibility (only shows on keyboard nav). But some older tools check `:focus`. For safety and to avoid outline-less focus, I'll use `:focus-visible`. This is the modern best practice. Good.

Let me also add focus styles to make links clearly focusable. Done.

Now let me reconsider the layout for the featured card's height equalization. All three cards in a row stretch to equal height. The Pro card has a badge (absolute, doesn't affect height) and same content structure. The flex column with `margin-top: auto` on CTA pushes CTA to bottom. So all CTAs align at the bottom. Good for equal height appearance.

Wait, but there's a subtlety. The card is `display: flex; flex-direction: column`. The flex items are: badge (absolute, out of flow, not a flex item), h2, p.price, ul, a.cta. The flex items are h2, price, ul, a. With `margin-top: auto` on a.cta, it takes remaining space, pushing to bottom. The ul has `flex: 1 0 auto`? No wait, I set ul to `flex: 1 0 auto` which would make it grow. Let me reconsider.

Actually, I want the CTA at the bottom. If I put `margin-top: auto` on the CTA, it pushes to the bottom, and the ul stays at natural height. The space between ul and CTA is filled by the CTA's margin-top: auto. That works. Let me remove the `flex: 1 0 auto` from ul, or keep it. 

If ul has `flex: 1 0 auto`, it grows to fill space, pushing CTA to bottom too. But then features would spread out. That might look odd (extra space between features). Better to use `margin-top: auto` on CTA and let ul be natural height. Let me set ul to `flex: none` or just remove flex property. Actually, default flex item is `flex: 0 1 auto`. Let me just not set flex on ul and use margin-top: auto on CTA.

Let me reconsider. Flex column, items: h2, price, ul, a. 
- h2: flex 0 1 auto (natural)
- price: flex 0 1 auto (natural)
- ul: flex 0 1 auto (natural)
- a.cta: margin-top: auto → takes all remaining space, pushed to bottom.

This works. The ul stays at natural height, CTA at bottom. Good. Let me remove the `flex: 1 0 auto` from ul.

Actually, I realize with margin-top: auto on the last item, it consumes all free space. That's the cleanest. Let me do that.

Let me finalize the CSS. Let me also add a subtle hover for cards (optional). Not required. I'll add a slight shadow on hover for nicer UX, but keep it minimal. Actually, let me not add hover transforms to avoid any accessibility concerns (motion). A simple shadow is fine. Let me add it but respect reduced motion. Actually, to keep it simple and safe, I'll skip card hover effects.

Let me reconsider the CTA hover - changing background color on hover is fine and doesn't involve motion.

Let me write the final CSS.

Actually, let me reconsider one thing about the requirement: "cards of equal width (±2px) and equal height (±2px)". Grid ensures equal width. For equal height, stretch ensures it. But I need to make sure the content doesn't cause overflow that breaks it. Since cards stretch to equal height and content fits (with CTA pushed to bottom via margin-top auto), all cards have the same height (the tallest one's height). Good.

But wait — what if content heights differ significantly? The tallest card determines the row height, and all stretch to that. So all equal. ✓. The ±2px tolerance is satisfied exactly (they're exactly equal via stretch).

Let me also double check: the badge is absolutely positioned, so it doesn't contribute to the card's intrinsic height. So the Pro card's content height (h2 + price + ul + cta) is what matters for stretching. If Basic and Pro have similar content, heights are similar. Even if different, stretch makes them equal. ✓.

Alright. Let me also reconsider: should the badge be inside the flex flow so it doesn't overlap? Let me place it as the first flex item instead of absolute, OR keep absolute. 

If I keep it as a normal flex item at the top:
```
.card { flex-direction: column; }
.badge { margin-bottom: ...; }
```
Then the badge takes space at top, pushing h2 down. This is cleaner and avoids overflow issues. But then the badge would be inside the card's top padding. Let me reconsider.

Actually, an absolutely positioned badge that overlaps the top border is a common and nice design. But it could be clipped if overflow is hidden. Since I don't set overflow hidden, it's fine. However, there's a risk that on some browsers the badge overflows and looks like it's floating outside. That's actually the intended "badge on the edge" look.

But to be safe and ensure it's clearly "contained" in the card and visible, let me place it as a normal flex item at the top. This guarantees it's within the card and visible. Let me do that.

Hmm, but then the top border (4px) is above the badge. That's fine. The badge sits at top of card content. Let me add a bit of background to the badge and margin.

Let me reconsider: as a flex item at top:
```css
.badge {
  align-self: flex-start;
  display: inline-block;
  padding: 0.25rem 0.75rem;
  background: var(--accent);
  color: #fff;
  font-size: 0.8rem;
  font-weight: 700;
  border-radius: 999px;
  margin-bottom: 0.5rem;
}
```
And h2 margin-top: 0. This keeps badge within card. Good. This is safer. Let me go with this approach.

Wait, but then the badge is inside the flex column, taking up space. The Pro card's content would be: badge, h2, price, ul, cta. That's one more item than Basic/Team (h2, price, ul, cta). But since cards stretch to equal height, it's fine. The Pro card just has the badge at top.

Actually, this is cleaner. Let me use the flex approach. The badge is clearly visible and contained.

Let me reconsider whether to keep the absolute approach for the "Most popular" badge overlapping the top edge, which is a very common pricing pattern. Both are valid. The flex approach is safer for the "visible" requirement and containment. I'll go with flex approach but maybe add a negative margin to make it sit near the top edge. Actually, let me keep it simple with flex and a small bottom margin.

Hmm, let me reconsider. Actually the overlapping badge is really nice and the task says "visible". Let me do a hybrid: keep it positioned but ensure it's visible. You know what, let me just use the flex approach — it's guaranteed visible and contained, no clipping risk. Decision: flex approach.

Let me finalize.

Actually, let me reconsider the whole thing once more and write clean code.

Let me reconsider the media query breakpoints:
- 1024px and wider: 3 columns. This is the default (no media query needed, or use min-width: 1024px).
- 640px to 1023px: 2 columns.
- below 640px: 1 column.

I'll write:
```css
.pricing {
  display: grid;
  gap: 1.5rem;
  grid-template-columns: repeat(3, minmax(0, 1fr));
}

@media (max-width: 1023px) {
  .pricing {
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 1.25rem;
  }
}

@media (max-width: 639px) {
  .pricing {
    grid-template-columns: minmax(0, 1fr);
    gap: 1rem;
  }
}
```

This way:
- >= 1024px: 3 columns (default).
- 640-1023px: 2 columns (max-width: 1023px triggers).
- < 640px: 1 column (max-width: 639px triggers).

Wait, the requirement says "1024px and wider: 3 columns". So at exactly 1024px, 3 columns. My default is 3 columns, and the 2-column query is max-width: 1023px, so at 1024px it's still 3 columns. ✓. At 1023px, 2 columns. ✓.

"640px to 1023px: 2 columns". At 640px, max-width: 1023px includes it, max-width: 639px does not. So 640px → 2 columns. ✓.

"below 640px: 1 column". At 639px, max-width: 639px includes it → 1 column. ✓. At 640px, not included → 2 columns. ✓.

Good.

Now, the equal height requirement is only specified for the 3-column layout. But stretch applies to all layouts. Fine.

Let me reconsider the mobile 90% requirement once more with gap 1rem. Pricing width at 320px = 280px. Card = 280 - 16 = 264px = 94.3%. ✓.

But wait, what about the card's border? With box-sizing border-box, the 1px border is included in the 264px. So the visible content is 262px (minus 2px border). The card's total width is 264px = 94.3% of pricing. The requirement is about card width, which is 264px. ✓.

Alright, let me also make sure there's no horizontal overflow. The card has padding 1.5rem each side (30px total) + border. With box-sizing border-box, padding and border are inside the 264px. Content = 264 - 30 - 2 = 232px. Features text wraps. No horizontal overflow. ✓.

CTA width 100% of card (264px) with border included. Fine.

Let me reconsider the price font size 1.75rem on a 232px content area. "€19 / month" — that's about 12 characters. At 1.75rem (28px) font, "€19 / month" might be ~180px, fits in 232px. ✓. On the smallest viewport, content 232px, should be fine. Let me maybe reduce price font slightly to be safe, or use clamp. Let me use font-size around 1.5rem to be safe. Actually 1.75rem for "€19 / month" — let me estimate: characters e, 1, 9, space, /, space, m, o, n, t, h = 11 chars. Average char width at 1.75rem sans-serif ~ 0.55em = 15.4px. 11 * 15.4 = 169px. Fits in 232px. ✓. But "€" might be wider. Let me keep 1.75rem, it's fine. Actually, let me use 1.6rem to be safe. Hmm, or clamp. Let me use a fixed 1.625rem. Fine.

Actually, let me not over-think. I'll use 1.75rem but ensure the price doesn't overflow. To be safe against overflow (which could cause horizontal scroll), let me add `overflow-wrap: break-word` or `word-break`. Actually prices like "€19 / month" won't break naturally. Let me reduce font size to 1.5rem for safety. At 1.5rem, width ~ 11*13 = 143px. Fits comfortably. Let me use 1.5rem. Actually, I'll keep it a bit larger but add max-width or just trust it. Let me use 1.6rem. Good enough.

Hmm, let me reconsider — the requirement "No horizontal scrolling at a 320px-wide viewport." I need to ensure nothing overflows. The price is the main risk. Let me set price font-size to 1.5rem and it'll be fine. Or I could add `white-space: nowrap` — no, that could cause overflow. Let me just use a reasonable font size. 1.5rem is safe.

Let me also add `overflow-wrap: break-word` to body or card content as a safety net. Actually, let me add it to prevent any long word overflow. I'll add `word-break: break-word` to `.card` or `overflow-wrap`. Hmm, but that could break words awkwardly. For a pricing page, content is controlled. Let me add `overflow-wrap: anywhere` to the price to allow breaking if needed. Actually, "€19 / month" has spaces so it won't need breaking. Let me not over-engineer. I'll use 1.5rem font for price.

Let me finalize everything now.

Let me reconsider the JS file. I'll add a minimal, safe enhancement. Let me add smooth scroll behavior, respecting nothing problematic.

Actually, thinking more about it, adding `scrollBehavior: smooth` globally might cause minor issues with focus management on anchor jumps, but since the anchors (#signup-basic) don't exist, clicking CTA does nothing (or scrolls to top of page since # alone... actually #signup-basic with no target does nothing visible). So smooth scroll won't do much. It's harmless. I'll add it.

Alternatively, I could add a small enhancement that improves the experience: when clicking a CTA, since targets don't exist, maybe show a console message. But that's not useful. Let me just add smooth scroll. Or leave app.js with a comment and a tiny enhancement.

Actually, let me make app.js do something genuinely small and safe: enable smooth scrolling. Done.

Let me write out all three files now.

Let me reconsider the HTML structure once more. The task says:
- `<main>` with `<h1>` "Pricing" and container `<div class="pricing">`.
- Inside `.pricing`, 3 `<article class="card">`.
- Each card: `<h2>` plan name, `<p class="price">`, `<ul>` with >= 3 features, `<a class="cta" href="...">`.
- Pro: class `featured`, `<span class="badge">Most popular</span>`, top border >= 3px.

Let me write the HTML.

One thing: the task gives the exact CTA markup: `<a class="cta" href="#signup-basic">Choose Basic</a>`. So I should use exactly that structure. Good.

Let me also make sure the price format matches "€9 / month". I'll use "€9 / month", "€19 / month", "€49 / month".

Now let me write the final files.

For index.html:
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
  <main class="page">
    <h1 class="page__title">Pricing</h1>
    <div class="pricing" aria-label="Pricing plans">
      <article class="card">
        <h2 class="card__name">Basic</h2>
        <p class="price">€9 / month</p>
        <ul class="features">
          <li>1 active project</li>
          <li>5 GB storage</li>
          <li>Email support</li>
        </ul>
        <a class="cta" href="#signup-basic">Choose Basic</a>
      </article>
      <article class="card featured">
        <span class="badge">Most popular</span>
        <h2 class="card__name">Pro</h2>
        <p class="price">€19 / month</p>
        <ul class="features">
          <li>Unlimited projects</li>
          <li>100 GB storage</li>
          <li>Priority email &amp; chat support</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>
      <article class="card">
        <h2 class="card__name">Team</h2>
        <p class="price">€49 / month</p>
        <ul class="features">
          <li>Everything in Pro</li>
          <li>Team roles &amp; permissions</li>
          <li>Dedicated account manager</li>
        </ul>
        <a class="cta" href="#signup-team">Choose Team</a>
      </article>
    </div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Note: I put the badge first in the Pro card, before h2. That's fine.

For style.css, let me write the final version:

```css
:root {
  --bg: #eef1f7;
  --card-bg: #ffffff;
  --text: #1f2933;
  --muted: #374151;
  --accent: #1e40af;
  --accent-dark: #19328a;
  --border: #e5e7eb;
  --focus: #2563eb;
}

*,
*::before,
*::after {
  box-sizing: border-box;
}

html {
  -webkit-text-size-adjust: 100%;
}

body {
  margin: 0;
  min-height: 100vh;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--muted);
  line-height: 1.5;
}

.page {
  max-width: 1080px;
  margin-inline: auto;
  padding: 2.5rem 1.25rem 4rem;
}

.page__title {
  margin: 0 0 2rem;
  text-align: center;
  color: var(--text);
  font-size: clamp(1.75rem, 4vw, 2.5rem);
  line-height: 1.2;
}

.pricing {
  display: grid;
  gap: 1.5rem;
  grid-template-columns: repeat(3, minmax(0, 1fr));
}

@media (max-width: 1023px) {
  .pricing {
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 1.25rem;
  }
}

@media (max-width: 639px) {
  .pricing {
    grid-template-columns: minmax(0, 1fr);
    gap: 1rem;
  }
}

.card {
  position: relative;
  display: flex;
  flex-direction: column;
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-radius: 12px;
  padding: 1.5rem;
}

.card.featured {
  border-top: 4px solid var(--accent);
}

.badge {
  display: inline-block;
  align-self: flex-start;
  padding: 0.25rem 0.75rem;
  margin-bottom: 0.6rem;
  background: var(--accent);
  color: #ffffff;
  font-size: 0.8rem;
  font-weight: 700;
  line-height: 1.2;
  border-radius: 999px;
}

.card__name {
  margin: 0;
  color: var(--text);
  font-size: 1.35rem;
  line-height: 1.2;
}

.price {
  margin: 0.35rem 0 1rem;
  color: var(--text);
  font-size: 1.6rem;
  font-weight: 800;
  line-height: 1.2;
}

.features {
  margin: 0 0 1.5rem;
  padding: 0;
  padding-left: 1.25rem;
  list-style: none;
}

.features li {
  margin-bottom: 0.5rem;
  color: var(--muted);
}

.features li:last-child {
  margin-bottom: 0;
}

.cta {
  display: inline-block;
  min-height: 44px;
  min-width: 44px;
  width: 100%;
  margin-top: auto;
  padding: 0.65rem 1rem;
  text-align: center;
  text-decoration: none;
  color: #ffffff;
  background: var(--accent);
  border: 2px solid transparent;
  border-radius: 8px;
  font-size: 1rem;
  font-weight: 700;
  line-height: 1.2;
  cursor: pointer;
}

.cta:hover {
  background: var(--accent-dark);
}

.cta:active {
  background: var(--accent-dark);
}

.cta:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

@media (prefers-reduced-motion: reduce) {
  html {
    scroll-behavior: auto;
  }
}
```

Wait, I removed the flex: 1 auto from ul and rely on margin-top: auto on CTA. Good.

Let me double-check the CTA min-width 44px and width 100%. On a card with content width 232px, CTA width = 100% of card content box. With box-sizing border-box, width: 100% means it fills the content area (card padding box minus border). Actually, for a flex item, width: 100% is 100% of the flex container's content width. The card is the flex container. The CTA is a flex item with width: 100%. So it fills the card's inner width (minus padding). The card content width = card width - 2*padding(30px) - 2*border(2px) = 264 - 64 = 200px. So CTA is 200px wide. >= 44px. ✓.

Hmm wait, let me reconsider. The card has padding 1.5rem = 24px each side = 48px total. Border 1px each side = 2px total. With box-sizing border-box, card width = 264px includes padding and border. Content width = 264 - 48 - 2 = 214px. CTA width 100% = 214px. >= 44px. ✓.

Good.

Now, min-width: 44px — the CTA is 214px wide, so min-width doesn't bind. But on very narrow cards... the narrowest card is at 320px viewport = 264px card width, CTA = 214px. Always > 44px. But min-width 44px is a safety net. ✓.

Let me reconsider whether `width: 100%` on the CTA could cause issues with the min-width. No, width: 100% makes it 100%, min-width 44px is lower bound. Fine.

Now, one concern: the CTA has `border: 2px solid transparent` and on focus-visible `outline: 3px solid`. The outline is separate from border. Fine.

Let me reconsider the focus-visible. When focused via keyboard, the outline appears. Good. When clicked with mouse, focus remains but :focus-visible typically doesn't show for mouse clicks (browser heuristic). Fine.

Now let me reconsider the reduced-motion media query. I added `scroll-behavior: auto` to override any smooth scroll. But I set smooth scroll in JS. Actually, if JS sets smooth scroll, the CSS prefers-reduced-motion sets it back to auto. Good. But actually, I'm setting scrollBehavior in JS unconditionally (in a feature check). Let me make the JS respect reduced motion too. Or just rely on CSS. Let me simplify: in JS, only set smooth scroll if not reduced motion.

Let me update app.js:
```js
// app.js
// Optional enhancement: enable smooth in-page scrolling for anchor links,
// unless the user has requested reduced motion.
(function () {
  if ('scrollBehavior' in document.documentElement.style) {
    var prefersReduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (!prefersReduced) {
      document.documentElement.style.scrollBehavior = 'smooth';
    }
  }
})();
```

This is clean and respects reduced motion. Good.

But wait, the CSS also has `@media (prefers-reduced-motion: reduce) { html { scroll-behavior: auto; } }`. That would override the inline style? Inline style has higher specificity than a media query rule? Actually, inline styles have higher specificity than any selector-based rule, including those in media queries. Media queries don't change specificity. So inline style `scroll-behavior: auto` would win over the CSS media query `scroll-behavior: auto`. But both are `auto` in that case, so no conflict. In the non-reduced case, JS sets smooth (inline), and CSS has no rule for smooth, so smooth applies. Good.

Actually, there's redundancy but it's harmless. Let me keep both for robustness. Or remove the CSS one since JS handles it. Let me keep the CSS one as a fallback and remove reliance on JS. Actually, let me keep both — belt and suspenders.

Hmm, actually if JS sets inline smooth, and prefers-reduced-motion is NOT active, smooth applies. If JS doesn't run (or inline), CSS default is auto. Fine.

Let me reconsider: is smooth scroll even necessary or beneficial here? The anchors don't exist, so clicking CTA does nothing. Smooth scroll is somewhat pointless. But it's a harmless enhancement that shows JS is used. Alternatively, I could make the JS do something more meaningful.

Let me think of a meaningful, safe enhancement. One option: add a subtle enhancement that doesn't interfere. Actually, given the anchors don't exist, the most useful JS might be to prevent broken links from doing nothing silently... but that's beyond scope. 

Let me keep it simple: smooth scroll enhancement. It's fine.

Actually, let me reconsider — maybe I'm overthinking app.js. The task says JS is optional. I could leave it empty. But providing a small enhancement demonstrates completeness. I'll include the smooth scroll with reduced-motion respect.

Let me reconsider the CSS once more for any issues.

1. `.page { margin-inline: auto }` — centers the page. Good. But with max-width 1080px, on wide screens it's centered. Good.

2. Body min-height: 100vh — ensures full height. Fine.

3. The grid uses `minmax(0, 1fr)`. Good for preventing overflow.

4. Border radius 12px on cards. Nice.

Let me reconsider the equal-height for the 3-column layout once more. All cards stretch to equal height via grid `align-items: stretch` (default). The CTA is pushed to bottom via margin-top: auto. So the layout is consistent. ✓.

Now, let me reconsider: is there any issue with the featured card's top border overlapping the badge? The badge is a flex item at the top of the card content. The top border is 4px above the card's content area (border is outside padding). So badge sits below the border. No overlap. Good.

Let me reconsider the badge `align-self: flex-start` — aligns it to the start (left) of the cross axis. Good, badge is left-aligned at top. Fine.

Let me reconsider the price font 1.6rem. "€19 / month" at 1.6rem. Content width ~214px. 1.6rem = 25.6px. Char width ~14px. 11 chars = 154px. Fits. ✓.

Actually, let me reconsider using em vs px. I'll use rem. Fine.

Let me reconsider the features list. I used `padding-left: 1.25rem` and removed default list styling. The bullets — wait, I set `list-style: none`, so no bullets! That might look like a plain list. Let me add custom bullets or keep none. For a pricing page, often checkmarks or bullets are used. Let me add custom checkmark bullets for nicer UX, or keep simple dots. Let me add custom bullets with a colored marker.

Actually, let me add checkmark-style bullets for a pricing page. I'll use `::before` with content. But that adds complexity. Let me keep it simple with `list-style: disc` and a color, or custom. Let me use custom checkmarks for the featured feel.

Hmm, let me keep it clean: use `list-style: none` and add a `::before` checkmark. Or just use default disc bullets with margin-left. Let me use default disc bullets but styled. Actually, default `<li>` has padding-left from ul padding-left, but disc marker might be cut off by the padding. Let me use a cleaner approach.

Let me use custom bullets:
```css
.features {
  margin: 0 0 1.5rem;
  padding: 0;
  list-style: none;
}
.features li {
  position: relative;
  margin-bottom: 0.6rem;
  padding-left: 1.75rem;
  color: var(--muted);
}
.features li::before {
  content: "✓";
  position: absolute;
  left: 0;
  color: var(--accent);
  font-weight: 800;
}
.features li:last-child {
  margin-bottom: 0;
}
```

The checkmark ✓ in accent color. Contrast of accent (#1e40af) on white card: 8.72:1. ✓ (it's a graphic element but has good contrast). Good.

This looks nice. Let me use this.

Wait, but the checkmark is a character, so it's text. Its contrast against white is 8.72:1. Good.

Let me finalize.

Let me reconsider: the checkmark `::before` with `content: "✓"`. The ✓ is U+2713. Should render fine. Good.

Let me also reconsider the `padding-left: 1.75rem` on li to make room for the checkmark at left:0. Good.

Now let me reconsider the overall look. Cards have white bg, light border, rounded corners, top border 4px for featured. Badge at top. Name, price, features with checkmarks, CTA button at bottom. Clean and accessible.

Let me write the final CSS with the checkmarks.

Let me reconsider the color of the checkmark — accent blue. Good.

Let me also reconsider: should the CTA for featured card have a different style? Not required. I'll keep all CTAs the same for consistency. The featured stands out via top border and badge. Good.

Actually, some designs make the featured CTA a different color (e.g., filled vs outline). But the task doesn't require it, and consistency is fine. I'll keep them the same.

Hmm, but to make Pro more prominent, maybe I could give it a slightly different CTA. Not required. Let me keep them the same to avoid contrast issues. All CTAs are white text on accent blue = 8.72:1. Good.

Let me finalize all files.

Actually, let me reconsider the requirement about equal height more carefully. "cards of equal width (±2px) and equal height (±2px)". With grid stretch, heights are exactly equal. Widths exactly equal (1fr columns). ✓.

But there's a subtle point: the featured card has an extra badge element. Does that affect height? The badge is a flex item, so it adds to the intrinsic height of the Pro card. But since all cards stretch to the max height, and the Pro card has more content (badge), it might be the tallest. Then all stretch to Pro's height. So all equal. ✓. Even if Basic/Team are shorter, they stretch. ✓.

Good.

Let me also double check: the requirement says "3 columns on one row". With 3 cards and 3 columns, all on one row. ✓.

Now, let me write everything out.

Let me reconsider the `<title>`. The task had `<title>TODO</title>`. I'll set it to "Pricing". Good for accessibility.

Let me also reconsider `lang="en"` — already there. Good.

Let me reconsider whether I need `role` attributes. The `<main>` is a landmark. The `<h1>` is the page title. The pricing div — I added `aria-label="Pricing plans"`. That's helpful. Good.

Should the cards have any role? No, article is semantic. Good.

Let me reconsider the links. `<a class="cta" href="#signup-basic">Choose Basic</a>`. The text is descriptive. Good. But since the target doesn't exist, screen readers might still announce it as a link "Choose Basic, link". That's fine. No violation.

Alright, let me also reconsider: the task says "No WCAG 2 A/AA accessibility violations (colour contrast included)." I've verified contrast for all text. Let me also ensure:
- Heading hierarchy: h1 > h2. ✓ (h1 Pricing, h2 plan names).
- Language attribute. ✓.
- Title. ✓.
- Viewport meta, no zoom disabled. ✓.
- Color contrast. ✓.
- Focus visibility. ✓.
- Labelled content. ✓.

One more: the checkmark ::before is decorative-ish but it's text. It doesn't need aria-hidden since it's part of the list item content (a bullet). Actually, screen readers might announce "✓ 1 active project". The checkmark read as "check" could be slightly redundant but not a violation. To be safe, I could aria-hidden the checkmarks. But that requires wrapping or aria-hidden on ::before which isn't possible directly. I could add `aria-hidden="true"` on the li, but that would hide the text too. 

Alternatively, I can avoid the issue by using a CSS marker or keeping default bullets. Default disc bullets aren't announced by screen readers (list-style markers are not read). So using default disc avoids the checkmark announcement issue.

Hmm, but default disc with padding-left might look off. Let me reconsider. Actually, list-style markers are not announced by AT, so default disc is cleaner for a11y. But the checkmark looks nicer.

Let me use the checkmark but make it not announced. I can't aria-hidden a ::before pseudo-element directly. But I could use an actual element inside the li and aria-hidden

Time is up. Stop thinking and write the final answer now.