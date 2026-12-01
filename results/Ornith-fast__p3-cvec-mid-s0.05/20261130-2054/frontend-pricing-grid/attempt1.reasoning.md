Let me build a responsive pricing section following all the requirements.

Let me think through the requirements carefully:

1. `<main>` with `<h1>` "Pricing" and container `<div class="pricing">` using CSS Grid.

2. Inside `.pricing`, exactly 3 `<article class="card">` in order: Basic, Pro, Team. Each has:
   - `<h2>` with plan name
   - `<p class="price">` (e.g. "€9 / month")
   - `<ul>` with at least 3 features
   - link `<a class="cta" href="#signup-basic">Choose Basic</a>` (Pro: `#signup-pro` "Choose Pro", Team: `#signup-team` "Choose Team")

3. Pro card has class `featured`, contains visible `<span class="badge">Most popular</span>`, top border at least 3px wide; other cards thinner than 3px.

4. Layout:
   - ≥1024px: 3 columns, equal width (±2px), equal height (±2px)
   - 640px-1023px: 2 columns (Basic, Pro first row; Team below)
   - <640px: 1 column, stacked, each card ≥90% of `.pricing` width

5. Each `.cta` at least 44px tall and 44px wide.

6. No horizontal scrolling at 320px viewport.

7. No WCAG 2.1 AA accessibility violations (colour contrast included).

Let me think about the CSS Grid.

For 3 columns, I'll use `grid-template-columns: repeat(3, 1fr)`.

For equal height, grid items stretch by default (`align-items: stretch`). For equal width, `1fr` ensures equal widths.

For the 2-column layout (640-1023px): `grid-template-columns: repeat(2, 1fr)`. With 3 cards, Basic and Pro on row 1, Team on row 2. That's the natural order.

For <640px: `grid-template-columns: 1fr`.

Now let me think about colors for good contrast.

I'll use a light background with dark text, or a dark theme. Let me go with a clean light theme with good contrast.

Let me pick colors:
- Background: #f4f6fb (light)
- Text: #1a2233 (dark) - good contrast on light
- Card background: #ffffff
- Pro card: maybe a distinct accent
- Primary color for CTA: a deep indigo/purple #4f46e5 (good contrast on white)
- Badge on Pro: a contrasting color

Let me check contrast ratios.

