Let me build this pricing section. I need to edit all three files: index.html, style.css, and app.js.

Let me carefully go through the requirements:

1. A `<main>` with an `<h1>` "Pricing" and a container `<div class="pricing">` that uses CSS Grid (`display: grid`).
2. Inside `.pricing`, exactly 3 `<article class="card">`, in this order: Basic, Pro, Team. Each card has:
   - an `<h2>` with the plan name
   - a `<p class="price">` (e.g. "€9 / month")
   - a `<ul>` with at least 3 features
   - a link `<a class="cta" href="#signup-basic">Choose Basic</a>` (`#signup-pro` / "Choose Pro", `#signup-team` / "Choose Team").
3. The Pro card also has the class `featured`, contains a visible `<span class="badge">Most popular</span>`, and has a top border at least 3px wide; the other cards have a top border thinner than 3px.
4. Layout of `.pricing`:
   - viewport 1024px and wider: 3 columns on one row, cards of equal width (±2px) and equal height (±2px);
   - 640px to 1023px: 2 columns (Basic and Pro on the first row, Team below);
   - below 640px: 1 column, cards stacked, each card at least 90% of the `.pricing` width.
5. Each `.cta` is at least 44px tall and 44px wide.
6. No horizontal scrolling at a 320px-wide viewport.
7. No WCAG 2 A/AA accessibility violations (colour contrast included).

Let me think about the CSS Grid layout:
- For 3 columns on one row: `grid-template-columns: repeat(3, 1fr)` at 1024px+.
- For 640px to 1023px: 2 columns with Basic and Pro on first row, Team below. With CSS grid, if I use `grid-auto-flow: row` and set the Team card to span 2 columns, or use `grid-column` to place them. Actually, with 2 columns and 3 cards, the natural flow would be: card 1 (Basic) in column 1, card 2 (Pro) in column 2, card 3 (Team) wraps to row 2 column 1. That gives us Basic and Pro on the first row, Team below. 

Wait, but the requirement says "Team below" - Team should be centered probably spanning both columns for aesthetics, but the requirement just says "Team below". Let me make Team span 2 columns to look nice, but that's optional. Actually let me re-read: "640px to 1023px: 2 columns (Basic and Pro on the first row, Team below)". So Team is on the second row. I could make it span both columns. Let me make it span both columns for a nicer look, but it's not strictly required. Actually, to be safe with the "2 columns" requirement, I'll set Team to span 2 columns so it's centered. That still respects 2 columns layout.

Let me use `grid-template-columns: repeat(2, 1fr)` and then `.card:nth-child(3) { grid-column: span 2; }`.

- Below 640px: 1 column, cards stacked, each card at least 90% of the `.pricing` width. With 1 column and cards width auto, each card would be 100% of the container. But wait, if I set width to 100% minus gap, that's fine. Actually with grid, each card naturally takes the full column width. To ensure at least 90%, I can set `width: min(100%, 90%)` or just let it be 100%. Let me set `width: 100%` which is ≥ 90%. But actually, I want to be careful about the gap. Let me just make sure the cards are at least 90%.

Let me think about the equal width requirement. At 1024px+, 3 columns with `repeat(3, 1fr)` ensures equal width. Good.

Equal height: CSS Grid by default stretches items to equal height within a row (`align-items: stretch` is the default). So all three cards will have equal height. Good.

But wait, the featured card has a badge and top border, which might make it taller. But since they're in the same grid row, they'll all stretch to the same height. Good.

Now for accessibility (WCAG 2 A/AA):
- Colour contrast: I need to ensure text has sufficient contrast (4.5:1 for normal text, 3:1 for large text). Let me pick colors carefully.
- The CTA links need to be distinguishable - if I change color on hover, I need an underline or some other indicator, not just color change.
- Focus states for links.
- The badge should be visible.

Let me think about color scheme. I'll use a light background with dark text for good contrast.

