Let me build a responsive pricing section. I'll create the three files: index.html, style.css, and app.js.

Let me think through the requirements carefully.

1. `<main>` with `<h1>` "Pricing" and container `<div class="pricing">` using CSS Grid.

2. Inside `.pricing`, exactly 3 `<article class="card">` in order: Basic, Pro, Team. Each has:
   - `<h2>` with plan name
   - `<p class="price">`
   - `<ul>` with at least 3 features
   - `<a class="cta">`

3. Pro card has class `featured`, visible `<span class="badge">Most popular</span>`, top border at least 3px; other cards top border thinner than 3px.

4. Layout:
   - ≥1024px: 3 columns, equal width (±2px), equal height (±2px)
   - 640-1023px: 2 columns (Basic, Pro first row, Team below)
   - <640px: 1 column, each card ≥90% of `.pricing` width

5. Each `.cta` ≥44px tall and wide.

6. No horizontal scroll at 320px viewport.

7. WCAG 2 AA accessibility (color contrast).

Let me think about the design.

For color contrast, I need good contrast ratios (4.5:1 for normal text, 3:1 for large text).

Let me pick colors:
- Background: white (#ffffff) or a light color
- Card: white with subtle border
- Text: dark (#1a202c or similar)
- Primary/accent: a deep blue or teal
- Badge: contrasting

Let me use:
- Background page: #f7fafc (light gray)
- Card: #ffffff
- Text: #1a202c (near black) - good contrast on white
- Heading text: #1a202c
- Price: #1a202c
- Features: #2d3748
- CTA button: deep blue #2b6cb0 on white text? Let me check contrast.

Actually, let me use a strong blue. #1a365d (deep navy) for primary, white text.

Contrast check for #1a365d on white:
#1a365d = rgb(26, 54, 93)
Relative luminance:
- R: 26/255 = 0.102 -> ((0.102+0.055)/1.055)^2.4 = (0.149)^2.4
  Let me compute. 0.149^2.4. ln(0.149) = -1.904, *2.4 = -4.57, e^-4.57 = 0.01036
- G: 54/255 = 0.2118 -> ((0.2118+0.055)/1.055)^2.4 = (0.251)^2.4
  ln(0.251) = -1.382, *2.4 = -3.317, e^-3.317 = 0.0362
- B: 93/255 = 0.3647 -> ((0.3647+0.055)/1.055)^2.4 = (0.3978)^2.4
  ln(0.3978) = -0.9218, *2.4 = -2.212, e^-2.212 = 0.1094

L = 0.2126*0.01036 + 0.7152*0.0362 + 0.0722*0.1094
= 0.002202 + 0.02589 + 0.007899
= 0.03599

White L = 1.0

Contrast = (1.0 + 0.05) / (0.03599 + 0.05) = 1.05 / 0.08599 = 12.2:1. 

That's great for white text on #1a365d.

For the featured card, I'll use a different background. Let me use a light blue background with dark text, or use the navy background with white text.

Actually for featured, let me give it a distinct look. I'll use a light background with a colored border, OR a filled dark card. Let me go with a filled dark card for strong visual distinction and easy contrast.

Featured card:
- Background: #1a365d (navy)
- Text: white
- Price: white
- Features: #e2e8f0 (light gray)
- CTA: white with navy text

CTA contrast on featured: white text on #1a365d = 12.2:1. Good.
Navy text (#1a365d) on white button = 12.2:1. Good.

For the non-featured cards:
- Background: white
- h2: #1a365d (navy) - contrast on white = 12.2:1. Good.
- price: #1a202c - good
- features: #2d3748 - let me check contrast on white.
  #2d3748 = rgb(45, 55, 72)
  R: 45/255 = 0.1765 -> ((0.1765+0.055)/1.055)^2.4 = (0.2194)^2.4
  ln(0.2194) = -1.516, *2.4 = -3.639, e^-3.639 = 0.02627
  G: 55/255 = 0.2157 -> ((0.2157+0.055)/1.055)^2.4 = (0.2566)^2.4
  ln(0.2566) = -1.360, *2.4 = -3.264, e^-3.264 = 0.03826
  B: 72/255 = 0.2824 -> ((0.2824+0.055)/1.055)^2.4 = (0.3198)^2.4
  ln(0.3198) = -1.140, *2.4 = -2.737, e^-2.737 = 0.06478
  L = 0.2126*0.02627 + 0.7152*0.03826 + 0.0722*0.06478
  = 0.005585 + 0.02736 + 0.004677
  = 0.03762
  Contrast = 1.05 / (0.03762+0.05) = 1.05/0.08762 = 11.98:1. Good.

- top border: 2px for non-featured (thinner than 3px), navy.
- Pro top border: 4px.

For the badge:
- On featured card (dark bg), badge should be contrasting. Let me use a bright accent. 
- Badge background: #f6ad55 (amber) or #ecc94b. Text: #1a202c (dark).
  Let me check #f6ad55 on white... actually badge is on dark card.
  Badge: bg #f6ad55, text #1a202c.
  #f6ad55 = rgb(246, 173, 85)
  R: 246/255 = 0.9647 -> linear: ((0.9647-0.055)/1.055)^2.4 = (0.8623)^2.4
  ln(0.8623) = -0.1481, *2.4 = -0.3554, e^-0.3554 = 0.701
  G: 173/255 = 0.6784 -> ((0.6784-0.055)/1.055)^2.4 = (0.5919)^2.4
  ln(0.5919) = -0.5243, *2.4 = -1.258, e^-1.258 = 0.2843
  B: 85/255 = 0.3333 -> ((0.3333-0.055)/1.055)^2.4 = (0.2638)^2.4
  ln(0.2638) = -1.332, *2.4 = -3.197, e^-3.197 = 0.0409
  L = 0.2126*0.701 + 0.7152*0.2843 + 0.0722*0.0409
  = 0.1490 + 0.2034 + 0.002953
  = 0.3553
  Text #1a202c on #f6ad55:
  #1a202c = rgb(26, 32, 44)
  R: 26/255 = 0.102 -> 0.01036 (from before)
  G: 32/255 = 0.1255 -> ((0.1255+0.055)/1.055)^2.4 = (0.1711)^2.4
  ln(0.1711) = -1.765, *2.4 = -4.236, e^-4.236 = 0.01447
  B: 44/255 = 0.1725 -> ((0.1725+0.055)/1.055)^2.4 = (0.2156)^2.4
  ln(0.2156) = -1.534, *2.4 = -3.682, e^-3.682 = 0.02517
  L = 0.2126*0.01036 + 0.7152*0.01447 + 0.0722*0.02517
  = 0.002202 + 0.01035 + 0.001817
  = 0.01437
  Contrast = (0.3553+0.05)/(0.01437+0.05) = 0.4053/0.06437 = 6.3:1. Good (≥3 for large text, ≥4.5 for normal).

Good.

Now let me write the HTML.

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
    <h1>Pricing</h1>
    <p class="subtitle">Choose the plan that fits your needs.</p>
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
        <p class="price">€29 / month</p>
        <ul>
          <li>Unlimited projects</li>
          <li>100 GB storage</li>
          <li>Priority support</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>

      <article class="card">
        <h2>Team</h2>
        <p class="price">€79 / month</p>
        <ul>
          <li>Unlimited projects</li>
          <li>1 TB storage</li>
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

Now CSS.

```css
:root {
  --bg: #f7fafc;
  --card-bg: #ffffff;
  --navy: #1a365d;
  --text: #1a202c;
  --muted: #2d3748;
  --border: #cbd5e0;
  --accent: #f6ad55;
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
  -webkit-text-size-adjust: 100%;
}

.page {
  max-width: 1100px;
  margin: 0 auto;
  padding: 3rem 1.25rem;
}

h1 {
  text-align: center;
  font-size: clamp(2rem, 5vw, 2.75rem);
  margin: 0 0 0.5rem;
  color: var(--navy);
}

.subtitle {
  text-align: center;
  max-width: 600px;
  margin: 0 auto 2.5rem;
  color: var(--muted);
  font-size: 1.1rem;
}

.pricing {
  display: grid;
  grid-template-columns: 1fr;
  gap: 1.5rem;
}

.card {
  position: relative;
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-top: 2px solid var(--navy);
  border-radius: 12px;
  padding: 2rem 1.75rem;
  display: flex;
  flex-direction: column;
  min-height: 0;
}

.card h2 {
  margin: 0 0 0.5rem;
  font-size: 1.5rem;
}

.price {
  font-size: 2.25rem;
  font-weight: 800;
  margin: 0 0 1.25rem;
  color: var(--text);
}

.price small {
  font-size: 1rem;
  font-weight: 500;
  color: var(--muted);
}

.card ul {
  list-style: none;
  margin: 0 0 1.75rem;
  padding: 0;
  flex: 1 1 auto;
}

.card li {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  padding: 0.5rem 0;
  color: var(--muted);
  border-bottom: 1px solid #edf2f7;
}

.card li:last-child {
  border-bottom: 0;
}

.check {
  flex: 0 0 auto;
  width: 1.1rem;
  height: 1.1rem;
  color: var(--navy);
}

.cta {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 44px;
  min-width: 44px;
  padding: 0.9rem 1.5rem;
  margin-top: auto;
  border-radius: 8px;
  text-decoration: none;
  font-weight: 700;
  font-size: 1.05rem;
  background: var(--navy);
  color: #ffffff;
  border: 2px solid transparent;
  transition: transform 0.12s ease, background 0.12s ease, box-shadow 0.12s ease;
}

.cta:hover {
  transform: translateY(-2px);
  box-shadow: 0 8px 20px rgba(26, 54, 93, 0.25);
}

.cta:focus-visible {
  outline: 3px solid #3182ce;
  outline-offset: 2px;
}

/* Featured card */
.card.featured {
  border-top: 4px solid var(--accent);
  background: var(--navy);
  color: #ffffff;
}

.card.featured h2 {
  color: #ffffff;
}

.card.featured .price {
  color: #ffffff;
}

.card.featured .price small {
  color: #cbd5e0;
}

.card.featured ul li {
  color: #e2e8f0;
  border-bottom-color: rgba(255, 255, 255, 0.15);
}

.card.featured .check {
  color: var(--accent);
}

.card.featured .cta {
  background: #ffffff;
  color: var(--navy);
}

.badge {
  position: absolute;
  top: -0.9rem;
  left: 50%;
  transform: translateX(-50%);
  background: var(--accent);
  color: var(--text);
  font-weight: 700;
  font-size: 0.85rem;
  padding: 0.35rem 1rem;
  border-radius: 999px;
  white-space: nowrap;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.15);
}

/* 2 columns: 640px - 1023px */
@media (min-width: 640px) {
  .pricing {
    grid-template-columns: repeat(2, 1fr);
  }
}

/* 3 columns: 1024px+ */
@media (min-width: 1024px) {
  .pricing {
    grid-template-columns: repeat(3, 1fr);
  }
}

@media (prefers-reduced-motion: reduce) {
  .cta {
    transition: none;
  }
}
```

Wait, I need to make sure the 3-column layout has equal width (±2px) and equal height (±2px).

For equal width: `grid-template-columns: repeat(3, 1fr)` with equal gaps. Since all cards have the same gap and 1fr columns, widths will be equal.

For equal height: CSS Grid by default stretches items (`align-items: stretch`), so all cards in a row will have the same height. Since I use `flex: 1 1 auto` on the `<ul>` and `margin-top: auto` on the CTA, the content will fill the height evenly.

Let me verify the equal height approach. Each card is a flex column. The `<ul>` has `flex: 1 1 auto` which makes it grow to fill available space. The CTA has `margin-top: auto` to push it to the bottom. This ensures all cards in a grid row stretch to the same height and content aligns.

Now for the 2-column layout where Team goes below. Grid auto-placement: Basic and Pro on row 1, Team on row 2. With `repeat(2, 1fr)`, this happens automatically.

For 1-column: each card at least 90% of `.pricing` width. Since `.pricing` is the container and cards are `1fr` (100% width), they'll be 100% which is ≥90%. Good.

Now, no horizontal scroll at 320px. I use `box-sizing: border-box`, percentages, and clamp. The body has padding 1.25rem on each side. Cards have max-width via grid. Should be fine.

Let me double check the viewport and no horizontal scroll. The `.page` max-width is 1100px with auto margins. On 320px, `.pricing` is 1 column, each card 100% width minus padding. Good.

Let me also add a skip focus and ensure the CTA min sizes.

For app.js - the task says JavaScript optional. I'll add a small enhancement: smooth scroll handling or focus management, and maybe a simple enhancement that doesn't break anything. Let me add a small script that adds smooth scrolling and handles anchor links gracefully, plus prefers-reduced-motion consideration. Actually, let me keep it minimal but functional.

Let me write app.js:

```js
// Progressive enhancement for the pricing section.
(function () {
  'use strict';

  // Ensure anchor links scroll smoothly, respecting reduced-motion.
  var reduceMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  document.addEventListener('click', function (e) {
    var link = e.target.closest && e.target.closest('a[href^="#"]');
    if (!link) return;

    var id = link.getAttribute('href').slice(1);
    var target = document.getElementById(id);

    if (target) {
      e.preventDefault();
      target.scrollIntoView({
        behavior: reduceMotion ? 'auto' : 'smooth',
        block: 'center'
      });
      target.focus({ preventScroll: true });
    }
  });
})();
```

Wait, but the anchor targets `#signup-basic` etc. don't exist as elements. That's fine per requirements (the href is specified). The JS will just not find them gracefully.

Actually, let me make the anchors point to real elements by adding id attributes to each card, so the scroll actually works. The requirement says links have href="#signup-basic" etc. I'll add matching ids to the articles.

Let me add ids: `id="signup-basic"`, `id="signup-pro"`, `id="signup-team"` to the articles.

Now let me also make sure the CTA is a real link with proper contrast and focus.

Let me reconsider the accessibility:
- Semantic HTML with main, h1, articles, lists.
- Alt-free since no images (using SVG checkmarks with aria-hidden).
- Focus visible styles.
- Color contrast verified.
- lang attribute set.

Let me finalize.

Actually, for the checkmark SVG, I'll use a simple path.

Let me also verify the top border widths:
- Non-featured: `border-top: 2px solid var(--navy)` → 2px < 3px. Good.
- Featured: `border-top: 4px solid var(--accent)` → 4px ≥ 3px. Good.

The badge is visible (absolutely positioned, contrasting colors).

Let me verify equal heights more carefully. In a grid row, all cells stretch to the tallest. With flex column inside and `flex: 1 1 auto` on ul, the ul fills remaining space in each card, pushing CTA to bottom. Since all cards share the row height, they're equal. ✓

One concern: the featured card has a badge positioned absolutely at top: -0.9rem, which overflows above the card. This is fine visually. The card's own height doesn't include the badge (absolute positioning removes it from flow), so it won't affect equal height calculations. Good.

Let me also ensure the price uses a small span for "/ month".

Final check on the CSS for mobile: at <640px, single column, gap 1.5rem. Cards are full width. Each card ≥90% of pricing width (it's 100%). ✓

Let me write everything out.

Actually, let me reconsider the subtitle — it's fine and adds polish.

Let me make sure there's no horizontal overflow. The `.page` has padding 3rem 1.25rem. On 320px viewport, content width = 320 - 2.5 = 317px. Cards fit. ✓

I think this is complete. Let me write the files.

Let me reconsider one thing about the grid equal width ±2px. With `repeat(3, 1fr)` and equal gaps, each column is exactly equal. Cards have padding and border, all border-box. Since all three cards have identical structure, they'll be equal width and height. ✓

Let me write final files.