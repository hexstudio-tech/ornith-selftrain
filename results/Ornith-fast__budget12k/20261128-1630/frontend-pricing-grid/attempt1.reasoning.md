Let me analyze this task carefully. I need to build a responsive pricing section using plain HTML and CSS.

Let me go through all the requirements:

1. A `<main>` with an `<h1>` "Pricing" and a container `<div class="pricing">` that uses CSS Grid (`display: grid`).

2. Inside `.pricing`, exactly 3 `<article class="card">`, in this order: Basic, Pro, Team. Each card has:
   - an `<h2>` with the plan name
   - a `<p class="price">` (e.g. "€9 / month")
   - a `<ul>` with at least 3 features
   - a link `<a class="cta" href="#signup-basic">Choose Basic</a>` (`#signup-pro` / "Choose Pro", `#signup-team` / "Choose Team")

3. The Pro card also has the class `featured`, contains a visible `<span class="badge">Most popular</span>`, and has a top border at least 3px wide; the other cards have a top border thinner than 3px.

4. Layout of `.pricing`:
   - viewport 1024px and wider: 3 columns on one row, cards of equal width (±2px) and equal height (±2px);
   - 640px to 1023px: 2 columns (Basic and Pro on the first row, Team below);
   - below 640px: 1 column, cards stacked, each card at least 90% of the `.pricing` width.

5. Each `.cta` is at least 44px tall and 44px wide.

6. No horizontal scrolling at a 320px-wide viewport.

7. No WCAG 2 A/AA accessibility violations (colour contrast included).

Let me think about the CSS Grid layout:

For 1024px and wider: 3 columns on one row
```css
.pricing {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 20px;
}
```

For 640px to 1023px: 2 columns (Basic and Pro on the first row, Team below)
This is tricky. With 2 columns and 3 cards, if I use `grid-template-columns: repeat(2, 1fr)`, then:
- Card 1 (Basic): row 1, col 1
- Card 2 (Pro): row 1, col 2
- Card 3 (Team): row 2, col 1

That works naturally! The third card goes to the next row starting at column 1.

For below 640px: 1 column
```css
.pricing {
  grid-template-columns: 1fr;
}
```

Let me use max-width media queries:
```css
.pricing {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 20px;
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
}
```

This handles the breakpoints nicely.

Now for equal width and height. With CSS Grid and `1fr` columns, all cards in a row will have equal width. For equal height, grid items are stretched by default (`align-items: stretch`), so cards in the same row will have equal height. Good.

But wait, for the 1024px+ case, all 3 cards are on one row, so they'll all be equal height. Good.

For the 640-1023px case, Basic and Pro are on row 1 (equal height), Team is alone on row 2. The requirement says "cards of equal width (±2px) and equal height (±2px)" only for the 1024px+ case. So we're fine.

Now, "each card at least 90% of the `.pricing` width" for below 640px. With `grid-template-columns: 1fr`, the card takes 100% of the width minus gaps. Since there's only one column, no gap, so it's 100%. Good. Actually, let me make sure there's no padding issue. Let me be careful.

Let me think about the border requirement:
- Pro card: top border at least 3px wide
- Other cards: top border thinner than 3px

```css
.card {
  border-top: 1px solid #ccc; /* thinner than 3px */
}

.card.featured {
  border-top: 4px solid #2563eb; /* at least 3px */
}
```

Now the badge:
```html
<span class="badge">Most popular</span>
```
Must be visible. Let me style it to be visible (e.g., a colored badge in the corner).

Now the CTA:
```css
.cta {
  min-height: 44px;
  min-width: 44px;
  display: inline-block; /* or block */
}
```

Actually, for a link to be at least 44px tall and wide, I should use `display: block` or `inline-block` with `min-height: 44px` and `min-width: 44px`. Let me make it a full-width button-like link.

Now accessibility - WCAG 2 A/AA:
- Colour contrast: text needs at least 4.5:1 contrast ratio (normal text) or 3:1 (large text).
- I need to pick colors that have good contrast.

