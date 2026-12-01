Let me build a responsive pricing section. Let me think through all the requirements carefully.

1. `<main>` with `<h1>` "Pricing" and container `<div class="pricing">` using CSS Grid.
2. Inside `.pricing`, exactly 3 `<article class="card">`: Basic, Pro, Team. Each has `<h2>`, `<p class="price">`, `<ul>` with at least 3 features, and `<a class="cta">`.
3. Pro card has class `featured`, contains `<span class="badge">Most popular</span>`, top border at least 3px; others thinner than 3px.
4. Layout:
   - 1024px+ : 3 columns one row, equal width (±2px) and equal height (±2px)
   - 640-1023px: 2 columns (Basic, Pro first row, Team below)
   - below 640px: 1 column, stacked, each card at least 90% of `.pricing` width
5. Each `.cta` at least 44px tall and 44px wide
6. No horizontal scrolling at 320px viewport
7. No WCAG 2 A/AA violations (color contrast included)

Let me think about the color scheme for contrast. I'll use a light background with dark text.

Let me plan the CSS Grid layout:
- `.pricing { display: grid; gap: 20px; }`
- For 1024px+: `grid-template-columns: repeat(3, 1fr);`
- For 640-1023px: `grid-template-columns: repeat(2, 1fr);`
- Below 640px: `grid-template-columns: 1fr;` and cards min-width 90%.

Wait, requirement 4 says "each card at least 90% of the `.pricing` width" for below 640px. If it's a single column with `1fr`, the card takes full width (100%), which is ≥ 90%. But to be safe I can set `min-width: 90%`. Actually with 1fr it's 100%. But maybe they want to ensure it. Let me set `.card { min-width: 90%; }` on the base. Actually, let me think — in the 3-column layout, if I set min-width: 90% it would break the 3-column layout. So I need to be careful.

Let me set the base card with `min-width: 0` to allow shrinking, and only in the single-column media query set min-width to 90%.

Actually, for equal heights (±2px), CSS Grid already makes all cells in a row equal height by default (align-items: stretch). So that's handled.

For equal width (±2px), `repeat(3, 1fr)` gives equal widths.

Let me think about the featured card. It needs a top border at least 3px. I'll give it a thicker border. The other cards have a top border thinner than 3px (e.g., 1px).

For the badge, I'll position it at the top, visible. I could use a badge that overlaps the top border or sits inside.

Let me think about color contrast. I'll use:
- Body background: #ffffff (white)
- Text color: #1a1a2e (very dark) — good contrast
- Card background: #ffffff
- Heading color: #1a1a2e
- Price color: #111827
- Link color: dark blue like #0b5fff or #1d4ed8

Let me make sure contrast ratios are good (at least 4.5:1 for normal text, 3:1 for large text).

Let me compute: 
- #1a1a2e on #ffffff: very dark, ratio ~15:1. Good.
- #1d4ed8 (blue) on #ffffff: Let me check. #1d4ed8 = rgb(29, 78, 216). Contrast ratio around 5.9:1. Good for normal text. Actually let me verify. 

Relative luminance:
R = 29/255 = 0.1137, G = 78/255 = 0.3059, B = 216/255 = 0.8471
Linearize:
R: ((0.1137+0.055)/1.055)^2.4 = (0.16)^2.4... let me compute. (0.1137-0.0399)/1.055 = 0.0738/1.055 = 0.06996, ^2.4... Actually the sRGB formula:
if c <= 0.03928: c/12.92 else ((c+0.055)/1.055)^2.4

R = 0.1137 > 0.03928: ((0.1137+0.055)/1.055)^2.4 = (0.1687/1.055)^2.4 = (0.1599)^2.4
ln(0.1599) = -1.833, *2.4 = -4.399, e^-4.399 = 0.01227
G = 0.3059: ((0.3059+0.055)/1.055)^2.4 = (0.3609/1.055)^2.4 = (0.3421)^2.4
ln(0.3421) = -1.0725, *2.4 = -2.574, e^-2.574 = 0.0761
B = 0.8471: ((0.8471+0.055)/1.055)^2.4 = (0.9021/1.055)^2.4 = (0.8551)^2.4
ln(0.8551) = -0.1565, *2.4 = -0.3756, e^-0.3756 = 0.6868
L = 0.2126*0.01227 + 0.7152*0.0761 + 0.0722*0.6868 = 0.002608 + 0.05443 + 0.04959 = 0.10663

