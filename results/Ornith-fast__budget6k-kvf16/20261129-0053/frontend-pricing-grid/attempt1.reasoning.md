Let me build this responsive pricing section. I need to edit all three files: index.html, style.css, and app.js.

Let me think through the requirements carefully:

1. A `<main>` with an `<h1>` "Pricing" and a container `<div class="pricing">` that uses CSS Grid (`display: grid`).

2. Inside `.pricing`, exactly 3 `<article class="card">`, in order: Basic, Pro, Team. Each card has:
   - an `<h2>` with the plan name
   - a `<p class="price">` (e.g. "€9 / month")
   - a `<ul>` with at least 3 features
   - a link `<a class="cta" href="#signup-basic">Choose Basic</a>` (#signup-pro / "Choose Pro", #signup-team / "Choose Team")

3. The Pro card also has class `featured`, contains a visible `<span class="badge">Most popular</span>`, and has a top border at least 3px wide; the other cards have a top border thinner than 3px.

4. Layout of `.pricing`:
   - viewport 1024px and wider: 3 columns on one row, cards of equal width (±2px) and equal height (±2px)
   - 640px to 1023px: 2 columns (Basic and Pro on the first row, Team below)
   - below 640px: 1 column, cards stacked, each card at least 90% of the `.pricing` width

5. Each `.cta` is at least 44px tall and 44px wide.

6. No horizontal scrolling at a 320px-wide viewport.

7. No WCAG 2 A/AA accessibility violations (colour contrast included).

Let me think about the CSS Grid layout.

For the 2-column layout with Basic and Pro on the first row and Team below, I can use explicit grid placement or just let them flow. With 3 items and 2 columns:
- Item 1 (Basic) → column 1, row 1
- Item 2 (Pro) → column 2, row 1
- Item 3 (Team) → column 1, row 2

That works naturally with `grid-auto-flow: row` and 2 columns. Actually with 2 columns and auto-placement, item 3 would go to row 2 column 1. 

For equal width and height in the 3-column layout, I need to make sure all cards have equal height. With CSS Grid, by default all cells in a row have equal height if I set `align-items: stretch` (which is default). But each card needs `min-height: 100%`? No, grid items stretch to fill the row height by default. So all three cards would be equal height automatically if they're in the same row. Good.

Wait, but the requirement says "cards of equal width (±2px) and equal height (±2px)". With grid, if all three are in one row, they'll have equal height automatically. And equal width with `grid-template-columns: repeat(3, 1fr)`. 

Let me use `grid-template-columns: repeat(3, minmax(0, 1fr))` to prevent overflow.

For accessibility, I need good color contrast. Let me pick colors carefully.

Let me design:
- Background: white or light
- Cards: white with border/shadow
- Featured card: slightly different background
- Text: dark enough for contrast
- CTA buttons: dark background with light text, or light text on dark

For WCAG AA, normal text needs 4.5:1 contrast ratio, large text (18pt+ or 14pt bold) needs 3:1.

Let me use:
- Text color: #1a1a1a (very dark, ~15:1 on white) - safe
- Price text: #111 - safe
- CTA button: background #1f2937 (dark gray/navy), text white - good contrast
- Badge: needs to be visible. Let me use a background that contrasts with text.

Let me think about the featured card. It should stand out. Maybe a different background color. Let me use a light tint background like #f8fafc or a subtle accent.

Actually, let me be careful about contrast. Let me use:

Colors:
- Body background: #f3f4f6 (light gray)
- Card background: #ffffff
- Card border: #d1d5db
- Heading text: #111827 (near black, great contrast on white)
- Price text: #111827
- Feature text: #374151 (dark gray, ~10:1 on white, good)
- CTA button: background #111827, text white → great contrast
- Featured card: could have a top border accent color. Let me use a distinct color like #2563eb (blue) for the border. Blue #2563eb on white... but border is just a border, contrast applies to the border itself. The badge "Most popular" - let me make it a solid background.

Let me make the badge: background #111827, text white. Or a colored badge. Let me do background #2563eb (blue) with white text. Blue #2563eb has luminance... let me check. #2563eb → rgb(37, 99, 235). White text on this: contrast ratio is about 3.5:1 for the blue. That might not be enough for normal text but badge could be large text. Actually 3.5:1 is fine for large text (≥18pt or 14pt bold). Let me make the badge text large/bold to be safe, or use a darker blue.

Actually, let me use a darker blue for the badge to be safe: #1d4ed8 or even #1e3a8a. Let me compute contrast for #1d4ed8 (rgb(29, 78, 216)) on white:
- Luminance of #1d4ed8... this is getting complex. Let me just use a very dark color for the badge: #111827 with white text, which is guaranteed high contrast. But then it's not very "poppy". 

Hmm, but the badge needs to be "visible". Let me make it a distinct color. Let me use background #2563eb and white text but make the text bold and reasonably sized. Actually for safety with AA, let me reconsider.

Let me compute contrast ratio for white (#ffffff) on #2563eb:
- #2563eb: R=37, G=99, B=235
- Convert to sRGB normalized: 
  - R: 37/255 = 0.1451
  - G: 99/255 = 0.3882
  - B: 235/255 = 0.9216
- Linearize (each channel > 0.03928, so ((c+0.055)/1.055)^2.4):
  - R: ((0.1451+0.055)/1.055)^2.4 = (0.1905/1.055)^2.4 = (0.1806)^2.4
    - ln(0.1806) = -1.711, ×2.4 = -4.106, e^-4.106 = 0.01647
  - G: ((0.3882+0.055)/1.055)^2.4 = (0.4432/1.055)^2.4 = (0.4201)^2.4
    - ln(0.4201) = -0.8673, ×2.4 = -2.082, e^-2.082 = 0.1247
  - B: ((0.9216+0.055)/1.055)^2.4 = (0.9766/1.055)^2.4 = (0.9257)^2.4
    - ln(0.9257) = -0.07724, ×2.4 = -0.1854, e^-0.1854 = 0.8308
- Relative luminance L = 0.2126×R + 0.7152×G + 0.0722×B
  - = 0.2126×0.01647 + 0.7152×0.1247 + 0.0722×0.8308
  - = 0.003502 + 0.08919 + 0.05999
  - = 0.1527
- White luminance = 1.0
- Contrast = (1.0 + 0.05) / (0.1527 + 0.05) = 1.05 / 0.2027 = 5.18

So white on #2563eb is about 5.18:1. That passes AA for normal text! Great. So I can use #2563eb badge with white text.

Actually wait, let me double check my calculation. The blue #2563eb is a medium blue. White text on it ~5:1. That's fine for AA normal text.

For the CTA buttons, let me use #111827 (near black) with white text — that's ~17:1, definitely passes.

Actually, for a nicer design, maybe the featured card's CTA is a different color. But let me keep it simple and accessible. Let me use the same dark CTA for all, or make featured one blue.

Let me make:
- Basic & Team CTA: border style (outline) with dark text, or filled dark
- Pro CTA: filled blue #2563eb

Let me think about the outline CTA. If it's a border with text color #111827 on white, that's fine contrast.

Let me design the CTA as a block-level button-like link.

Now, let me also think about the "at least 44px tall and 44px wide" requirement. I'll set min-height: 44px and min-width: 44px, and display block with text-align center. Width will be at least the container width (100%), so it'll be wider than 44px. Height min 44px.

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
    <h1 class="title">Pricing</h1>
    <div class="pricing">
      <article class="card">
        <h2 class="plan">Basic</h2>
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
        <h2 class="plan">Pro</h2>
        <p class="price">€19 / month</p>
        <ul class="features">
          <li>Unlimited projects</li>
          <li>100 GB storage</li>
          <li>Priority support</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>
      <article class="card">
        <h2 class="plan">Team</h2>
        <p class="price">€49 / month</p>
        <ul class="features">
          <li>Everything in Pro</li>
          <li>Team collaboration</li>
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

Wait, I need to double check the badge placement. The badge is inside the Pro card. It should be visible. Let me place it at the top of the card.

Now for the CSS. Let me structure it.

```css
:root {
  --bg: #f3f4f6;
  --card-bg: #ffffff;
  --border: #d1d5db;
  --text: #111827;
  --text-muted: #374151;
  --accent: #2563eb;
  --accent-dark: #1d4ed8;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  line-height: 1.5;
}

.page {
  max-width: 1080px;
  margin: 0 auto;
  padding: 2rem 1rem;
}

.title {
  text-align: center;
  margin-bottom: 2rem;
  font-size: clamp(1.75rem, 4vw, 2.5rem);
}

.pricing {
  display: grid;
  gap: 1.5rem;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  align-items: stretch;
}

.card {
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-radius: 12px;
  padding: 1.5rem;
  display: flex;
  flex-direction: column;
  /* top border set below */
}

.card {
  border-top-width: 4px;  /* wait, need featured > 3px, others < 3px */
}
```

Hmm, let me reconsider the top border. Requirement 3: "has a top border at least 3px wide; the other cards have a top border thinner than 3px."

So featured card top border ≥ 3px, others < 3px. Let me set:
- Default card: `border-top: 1px solid var(--border)` (1px < 3px ✓)
- Featured: `border-top: 4px solid var(--accent)` (4px ≥ 3px ✓)

But wait, I have `border: 1px solid var(--border)` on all cards. For featured I need to override the top border. Let me do:

```css
.card {
  border: 1px solid var(--border);
  border-top-width: 1px;
}

.card.featured {
  border-top: 4px solid var(--accent);
}
```

That works. Featured has 4px top border (≥3), others have 1px (<3).

Now the layout breakpoints:

```css
@media (max-width: 1023px) and (min-width: 640px) {
  .pricing {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

@media (max-width: 639px) {
  .pricing {
    grid-template-columns: 1fr;
  }
  .card {
    width: 100%;  /* at least 90% of pricing width */
  }
}
```

Wait, for the 2-column layout, I need Basic and Pro on the first row and Team below. With 2 columns and 3 items flowing in order:
- Basic → row 1, col 1
- Pro → row 1, col 2
- Team → row 2, col 1

Yes, that's the natural flow. Good.

For 1-column layout, each card should be at least 90% of the .pricing width. With `grid-template-columns: 1fr`, each card takes 100% minus gaps. Actually with 1 column, the card fills the column which is ~100% of pricing width (minus padding). So that's ≥90%. Good. But to be safe, I can set `.card { width: 100% }` but grid items already stretch. Actually with grid, items stretch to fill the track. So they'll be 100% of the column width. Good.

Hmm, but wait — "each card at least 90% of the .pricing width". The .pricing has padding? No, .pricing itself doesn't have padding, the .page does. The card inside .pricing with 1 column grid-template-columns: 1fr would be 100% of .pricing's content width. Good.

Actually, let me reconsider. The requirement says "each card at least 90% of the .pricing width". A single 1fr column gives 100% of the pricing inner width. That satisfies ≥90%. Good.

For equal height in 3-column: grid align-items: stretch (default) makes all cards in a row equal height. Since all 3 are in row 1, they're equal height. Good. Equal width with repeat(3, minmax(0,1fr)). Good.

Now let me handle the CTA:

```css
.cta {
  margin-top: auto;
  display: inline-block;
  min-height: 44px;
  min-width: 44px;
  text-align: center;
  padding: 0.75rem 1.25rem;
  border-radius: 8px;
  text-decoration: none;
  font-weight: 600;
}

.card .cta {
  background: transparent;
  color: var(--text);
  border: 2px solid var(--text);
}

.card.featured .cta {
  background: var(--accent);
  color: #ffffff;
  border-color: var(--accent);
}
```

Wait, the outline CTA has border 2px solid var(--text) with color var(--text). The text contrast against white card: #111827 on white = ~16:1. Good. The border is 2px, that's fine.

Featured CTA: background #2563eb, white text = 5.18:1. Good.

Hmm, but min-width: 44px and display inline-block with width 100%? Let me make the CTA full width. Let me set `width: 100%` so it spans the card. Actually inline-block with width:100% works. Or make it display block. Let me use:

```css
.cta {
  display: block;
  min-height: 44px;
  min-width: 44px;
  ...
}
```

With display block, it takes full width of the card's content area. min-width: 44px is redundant but harmless. min-height: 44px ensures height.

Actually, let me reconsider the min-width requirement. "Each .cta is at least 44px tall and 44px wide." With display block and full width, it'll be at least as wide as the card which is more than 44px on any reasonable viewport. But at 320px viewport, the card might be ~280px wide, so CTA is ~280px wide. Fine. But to be explicit and safe, min-width: 44px.

Now let me handle the badge:

```css
.badge {
  display: inline-block;
  background: var(--accent);
  color: #ffffff;
  font-size: 0.8rem;
  font-weight: 700;
  padding: 0.25rem 0.75rem;
  border-radius: 999px;
  align-self: flex-start;
  margin-bottom: 0.5rem;
}
```

White on #2563eb = 5.18:1, passes AA for normal text (≥4.5:1). Font-size 0.8rem = 12.8px, not large text, so needs 4.5:1. 5.18 passes. Good.

Let me place the badge at the top. Since card is flex column, badge first, then align-self flex-start.

Now the price:

```css
.price {
  font-size: 2rem;
  font-weight: 800;
  margin: 0.5rem 0 1rem;
  color: var(--text);
}
```

#111827 on white, great contrast.

Plan heading:

```css
.plan {
  margin: 0;
  font-size: 1.4rem;
}
```

Features:

```css
.features {
  margin: 0 0 1.5rem;
  padding-left: 1.25rem;
  color: var(--text-muted);
}

.features li {
  margin-bottom: 0.5rem;
}
```

#374151 on white: let me check contrast. #374151 = rgb(55, 65, 81).
- R: 55/255 = 0.2157
- G: 65/255 = 0.2549
- B: 81/255 = 0.3176
- Linearize:
  - R: ((0.2157+0.055)/1.055)^2.4 = (0.2707/1.055)^2.4 = (0.2566)^2.4
    - ln(0.2566) = -1.360, ×2.4 = -3.264, e^-3.264 = 0.03825
  - G: ((0.2549+0.055)/1.055)^2.4 = (0.3099/1.055)^2.4 = (0.2937)^2.4
    - ln(0.2937) = -1.225, ×2.4 = -2.940, e^-2.940 = 0.05289
  - B: ((0.3176+0.055)/1.055)^2.4 = (0.3726/1.055)^2.4 = (0.3532)^2.4
    - ln(0.3532) = -1.041, ×2.4 = -2.498, e^-2.498 = 0.08224
- L = 0.2126×0.03825 + 0.7152×0.05289 + 0.0722×0.08224
  - = 0.008132 + 0.03783 + 0.005938
  - = 0.0519
- Contrast = (1.05)/(0.0519+0.05) = 1.05/0.1019 = 10.3

So #374151 on white = 10.3:1. Great for body text.

Now, the 320px viewport no horizontal scroll. Let me make sure nothing overflows. The `minmax(0, 1fr)` prevents grid columns from overflowing. Also box-sizing: border-box. And gap adds to width but grid accounts for it. Actually, with grid-template-columns: repeat(3, minmax(0, 1fr)) and gap, the total is 3 columns + gaps = 100% of container. minmax(0, 1fr) ensures columns shrink to 0 minimum so they don't overflow. Good.

But wait, there's also the padding on .page (1rem each side). At 320px, .page is 320 - 32 = 288px. .pricing is 288px. With 3 columns and gap 1.5rem (24px) × 2 gaps = 48px. So 3 columns share 288-48 = 240px, each 80px. Card padding 1.5rem = 24px each side = 48px. So content area = 80-48 = 32px. That's tight but no overflow since minmax(0,...) allows shrinking. Content might wrap but won't scroll horizontally. Good.

Actually, let me reconsider. At 320px, should it be 1 column? The requirement says below 640px is 1 column. So at 320px it's 1 column. Good, no issue.

Let me reconsider the 640-1023 layout. 2 columns. At 640px, .page is 640-32 = 608px. 2 columns share 608 - 48 (gaps)

Time is up. Stop thinking and write the final answer now.