Let me build this pricing section. I need to create three files: index.html, style.css, and app.js.

Let me think through the requirements carefully.

1. A `<main>` with an `<h1>` "Pricing" and a container `<div class="pricing">` using CSS Grid.

2. Inside `.pricing`, exactly 3 `<article class="card">` in order: Basic, Pro, Team. Each card has:
   - `<h2>` with plan name
   - `<p class="price">` (e.g. "€9 / month")
   - `<ul>` with at least 3 features
   - link `<a class="cta" href="#signup-basic">Choose Basic</a>` (and variations)

3. Pro card:
   - class `featured`
   - visible `<span class="badge">Most popular</span>`
   - top border at least 3px
   - other cards have top border thinner than 3px

4. Layout of `.pricing`:
   - 1024px and wider: 3 columns, equal width (±2px), equal height (±2px)
   - 640px-1023px: 2 columns (Basic and Pro on first row, Team below)
   - below 640px: 1 column, stacked, each card at least 90% of `.pricing` width

5. Each `.cta` at least 44px tall and 44px wide.

6. No horizontal scrolling at 320px viewport.

7. WCAG 2 A/AA accessibility (color contrast).

Let me think about the CSS Grid layout.

For 3 columns with equal width and height:
```css
.pricing {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 20px;
}
```

For equal height, I can set the cards to `display: flex; flex-direction: column` so they stretch to equal height. That ensures equal height.

For 2 columns (640-1023):
```css
@media (max-width: 1023px) {
  .pricing {
    grid-template-columns: repeat(2, 1fr);
  }
}
```

Wait, but I need Basic and Pro on the first row, Team on the second. With CSS Grid, if I just do repeat(2, 1fr), the items will flow: Basic (1,1), Pro (1,2), Team (2,1). That's exactly what we want.

For 1 column (below 640):
```css
@media (max-width: 639px) {
  .pricing {
    grid-template-columns: 1fr;
  }
}
```

For the "each card at least 90% of the .pricing width" — with 1 column, each card is 100% by default, so that's fine. But maybe I should ensure the card has min-width or something. Actually with 1fr, each card takes full width. To ensure at least 90%, I can add `min-width: 90%` or just rely on the 1fr. Actually, let me add a min-width to be safe.

Now for the equal height requirement (±2px). Using flexbox column inside card ensures they all stretch to the same height within the grid row. Grid already stretches items by default with `align-items: stretch`, so all cards in a row will be equal height. Good.

For equal width (±2px): `repeat(3, 1fr)` gives equal widths. Good.

Now the Pro card top border at least 3px, others thinner. Let me use 4px for Pro and 1px for others. Actually let me make a clear distinction: Pro gets `border-top: 4px solid` and others `border-top: 1px solid`.

The badge should be visible. Let me position it or just place it prominently.

Let me think about colors for accessibility. WCAG 2 AA requires contrast ratio of 4.5:1 for normal text and 3:1 for large text.

Let me pick a color scheme:
- Background: #ffffff (white) or a light background
- Card background: white with border
- Text: dark colors

Let me use:
- Body background: #f4f7fb or similar
- Card background: #ffffff
- Primary text: #1a202c (dark navy) - good contrast on white
- Price text: larger, dark
- CTA button: dark background with light text

Let me think about the CTA contrast. If I use a dark button:
- Background: #1a365d (dark blue) 
- Text: #ffffff
- Contrast ratio between #ffffff and #1a365d... #1a365d is rgb(26, 54, 93). Luminance calculation... Let me estimate. It's a fairly dark blue, white text should have good contrast (>4.5:1). 

Actually, let me be careful and use well-tested combinations.

For the "Most popular" badge, I want it to stand out. Let me use a contrasting color like a teal or a distinct color with dark text.

Let me compute contrasts to be safe.

Actually, let me use a simpler, safe palette:
- Text color: #1f2933 (dark gray)
- Secondary text (features): #4a5568 (medium-dark)
- CTA: background #2d5be3 or a dark blue