White L = 1.0
Contrast = (1.0 + 0.05)/(0.10663 + 0.05) = 1.05/0.15663 = 6.70:1. Good, > 4.5.

For the featured card, I'll use a darker background with light text. Let me use a background like #1e293b (dark slate) with white text. Actually, let me make the featured card distinct but ensure contrast.

Let me use featured background #111827 (near black) with white text. Text on it: white on #111827, ratio ~16:1. Good.

For the badge, I'll use a contrasting color. On the featured (dark) card, badge could be a bright accent. Let me use #fbbf24 (amber) or a green. Let me use #f59e0b amber with dark text, or white text on amber.

Amber #f59e0b = rgb(245, 158, 11). Text on it:
Let me use dark text #1a1a2e on amber.
R = 245/255 = 0.9608, G = 158/255 = 0.6196, B = 11/255 = 0.0431
R: ((0.9608+0.055)/1.055)^2.4 = (1.0158/1.055)^2.4 = (0.9629)^2.4. ln(0.9629) = -0.0378, *2.4 = -0.0907, e^-0.0907 = 0.9133
G: ((0.6196+0.055)/1.055)^2.4 = (0.6746/1.055)^2.4 = (0.6394)^2.4. ln(0.6394) = -0.4472, *2.4 = -1.073, e^-1.073 = 0.3419
B: ((0.0431+0.055)/1.055)^2.4 = (0.0981/1.055)^2.4 = (0.0930)^2.4. ln(0.093) = -2.375, *2.4 = -5.70, e^-5.70 = 0.00334
L = 0.2126*0.9133 + 0.7152*0.3419 + 0.0722*0.00334 = 0.19416 + 0.24453 + 0.000241 = 0.43893
Dark text #1a1a2e:
R = 26/255 = 0.102, G = 26/255 = 0.102, B = 46/255 = 0.1804
R: ((0.102-0.0399)/1.055)^2.4 = (0.0621/1.055)^2.4 = (0.05886)^2.4. ln(0.05886) = -2.833, *2.4 = -6.799, e^-6.799 = 0.001114
G: same = 0.001114
B: ((0.1804-0.0399)/1.055)^2.4 = (0.1405/1.055)^2.4 = (0.1332)^2.4. ln(0.1332) = -2.016, *2.4 = -4.838, e^-4.838 = 0.00791
L = 0.2126*0.001114 + 0.7152*0.001114 + 0.0722*0.00791 = 0.000237 + 0.000797 + 0.000571 = 0.001605
Contrast = (0.43893+0.05)/(0.001605+0.05) = 0.48893/0.051605 = 9.48:1. Good.

OK amber with dark text works.

Now let me think about accessibility:
- lang="en" already there
- Proper headings
- Links with text
- Buttons/links accessible
- Focus states for keyboard navigation
- Color contrast

Let me also add aria attributes maybe. The `<a class="cta">` is a link, that's fine. I could add aria-label but the text is descriptive.

Let me make sure the `.cta` is at least 44x44. I'll set min-height: 44px, min-width: 44px, padding.

For no horizontal scroll at 320px: I need to make sure nothing overflows. Use `box-sizing: border-box`, `width: 100%`, and the grid with gaps. At 320px single column, the card width = 320px minus padding. Let me set body max-width and center.

Actually, the requirement says "each card at least 90% of the `.pricing` width" below 640px. If `.pricing` has padding, and card is 1fr, the card will be (pricing width - gap). With gap 20px and single column, there's only one card per row, so card width = pricing content width. That's 100% of pricing content area, which is ≥ 90%. Good.

But wait, I should double check that the grid doesn't cause horizontal scroll. With `grid-template-columns: 1fr` single column, no overflow. Good.

For the 3-column layout, I need equal widths ±2px. `repeat(3, 1fr)` ensures equal. But gaps add. With `gap: 20px`, three columns each (100% - 40px)/3. Equal. Good.

Let me also consider: the requirement "cards of equal width (±2px) and equal height (±2px)". Grid stretch handles height equal within a row. Width equal via 1fr. Good.