Let me pick a color scheme:
- Background: white (#ffffff) or light
- Text: dark (#1a1a1a or #212529)
- Accent: a blue that works with white text

Let me think about the CTA button. If it has white text on a blue background, I need blue dark enough for 4.5:1 contrast with white. 

#2563eb (a medium blue) has contrast with white... let me estimate. Actually #2563eb has a contrast ratio of about 4.6:1 with white. Hmm, that's borderline. Let me use a darker blue like #1d4ed8 or #1e40af to be safe.

Actually, let me use #1e40af (darker blue) which has good contrast with white text. Let me verify: #1e40af contrast with white is about 7.5:1. Good.

For the badge "Most popular", if it's white text on the blue background, that's fine too.

Let me think about the featured card. It should stand out. Let me give it a slightly different background or a border.

Let me now write the HTML:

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
          <li>50 GB storage</li>
          <li>Priority support</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>
      <article class="card">
        <h2>Team</h2>
        <p class="price">€49 / month</p>
        <ul>
          <li>Everything in Pro</li>
          <li>Unlimited storage</li>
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

Now the CSS:

```css
:root {
  --bg: #ffffff;
  --text: #1a202c;
  --muted: #4a5568;
  --accent: #1e40af;
  --accent-hover: #1a365d;
  --card-bg: #ffffff;
  --card-border: #cbd5e0;
  --featured-bg: #f7fafc;
}

* {
  box-sizing: border-box;
}

html, body {
  margin: 0;
  padding: 0;
}

body {
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
}

main {
  max-width: 1080px;
  margin: 0 auto;
  padding: 48px 16px;
}

h1 {
  text-align: center;
  font-size: 2rem;
  margin-bottom: 1.5rem;
}

.pricing {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 24px;
  align-items: start;
}

.card {
  position: relative;
  background: var(--card-bg);
  border: 1px solid var(--card-border);
  border-top: 1px solid var(--card-border);
  border-radius: 12px;
  padding: 24px;
  display: flex;
  flex-direction: column;
}

.card h2 {
  margin: 0 0 8px;
  font-size: 1.4rem;
}

.price {
  font-size: 1.75rem;
  font-weight: 700;
  margin: 0 0 16px;
  color: var(--text);
}

.card ul {
  list-style: none;
  margin: 0 0 24px;
  padding: 0;
  flex: 1;
}

.card li {
  padding: 8px 0 8px 28px;
  position: relative;
  color: var(--muted);
}

.card li::before {
  content: "✓";
  position: absolute;
  left: 0;
  color: var(--accent);
  font-weight: 700;
}

.cta {
  display: inline-block;
  min-height: 44px;
  min-width: 44px;
  text-align: center;
  text-decoration: none;
  background: var(--accent);
  color: #ffffff;
  border: none;
  border-radius: 8px;
  padding: 12px 16px;
  margin-top: auto;
  font-weight: 600;
}

.cta:hover {
  background: var(--accent-hover);
}

.cta:focus-visible {
  outline: 3px solid #f6ad55;
  outline-offset: 2px;
}

.card.featured {
  border-top: 4px solid var(--accent);
  background: var(--featured-bg);
}

.badge {
  position: absolute;
  top: -14px;
  left: 50%;
  transform: translateX(-50%);
  background: var(--accent);
  color: #ffffff;
  font-size: 0.8rem;
  font-weight: 700;
  padding: 4px 12px;
  border-radius: 999px;
  white-space: nowrap;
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
}
```

Wait, let me reconsider the height equality. The requirement says for 1024px+: "cards of equal width (±2px) and equal height (±2px)". 

With CSS Grid, by default `align-items: stretch`, so all items in a row stretch to the same height. But I set `align-items: start` which would prevent stretching. Let me remove that or set it to stretch. Actually, the default is stretch, so let me just not override it, or explicitly set `align-items: stretch`.

But there's a subtlety. If I use `margin-top: auto` on the CTA to push it to the bottom, and the cards are stretched to equal height, then the CTAs will all align at the bottom. That's good. But I need `align-items: stretch` (the default) for the heights to be equal.

Actually, let me reconsider. With `align-items: stretch` (default), all cards in a grid row stretch to the tallest card's height. Since all my cards have the same content structure (h2, price, ul with 3 li, a), they should be roughly the same height anyway. But to guarantee equal height, stretch is the way.

Let me set `align-items: stretch` explicitly or just leave the default. Let me leave default (stretch).

Hmm, but actually there might be an issue. Let me reconsider the `margin-top: auto` on `.cta`. This works when the card is a flex container and stretched. The flex container (card) stretches to equal height, and `margin-top: auto` pushes the CTA to the bottom. Good.

Let me double check the border requirement. "has a top border at least 3px wide" for featured. I used `border-top: 4px solid`. Good. "the other cards have a top border thinner than 3px" - I used `border-top: 1px solid`. Good. But wait, I also have `border: 1px solid` on all cards, which sets all borders to 1px including top. Then I override `.card.featured` with `border-top: 4px`. That's fine.

Actually, let me be careful with the CSS cascade. `.card { border: 1px solid ...; border-top: 1px solid ...; }`. The `border` shorthand sets border-top to 1px, then I explicitly set `border-top: 1px` again. Then `.card.featured { border-top: 4px }`. Since `.card.featured` has higher specificity than `.card`, and both set border-top, the featured one wins. Good.

Now let me think about accessibility more carefully.

WCAG 2 AA requirements:
1. Colour contrast: normal text ≥ 4.5:1, large text (≥18.66px bold or ≥24px) ≥ 3:1.
2. Focus indicators visible.
3. Semantic HTML (headings, landmarks, list).
4. Alt text for images (none here).
5. Language attribute (lang="en" - good).
6. Form labels (no forms here, just links).

Let me verify colour contrasts:
- Text #1a202c on white #ffffff: This is very dark, contrast is about 14.7:1. 
- Muted text #4a5568 on white: contrast is about 7.8:1. Good for normal text.
- Price #1a202c on white: 14.7:1. Good. (Also large text due to font-size.)
- CTA white #ffffff on #1e40af: Let me compute. #1e40af... 

Let me compute contrast for #1e40af with white.
#1e40af = rgb(30, 64, 175)
Relative luminance:
- R: 30/255 = 0.1176 → linearized: ((0.1176+0.055)/1.055)^2.4 = (0.1646)^2.4... let me compute. Actually let me use the sRGB formula.

For each channel c in [0,1]:
if c <= 0.03928: c/12.92
else: ((c+0.055)/1.055)^2.4

R = 30/255 = 0.11765 → ((0.11765+0.055)/1.055)^2.4 = (0.16474)^2.4
Let me compute ln(0.16474) = -1.8033, ×2.4 = -4.328, e^-4.328 = 0.01319
So R_lin = 0.01319

G = 64/255 = 0.25098 → ((0.25098+0.055)/1.055)^2.4 = (0.28998)^2.4
ln(0.28998) = -1.2377, ×2.4 = -2.9705, e^-2.9705 = 0.05131
G_lin = 0.05131

B = 175/255 = 0.68627 → ((0.68627+0.055)/1.055)^2.4 = (0.70263)^2.4
ln(0.70263) = -0.35285, ×2.4 = -0.84684, e^-0.84684 = 0.42867
B_lin = 0.42867

L = 0.2126×0.01319 + 0.7152×0.05131 + 0.0722×0.42867
= 0.002804 + 0.036696 + 0.030950
= 0.07045

White L = 1.0
Contrast = (1.0 + 0.05) / (0.07045 + 0.05) = 1.05 / 0.12045 = 8.72:1

Great, #1e40af with white gives about 8.7:1. Well above 4.5:1.

Badge white on #1e40af: same, 8.7:1. Good.

Let me also check the focus outline color #f6ad55 (light orange) on various backgrounds. On white background, #f6ad55 = rgb(246, 173, 85). Contrast with white:
R = 246/255 = 0.9647 → ((0.9647+0.055)/1.055)^2.4 = (0.9666)^2.4, ln(0.9666) = -0.034, ×2.4 = -0.0816, e^-0.0816 = 0.9216
G = 173/255 = 0.6784 → ((0.6784+0.055)/1.055)^2.4 = (0.6952)^2.4, ln(0.6952) = -0.3637, ×2.4 = -0.8729, e^-0.8729 = 0.4176
B = 85/255 = 0.3333 → ((0.3333+0.055)/1.055)^2.4 = (0.3680)^2.4, ln(0.3680) = -0.9997, ×2.4 = -2.399, e^-2.399 = 0.0908
L = 0.2126×0.9216 + 0.7152×0.4176 + 0.0722×0.0908 = 0.1959 + 0.2987 + 0.00655 = 0.5011
Contrast with white = (1.0+0.05)/(0.5011+0.05) = 1.05/0.5511 = 1.905:1

That's low for the focus ring against white background. But focus rings are typically evaluated against adjacent colors and the requirement is that they're visible. WCAG 2.4.11 (Focus Not Obscured - Minimum) and 2.4.7 (Focus Visible) require visible focus. The focus ring #f6ad55 might not be very visible on white. Let me use a darker color for the focus ring.

Actually, WCAG 2.4.7 Focus Visible just requires that a focus indicator is visible. It doesn't specify a contrast ratio, but for it to be "visible" it should have some contrast. Let me use a darker blue or a color that contrasts well. Let me use #1a365d or a dark outline. Actually, a common accessible focus indicator is a solid outline in a dark color or a contrasting color.

Let me use a focus outline that's clearly visible. Maybe I'll use a dark blue outline: #1a365d, or use both an outline and ensure it's visible. Actually, let me reconsider.

For the CTA (blue background), a light outline would be visible. For the non-focused state, the CTA is on white background. When focused, the ring appears around the button. The ring needs to be visible against both the button background (blue) and the surrounding white.

Let me use a focus ring that works. A common choice is `outline: 3px solid #005fcc` or similar dark blue. But on the blue button, dark blue isn't visible. Hmm.

Actually, let me use a two-part approach or just pick a color that works on both. 

Option: Use a black or very dark outline with a light offset. Actually the standard accessible focus indicator often uses a combination.

Let me think. The button has blue background. The surrounding is white. A focus ring needs to be visible on both. 
- On blue (#1e40af): light colors work (white, yellow, light orange).
- On white: dark colors work (black, dark blue).

There's no single color that's highly visible on both, but we want reasonable visibility. 

Actually, WCAG 2.4.7 doesn't require a specific contrast for the focus indicator itself, just that it's visible. Many designs use a 2-3px outline in a contrasting color. Let me use a focus ring that's reasonably visible.

Let me use `outline: 3px solid #2b6cb0` with offset... hmm.

Actually, let me reconsider. A widely recommended accessible focus style is a dark outline. For example, Bootstrap uses `box-shadow: 0 0 0 0.2rem rgba(0,123,255,.5)` which is a semi-transparent blue shadow. On white that's visible (blue tint), on blue it blends.

Alternatively, I could use `outline: 2px solid #005a3c` (dark green) - visible on white, not great on blue.

Let me just go with a clear, high-visibility approach. I'll use a focus ring that has good contrast against the button's blue and reasonable contrast against white. 

Actually, the simplest robust solution: use a solid outline in a color like #1a365d (dark navy) with outline-offset. On white background it's clearly visible. On the blue button, dark navy vs #1e40af... let me check. #1a365d = rgb(26, 54, 93), #1e40af = rgb(30, 64, 175). These are similar-ish. Not great contrast on blue.

Hmm. Let me think differently. What if the focus ring is a bright color like #ffd600 (yellow)? On blue it's very visible (yellow on blue ~ high contrast). On white, yellow isn't great but it's a bright ring.

Let me compute yellow #ffd600 on white:
R = 255/255 = 1.0 → 1.0
G = 214/255 = 0.8392 → ((0.8392+0.055)/1.055)^2.4 = (0.8476)^2.4, ln(0.8476) = -0.1653, ×2.4 = -0.3967, e^-0.3967 = 0.6727
B = 0/255 = 0 → 0
L = 0.2126×1.0 + 0.7152×0.6727 + 0 = 0.2126 + 0.4811 = 0.6937
Contrast with white = 1.05/(0.6937+0.05) = 1.05/0.7437 = 1.41:1. Low on white.

OK here's the thing. For the focus indicator to be truly accessible, I think using a dark outline is the standard. Let me reconsider what's most important.

Actually, I realize the focus ring appears around the entire button, so part of it is against the white background (top, bottom, left, right outer edges) and part is against... no wait, the outline is outside the button's box, so it's against whatever is behind the button, which is white (the card background) or the card's own background.

Wait, actually the CTA is inside the card. The card has a white/light background. So the focus ring (which is outside the button's border) sits on the card background, which is white or #f7fafc for featured. So the ring is against a light background. Therefore a dark ring is visible!

So I should use a dark focus ring. Let me use #1a365d or even better, a very visible dark color. Let me use `outline: 3px solid #1a365d` or black.

Hmm, but actually let me reconsider - the ring being on the card background (white/#f7fafc) means dark works great. Let me use a dark navy: #1a365d. Contrast of #1a365d on white:
#1a365d = rgb(26, 54, 93)
R = 26/255 = 0.10196 → ((0.10196+0.055)/1.055)^2.4 = (0.14879)^2.4, ln(0.14879) = -1.905, ×2.4 = -4.572, e^-4.572 = 0.01034
G = 54/255 = 0.21176 → ((0.21176+0.055)/1.055)^2.4 = (0.25285)^2.4, ln(0.25285) = -1.3753, ×2.4 = -3.3007, e^-3.3007 = 0.0368
B = 93/255 = 0.36471 → ((0.36471+0.055)/1.055)^2.4 = (0.39783)^2.4, ln(0.39783) = -0.9219, ×2.4 = -2.2126, e^-2.2126 = 0.1094
L = 0.2126×0.01034 + 0.7152×0.0368 + 0.0722×0.1094 = 0.002198 + 0.02632 + 0.007897 = 0.036415
Contrast with white = 1.05/(0.036415+0.05) = 1.05/0.086415 = 12.15:1

Great, dark navy on white is 12:1. Very visible. 

So focus ring: `outline: 3px solid #1a365d; outline-offset: 2px;`. This will be very visible on the light card background.

But wait, when the button is focused, the outline is drawn outside the border. Since the button has padding and the outline-offset pushes it 2px out, the ring sits on the card background. Good, dark ring on light bg. Visible.

Now, let me reconsider whether I even need app.js. The task says "JavaScript optional". I'll add a minimal, harmless script that doesn't break anything. Maybe nothing needed. But the file is linked. Let me add something minimal and useful, or just leave it empty. Since it's optional, I could leave it empty. But let me add a tiny enhancement that doesn't affect requirements—maybe just a console log or nothing. 

Actually, to be safe and not introduce issues, let me put a minimal no-op or a small enhancement. Let me add a small enhancement: none needed. I'll keep app.js minimal but present. Actually, let me add a small bit of JS that could be useful, like nothing that breaks. I'll just leave a comment or empty. But an empty script is fine.

Hmm, let me reconsider. The task says "JavaScript optional". I'll add a small enhancement that's safe. Let me not overthink—I'll add a minimal script that does something harmless and doesn't affect the layout/accessibility. Perhaps nothing. Let me just leave it with a comment.

Actually, I want to make sure the page works without JS. So app.js should be non-essential. Let me add a tiny enhancement like setting a data attribute or nothing. I'll keep it minimal.

Let me reconsider the "no horizontal scrolling at 320px viewport" requirement. This means at 320px width, nothing overflows horizontally. 

Concerns:
- The `gap` in grid. With `grid-template-columns: repeat(3, 1fr)` and gap 24px, at 320px this would be very cramped but shouldn't overflow since `1fr` divides evenly. Actually with 3 columns and 24px gap (2 gaps = 48px) on 320px, each column is (320 - 48)/3 = 90.67px. That's narrow but no overflow. But at 320px, the media query `max-width: 639px` kicks in, so it becomes 1 column. Good.
- With 1 column, the card is 100% width minus nothing (no gap in single column? Actually gap only applies between tracks, so single column = no horizontal gap). Card width = 100% of container. Container (main) has max-width 1080px and padding 16px, centered. At 320px, main is 320px wide, padding 32px total, so .pricing is 288px wide. Card is 288px. The badge "Most popular" might be wide. Let me check: badge font 0.8rem (~12.8px), padding 4px 12px, "Most popular" is 12 chars. At 12.8px, 12 chars ≈ 12×0.65em... hard to estimate. "Most popular" at 12.8px sans-serif ≈ maybe 70-80px. Plus padding 24px = ~100px. Card padding 24px each side = 200px total needed. Card is 288px. So badge fits. But badge is positioned `left: 50%; transform: translateX(-50%)` and `top: -14px`. It's centered, so it extends 50px each side from center. Card center is at 144px. Badge extends from 144-50=94 to 144+50=194. Card is 0-288. So it fits within. Good.

Wait, but the badge is `position: absolute` relative to the card (`.card` has `position: relative`). The badge extends above the card (top: -14px). That's fine, it's within the horizontal bounds.

Actually, let me reconsider. The card has `border-radius: 12px` and the badge is positioned at top: -14px, sticking out above. With `overflow` not set to hidden on the card, the badge shows. Good. But could the badge cause horizontal overflow? It's centered and within card width, so no.

Let me also make sure the price "€49 / month" doesn't overflow. At small sizes, €49 / month is short. Fine.

Let me reconsider the list items with the checkmark. `padding: 8px 0 8px 28px`. The checkmark is at left:0. The text starts at 28px. Fine.

Now, let me reconsider the equal height requirement more carefully. For 1024px+, all 3 cards on one row. With grid `align-items: stretch` (default), they stretch to equal height. But I need to make sure the content fills nicely. Since I use flex column with `margin-top: auto` on CTA, the CTA goes to the bottom. Good.

But wait, there's a subtle issue: if cards have different content heights, stretch makes them equal, and `margin-top: auto` pushes CTA down. That's the desired behavior. Good.

Let me reconsider: should I set `align-items: stretch`? Default grid `align-items` is `stretch` (well, `align-items` defaults to `stretch` for grid containers). Actually, the initial value of `align-items` is `normal`, but for grid items, `normal` behaves like `stretch`. So default is effectively stretch. Good. I'll leave it default, or set explicitly. Let me set `align-items: stretch` explicitly for clarity. Actually, if I set it, then all cards stretch. Good.

Hmm wait, but there's a concern. If `align-items: stretch` and the cards have equal content, they're equal height. But the requirement is ±2px. Since content is identical structure, they should be exactly equal. Good.

Let me also double check: the requirement says cards of equal width ±2px. With `repeat(3, 1fr)`, all columns are exactly 1fr, so equal width. Good.

Now let me reconsider the 640-1023px case: 2 columns, Basic and Pro on first row, Team below. With `repeat(2, 1fr)`:
- Basic: grid-row 1, grid-column 1
- Pro: grid-row 1, grid-column 2
- Team: grid-row 2, grid-column 1

Yes! This is the natural flow order. Good.

Now let me reconsider accessibility once more:
- `<main>` landmark: good.
- `<h1>`: good. Single h1.
- Cards use `<article>`: good semantic.
- `<h2>` for plan names: good (h1 then h2).
- `<ul>`/`<li>` for features: good.
- `<a>` for CTA: good.
- `lang="en"`: good.
- Viewport meta: good.
- Color contrast: verified above, all good.
- Focus visible: I have `:focus-visible` outline. Good.

Let me also add a visually hidden skip? Not needed.

Let me reconsider the `:focus-visible` selector. It's well supported. Good. But to be safe, maybe also add `:focus`. Actually `:focus-visible` is preferred to avoid focus rings on mouse click. Let me use `:focus-visible`. Some older screen readers might want `:focus`, but `:focus-visible` is the modern standard. I'll use `:focus-visible`.

Now, one more accessibility consideration: the badge "Most popular" - should it be announced? It's just a span with text, it'll be announced as part of the card. That's fine. But semantically, it might be good to indicate the card is featured. Not strictly required. The requirement just says "contains a visible span class badge Most popular". So I'll keep it simple.

Actually, let me reconsider: for the featured card, screen readers might want to know it's featured. But the requirement doesn't demand it. I'll leave it, but I could add `aria-label` to the article. Let me not over-engineer. Actually, adding `aria-label="Pro, most popular"` to the featured article would be nice for accessibility. But it might conflict with the visible content. Let me add it to be safe—no, actually if I add aria-label to the article, it overrides the accessible name of the article, but articles aren't usually landmark-named. It's fine. Let me skip it to avoid complexity. The badge text is visible and will be read.

Hmm, actually let me reconsider. There might be a concern that the badge appears before the h2 in DOM (I put it first in Pro). When screen reader reads, it reads "Most popular" then "Pro". That's fine.

Let me reconsider the order of elements in the card. Requirement: h2 (plan name), p.price, ul (features), a.cta. The badge is additional. I'll put badge first (it's a visual accent) or after h2. Let me put it as the first child for visual positioning (top of card). DOM order: badge, h2, price, ul, cta. That's fine.

Actually, for better reading order, maybe put badge after h2. But visually it's at the top center. Let me keep it first; screen readers read top-to-bottom-ish but DOM order matters more. "Most popular" then "Pro" is fine.

Now let me finalize the CSS and make sure everything is clean.

Let me reconsider the `box-sizing`. I set `* { box-sizing: border-box; }`. This ensures padding is included in width. Good for preventing overflow.

Let me reconsider body margin. I set `margin: 0; padding: 0;`. Good.

Let me reconsider the main padding and max-width. At 320px, main max-width 1080px becomes 320px (viewport width), padding 16px each side. So content area is 288px. Good.

Let me write final files.

Actually, let me reconsider the price font. "€9 / month" - the € symbol. Should be fine in UTF-8.

Let me reconsider whether the CTA needs `min-width: 44px`. The requirement: "Each .cta is at least 44px tall and 44px wide." With `display: block` and full width, it'd be wider than 44px. With `min-height: 44px` and `min-width: 44px`, and if I make it a block that fills the card, width > 44px. Let me make it `display: block; width: 100%; min-height: 44px;` so it's at least 44px tall and fills width (which is > 44px). That satisfies "at least 44px wide". 

Actually, let me use `min-width: 44px` and `display: block; width: 100%`. Width 100% of card which is > 44px. min-height 44px. Good.

Hmm, but for very small cards, width 100% of card. At 640-1023px with 2 columns, card width is roughly (viewport - gap)/2. At 640px, (640 - 24)/2 = 308px. Card padding 24×2 = 48, so content area 260px. CTA width 260px > 44px. Good.

Let me make the CTA a nice button. `display: block; width: 100%; min-height: 44px; text-align: center; ...`. Good.

Now let me reconsider: the requirement says "at least 44px tall and 44px wide". A full-width button is at least 44px wide (since card is wider than 44px). And 44px tall via min-height. Good.

Let me also double check: at 320px, 1 column, card width ~288px minus padding 48 = 240px content. CTA 240px wide, 44px tall. Good.

Let me finalize.

One more: the requirement "No WCAG 2 A/AA accessibility violations (colour contrast included)." Let me make sure all text has sufficient contrast:
- h1 #1a202c on white: 14.7:1 ✓
- h2 #1a202c on white/card: 14.7:1 ✓
- price #1a202c: 14.7:1 ✓ (also large)
- li text #4a5568 on white/card: 7.8:1 ✓
- li checkmark #1e40af on white: 8.7:1 ✓ (it's a symbol, but fine)
- cta text white on #1e40af: 8.7:1 ✓
- badge text white on #1e40af: 8.7:1 ✓
- cta hover #1a365d on white text: even higher ✓

All good.

Wait, for the featured card, background is #f7fafc (very light gray). Text #1a202c on #f7fafc:
#f7fafc = rgb(247, 250, 252)
Very light, contrast with #1a202c is slightly less than on pure white but still very high (~14:1). Fine.
li text #4a5568 on #f7fafc: similar to white, ~7.5:1. Fine.

Good.

Let me also make sure the CTA text on hover (#1a365d background) - white text on #1a365d:
#1a365d luminance computed earlier ~0.0364. Contrast = 1.05/0.0864 = 12.15:1. ✓

Now, let me reconsider the focus ring color once more. I'll use `#1a365d` dark navy. On the card background (white or #f7fafc), it's 12:1. Very visible. 

Let me write it all out.

Actually, let me reconsider whether to use `:focus-visible` or `:focus`. To be maximally compatible and ensure focus is visible, I'll use `:focus-visible`. That's the modern best practice and satisfies WCAG 2.4.7.

Let me also add `scroll-margin` or something for the anchor links? The CTAs link to `#signup-basic` etc. which don't exist. That's per the requirement, so it's fine. They're just anchors. No need for signup sections.

Let me reconsider: should I add `tabindex` or anything? No.

Let me finalize the code.

For app.js, let me add a minimal, safe enhancement. Since it's optional, I'll add a tiny script that does nothing harmful. Maybe I'll add a small enhancement that focuses nothing or sets nothing. Actually, let me just leave it minimal with a comment, or add a tiny enhancement like a console message. 

Hmm, to be safe, let me add a small enhancement that doesn't affect anything: perhaps nothing. But an empty script tag is fine. Let me add a comment. Actually, I'll add a minimal enhancement: nothing that changes layout. Let me just put a comment.

Wait, I want to make sure the page works without JS. So app.js should be non-essential. Let me add a small enhancement that could be useful, like nothing that breaks. I'll keep it minimal.

Actually, let me add a tiny bit of JS that adds a subtle enhancement but is fully optional and non-breaking. For example, I could add a "back to top" or something, but that's overkill. Let me just keep app.js with a harmless comment or a minimal enhancement.

Let me reconsider - maybe I'll add a small enhancement that improves accessibility slightly, like ensuring the featured card is marked. But it's already marked with class. Let me just leave app.js minimal.

I'll put a simple comment in app.js. Actually, let me add a tiny enhancement that's genuinely useful and non-breaking: nothing. OK let me just write a minimal file.

Let me reconsider the whole thing once more and write final versions.

Actually, I realize I should double-check the media query breakpoints match the requirement:
- "viewport 1024px and wider: 3 columns" → default (no query) = 3 columns, applies when width ≥ 1024px.
- "640px to 1023px: 2 columns" → `@media (max-width: 1023px)` sets 2 columns. This applies for width ≤ 1023px. Combined with default 3 columns for ≥1024px, we get 2 columns for 640-1023px. ✓
- "below 640px: 1 column" → `@media (max-width: 639px)` sets 1 column. ✓

Good.

Let me reconsider: at exactly 1024px, default applies (3 columns). At 1023px, max-width:1023px applies (2 columns). Good, matches "1024px and wider: 3 columns" and "640px to 1023px: 2 columns".

At exactly 640px, max-width:639px does NOT apply (640 > 639), so 2 columns applies. "640px to 1023px: 2 columns" ✓. At 639px, 1 column. "below 640px: 1 column" ✓.

Great.

Now let me write the final files.

Let me reconsider the CSS for `.pricing` gap and equal heights. I'll keep gap 24px.

Let me also add a subtle shadow to cards for visual appeal? Optional. Let me add a light shadow to featured. Keep it simple.

Actually, let me keep it clean and professional. I'll add a subtle box-shadow to cards.

Let me write final CSS:

```css
:root {
  --bg: #ffffff;
  --surface: #ffffff;
  --surface-featured: #f5f8ff;
  --text: #1a202c;
  --muted: #4a5568;
  --accent: #1e40af;
  --accent-hover: #1a365d;
  --border: #cbd5e0;
  --focus: #1a365d;
}

*, *::before, *::after {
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
  -webkit-font-smoothing: antialiased;
}

main {
  max-width: 1080px;
  margin: 0 auto;
  padding: 56px 16px;
}

h1 {
  text-align: center;
  font-size: clamp(1.6rem, 4vw, 2.4rem);
  margin: 0 0 8px;
}

.pricing {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 24px;
  align-items: stretch;
}

.card {
  position: relative;
  display: flex;
  flex-direction: column;
  background: var(--surface);
  border: 1px solid var(--border);
  border-top: 1px solid var(--border);
  border-radius: 12px;
  padding: 28px 24px;
  box-shadow: 0 1px 2px rgba(26, 32, 44, 0.06), 0 2px 8px rgba(26, 32, 44, 0.06);
}

.card h2 {
  margin: 0 0 6px;
  font-size: 1.4rem;
}

.price {
  margin: 0 0 20px;
  font-size: 1.9rem;
  font-weight: 800;
  color: var(--text);
}

.price small {
  font-size: 0.9rem;
  font-weight: 500;
  color: var(--muted);
}

.card ul {
  list-style: none;
  margin: 0 0 28px;
  padding: 0;
  flex: 1 1 auto;
}

.card li {
  position: relative;
  padding: 9px 0 9px 30px;
  color: var(--muted);
  border-bottom: 1px solid rgba(203, 213, 224, 0.5);
}

.card li:last-child {
  border-bottom: none;
}

.card li::before {
  content: "✓";
  position: absolute;
  left: 0;
  top: 9px;
  width: 20px;
  height: 20px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  font-size: 0.8rem;
  color: #ffffff;
  background: var(--accent);
  border-radius: 50%;
}

.cta {
  display: block;
  width: 100%;
  min-height: 44px;
  min-width: 44px;
  margin-top: auto;
  text-align: center;
  text-decoration: none;
  font-weight: 700;
  font-size: 1rem;
  color: #ffffff;
  background: var(--accent);
  border: 2px solid transparent;
  border-radius: 10px;


Time is up. Stop thinking and write the final answer now.