Let me verify contrast for feature text #4a5568 on white.
#4a5568 = rgb(74, 85, 104)
Relative luminance:
R: 74/255 = 0.2902 → ((0.2902+0.055)/1.055)^2.4 = (0.3272)^2.4
Let me compute: 0.3272^2.4. ln(0.3272) = -1.117, ×2.4 = -2.68, e^-2.68 = 0.0685
G: 85/255 = 0.3333 → ((0.3333+0.055)/1.055)^2.4 = (0.3681)^2.4
ln(0.3681) = -0.9994, ×2.4 = -2.398, e^-2.398 = 0.0909
B: 104/255 = 0.4078 → ((0.4078+0.055)/1.055)^2.4 = (0.4387)^2.4
ln(0.4387) = -0.8238, ×2.4 = -1.977, e^-1.977 = 0.1385
L = 0.2126×0.0685 + 0.7152×0.0909 + 0.0722×0.1385
= 0.01456 + 0.06501 + 0.01000 = 0.08957
White L = 1.0
Contrast = (1.0 + 0.05) / (0.08957 + 0.05) = 1.05 / 0.13957 = 7.52:1
Great, that passes AA for normal text.

For the price text, let me use #1f2933 (very dark). That's near black, high contrast.

CTA button: Let me use background #1a365d and text white.
#1a365d = rgb(26, 54, 93)
R: 26/255 = 0.102 → 0.102 < 0.03928? No. ((0.102+0.055)/1.055)^2.4 = (0.1488)^2.4
ln(0.1488) = -1.905, ×2.4 = -4.57, e^-4.57 = 0.01036
G: 54/255 = 0.2118 → ((0.2118+0.055)/1.055)^2.4 = (0.2529)^2.4
ln(0.2529) = -1.375, ×2.4 = -3.299, e^-3.299 = 0.0369
B: 93/255 = 0.3647 → ((0.3647+0.055)/1.055)^2.4 = (0.3978)^2.4
ln(0.3978) = -0.9219, ×2.4 = -2.213, e^-2.213 = 0.1093
L = 0.2126×0.01036 + 0.7152×0.0369 + 0.0722×0.1093
= 0.002203 + 0.02639 + 0.007891 = 0.03648
Contrast with white = (1.0+0.05)/(0.03648+0.05) = 1.05/0.08648 = 12.14:1
Great.

For the badge, let me use a background that contrasts well with its text. Let me use a teal/green: background #0f766e (dark teal), text white.
#0f766e = rgb(15, 118, 110)
R: 15/255 = 0.0588 → ((0.0588+0.055)/1.055)^2.4 = (0.1079)^2.4
ln(0.1079) = -2.226, ×2.4 = -5.34, e^-5.34 = 0.00479
G: 118/255 = 0.4627 → ((0.4627+0.055)/1.055)^2.4 = (0.4908)^2.4
ln(0.4908) = -0.7118, ×2.4 = -1.708, e^-1.708 = 0.1812
B: 110/255 = 0.4314 → ((0.4314+0.055)/1.055)^2.4 = (0.4611)^2.4
ln(0.4611) = -0.7742, ×2.4 = -1.858, e^-1.858 = 0.1561
L = 0.2126×0.00479 + 0.7152×0.1812 + 0.0722×0.1561
= 0.001018 + 0.1296 + 0.01127 = 0.1419
Contrast with white = 1.05/(0.1419+0.05) = 1.05/0.1919 = 5.47:1
Good for AA.

Let me also make sure the badge text is readable. White on #0f766e = 5.47:1. Good.

Now, for hover/focus states, I need visible focus indicators for accessibility. Let me add `:focus-visible` styles.

Let me also handle the viewport meta (already there).

For no horizontal scroll at 320px: I need to ensure content fits. Use `box-sizing: border-box`, `width: 100%`, and avoid fixed widths. The grid with `1fr` and gaps will wrap. Let me set `.pricing` with padding and ensure cards don't overflow.

Cards should have `min-width: 0` to prevent overflow in flex/grid. Actually for grid items, I should add `min-width: 0` to avoid content overflow issues.

Let me also make sure text wraps and doesn't cause horizontal scroll.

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
    <div class="pricing">
      <article class="card">
        <h2 class="card__plan">Basic</h2>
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
        <h2 class="card__plan">Pro</h2>
        <p class="price">€29 / month</p>
        <ul class="features">
          <li>Unlimited projects</li>
          <li>100 GB storage</li>
          <li>Priority support</li>
          <li>Analytics dashboard</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>
      <article class="card">
        <h2 class="card__plan">Team</h2>
        <p class="price">€79 / month</p>
        <ul class="features">
          <li>Everything in Pro</li>
          <li>Team collaboration</li>
          <li>Admin controls</li>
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
  --bg: #f4f7fb;
  --card-bg: #ffffff;
  --text: #1f2933;
  --muted: #4a5568;
  --accent: #1a365d;
  --accent-text: #ffffff;
  --badge-bg: #0f766e;
  --badge-text: #ffffff;
  --border: #d9e1ec;
  --featured-border: #2d5be3;
}