Now, let me write the HTML.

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
    <h1 class="heading">Pricing</h1>
    <p class="subtitle">Choose the plan that fits your needs.</p>
    <div class="pricing">
      <article class="card">
        <h2 class="card__title">Basic</h2>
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
        <h2 class="card__title">Pro</h2>
        <p class="price">€19 / month</p>
        <ul class="features">
          <li>Unlimited projects</li>
          <li>100 GB storage</li>
          <li>Priority support</li>
          <li>Analytics dashboard</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>
      <article class="card">
        <h2 class="card__title">Team</h2>
        <p class="price">€49 / month</p>
        <ul class="features">
          <li>Everything in Pro</li>
          <li>Unlimited members</li>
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
:root {
  --bg: #ffffff;
  --text: #1a1a2e;
  --muted: #4a4a5a;
  --card-bg: #ffffff;
  --card-border: #d8dce6;
  --accent: #1d4ed8;
  --accent-text: #ffffff;
  --featured-bg: #111827;
  --featured-text: #f9fafb;
  --featured-muted: #cbd5e1;
  --badge-bg: #f59e0b;
  --badge-text: #1a1a2e;
  --gap: 24px;
}

*, *::before, *::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
  -webkit-font-smoothing: antialiased;
}

.page {
  max-width: 1120px;
  margin: 0 auto;
  padding: 48px 20px;
}

.heading {
  font-size: clamp(1.75rem, 4vw, 2.5rem);
  margin: 0 0 8px;
  text-align: center;
}

.subtitle {
  text-align: center;
  color: var(--muted);
  margin: 0 0 40px;
  font-size: 1.05rem;
}

.pricing {
  display: grid;
  grid-template-columns: 1fr;
  gap: var(--gap);
  align-items: start;
}

.card {
  position: relative;
  background: var(--card-bg);
  border: 1px solid var(--card-border);
  border-top: 1px solid var(--card-border); /* thinner than 3px */
  border-radius: 14px;
  padding: 28px 24px;
  display: flex;
  flex-direction: column;
  min-width: 0;
}

.card__title {
  margin: 0 0 8px;
  font-size: 1.4rem;
}

.price {
  margin: 0 0 20px;
  font-size: 2rem;
  font-weight: 700;
  color: var(--text);
}

.features {
  list-style: none;
  margin: 0 0 28px;
  padding: 0;
  flex: 1 0 auto;
}

.features li {
  padding: 8px 0 8px 28px;
  position: relative;
}

.features li::before {
  content: "✓";
  position: absolute;
  left: 0;
  color: var(--accent);
  font-weight: 700;
}

.cta {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 48px;
  min-width: 120px;
  margin-top: auto;
  padding: 12px 20px;
  border-radius: 10px;
  text-decoration: none;
  font-weight: 600;
  background: var(--accent);
  color: var(--accent-text);
  transition: background 0.15s ease;
}

.cta:hover {
  background: #193fc0;
}

.cta:focus-visible {
  outline: 3px solid #f59e0b;
  outline-offset: 2px;
}

/* Featured card */
.card.featured {
  background: var(--featured-bg);
  color: var(--featured-text);
  border: 1px solid #1f2937;
  border-top: 4px solid #f59e0b; /* at least 3px */
}

.card.featured .price {
  color: #ffffff;
}

.card.featured .features li::before {
  color: #fbbf24;
}

.card.featured .cta {
  background: #f59e0b;
  color: var(--badge-text);
}

.card.featured .cta:hover {
  background: #e8910a;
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
  padding: 5px 14px;
  border-radius: 999px;
  white-space: nowrap;
  box-shadow: 0 2px 6px rgba(0,0,0,0.18);
}

/* 640px to 1023px: 2 columns */
@media (min-width: 640px) {
  .pricing {
    grid-template-columns: repeat(2, 1fr);
  }
}

/* 1024px and wider: 3 columns */
@media (min-width: 1024px) {
  .pricing {
    grid-template-columns: repeat(3, 1fr);
    align-items: stretch;
  }
}