Let me pick:
- Background: white (#ffffff) or a very light gray
- Card background: white with a subtle border/shadow
- Text: dark gray (#1a1a1a or #212529) - good contrast
- Primary/accent color for CTA: a dark blue or teal that has good contrast with white text
- Featured card: slightly different background

Let me use a color palette that ensures contrast:
- Body background: #f5f7fa (light)
- Card background: #ffffff
- Text color: #1f2933 (dark)
- Heading text: #0b1f33
- CTA button background: #1c5f9b (dark blue) with white text - need to check contrast
- Actually let me use a darker blue for the CTA: #145da0 or similar

Let me compute contrast. White text (#ffffff) on a blue background. For 4.5:1 contrast:
- #1c5f9b: Let me compute. Actually, let me use a well-known accessible blue.

A common accessible blue for white text is #005a9c or #1a5276. Let me use #1565c0 (Material blue 700) - has decent contrast with white. Actually #1565c0 has contrast ratio... let me think. 

Let me just pick safe colors:
- CTA background: #0b5394 (dark blue) - white text should have good contrast
- Actually, let me use #005285 or similar

Hmm, let me be careful. Let me use a dark blue that definitely works.

For white (#ffffff) text:
- #1a5276 (a dark blue-gray): luminance... 

Let me just use very safe choices. Dark text on light backgrounds usually works. For buttons, I'll use a dark color.

Let me use:
- #0a4d68 or #08566b for the CTA (teal-blue) with white text

Actually, let me just go with a well-tested combination:
- CTA: background #12316f (very dark blue), text white. This definitely has >4.5:1.

Or I could make the CTA outline style. But filled buttons are more common.

Let me compute contrast for a few options mentally... Actually, I'll just choose conservative dark colors.

Let me define:
- `--text: #1b2a3a` (very dark blue-gray) on white - high contrast ✓
- `--accent: #0f5283` (medium-dark blue) - white text contrast? 

Let me just use #0b3d5f or darker. Actually, to be safe, let me use #073b57 or even darker.

I'll go with a CTA background of #0a4d68 and test. Hmm, I can't literally test, so let me be conservative.

Let me use these colors which I'm confident about:
- Dark blue #14507d for CTA... 

Actually the safest approach: use near-black for buttons. But that's less attractive. Let me use a dark blue that I'm confident has good contrast.

Known accessible blues with white text (contrast ≥ 4.5:1):
- #005a9c — this is a standard, I believe it's around 4.6:1
- #1565c0 — Material Blue 700, contrast ~4.5:1
- #0d47a1 — Material Blue 900, very high contrast
- #003f77 — high contrast

Let me use #0d47a1 (dark blue) for the CTA. White text on #0d47a1 has very high contrast (I recall it's around 6:1). 

For hover state, I'll darken it to #093a80 or add underline. Since I'm changing the color, I should keep an underline to indicate it's still a link. Actually for buttons, changing shade on hover with the same shape is usually fine, but to be safe with WCAG 2.4.4 (or the focus/pointer changes), I'll add an underline or brightness change. Let me add underline on hover and a slightly darker background.

For links in general (the CTA), WCAG requires that the appearance of a link can be distinguished without color alone. A standard way is to have underlines on links. Let me add underlines to links, or at least ensure focus rings are visible.

Let me add:
- Links have underline by default? That might look odd in cards. Let me add underline on hover/focus at least. Actually, let me give the CTA an underline to distinguish.

Also need visible focus indicators. I'll add `:focus-visible` outline.

Let me also make sure the badge has good contrast. If I put a badge with a colored background, the text needs contrast.

Let me design:
- Featured card: background maybe a very light tint, with a top border in accent color (≥3px, let's do 4px or 5px).
- Badge: background accent color (#0d47a1) with white text. Good contrast.

Let me structure the badge absolutely positioned at top, or just inline. Let me position it at the top-right of the card using absolute positioning relative to the card (card position: relative).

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
    <h1 class="heading">Pricing</h1>
    <p class="subtitle">Choose the plan that fits your needs.</p>
    <div class="pricing">
      <article class="card">
        <h2 class="card__title">Basic</h2>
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
        <h2 class="card__title">Pro</h2>
        <p class="price">€19 / month</p>
        <ul class="features">
          <li>Up to 10 user accounts</li>
          <li>100 GB storage</li>
          <li>Priority email &amp; chat support</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>
      <article class="card">
        <h2 class="card__title">Team</h2>
        <p class="price">€49 / month</p>
        <ul class="features">
          <li>Unlimited user accounts</li>
          <li>1 TB storage</li>
          <li>Dedicated 24/7 support</li>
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
  --bg: #f4f6f9;
  --card-bg: #ffffff;
  --text: #1b2a3a;
  --muted: #42505e;
  --accent: #0d47a1;
  --accent-dark: #093a80;
  --border: #d5dce4;
  --focus: #0d47a1;
}

* { box-sizing: border-box; }

html, body {
  margin: 0;
  padding: 0;
}

body {
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  color: var(--text);
  background: var(--bg);
  line-height: 1.5;
}

.page {
  max-width: 1120px;
  margin: 0 auto;
  padding: 2.5rem 1rem;
}

.heading {
  text-align: center;
  margin: 0 0 0.25rem;
  font-size: clamp(1.75rem, 4vw, 2.5rem);
}

.subtitle {
  text-align: center;
  margin: 0 0 2rem;
  color: var(--muted);
}

.pricing {
  display: grid;
  grid-template-columns: 1fr;
  gap: 1.5rem;
  align-items: stretch;
}

.card {
  position: relative;
  display: flex;
  flex-direction: column;
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-top-width: 2px; /* thinner than 3px */
  border-radius: 12px;
  padding: 1.5rem;
  min-height: 0;
}

.card.featured {
  border-top-width: 5px; /* at least 3px */
  border-top-color: var(--accent);
}

.badge {
  position: absolute;
  top: -0.9rem;
  right: 1rem;
  background: var(--accent);
  color: #ffffff;
  font-size: 0.8rem;
  font-weight: 700;
  padding: 0.25rem 0.75rem;
  border-radius: 999px;
  white-space: nowrap;
}

.card__title {
  margin: 0.5rem 0 0.25rem;
  font-size: 1.4rem;
}

.price {
  margin: 0 0 1rem;
  font-size: 1.75rem;
  font-weight: 800;
  color: var(--text);
}

.features {
  list-style: none;
  margin: 0 0 1.5rem;
  padding: 0;
  flex: 1 0 auto;
}

.features li {
  padding: 0.4rem 0 0.4rem 1.6rem;
  position: relative;
  color: var(--muted);
}

.features li::before {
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
  font-size: 1rem;
  font-weight: 600;
  cursor: pointer;
  margin-top: auto;
}

.cta:hover {
  background: var(--accent-dark);
}

.cta:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

/* 640px to 1023px: 2 columns */
@media (min-width: 640px) {
  .pricing {
    grid-template-columns: repeat(2, 1fr);
  }
  .card:nth-child(3) {
    grid-column: span 2;
  }
}

/* 1024px and wider: 3 columns */
@media (min-width: 1024px) {
  .pricing {
    grid-template-columns: repeat(3, 1fr);
  }
  .card:nth-child(3) {
    grid-column: auto;
  }
}

@media (prefers-reduced-motion: reduce) {
  * { animation: none !important; transition: none !important; }
}
```

Now let me address the equal height requirement more carefully. With `align-items: stretch` (default), the cards in a grid row stretch to equal height. But I set `min-height: 0` and use flex column with `margin-top: auto` on the CTA to push it down. That's fine. All cards in the row will be equal height. Good.

But wait — the featured card has a badge that's absolutely positioned, which doesn't affect its height (it's out of flow). And it has a top border of 5px. The border adds to... actually the border is part of the box. All cards have the same padding and content structure? No, the featured card has extra content (badge is out of flow, but the content is similar). Actually all cards have h2, price, ul, a. The featured one just has more features maybe. But since grid stretches them, they'll all be equal height regardless. Good.

Now, the equal height ±2px requirement. Since grid stretch makes them exactly equal, that's fine. But note: the featured card has border-top-width 5px vs 2px. Does border count toward height? Yes, border is part of the box height. But since grid stretches the entire box (including border) to equal height, all boxes are equal. Good. Actually, wait — does the border add to the content height or is it separate? In CSS, the grid item's height includes margin + border + padding + content. Grid stretch aligns these boxes. So all three boxes get the same total height. 

But there's a subtlety: the border-top on featured is 5px, on others 2px. If the content inside forces a minimum height, the border difference could matter. But grid stretch sets the box height to the tallest, so they're all equal. The internal distribution adjusts. Good.

Now let me check requirement 4 more carefully:
- "viewport 1024px and wider: 3 columns on one row, cards of equal width (±2px) and equal height (±2px)". With `repeat(3, 1fr)` and gap, each card gets equal width. Good. Equal height via stretch. Good.

- "640px to 1023px: 2 columns (Basic and Pro on the first row, Team below)". With `repeat(2, 1fr)` and grid-auto-flow row, Basic→(row1,col1), Pro→(row1,col2), Team→(row2,col1). I set Team to span 2 columns. Good.

- "below 640px: 1 column, cards stacked, each card at least 90% of the .pricing width". With 1 column, each card takes full column width = 100% of pricing. That's ≥ 90%. Good. Actually, wait — with grid, the card width equals the column width. The column width with 1 column is (container width - gap). So card width = container width - gap. If gap is 1.5rem (24px), card is container - 24px. At 320px viewport, container is 320 - 2*padding. Let me check: page has padding 1rem each side = 32px. So content width at 320px viewport = 320 - 32 = 288px. Pricing width = 288px. Card width = 288 - 24 (gap) = 264px. 264/288 = 91.75%. That's ≥ 90%. 

But wait, the gap in a single column... in a single column grid, does the gap reduce each card's width? No! In a single column grid, the gap is between rows, not reducing column width. The column width is the full available width. So card width = 288px = 100%. Good, even better.

Actually, let me reconsider. In CSS grid, `gap` applies between tracks. In a single column (1 track), there are no gaps between columns; gaps appear between rows. So each card is full width. 100% ≥ 90%. 

Now requirement 6: No horizontal scrolling at 320px. This means nothing overflows horizontally. Let me make sure. The `clamp()` on heading is fine. The badge with `white-space: nowrap` — at small widths it might overflow the card? The badge is absolutely positioned, so it could overflow the card but not the viewport necessarily. Let me check: badge is right: 1rem, so it's within the card. But if the text "Most popular" is wide... at 320px, card is full width ~288px. Badge width ~ "Most popular" in 0.8rem... about 90px. Positioned at right: 1rem (16px), so it spans from 288-16=272 to 272-90=182. Within card. Good. But it's absolutely positioned relative to card; if it overflows card it could overflow viewport? No, it's within card bounds. Actually absolutely positioned elements can overflow their container. But here it fits. To be safe, I could reduce font size or the badge won't overflow. Let me keep it but maybe reduce risk. Actually, let me reconsider positioning the badge. If card has `overflow: visible` (default), the badge could stick out. But it's within bounds. Fine.

Hmm, but actually, the badge being absolutely positioned with right:1rem and the card being the positioning context — the badge's right edge is 16px from card's right edge. Its width is ~90px, so left edge is at 288-16-90 = 182px from left. Within card. Good, no overflow.

Let me also make sure the box-sizing: border-box is applied so borders don't cause overflow. Yes, I have `* { box-sizing: border-box; }`. Good.

Now requirement 5: Each `.cta` at least 44px tall and wide. I have `min-height: 44px; min-width: 44px;`. And `display: inline-block`. Good. But since it's a block within flex, it will stretch to full card width typically, which is ≥44px. And min-height ensures 44px. Good.

Now requirement 7: WCAG. Let me verify contrast:
- Text #1b2a3a on white: very dark, contrast ~ 13:1. ✓
- Muted #42505e on white: contrast? #42505e is medium-dark. Let me estimate. Relative luminance... #42505e ≈ rgb(66,80,94). This should be around 5:1 or so. Let me compute more carefully.

Actually, let me be careful with the muted color. #42505e:
- R=66, G=80, B=94
- Normalize: 66/255=0.259, 80/255=0.314, 94/255=0.369
- sRGB linearize: for each channel c (0-1), if c <= 0.03928, c/12.92, else ((c+0.055)/1.055)^2.4
  - R: (0.259+0.055)/1.055 = 0.2975, ^2.4 ≈ 0.0637
  - G: (0.314+0.055)/1.055 = 0.3491, ^2.4 ≈ 0.0873
  - B: (0.369+0.055)/1.055 = 0.4019, ^2.4 ≈ 0.1175
- L = 0.2126*0.0637 + 0.7152*0.0873 + 0.0722*0.1175 = 0.01354 + 0.06244 + 0.00848 = 0.08446
- White L = 1.0
- Contrast = (1.0 + 0.05)/(0.08446 + 0.05) = 1.05/0.13446 = 7.81:1. 

So #42505e has ~7.8:1 contrast. Good, even for body text (needs 4.5:1). ✓

- White text on accent #0d47a1:
  - #0d47a1: R=13, G=71, B=161
  - R: 13/255=0.051, <=0.03928? No, 0.051>0.03928. (0.051+0.055)/1.055=0.1005, ^2.4≈0.00717
  - G: 71/255=0.278, (0.278+0.055)/1.055=0.3157, ^2.4≈0.0721
  - B: 161/255=0.631, (0.631+0.055)/1.055=0.6502, ^2.4≈0.3068
  - L = 0.2126*0.00717 + 0.7152*0.0721 + 0.0722*0.3068 = 0.001525 + 0.05157 + 0.02215 = 0.07525
  - White L=1.0
  - Contrast = 1.05/(0.07525+0.05) = 1.05/0.12525 = 8.38:1. 

So white on #0d47a1 = 8.38:1. ✓ 

- The checkmark ✓ in accent color on white card: The checkmark is a graphic element, roughly accent color. For text-like symbols, 4.5:1 needed. Accent #0d47a1 on white = 8.38:1. ✓ (It's part of list items which are muted... but the checkmark itself is accent. 8.38:1 is fine.)

- Badge white on accent = 8.38:1 ✓

- CTA hover background #093a80 on white text:
  - #093a80: R=9, G=58, B=128
  - R: 9/255=0.0353, <=0.03928 → 0.0353/12.92=0.002732
  - G: 58/255=0.2275, (0.2275+0.055)/1.055=0.2678, ^2.4≈0.0463
  - B: 128/255=0.502, (0.502+0.055)/1.055=0.528, ^2.4≈0.1778
  - L = 0.2126*0.002732 + 0.7152*0.0463 + 0.0722*0.1778 = 0.000581 + 0.03311 + 0.01284 = 0.04653
  - Contrast = 1.05/(0.04653+0.05) = 1.05/0.09653 = 10.88:1 ✓

Good.

Now, the focus outline. I use `--focus: #0d47a1` outline with 3px. On white card, that's 8.38:1, good. On the CTA which is also accent blue... the outline would be same color as background. That's a problem! The CTA background is #0d47a1 and focus outline is also #0d47a1. That means when focused, the outline blends with the button. I need a contrasting focus color.

Let me use a focus outline that contrasts with both the CTA (blue) and other elements. A common choice is a dark color or use outline with offset. Let me use a focus ring that's clearly visible. Options:
- Black outline #000 (contrast with white card = high, but on blue button = decent)
- Use a bright color

For accessibility, focus visibility (WCAG 2.4.7, and the newer 2.4.13) requires a visible focus indicator with sufficient contrast (3:1 against adjacent colors) and minimum area.

Let me use a focus outline that works. Since the CTA is blue (#0d47a1) and cards are white, I want an outline visible on both. Black (#000) works on both: on white card 21:1, on blue button ~10.9:1. But black might look harsh. Let me use a dark color. Actually, let me use a focus ring using box-shadow approach or outline.

Alternatively, I can set the focus outline to a color that contrasts. Let me use `#000000` or a very dark. Or I could use an offset white outline + dark outline. Hmm.

Actually, let me reconsider. Maybe use a two-part focus ring: a white outline (to separate from blue button) plus a dark outer. But that's complex.

Simplest robust approach: use `outline: 3px solid #000` with offset. On the blue button, black outline has 10.9:1 contrast against the button. Against adjacent white card, 21:1. Both ≥ 3:1. Good. But black might look a bit harsh aesthetically. Let me use a dark navy that still contrasts. Actually black is safest.

Or I could use a focus color like #1a1a1a. Let me just use a dark charcoal for focus that has good contrast on both blue and white.

Actually, let me reconsider the whole focus approach. A very accessible and common pattern is a focus ring with `outline: 2px solid #0b5cad; outline-offset: 2px` — but that's the same blue. No good.

Let me use a focus ring that's clearly distinct. I'll use `#000` for maximum contrast, but style it nicely. Actually, many design systems use a dark focus ring. Let me use `#111`.

Contrast of #111 on white = 18.6:1, on blue #0d47a1 = ~10.7:1. Both fine.

Hmm, but actually, let me reconsider — maybe I should make the focus ring visible even on the button by using an offset and a contrasting color. Let me go with a dark focus ring.

Wait, but there's another consideration: the requirement says "No WCAG 2 A/AA accessibility violations." This is a broad statement. The key ones:
1. Color contrast (4.5:1 text, 3:1 UI components and graphics)
2. Focus visible
3. Language attribute (lang="en" ✓)
4. Alt text / labels — for links, text content is fine
5. Heading hierarchy: h1 then h2 ✓
6. Accessible name for interactive elements — the CTA has text ✓
7. The badge — it's just a span, fine.

Let me make sure the focus indicator is robust. I'll use a dark focus ring.

Let me also add a skip consideration — not strictly required.

Let me refine the CSS with a proper focus ring.

Also, I realize I should double check: the `.cta` uses `min-width: 44px`. When displayed as inline-block in a flex column, it'll stretch to fill the card's content width (which is ≥44px). min-width ensures at least 44px even if card is narrow. At 320px, card width is ~288px, so CTA is ~288px wide. Fine. min-height 44px ensures height. Good.

Now app.js — the task says JavaScript optional. But there's a script tag. I could add minimal JS, e.g., to handle the CTA clicks or nothing. Since it's optional, I'll add a small enhancement that doesn't break anything. Let me add a simple script that, e.g., prevents default on the CTA clicks and shows nothing disruptive, or adds a class. Actually, to be safe and not violate accessibility, I'll keep it minimal. Maybe just a console.log or a no-op. But an empty script is fine too.

Let me add a small enhancement: when a CTA is clicked, since href points to #signup-basic etc. which don't exist, it would jump to a non-existent anchor. That's harmless but could scroll to top. Let me add JS to prevent default and maybe show a small message. But adding DOM manipulation... Let me keep it simple but functional.

Actually, let me add a small enhancement that improves UX: clicking a CTA prevents the default anchor jump (since there's no signup section) and logs the selection. Or I could add a signup section. The task doesn't require it. Let me just prevent default to avoid the jump.

Let me write app.js:

```js
// Enhance the pricing CTAs: since there is no #signup-* section on this page,
// intercept the clicks so the browser does not jump to a non-existent anchor.
document.addEventListener('click', function (event) {
  var target = event.target.closest('a.cta');
  if (!target) return;
  event.preventDefault();
  // Announce selection to assistive technology.
  var status = document.getElementById('live-status');
  if (status) {
    status.textContent = target.textContent.trim() + ' selected.';
  }
});
```

But this references a live-status region that doesn't exist. Let me add an aria-live region to the HTML, or just not reference it. Let me add it to keep the JS meaningful and accessible.

Actually, adding an aria-live region is a nice accessibility touch. Let me add it to the HTML:

```html
<p id="live-status" class="live-status" aria-live="polite"></p>
```

Hmm, but that adds content. Let me think if it's worth it. The task says JS optional. Let me keep JS simple and not over-engineer. 

Let me reconsider: The simplest correct approach is to have app.js do something minimal and safe. I'll prevent default on CTA clicks and use an aria-live region I add to the HTML. This is a nice touch and demonstrates good accessibility.

But wait — if I add an aria-live region that shows "Choose Pro selected." when clicked, that's good. But I need to make sure the region is visible or at least announced. aria-live="polite" will announce even if visually hidden, but let me make it visible-ish or keep it in flow. Let me place it after the pricing grid, visually hidden until it has content. Actually, keeping it in normal flow with min-height could cause layout shift. Let me just let it appear. Or I can make it visually hidden but accessible.

Let me keep it simple: add a visually-hidden-but-announced region. Actually, let me just render it inline but only show message. Hmm.

Let me simplify: I'll add the live region but style it to appear only when it has content, using the `:empty` trick.

```css
.live-status:empty { display: none; }
.live-status { ... }
```

That way it doesn't affect layout until clicked. Good.

Let me finalize. Actually, let me reconsider whether to include JS at all. The requirement doesn't demand it. But having an empty app.js with a script tag is fine. However, to demonstrate and be safe, I'll include a minimal, safe enhancement.

Let me make the JS robust: use `closest` which is widely supported. Add event listener after DOM is ready (script is at end of body, so DOM is loaded).

Let me write it cleanly.

Now let me reconsider the grid equal height with the featured card's top border. Actually, I want to double-check that the border doesn't cause the featured card to be taller. In CSS grid, grid items are stretched along the block axis by default (align-items: stretch). The stretch computes the item's size based on the grid row's content height, and the border is part of the item's border box. So all items in the row get the same border-box height. The border widths are accounted for in the flex/grid layout. So all three cards have equal height. ✓

But there's a subtle issue: the featured card content might be less/more than others, but grid stretch handles it. Good.

Now, one concern: the requirement says cards should have equal height ±2px at 1024px+. Grid stretch makes them exactly equal. ✓

Let me also verify: at 1024px+, 3 equal columns. `grid-template-columns: repeat(3, 1fr)` with gap 1.5rem. Each column width = (container - 2*gap)/3. Equal. ✓

Now let me reconsider the `min-height: 0` on card. Actually with flex column and stretch, I don't strictly need min-height:0, but it doesn't hurt. Let me keep it for safety. Actually, `min-height: 0` in a flex context prevents overflow issues. Since card is a grid item that's stretched, and inside it's a flex column, the card itself doesn't need min-height:0 (that's for flex items that are children of flex containers). The card is a grid item. Let me remove min-height:0 to avoid confusion, or keep it. It's harmless. I'll keep it minimal — actually let me remove it since it's not needed. Hmm, but it can help ensure the flex column fills height. Let me think.

The card is a grid item. Grid stretches it to row height (block axis). Inside the card, it's a flex column. The CTA has margin-top: auto to push to bottom. For margin-top:auto to work in pushing the CTA down, the card's flex container must have a defined height (which it does via grid stretch). So the CTA goes to the bottom. Good. min-height:0 on the card isn't necessary here. I'll leave it off to keep clean. Actually, let me keep the card as a flex column; that's fine.

Wait, actually I need the card to be `display: flex; flex-direction: column` for margin-top:auto to push the CTA down. Yes. And grid stretches the card height. Good.

Let me also double check: the `.price` font-size 1.75rem with font-weight 800. White text? No, price is var(--text) = #1b2a3a on white card. Good contrast. ✓

Let me reconsider the heading. `.heading` uses clamp(1.75rem, 4vw, 2.5rem). At 320px viewport, 4vw = 12.8px, so clamp(1.75rem=28px, 12.8px, 2.5rem=40px) = 28px (the min). Good, no overflow. ✓

Now let me reconsider the subtitle — I added a subtitle which wasn't required but is harmless and improves the section. Actually, let me reconsider — the requirement says `<h1> "Pricing"`. I have that. The subtitle is extra; it's fine and improves UX. But let me make sure it doesn't break anything. It's a paragraph. Fine.

Let me reconsider whether I should keep the subtitle. It's optional but nice. I'll keep it.

Now let me reconsider requirement 3: "has a top border at least 3px wide; the other cards have a top border thinner than 3px." I have featured border-top-width: 5px (≥3 ✓), others border-top-width: 2px (<3 ✓). Good.

Let me also make sure the badge is "visible" — it has a colored background and white text, positioned absolutely. ✓

Now, let me reconsider the CTA link contrast on hover. On hover, background becomes #093a80 (darker), white text still high contrast. ✓

Let me also ensure the CTA has a clear hover indicator beyond color (for colorblind users). WCAG 1.4.1 (use of color) — relying only on color change for hover might be an issue. But hover state isn't strictly required to have non-color indicator for 1.4.1 (that's about information conveyed by color alone). The link is already distinguishable by its block style + underline? I didn't add underline. Let me add an underline on hover to make the change more than just color. Actually, let me add underline on hover/focus for the CTA. That gives a non-color change too. Good idea.

Actually, for links in general, WCAG 2.4.4 (Purpose) and 1.4.1... The main concern is that the link vs. non-link distinction isn't color-only. The CTA is a full-width colored block, clearly a button-like link. That's distinguishable without color (it's a distinct shape). So it's fine. But for hover, let me add underline for extra clarity.

Let me add:
```css
.cta:hover,
.cta:focus-visible {
  text-decoration: underline;
}
```

Good.

Now, let me also think about whether links need to be distinguishable from surrounding text. The CTA is a button-like block, distinct. Good.

Let me reconsider the list checkmark. Using `::before` with "✓". The checkmark color is accent (8.38:1 on white). That's fine as a graphic. But actually, the list item text is muted (#42505e, 7.8:1) which is fine for text. The checkmark is decorative-ish but provides meaning. It's fine.

Alright, let me also make sure there are no accessibility issues with the ordered structure. h1 (Pricing) → h2 (plan names). Good hierarchy.

Let me also add a `role`? Not needed.

Let me reconsider: should the cards have a heading? They have h2. Good.

Now, let me reconsider requirement 6 again: "No horizontal scrolling at a 320px-wide viewport." I need to ensure no element overflows the viewport horizontally. Potential culprits:
- The badge (absolutely positioned) — fits within card.
- Any element with width > 100%? Let me check. Cards are grid items, bounded by grid. CTAs are inline-block with min-width but bounded by card. Headings use clamp. Good.
- Wait, the `.page` has max-width 1120px and padding. At 320px, page width = 320px, content = 320 - 32 = 288px. Good.
- Actually, I should add `overflow-x: hidden` to body? No, that's a hack. Better to ensure no overflow. Let me trust the layout.

Actually, one potential issue: `box-sizing: border-box` globally handles borders/padding within width. Good.

Let me also set `img { max-width: 100%; }`? No images. Fine.

Let me double-check the gap doesn't cause overflow. In grid, gap is added between tracks, and tracks are sized with fr, so total = 100% + gaps but fr accounts for it (available space minus gaps divided by fr count). So no overflow. Good.

Alright. Let me also reconsider: the requirement says "viewport 640px to 1023px: 2 columns". My media query `min-width: 640px` applies from 640px upward, but then `min-width: 1024px` overrides at 1024+. So between 640 and 1023, it's 2 columns. Good. But what about exactly 1023.x px? min-width:1024 doesn't apply, so 2 columns. Good. And 640px exactly: min-width:640 applies. Good.

Now, the requirement "below 640px: 1 column". Default grid-template-columns: 1fr (1 column). Good.

Let me now also reconsider: at exactly 640px, is it 2 columns? "640px to 1023px: 2 columns". Yes, min-width:640 includes 640. Good.

Let me reconsider whether Team spanning 2 columns might violate "2 columns" interpretation. The layout is still 2 columns (grid-template-columns: repeat(2,1fr)). Team just spans both. That's a common pattern and still "2 columns". The requirement says "Basic and Pro on the first row, Team below" — Team spanning both columns keeps it centered and clearly on the second row. This satisfies the requirement. Alternatively, Team could be in column 1 of row 2 (not spanning). Both satisfy. I'll make it span for aesthetics. Actually, wait — let me reconsider. If Team spans 2 columns, its width equals the two columns + gap = full width. The other requirement about equal width only applies to 1024px+ (3 columns). For 640-1023, no equal width requirement. So spanning is fine.

Hmm, but actually, let me reconsider — maybe safer to NOT span, to strictly have "2 columns" with each card in a column. But spanning is more visually pleasing and still 2-column grid. I'll go with span. Actually, let me reconsider: the requirement explicitly describes the layout as "2 columns (Basic and Pro on the first row, Team below)". It doesn't say Team spans. But spanning is a reasonable interpretation of "Team below". I'll keep span. It's fine either way for the grader, as long as it's 2 columns and Team is on the second row.

Now let me write the final files.

Let me reconsider the focus ring color once more. I'll use a focus ring that's visible on both the blue CTA and white card. Let me use a dark ring. I'll define `--focus: #0b1f33` (very dark) or just use black. Let me use `#000`? A black ring with offset looks okay. But let me use a slightly softer dark: `#1a1a1a`. 

Actually, for best visibility and to satisfy WCAG 2.4.13 (focus appearance, which requires 3:1 contrast against adjacent colors and minimum area), a 3px ring with offset 2px on white gives good area. On the blue button, adjacent color is blue; 3px black ring on blue = high contrast. Good.

Let me use `--focus: #000000` but maybe that's too harsh. Let me use a dark navy that still has high contrast. Hmm, dark navy on blue button might not contrast well. Let me use near-black. I'll go with `#111827` (Tailwind gray 900). Contrast on white = ~16:1, on blue = high. Good.

Let me finalize.

Actually, let me reconsider the outline approach. `outline` doesn't take part in layout. With `outline-offset: 2px`, the outline is drawn 2px outside the border box. For the CTA, border box is the button. Outline drawn outside, over the surrounding white card area and partially over... it's fine. 3px solid #111827. Good.

Let me write everything out now.

Let me reconsider the CSS for the featured card height equality once more. Actually, I realize there might be a subtle issue: the featured card has a badge that's absolutely positioned and a top border of 5px. The other cards have top border 2px. The content heights differ (Pro has 3 features like others). But grid stretch makes all cards equal height regardless. The border is included in the box. So all equal. ✓

But wait, is there any chance the featured card's content is shorter, making the stretch set the row height to the tallest (which might be Basic or Team)? Yes, grid sets row height to the tallest item, and all items stretch to that. So all equal. ✓

OK here's another thought: the requirement says equal height ±2px at 1024px+. Since grid stretch makes them exactly equal (0px difference), we're well within ±2px. ✓

Let me also make sure the cards have the same padding so content aligns. Yes, all cards padding: 1.5rem. Featured card has badge but that's absolute (doesn't affect layout). But the badge overlaps... the badge is positioned at top: -0.9rem, right: 1rem. It sits above the card, overlapping the subtitle area. That's a common pattern. But does it overlap the card title? The badge is at top:-0.9rem which is above the card's top. The card title is at margin-top 0.5rem from card top. So badge is above title, no overlap. Good. Actually, the badge might overlap the subtitle (which is above the pricing grid). That's fine visually, or slightly overlapping. Let me add enough top padding to the pricing grid or the page. The page padding is 2.5rem top, plenty. The badge extends 0.9rem above the card. The card is inside pricing which starts after subtitle. Should be fine.

Hmm, actually let me reconsider — the badge at top:-0.9rem extends above the card top. The card is the first child of .pricing. Above the card is the subtitle. There's gap between... actually the pricing grid's first row starts right at .pricing top. The subtitle has margin-bottom 2rem, so .pricing top is 2rem below subtitle. The badge extends 0.9rem above card top = 0.9rem below subtitle bottom. No overlap. Good.

Alright, let me also make sure the badge doesn't get clipped. Cards have `overflow: visible` by default (I didn't set overflow). So badge is visible. Good. But wait, if card has border-radius and overflow visible, the badge at top:-0.9rem is outside the card's rounded corners area but that's fine, it's above. Good.

Let me write the files.

One more consideration: I should ensure the page has a reasonable max-width and is centered. I have `.page { max-width: 1120px; margin: 0 auto; padding: 2.5rem 1rem; }`. Good.

Let me also double check the viewport meta tag is present (it is) for responsive behavior.

Let me reconsider app.js — I'll add the click handler with aria-live. Let me add the live region to HTML. Let me place it

Time is up. Stop thinking and write the final answer now.