body {
  margin: 0;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
}

.page {
  max-width: 1100px;
  margin: 0 auto;
  padding: 3rem 1.25rem;
}

.page__title {
  text-align: center;
  margin: 0 0 2rem;
  font-size: clamp(1.75rem, 4vw, 2.5rem);
}

.pricing {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 1.5rem;
  align-items: stretch;
}

.card {
  position: relative;
  display: flex;
  flex-direction: column;
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-top: 1px solid var(--border);
  border-radius: 12px;
  padding: 1.75rem;
  min-width: 0;
}

.card h2 {
  margin: 0 0 0.5rem;
  font-size: 1.4rem;
}

.price {
  margin: 0 0 1.25rem;
  font-size: 2rem;
  font-weight: 700;
  color: var(--text);
}

.features {
  list-style: none;
  margin: 0 0 1.5rem;
  padding: 0;
  flex: 1 1 auto;
}

.features li {
  padding: 0.5rem 0;
  border-bottom: 1px solid var(--border);
  color: var(--muted);
}

.features li:last-child {
  border-bottom: 0;
}

.cta {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 44px;
  min-width: 44px;
  padding: 0.75rem 1.25rem;
  margin-top: auto;
  text-decoration: none;
  color: var(--accent-text);
  background: var(--accent);
  border: 2px solid transparent;
  border-radius: 8px;
  font-weight: 600;
  cursor: pointer;
  text-align: center;
}

.cta:hover {
  background: #132a49;
}

.cta:focus-visible {
  outline: 3px solid #2d5be3;
  outline-offset: 2px;
}

.badge {
  position: absolute;
  top: -0.9rem;
  left: 50%;
  transform: translateX(-50%);
  background: var(--badge-bg);
  color: var(--badge-text);
  font-size: 0.8rem;
  font-weight: 700;
  padding: 0.3rem 0.9rem;
  border-radius: 999px;
  white-space: nowrap;
}