/* Below 640px: single column, cards at least 90% width */
@media (max-width: 639px) {
  .card {
    min-width: 90%;
  }
}
```

Wait, I need to double check the equal height requirement. In Grid, by default `align-items: stretch`, so all cards in a row stretch to the tallest. I set `align-items: start` on `.pricing` though. Let me reconsider.

If I set `align-items: start`, cards won't stretch vertically, so heights differ based on content. The requirement says equal height ±2px. Hmm. But the cards have different content lengths (Pro has 4 features, others 3). So heights would differ.

The requirement: "viewport 1024px and wider: 3 columns on one row, cards of equal width (±2px) and equal height (±2px)".

So in the 3-column layout, all three cards must have equal height within 2px. Grid's default stretch handles this — all cells in a row are equal height. So I should NOT set align-items: start. Let me use stretch (default) or explicitly align-items: stretch.

But then the `margin-top: auto` on cta won't push to bottom because stretch already makes them equal. Actually with stretch, all cards equal height, so cta at bottom works naturally. Let me remove align-items: start and let it stretch. Actually, I'll keep `margin-top: auto` on cta as a fallback but it's not needed with stretch. Actually with stretch it's fine.

Wait, but if align-items is stretch, the cards all become the same height. Good. Let me set align-items: stretch explicitly for clarity. Actually default is stretch, so I can omit. But let me be explicit.

Hmm, but there's a subtlety. With `align-items: stretch`, the height is determined by the tallest card. All stretch to that. Equal height. 

Now for the 2-column layout (640-1023px): Basic and Pro on first row, Team on second row. With `repeat(2, 1fr)`, the natural order places Basic (col1 row1), Pro (col2 row1), Team (col1 row2). That matches the requirement. Good. Heights: row1 has Basic and Pro equal height; Team alone in row2. The requirement only specifies equal height for the 3-column layout. So fine.

For below 640px: single column. Cards stacked. Each card min-width 90%. Since it's 1fr and single card per row, card is ~100% of pricing content. Setting min-width: 90% ensures it. Good.

Now, no horizontal scroll at 320px. Let me check. Body has no fixed width. `.page` max-width 1120px, centered with margin auto, padding 20px. At 320px, page width = 320px. Content: heading centered, fits. `.pricing` single column, card min-width 90% = 288px, fits within 320-40=280... wait.

`.pricing` is inside `.page`. `.page` padding is 20px each side. So content width = 320 - 40 = 280px. Card min-width 90% of `.pricing` = 0.9 * 280 = 252px. Card actual width = 280px (1fr fills). 280 ≥ 252. Good. No overflow.

But wait — the card has border 1px and padding 28px 24px. With box-sizing border-box, width includes border and padding. Card width = 280px (1fr of 280). Content inside = 280 - 48 (padding) - 2 (border) = 230px. Features text like "Unlimited projects" — at font size ~1rem, that's about 15 chars * ~0.6em... "Unlimited projects" ~ 18 chars. At 16px, avg char width ~9px, so ~160px. Fits in 230px. Good. No horizontal scroll.

Actually, let me reconsider the padding. 28px horizontal padding each side = 56px. Plus border 2px. So content = 280 - 58 = 222px. "Unlimited projects" ~ 160-180px. Fits.

Let me double-check the 3-column equal width. At 1024px+, page max-width 1120, padding 20px, content = 1080px. Grid gap 24px, 3 columns. Each column = (1080 - 2*24)/3 = (1080-48)/3 = 1032/3 = 344px. All equal. ±0px. Good.

Now the featured card top border: 4px, others 1px. Requirement: featured at least 3px, others thinner than 3px. 4px ≥ 3px ✓, 1px < 3px ✓. Good.

Now let me reconsider the badge. It's absolutely positioned relative to the card (position: relative on card). It's at top center, overlapping the top border. It should be visible. Good. But absolutely positioned elements are out of flow — does it affect card height? The card height is determined by content; the badge overlaps above. Since badge is at top:-14px, it extends above the card top. This might cause the card to overlap the card above it in stacked layouts. In single column (mobile), the badge at top:-14px would overlap the card above. Hmm.

To avoid overlap in stacked layout, I could add top padding to the card or a min-height. Actually, the badge extending above would overlap the previous card's content. Let me add some top padding to the card to make room, or add margin. 

Actually, a common approach: add `padding-top: 22px` to the featured card so the badge fits within. But the badge is at top:-14px, so it needs ~14px + font height above content. Let me set featured card padding-top higher, or add margin-top.

Alternatively, position the badge inside without negative offset, sitting on top border. But requirement says "visible" badge. Let me keep it overlapping but ensure no content overlap.

Let me add to `.card.featured`: `padding-top: 30px;` so the badge (top -14px) sits within the card's padding area without overlapping the card above. Actually the badge top is -14px relative to card padding box top. If card has padding-top 30px, then badge top at -14px means it starts 14px above the content but within... hmm, let me think.

The card's padding box top is at card top + 0 (border). Content box starts after padding. If padding-top is 30px, content starts 30px below card top. Badge is positioned at top: -14px relative to padding box (i.e., relative to card's top border edge). So badge top is 14px above the card's top border. That overlaps the card above.

To prevent overlap with card above, I can add margin-top to the featured card, or add padding-top large enough that the badge sits inside.

Simplest: give the featured card a larger top padding so badge fits inside the card, and it doesn't overlap neighbors. If badge is 28px tall and centered at top:-14px... let me just make the card padding-top 32px and badge top -14px. The badge spans from -14px to +14px (28px tall). With padding-top 32px, the badge's bottom (+14px) is at 14px, and content starts at 32px. So there's 18px gap between badge bottom and content. Badge top at -14px extends 14px above card top → overlaps card above.

To avoid overlap, add margin-top to featured card OR add padding-top equal to make badge fully inside. If I want badge fully inside card: badge top should be ≥ 0. Set badge top: 8px and center vertically? But then it's not on the border.

Hmm, let me reconsider. The requirement just says the badge is visible. It doesn't require it to overlap the border. Let me make it sit nicely at the top inside the card, or on the border without overlapping neighbors.

Option: Position badge at top: 0, vertically centered, so it sits on the top border, half inside half outside. But that overlaps neighbors in stacked mode.

Cleaner option: Put badge inside the card at the very top with padding. Let me restructure the featured card so the badge is a normal flow element at the top.

Actually, let me keep badge absolutely positioned but add `padding-top` to the featured card large enough (e.g., 34px) and set badge top to a positive value so it's fully inside:

`.card.featured { padding-top: 34px; }`
`.badge { top: 12px; }` — but then it's centered within padding. Hmm, but then it overlaps the title area? No, title comes after in flow.

Wait, if badge is absolutely positioned at top:12px, it floats over the title. That's not ideal.

Let me instead make the badge a normal flow element. Put it as first child, in flow, centered. This is cleaner and avoids overlap issues.

```html
<article class="card featured">
  <span class="badge">Most popular</span>
  <h2 ...>Pro</h2>
  ...