For text on white (#ffffff):
- #1a2233: very dark, contrast ratio ~ 15:1. Good.
- For price, maybe #1a2233 too.
- For features list text: #334155 (dark slate). Contrast on white: let me estimate. #334155 = rgb(51, 65, 85). Luminance...

Actually, let me just use dark enough colors.

For CTA button: background #4f46e5, text white #ffffff.
Contrast of white on #4f46e5:
#4f46e5 = rgb(79, 70, 229).
Relative luminance:
R: 79/255 = 0.3098 -> ((0.3098+0.055)/1.055)^2.4 = (0.3473)^2.4... 
Let me compute more carefully.

sRGB to linear:
For each channel, if c <= 0.03928, c/12.92, else ((c+0.055)/1.055)^2.4.

R = 79/255 = 0.30980
G = 70/255 = 0.27451
B = 229/255 = 0.89804

R_lin: ((0.30980+0.055)/1.055)^2.4 = (0.34725)^2.4
ln(0.34725) = -1.0576
*2.4 = -2.538
exp = 0.0791

G_lin: ((0.27451+0.055)/1.055)^2.4 = (0.31233)^2.4
ln(0.31233) = -1.1638
*2.4 = -2.793
exp = 0.0613

B_lin: ((0.89804+0.055)/1.055)^2.4 = (0.90335)^2.4
ln(0.90335) = -0.10164
*2.4 = -0.2439
exp = 0.7835

L = 0.2126*0.0791 + 0.7152*0.0613 + 0.0722*0.7835
= 0.01682 + 0.04384 + 0.05657
= 0.11723

White L = 1.0

Contrast = (1.0 + 0.05) / (0.11723 + 0.05) = 1.05 / 0.16723 = 6.28

That's > 4.5. 

For the badge on Pro card. Let me make Pro card have a nice accent. 

Let me think about the Pro card. It should stand out. I'll give it a top border (say 4px) in the accent color, and a badge.

Badge: I'll place it as an absolutely positioned element or as a small pill. Let me make it visible with good contrast.

Badge background: #4f46e5, text white. Or badge could be a pill with white background and dark text. Let me make badge: background #4f46e5, color white, so it's visible.

Actually, let me reconsider the overall design.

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
    <h1>Pricing</h1>
    <p class="subtitle">Choose the plan that fits your needs.</p>
    <div class="pricing">
      <article class="card">
        <h2>Basic</h2>
        <p class="price">€9 / month</p>
        <ul>
          <li>1 user account</li>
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
          <li>5 user accounts</li>
          <li>50 GB storage</li>
          <li>Priority support</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>

      <article class="card">
        <h2>Team</h2>
        <p class="price">€79 / month</p>
        <ul>
          <li>Unlimited users</li>
          <li>500 GB storage</li>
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
  --bg: #f4f6fb;
  --card-bg: #ffffff;
  --text: #1a2233;
  --muted: #4a5568;
  --border: #dfe4ee;
  --accent: #4f46e5;
  --accent-dark: #4338ca;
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

main.page {
  max-width: 1100px;
  margin: 0 auto;
  padding: 48px 20px;
}

h1 {
  text-align: center;
  font-size: clamp(1.75rem, 4vw, 2.5rem);
  margin: 0 0 8px;
}

.subtitle {
  text-align: center;
  color: var(--muted);
  margin: 0 0 40px;
}

.pricing {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 24px;
  align-items: stretch;
}

.card {
  display: flex;
  flex-direction: column;
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-top: 2px solid var(--border);
  border-radius: 14px;
  padding: 28px 24px;
  box-shadow: 0 6px 20px rgba(20, 30, 60, 0.08);
  position: relative;
}

.card h2 {
  margin: 0 0 8px;
  font-size: 1.4rem;
}

.price {
  font-size: 2rem;
  font-weight: 700;
  margin: 0 0 20px;
  color: var(--text);
}

.price small {
  font-size: 1rem;
  font-weight: 500;
  color: var(--muted);
}

.card ul {
  list-style: none;
  margin: 0 0 24px;
  padding: 0;
  flex: 1;
}

.card li {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 0;
  color: var(--muted);
  border-bottom: 1px solid var(--border);
}

.card li:last-child {
  border-bottom: none;
}

.check {
  color: var(--accent);
  font-weight: 700;
  flex: 0 0 auto;
}

.cta {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 48px;
  min-width: 120px;
  padding: 12px 20px;
  margin-top: auto;
  background: var(--accent);
  color: #ffffff;
  font-size: 1.05rem;
  font-weight: 600;
  text-decoration: none;
  border-radius: 10px;
  transition: background 0.15s ease;
}

.cta:hover {
  background: var(--accent-dark);
}

.cta:focus-visible {
  outline: 3px solid #1a2233;
  outline-offset: 2px;
}

/* Badge for featured card */
.card.featured {
  border-top: 4px solid var(--accent);
  box-shadow: 0 10px 28px rgba(79, 70, 229, 0.18);
}

.badge {
  position: absolute;
  top: -14px;
  left: 50%;
  transform: translateX(-50%);
  background: var(--accent);
  color: #fff;
  font-size: 0.8rem;
  font-weight: 700;
  padding: 6px 16px;
  border-radius: 999px;
  white-space: nowrap;
  box-shadow: 0 4px 10px rgba(79, 70, 229, 0.3);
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
    width: 92%;
    margin: 0 auto;
  }
}
```

Wait, I need to double check the equal height requirement. With `align-items: stretch` (default), all cards in a row stretch to the same height. Good.

Equal width: `repeat(3, 1fr)` gives equal widths. Good.

Now, for the 1-column layout, each card should be at least 90% of `.pricing` width. Since `.pricing` is full width (max-width 1100px, centered), and each card is `width: 92%`. That's ≥90%. Good.

Actually, wait - in the 1-column case, `grid-template-columns: 1fr` makes one column that fills the pricing container. If I set `.card { width: 92% }`, it will be 92% of the column = 92% of pricing. Good.

But I should make sure the card doesn't overflow. With `box-sizing: border-box`, padding is included. width 92% with padding 28px 24px - fine.

Let me check the 320px viewport for no horizontal scroll. The body has no horizontal overflow. Cards are 92% width, well within. Good.

Let me verify contrast for the muted text #4a5568 on white.
#4a5568 = rgb(74, 85, 104).
R = 74/255 = 0.29020
G = 85/255 = 0.33333
B = 104/255 = 0.40784

R_lin: ((0.29020+0.055)/1.055)^2.4 = (0.32720)^2.4
ln(0.32720) = -1.1170
*2.4 = -2.681
exp = 0.0685

G_lin: ((0.33333+0.055)/1.055)^2.4 = (0.36809)^2.4
ln(0.36809) = -0.9995
*2.4 = -2.399
exp = 0.0908

B_lin: ((0.40784+0.055)/1.055)^2.4 = (0.43871)^2.4
ln(0.43871) = -0.8239
*2.4 = -1.977
exp = 0.1385

L = 0.2126*0.0685 + 0.7152*0.0908 + 0.0722*0.1385
= 0.01456 + 0.06494 + 0.01000
= 0.0895

Contrast = 1.05 / (0.0895 + 0.05) = 1.05 / 0.1395 = 7.53

Good, > 4.5.

For the check mark #4f46e5 on white - that's a decorative element, contrast ~6.28, fine. Actually it's on white background. Good.

Let me verify the badge #4f46e5 with white text - computed 6.28. Good.

Now let me think about accessibility:
- lang="en" ✓
- semantic HTML (main, article, h1, h2) ✓
- alt-free (no images) ✓
- Focus styles on CTA ✓
- Good contrast ✓
- Skip? Not needed.

Let me add a visually-hidden skip link? Not required but nice. Actually, keep it simple but accessible.

Let me also add aria-labels maybe. The list has features. Could add role but not necessary.

Let me also ensure the price uses a small for "/ month".

Now, app.js - JavaScript is optional. I'll add a small enhancement, e.g., smooth behavior or just a console log / no-op. Let me add something minimal and useful, like ensuring the CTA buttons have keyboard support (they already do as links). I'll add a small enhancement that logs or adds a subtle interaction.

Actually, let me add a small enhancement that adds a "selected" state handling and maybe a simple interactivity. Keep it minimal and framework-free.

I'll add:
```js
// Minimal enhancement: no frameworks required.
(function () {
  'use strict';

  const cards = document.querySelectorAll('.card');
  const ctas = document.querySelectorAll('.cta');

  // Focus the first CTA with keyboard navigation hint (optional).
  ctas.forEach(function (cta) {
    cta.addEventListener('click', function (e) {
      const target = cta.getAttribute('href');
      console.log('Selected plan:', target);
    });
  });

  // Respect prefers-reduced-motion.
  const mq = window.matchMedia('(prefers-reduced-motion: no-preference)');
  function applyMotion(e) {
    document.documentElement.style.setProperty(
      '--transition-duration',
      e.matches ? '0.15s' : '0s'
    );
  }
  mq.addEventListener('change', applyMotion);
  applyMotion(mq);
})();
```

Let me finalize. I'll make the CSS clean.

Let me double check the grid equal height and the flex layout inside cards. Using flex column with `margin-top: auto` on cta pushes it to bottom. Good.

One concern: In the 3-column layout, all cards equal height because grid stretches them and inner flex pushes content. Good.

Let me also make sure `.card` has `min-width: 0` to avoid overflow issues in grid. Add `min-width: 0`.

Let me write final files.

Actually, let me reconsider the price. I'll use:
Basic: €9 / month
Pro: €29 / month
Team: €79 / month

Let me finalize everything.

For the CSS, I'll include the transition duration variable usage.

Let me write it all out.