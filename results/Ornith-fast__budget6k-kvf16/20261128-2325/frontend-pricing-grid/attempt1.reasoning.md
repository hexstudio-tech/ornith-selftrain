Let me build this responsive pricing section. Let me carefully go through all the requirements.

1. A `<main>` with an `<h1>` "Pricing" and a container `<div class="pricing">` that uses CSS Grid.

2. Inside `.pricing`, exactly 3 `<article class="card">`, in order: Basic, Pro, Team. Each card has:
   - an `<h2>` with the plan name
   - a `<p class="price">` (e.g. "€9 / month")
   - a `<ul>` with at least 3 features
   - a link `<a class="cta" href="#signup-basic">Choose Basic</a>`

3. The Pro card also has the class `featured`, contains a visible `<span class="badge">Most popular</span>`, and has a top border at least 3px wide; the other cards have a top border thinner than 3px.

4. Layout of `.pricing`:
   - viewport 1024px and wider: 3 columns on one row, cards equal width (±2px) and equal height (±2px)
   - 640px to 1023px: 2 columns (Basic and Pro on first row, Team below)
   - below 640px: 1 column, cards stacked, each card at least 90% of the `.pricing` width

5. Each `.cta` is at least 44px tall and 44px wide.

6. No horizontal scrolling at 320px-wide viewport.

7. No WCAG 2 A/AA accessibility violations (colour contrast included).

Let me think about the CSS Grid layout.

For 1024px and wider: 3 columns.
```css
.pricing {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 20px;
}
```

For 640px to 1023px: 2 columns (Basic and Pro on first row, Team below). With `grid-auto-flow: row`, 3 items in a 2-column grid would place Basic in column 1, Pro in column 2, Team in column 1 of the second row. That's exactly what we want.

For below 640px: 1 column.

Now for equal height: CSS Grid makes all cells in a row equal height by default (stretch). So equal height is automatic. But the requirement says "equal height (±2px)". Since grid stretch makes them equal, that's fine. But wait, the featured card has a badge and a thicker border, which could affect height. Actually grid stretch will make all cards in a row the same height regardless of content. So that's fine.

Actually, let me think about the height requirement more carefully. The requirement is that cards have equal width and equal height within ±2px. With grid `1fr` columns and stretch, all cards in a row get equal height. Good.

But there's a subtlety: the featured card has a badge. If the badge is positioned inside the card (in the normal flow), it takes up space and the card might be taller. But since grid stretches all cards to equal height, the shorter cards will stretch to match. So heights are equal. Good.

Let me think about the badge. It should be "visible". Let me place it at the top. I could use absolute positioning relative to the card, or just place it as a normal element. Let me make the card `position: relative` and position the badge. Actually, let me just include it in the flow at the top of the card. That's simplest and visible.

Hmm, but a badge "Most popular" is usually at the top-right corner. Let me position it absolutely. But that could interfere with layout. Let me think.

Actually, let me keep it simple and robust. I'll make the card `position: relative` and position the badge at the top center or top-right using absolute positioning. This is a common pattern.

Let me consider the border requirement: Pro has top border at least 3px; others thinner than 3px. So:
```css
.card {
  border-top: 2px solid ...; /* thinner than 3px */
}
.card.featured {
  border-top: 4px solid ...; /* at least 3px */
}
```

Now for accessibility, colour contrast. Let me pick colours with good contrast.