.card.featured {
  border-top: 4px solid var(--featured-border);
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
    min-width: 0;
    width: 100%;
  }
}
```

Wait, I need to double-check the equal height requirement. With `align-items: stretch` (default) and cards as flex column, all cards in a row stretch to the same height. Good.

For equal width ±2px: repeat(3, 1fr) ensures equal widths. Good.

For the badge position — I positioned it absolutely at top center. But the card needs `position: relative` which I set. Good. But the badge overlaps the top border. That's a common pattern. Let me make sure it's visible. The badge is at top: -0.9rem, so it sits partly above the card. That's fine and visible.

Actually, let me reconsider — putting the badge partially outside might look odd but it's a common and visible approach. Alternatively, I could place it inside at the top. Let me keep it inside but positioned nicely. Actually, the overlapping badge is fine and clearly visible.

Hmm, but let me reconsider. Some might prefer the badge inside. Let me place it inside the card at the top so it's fully contained and visible. Let me adjust:

Actually, the overlapping badge is a nice touch. But to be safe about "visible", let me make it clearly visible inside. Let me place it as a block at the top of the card.

Let me reconsider the layout. I'll put the badge as a block element at the top of the Pro card, before the h2.

```css
.badge {
  display: inline-block;
  align-self: flex-start;
  background: var(--badge-bg);
  color: var(--badge-text);
  font-size: 0.8rem;
  font-weight: 700;
  padding: 0.3rem 0.9rem;
  border-radius: 999px;
  margin-bottom: 1rem;
}
```

This keeps it inside the card, clearly visible. Good.

Now for app.js. The task says JavaScript is optional. I'll add a small enhancement that doesn't break anything. Maybe just a console log or a simple interaction. Let me add something minimal and safe — perhaps nothing functional is required, but I'll add a small script that could enhance. Let me add a simple script that adds a subtle enhancement, like logging or toggling. Actually, to be safe and not introduce issues, I'll add a minimal script.

Let me add a simple enhancement: ensure the page is accessible, maybe add a "back to top" or just a console message. I'll keep it minimal but functional.

Actually, let me add something useful: a script that highlights the featured card or adds aria attributes. But I must be careful not to break accessibility. Let me add a simple script that ensures the CTA buttons have proper roles (they already do as `<a>`).

I'll add a minimal, safe script:

```js
// Minimal enhancement: nothing required, but keep JS for future use.
document.addEventListener('DOMContentLoaded', function () {
  console.log('Pricing section loaded.');
});
```

That's safe. But maybe I should add something more meaningful. Let me add a feature where clicking a CTA scrolls to the corresponding signup section, or adds a subtle animation. Actually, let me add a simple enhancement that doesn't risk breaking anything.

Let me add a script that adds a subtle "featured" focus behavior and maybe a keyboard enhancement. Actually, I'll keep it simple and robust.

Let me finalize. Let me reconsider the equal height and the gap. With gaps of 1.5rem, cards in a row have equal height due to stretch. Good.

Let me double check the "at least 90% of .pricing width" for single column. With 1fr and the card width:100%, it's 100%. Good. But the .pricing itself has padding on .page. The card is inside .pricing, so it's 100% of .pricing content width. Good.

Let me verify no horizontal scroll at 320px. The page has max-width 1100px and centering. At 320px, the .pricing is 1 column, each card 100% of pricing width. Pricing has no horizontal overflow. Card content wraps. The price font-size 2rem might be wide but with wrapping it should fit. Let me check "€29 / month" at 2rem on a ~290px card. That's about 7 characters at 2rem (32px). "€29 / month" is 12 chars. At 32px font, that's too wide for 290px. It will wrap. That's fine, no horizontal scroll since text wraps. Good.

Actually, let me reduce the price font a bit to be safe, or rely on wrapping. Wrapping is fine. But wrapping the price might look odd. Let me set price to font-size: 1.75rem and allow wrapping. Actually wrapping is acceptable. Let me keep 2rem but ensure it wraps. With `word-break` or just normal wrapping, it'll wrap. Let me add `white-space: normal` (default). Good.

Hmm, but let me make price font-size: 2rem, it will wrap on small screens. That's acceptable.

Let me also ensure the CTA min-width 44px and min-height 44px. Done.

Let me also add a focus-visible to the cards? Not required but nice. I'll focus on requirements.

Let me reconsider accessibility:
- lang="en" ✓
- Semantic HTML: main, h1, h2, article, ul/li, a ✓
- Heading order: h1, then h2 for each card ✓
- Color contrast: verified above.
- Focus indicators: added focus-visible ✓
- Buttons are links with proper href ✓
- Alt text: no images.
- Badge: it's just text, fine.

Let me also add aria-label to the ul? Not necessary.

One thing: the `<a class="cta">` should have distinguishable focus. I added outline. Good.

Let me also make sure the body text color has good contrast on the background. #1f2933 on #f4f7fb.
#f4f7fb is light, near white. #1f2933 is dark. Contrast is very high. Good.

Let me write the final files.

Actually, let me reconsider the border-top for featured vs others. Featured: 4px. Others: 1px. Requirement: featured at least 3px, others thinner than 3px. 4px ≥ 3px ✓, 1px < 3px ✓. Good.

Let me also double check: "contains a visible span class badge Most popular". I placed it inside the Pro card. Good.

Let me reconsider whether the badge should be inside or absolute. I'll go with inside (block). 

Let me finalize all files.

For app.js, let me add a slightly more meaningful but safe enhancement. I'll add a script that:
1. Logs loaded
2. Adds a keyboard-accessible enhancement (optional)

Actually, let me keep it clean and add a small enhancement that improves UX without breaking anything — e.g., smooth scroll behavior isn't CSS-only... Actually I can add scroll-behavior to CSS. Let me add `html { scroll-behavior: smooth; }` in CSS. That helps the anchor links.

For app.js, I'll add a minimal enhancement. Let me make it add aria-current or a console message. I'll keep it minimal.

Let me write everything out.

Let me reconsider the CSS for the grid equal width. Actually `repeat(3, 1fr)` gives mathematically equal columns, so ±2px easily satisfied.

For 2 columns, Basic and Pro on row 1, Team on row 2. Grid auto-placement fills row-major: item1→(1,1), item2→(1,2), item3→(2,1). ✓

Let me finalize.

One more consideration: the `.card` has `border-top: 1px` via the `.card` rule AND I set `border: 1px solid` which also sets top border to 1px. Then `.card.featured` overrides to 4px. Good. Actually `border: 1px solid var(--border)` already sets border-top to 1px, so I don't need the separate `border-top: 1px`. Let me remove the redundant line. But having both is harmless. I'll just use `border: 1px solid` and override in featured.

Let me write final CSS.

Let me also add a subtle hover for cards for polish. Optional.

Final answer below.

Let me reconsider the price text color and size once more, and ensure the price is prominent. I'll use font-weight 700, color var(--text).

Let me also ensure the features list looks clean.

Writing final.