</article>
```

CSS:
```css
.card.featured {
  padding-top: 20px;
}
.badge {
  display: block;
  align-self: center;
  margin: 0 auto 12px;
  ...
}
```

This way badge is in flow, centered, above the title. No overlap. Clean. But the requirement says "contains a visible span.badge" — doesn't require absolute positioning. This is fine and visible.

But the top border (4px) is behind it. The badge sits below the border. That's fine and visible.

Hmm, but many designs put the badge overlapping the top. Either is acceptable. Let me go with in-flow for robustness. Actually, let me do the overlapping style but handle it properly, since it looks nicer and is a common pattern. Let me reconsider overlap handling.

Actually, in-flow badge is safer and simpler. Let me go with that. But I want it to look good. Let me center it and give it a nice look.

Actually, let me reconsider — I'll do the absolutely-positioned overlapping badge but add proper top padding to the featured card so it doesn't overlap the card above. This is the classic "popular" pricing card look.

Let me set:
```css
.card.featured {
  padding: 32px 24px 28px; /* more top for badge */
}
.badge {
  position: absolute;
  top: -16px;
  ...
}
```

With top -16px, badge extends 16px above card. In stacked (mobile) mode, this overlaps the card above. To prevent, add margin-top to featured card:

```css
.card.featured {
  margin-top: 24px; /* room for badge */
}
```

Then badge top -16px fits within the 24px margin. And the card's own top padding can be normal. Let me use this approach.

Actually, let me combine: margin-top on featured card to make room for badge, and badge at top -16px. This way:
- Badge extends 16px above the featured card's top border.
- The margin-top (24px) provides space so badge doesn't overlap the card above.

In the 3-column layout, the featured card has margin-top but since all cards stretch to equal height, the margin might affect spacing. Hmm, margins in grid... Actually, margin on grid items can cause overlap issues. Let me avoid margin-top and instead use padding-top.

Let me think again. If I use padding-top on the featured card:
- Card content starts lower.
- Badge at top:-16px extends above the border, overlapping card above.

The overlap with card above is the issue. In a single-column stacked layout, consecutive cards with gap 24px. The featured card's badge extends -16px above its top, into the 24px gap area, potentially overlapping the bottom of the card above.

To fully avoid, I'd need the badge to not extend above the card. So in-flow badge is the cleanest.

Decision: Use in-flow badge. Clean, no overlap, fully visible, accessible.

Let me finalize the CSS with in-flow badge.

Actually, wait. Let me reconsider whether the badge overlapping is important. The task says "contains a visible span.badge Most popular". In-flow centered badge at top is visible. Good. Let me go with it.

Let me also make sure the featured card's top border (4px amber) is visible behind/above the badge. Since badge is in flow below the border, the border shows at the very top. Good.

Let me now also reconsider the `align-items` for equal height. I'll use stretch (default). But with in-flow badge in the featured card, the Pro card is taller (badge + 4 features). That's fine; all three stretch to Pro's height.

Wait, but Basic and Team have 3 features, Pro has badge + 4 features. With stretch, Basic and Team grow to match Pro. The cta has margin-top: auto to push to bottom. Good.

Let me also double check: in the 2-column layout, row 1 = Basic + Pro, row 2 = Team. Basic and Pro stretch equal height. Team alone. Fine.

Now let me reconsider focus states and accessibility.

- `:focus-visible` on cta with clear outline. Good.
- Links are real `<a>` with href. Good.
- The `<a class="cta">` — screen readers announce as link with text "Choose Basic". Good.

Let me also add a visually hidden skip? Not needed.

Let me ensure color contrast for all text:
- Body text #1a1a2e on white: ~15:1 ✓
- Muted #4a4a5a on white: Let me check. #4a4a5a = rgb(74,74,90). 
  R=74/255=0.2902, G=0.2902, B=90/255=0.3529
  R: ((0.2902-0.0399)/1.055)^2.4 = (0.2503/1.055)^2.4 = (0.2373)^2.4. ln(0.2373)=-1.438, *2.4=-3.451, e^-3.451=0.0317
  G same = 0.0317
  B: ((0.3529-0.0399)/1.055)^2.4 = (0.313/1.055)^2.4=(0.2967)^2.4. ln(0.2967)=-1.215,*2.4=-2.916,e^-2.916=0.0542
  L=0.2126*0.0317+0.7152*0.0317+0.0722*0.0542=0.00674+0.02267+0.00391=0.03332
  Contrast=(0.03332+0.05)/(0.05)=1.666/... wait (L+0.05). White=(1+0.05)/(0.03332+0.05)=1.05/0.08332=12.6:1. 

Wait that's high. Let me recompute. 1.05/0.08332 = 12.6. Hmm that seems too high for a medium gray. Let me recheck. Actually #4a4a5a is fairly dark, so high contrast makes sense. OK fine, >4.5.

- Price #1a1a2e on white: ✓
- Cta #ffffff on #1d4ed8: computed 6.7:1 ✓
- Featured text #f9fafb on #111827: near white on near black, ~16:1 ✓
- Featured muted — I used #cbd5e1 for features li::before (checkmark). Let me check on #111827. #cbd5e1=rgb(203,213,225). That's light, good contrast on dark. ✓
- Badge #f59e0b with #1a1a2e text: 9.48:1 ✓

Let me make the features text in featured card white (#f9fafb) for good contrast. The `<li>` color should be light. Let me set `.card .features li { color: inherit }` — since card has color, it inherits. For basic cards color is #1a1a2e (dark), for featured #f9fafb (light). Good, li inherits.

Wait, but I set `.features li` without color, so it inherits from card. For basic: inherits #1a1a2e ✓. For featured: inherits #f9fafb ✓.

The checkmark `::before` — for basic I set color var(--accent) #1d4ed8 on white ✓. For featured I set #fbbf24 on dark ✓.

Now, the heading `h1` — default browser color is dark (black) on white, fine. But I might override. Let me set `.heading { color: var(--text) }` = #1a1a2e. ✓

Let me also handle the subtitle color.

Now app.js — the task says JavaScript optional. I can add a small enhancement, e.g., no-op or a small interactivity. Since it's optional, I'll add a minimal script that does something harmless, like adding a class or handling the anchor links. Actually, to be safe and not break anything, I'll add a simple script that could enhance (e.g., mark active plan or add aria). But it must not introduce violations.

Let me add a minimal JS that, for example, adds a subtle interaction or just a console log / no-op. Actually, let me add something useful: when a cta is clicked, it's a hash link to #signup-basic etc. I could add smooth scroll. But that's optional.

I'll add a small, safe enhancement: prevent default on cta clicks and show a console message, or add tabindex handling. Actually, simplest safe: a no-op with a comment. But let me add a tiny enhancement that improves accessibility, like ensuring the featured card has aria-label or marking it.

Let me write app.js to add an aria-current or a small enhancement. I'll keep it minimal and safe:

```javascript
// Minimal enhancement: no frameworks, no external dependencies.
(function () {
  'use strict';

  // Ensure the featured card is announced as such to assistive tech.
  var featured = document.querySelector('.card.featured');
  if (featured) {
    featured.setAttribute('aria-label', 'Pro plan, most popular');
  }

  // Smooth-scroll for in-page anchor links (progressive enhancement).
  document.querySelectorAll('a[href^="#"]').forEach(function (link) {
    link.addEventListener('click', function (e) {
      var id = this.getAttribute('href').slice(1);
      var target = document.getElementById(id);
      if (target) {
        e.preventDefault();
        target.scrollIntoView({ behavior: 'smooth' });
        target.focus && target.focus();
      }
    });
  });
})();
```

This is safe and adds progressive enhancement. But scrollIntoView might not be needed. It's fine.

Actually, adding target.focus() could cause issues if target has no focusable. Let me guard. Also, the anchors point to #signup-basic which don't exist as elements. So the `if (target)` guard handles that — nothing happens. Good, so clicking cta does nothing if target missing. That's acceptable (progressive enhancement).

Hmm, but if targets don't exist, the links do nothing via JS but still work as hash links (browser scrolls to nothing / updates URL). That's fine.

Actually, let me reconsider — maybe I should create the signup sections? The task doesn't require signup sections, just the links point to them. I'll leave links as-is. The JS is progressive enhancement.

Let me keep app.js minimal and robust.

Now let me reconsider the viewport meta and no horizontal scroll. Already have viewport meta. Good.

Let me reconsider requirement 6: "No horizontal scrolling at a 320px-wide viewport." I need to ensure the widest element ≤ viewport width. The widest is the page content. Let me verify no element exceeds. The `.page` max-width 1120, but at 320 it's 320. Card 1fr. No overflow. Body margin 0. Good.

But wait, I should double-check `clamp()` on heading doesn't overflow at small sizes. clamp(1.75rem, 4vw, 2.5rem). At 320px, 4vw = 12.8px = 0.8rem, clamped to min 1.75rem = 28px. Centered, fits. Good.

Also subtitle centered, fits.

Let me also make sure the `.cta` min-width 120px doesn't overflow at 320px. Card content width ~222px. Cta min-width 120px, fits. Good.

Now let me reconsider equal height ±2px more carefully. With grid stretch, all cards in a row have exactly the same height (grid enforces). So ±0px. ✓. 

One concern: border on cards. The border-top for featured is 4px, others 1px. Does the different top border affect the card's total height such that they're not equal? In grid, all cells stretch to the same height regardless of their internal borders. The border is part of each card's box, and the box height is equal. So all three have equal total height. ✓. The different border-top is within each card, doesn't change the equal-height enforcement.

Let me finalize.

Actually, let me reconsider the `align-items`. Default is `stretch`. I'll set it explicitly to `stretch` in the base `.pricing`. But I earlier wrote `align-items: start`. Let me change to stretch. Actually, for the single-column and 2-column layouts, stretch also makes cards equal height within their rows, which is fine (not required but not harmful). For the featured card with badge, stretch is fine.

Wait, but there's a subtle issue: with `align-items: stretch`, and the featured card having an absolutely... no, in-flow badge. Fine.

Let me write the final CSS.

Let me reconsider: should `.pricing` have a min-width to prevent squishing? At 320px single column, fine. No min-width needed.

Let me also add `width: 100%` to cards? With grid, they fill columns automatically. No need.

Let me reconsider the `.card` `min-width: 0` — this allows grid items to shrink below content size if needed, preventing overflow. Good practice. Keep it.

Let me also double check the featured card border. I want border-top 4px. Let me set:
```css
.card {
  border: 1px solid var(--card-border);
}
.card.featured {
  border-top: 4px solid var(--badge-bg);
}
```
Wait, but `.card` sets border: 1px all sides. Then `.card.featured` overrides border-top to 4px. The other three sides remain 1px. Requirement: featured top border ≥3px (4px ✓), others top border <3px (1px ✓). Good.

But for featured, I also set a different border color (dark). Let me set:
```css
.card.featured {
  border: 1px solid #1f2937;
  border-top: 4px solid var(--badge-bg);
}
```
This gives featured a dark border all around with amber top. Good.

Now let me write everything out.

Let me reconsider the color for basic card borders: var(--card-border) = #d8dce6. Fine, light gray, visible.

Let me reconsider the `:focus-visible` outline color. I use amber #f59e0b which is visible on white and on dark cards. Good. Outline 3px, offset 2px.

Now, one more accessibility consideration: the `<a class="cta">` needs sufficient size (44x44). I set min-height 48px, min-width 120px, padding. Well above 44x44. Good.

Also, ensure the cta has `display: inline-flex` and full width? I set it block-like via flex. Let me set `width: 100%`? Not necessary but nice. Let me set `display: flex; width: 100%; justify-content: center; align-items: center; min-height: 48px;`. That makes it full width, ≥44px tall. Good.

Actually full-width cta is nice for mobile. Let me do width: 100%.

Let me finalize all files.

Let me reconsider the price formatting. "€9 / month". Use the € sign. In HTML I'll use the literal € character. Good.

Let me write final files.

Actually, let me reconsider requirement 2: "a `<p class="price">` (e.g. "€9 / month")". So price class. Good.

"at least 3 features" — Basic 3, Pro 4, Team 3. Good.

Let me also add `role` — not needed, semantic HTML.

Let me reconsider: should the `<main>` have proper structure. Yes.

Let me also add a `<nav>`? No, not required.

Final HTML:

Let me also reconsider the title: "Pricing".

Now let me write app.js more carefully. The querySelectorAll for `a[href^="#"]` will also catch the cta links. Good. But it also catches any other hash links. Fine.

One issue: `target.focus && target.focus()` — the signup targets don't exist, so this code path won't run. Fine.

Let me finalize.

Actually, I realize I should double check: does the featured card need the badge to be "visible"? Yes, in-flow centered badge is visible. Good.

Let me also make sure the badge doesn't get clipped. It's in flow, so no clipping. Good.

Let me write the CSS once more, cleanly.

I want to double-check the contrast of the muted checkmark on basic card. In `.features li::before` for basic I set color var(--accent) #1d4ed8. On white card: 6.7:1 ✓. For featured, #fbbf24 on #111827. Let me check #fbbf24 on #111827.
#fbbf24 = rgb(251,191,36).
R=251/255=0.9843, G=191/255=0.7490, B=36/255=0.1412
R: ((0.9843+0.055)/1.055)^2.4 = (1.0393/1.055)^2.4=(0.9851)^2.4. ln(0.9851)=-0.01502,*2.4=-0.03605,e^=0.9646
G: ((0.7490+0.055)/1.055)^2.4=(0.804/1.055)^2.4=(0.7621)^2.4. ln(0.7621)=-0.2717,*2.4=-0.652,e^=0.521
B: ((0.1412-0.0399)/1.055)^2.4=(0.1013/1.055)^2.4=(0.096)^2.4. ln(0.096)=-2.343,*2.4=-5.623,e^=0.00361
L=0.2126*0.9646+0.7152*0.521+0.0722*0.00361=0.2051+0.3727+0.00026=0.5781
Dark #111827=rgb(17,24,39).
R=17/255=0.0667,G=24/255=0.094,B=39/255=0.1529
R:((0.0667-0.0399)/1.055)^2.4=(0.0268/1.055)^2.4=(0.0254)^2.4. ln(0.0254)=-3.673,*2.4=-8.815,e^=0.000245
G:((0.094-0.0399)/1.055)^2.4=(0.0541/1.055)^2.4=(0.0513)^2.4. ln(0.0513)=-2.97,*2.4=-7.128,e^=0.000801
B:((0.1529-0.0399)/1.055)^2.4=(0.113/1.055)^2.4=(0.1071)^2.4. ln(0.1071)=-2.234,*2.4=-5.362,e^=0.00469
L=0.2126*0.000245+0.715

Time is up. Stop thinking and write the final answer now.