Let me think about the color scheme:
- Background: white (#ffffff) or a light color
- Card background: white
- Text: dark (#1a1a1a or #212529 for good contrast)
- Primary/CTA color: a dark blue or green

Let me use:
- Body background: #f4f6f8 (light gray)
- Card background: #ffffff
- Text color: #1f2937 (dark gray, contrast with white is high)
- CTA button background: #1d4ed8 (blue) with white text — need to check contrast. #1d4ed8 with white text: contrast ratio is about 4.6:1, which passes AA for normal text. Actually let me compute. 

Let me use a darker blue to be safe: #1e40af. White text on #1e40af. 

Actually, let me compute contrast ratios properly.

Contrast ratio = (L1 + 0.05) / (L2 + 0.05)

For white (#ffffff), L = 1.0 (relative luminance).

For #1e40af:
- R = 0x1e = 30, G = 0x40 = 64, B = 0xaf = 175
- Convert to sRGB: 30/255 = 0.1176, 64/255 = 0.251, 175/255 = 0.686
- Linearize: 
  - R: 0.1176 <= 0.03928? No. ((0.1176+0.055)/1.055)^2.4 = (0.1656)^2.4. ln(0.1656) = -1.798, *2.4 = -4.315, exp = 0.01337
  - G: ((0.251+0.055)/1.055)^2.4 = (0.2901)^2.4. ln(0.2901) = -1.237, *2.4 = -2.970, exp = 0.0513
  - B: ((0.686+0.055)/1.055)^2.4 = (0.7024)^2.4. ln(0.7024) = -0.3533, *2.4 = -0.848, exp = 0.4283
- L = 0.2126*0.01337 + 0.7152*0.0513 + 0.0722*0.4283 = 0.002842 + 0.03669 + 0.03092 = 0.07045
- Contrast with white = (1.0 + 0.05)/(0.07045 + 0.05) = 1.05/0.12045 = 8.72

So white text on #1e40af has contrast 8.72:1. Passes AA and AAA. 

For the featured card, I might use a different background. Let me use a light background for the featured card to make it stand out, or keep it white. Let me use a subtle background like #f0f4ff or a light blue tint.

Actually, let me make the featured card have a slightly different look. Let me use background #f8fafc for featured, or keep white but add the border and badge.

Let me think about the badge color. Badge "Most popular" — let me use a green or the primary color with white text. If I use #1e40af with white text, contrast is 8.72, passes. Let me use a darker green maybe. Let me use #15803d (green) with white text.

For #15803d:
- R = 0x15 = 21, G = 0x80 = 128, B = 0x3d = 61
- 21/255 = 0.0824, 128/255 = 0.502, 61/255 = 0.239
- Linearize:
  - R: ((0.0824+0.055)/1.055)^2.4 = (0.1302)^2.4. ln(0.1302) = -2.039, *2.4 = -4.893, exp = 0.00749
  - G: ((0.502+0.055)/1.055)^2.4 = (0.528)^2.4. ln(0.528) = -0.6387, *2.4 = -1.533, exp = 0.2158
  - B: ((0.239+0.055)/1.055)^2.4 = (0.2787)^2.4. ln(0.2787) = -1.277, *2.4 = -3.065, exp = 0.0466
- L = 0.2126*0.00749 + 0.7152*0.2158 + 0.0722*0.0466 = 0.001592 + 0.15434 + 0.003365 = 0.1593
- Contrast with white = 1.05/(0.1593+0.05) = 1.05/0.2093 = 5.02

So white text on #15803d is 5.02:1, passes AA. Good.

Let me use these colors.

Let me also think about the secondary text color for features. Let me use #374151 (dark gray) on white, which has high contrast.

For #374151:
- R = 0x37 = 55, G = 0x41 = 65, B = 0x51 = 81
- 55/255 = 0.2157, 65/255 = 0.2549, 81/255 = 0.3176
- Linearize:
  - R: ((0.2157+0.055)/1.055)^2.4 = (0.2566)^2.4. ln(0.2566) = -1.36, *2.4 = -3.264, exp = 0.03827
  - G: ((0.2549+0.055)/1.055)^2.4 = (0.2937)^2.4. ln(0.2937) = -1.225, *2.4 = -2.94, exp = 0.0528
  - B: ((0.3176+0.055)/1.055)^2.4 = (0.3532)^2.4. ln(0.3532) = -1.041, *2.4 = -2.498, exp = 0.0822
- L = 0.2126*0.03827 + 0.7152*0.0528 + 0.0722*0.0822 = 0.008136 + 0.03776 + 0.005935 = 0.05183
- Contrast with white = 1.05/(0.05183+0.05) = 1.05/0.10183 = 10.31

Great, very high contrast.

Now let me think about the h1 color. Let me use #111827 (very dark) on the body background #f4f6f8.

For #111827 on #f4f6f8:
- #111827: R=17, G=24, B=39 → 0.0667, 0.0941, 0.1529
- Linearize:
  - R: ((0.0667+0.055)/1.055)^2.4 = (0.1153)^2.4. ln(0.1153) = -2.16, *2.4 = -5.184, exp = 0.00559
  - G: ((0.0941+0.055)/1.055)^2.4 = (0.1413)^2.4. ln(0.1413) = -1.957, *2.4 = -4.697, exp = 0.00912
  - B: ((0.1529+0.055)/1.055)^2.4 = (0.1971)^2.4. ln(0.1971) = -1.624, *2.4 = -3.898, exp = 0.02027
- L = 0.2126*0.00559 + 0.7152*0.00912 + 0.0722*0.02027 = 0.001189 + 0.006523 + 0.001464 = 0.009176
- #f4f6f8: R=244, G=246, B=248 → 0.9569, 0.9647, 0.9725
- Linearize:
  - R: ((0.9569+0.055)/1.055)^2.4 = (0.9592)^2.4. ln(0.9592) = -0.04166, *2.4 = -0.09998, exp = 0.9049
  - G: ((0.9647+0.055)/1.055)^2.4 = (0.9666)^2.4. ln(0.9666) = -0.03402, *2.4 = -0.08165, exp = 0.9216
  - B: ((0.9725+0.055)/1.055)^2.4 = (0.9739)^2.4. ln(0.9739) = -0.02645, *2.4 = -0.06348, exp = 0.9385
- L = 0.2126*0.9049 + 0.7152*0.9216 + 0.0722*0.9385 = 0.19238 + 0.65913 + 0.06776 = 0.91927
- Contrast = (0.91927+0.05)/(0.009176+0.05) = 0.96927/0.059176 = 16.38

Great, very high contrast.

Now let me think about the CTA hover state. When hovering, I might darken the button. Let me use #1e3a8a (darker blue) on hover. White text still has high contrast.

Now, let me think about focus states for accessibility. I'll add outline on focus.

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
  <main class="page">
    <h1 class="page__title">Pricing</h1>
    <div class="pricing">
      <article class="card">
        <h2 class="card__name">Basic</h2>
        <p class="price">€9 / month</p>
        <ul class="features">
          <li>1 user account</li>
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
          <li>5 user accounts</li>
          <li>50 GB storage</li>
          <li>Priority email &amp; chat support</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>
      <article class="card">
        <h2 class="card__name">Team</h2>
        <p class="price">€49 / month</p>
        <ul class="features">
          <li>Unlimited users</li>
          <li>500 GB storage</li>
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

Now the CSS.

```css
:root {
  --bg: #f4f6f8;
  --card-bg: #ffffff;
  --text: #1f2937;
  --muted: #374151;
  --border: #d1d5db;
  --primary: #1e40af;
  --primary-hover: #1e3a8a;
  --badge-bg: #15803d;
}

* {
  box-sizing: border-box;
}

html, body {
  margin: 0;
  padding: 0;
}

body {
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
  padding: 2rem 1rem;
}

.page {
  max-width: 1100px;
  margin: 0 auto;
}

.page__title {
  text-align: center;
  font-size: 2rem;
  margin: 0 0 1.5rem;
  color: #111827;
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
  border-top: 2px solid var(--border);
  border-radius: 12px;
  padding: 1.5rem;
  display: flex;
  flex-direction: column;
  min-width: 0;
}

.card.featured {
  border-top: 4px solid var(--primary);
  background: #f5f7ff;
}

.badge {
  position: absolute;
  top: -14px;
  left: 50%;
  transform: translateX(-50%);
  background: var(--badge-bg);
  color: #ffffff;
  font-size: 0.75rem;
  font-weight: 700;
  padding: 0.25rem 0.75rem;
  border-radius: 999px;
  white-space: nowrap;
}

.card__name {
  margin: 0.5rem 0 0.25rem;
  font-size: 1.4rem;
  color: #111827;
}

.price {
  margin: 0 0 1rem;
  font-size: 1.75rem;
  font-weight: 700;
  color: #111827;
}

.features {
  list-style: none;
  margin: 0 0 1.5rem;
  padding: 0;
  flex: 1;
}

.features li {
  padding: 0.4rem 0;
  color: var(--muted);
  border-bottom: 1px solid var(--border);
}

.features li:last-child {
  border-bottom: 0;
}

.cta {
  display: inline-block;
  min-height: 44px;
  min-width: 44px;
  text-align: center;
  text-decoration: none;
  font-weight: 600;
  color: #ffffff;
  background: var(--primary);
  border: 0;
  border-radius: 8px;
  padding: 0.75rem 1rem;
  margin-top: auto;
}

.cta:hover {
  background: var(--primary-hover);
}

.cta:focus-visible {
  outline: 3px solid #facc15;
  outline-offset: 2px;
}

@media (max-width: 1023px) {
  .pricing {
    grid-template-columns: repeat(2, 1fr);
  }
}

@media (max-width: 639px) {
  .pricing {
    grid-template-columns: 1fr;
  }
  .card {
    width: 100%;
  }
}

@media (prefers-reduced-motion: reduce) {
  * {
    animation-duration: 0.01ms !important;
  }
}
```

Wait, let me reconsider the height equality requirement. In the 3-column layout, grid stretch makes all cards equal height. Good. But the featured card has a badge that's absolutely positioned, so it doesn't affect the card's content height. Good.

Actually, wait. Let me reconsider. The badge is absolutely positioned, so it floats above. That's fine for height equality because it's removed from the flow.

But actually, there's a subtle issue. The requirement says "cards of equal width (±2px) and equal height (±2px)". With grid, all cards in a row stretch to the tallest card's height. Since they all contain similar content, they'll be equal. Grid stretch ensures equal height regardless. Good.

Now, the "each card at least 90% of the `.pricing` width" in the single column layout. In 1-column mode, `grid-template-columns: 1fr` makes each card take the full column width, which is the full pricing width minus gap. Since there's one column, the card is ~100% of the pricing width (minus padding on body). That's ≥90%. Good. Actually, let me set width: 100% explicitly to be safe. But grid 1fr already does that. The card has padding inside, but the card's border box is the full column. So the card's outer width is the column width. Good.

Wait, but actually the requirement is "each card at least 90% of the `.pricing` width". The card's width equals the column width which equals the pricing content width. So it's 100%. Good.

Now for the 3-column equal width: `repeat(3, 1fr)` makes each column equal width. Cards fill columns. With gap, the cards have equal width. Good.

Let me double check the 2-column layout for 640-1023px. With 3 items and `grid-template-columns: repeat(2, 1fr)`, grid auto-flow is default (row). So:
- Item 1 (Basic) → row 1, col 1
- Item 2 (Pro) → row 1, col 2
- Item 3 (Team) → row 2, col 1

That matches "Basic and Pro on the first row, Team below". 

Now, requirement 6: No horizontal scrolling at 320px viewport. The body has padding, max-width is on `.page`. At 320px, the pricing is 1 column. The card is 100% width. With `box-sizing: border-box` and padding, the card content fits. Let me make sure nothing overflows. The body

Time is up. Stop thinking and write the final answer now.