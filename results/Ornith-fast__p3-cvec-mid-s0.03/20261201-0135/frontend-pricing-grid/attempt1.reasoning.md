Let me build a responsive pricing section. Let me carefully go through all the requirements.

1. A `<main>` with an `<h1>` "Pricing" and a container `<div class="pricing">` that uses CSS Grid.

2. Inside `.pricing`, exactly 3 `<article class="card">`, in order: Basic, Pro, Team. Each card has:
   - `<h2>` with plan name
   - `<p class="price">` (e.g. "€9 / month")
   - `<ul>` with at least 3 features
   - link `<a class="cta" href="#signup-basic">Choose Basic</a>` etc.

3. Pro card has class `featured`, contains `<span class="badge">Most popular</span>`, top border at least 3px; other cards top border thinner than 3px.

4. Layout:
   - 1024px+ : 3 columns one row, equal width (±2px) and equal height (±2px)
   - 640-1023px: 2 columns (Basic and Pro first row, Team below)
   - below 640px: 1 column, stacked, each card ≥90% of `.pricing` width

5. Each `.cta` at least 44px tall and 44px wide.

6. No horizontal scrolling at 320px viewport.

7. No WCAG 2 A/AA accessibility violations (color contrast included).

Let me think about the CSS Grid layout.

For equal height cards, I'll use `align-items: stretch` (default) and ensure content fills. Cards need equal height. With grid, all cells in a row stretch to the tallest by default. Good.

For equal width within ±2px, use `grid-template-columns: repeat(3, 1fr)` with equal gaps.

For the 2-column layout: Basic and Pro on first row, Team below. With `grid-template-columns: repeat(2, 1fr)`, items flow: item1 (Basic) col1, item2 (Pro) col2, item3 (Team) col1 row2. That works naturally.

For 1 column: `grid-template-columns: 1fr`.

Now color contrast. Let me pick colors.

Background: white (#ffffff) for cards.
Text: dark. Let me use a near-black for body background maybe.

Let me design:
- Body background: #f4f6fb or similar light.
- Card background: #ffffff.
- Heading text: #1a2233 (dark navy) — good contrast on white.
- Body text: #334155 — good contrast on white.
- CTA button: dark background with light text. E.g., background #1a2233, text #ffffff. Contrast: #1a2233 on #fff text... actually the button text is on button bg. Let me compute contrast between #ffffff text and #1a2233 bg.

#1a2233 = rgb(26, 34, 51).
Luminance: 
R=26/255=0.102, G=34/255=0.133, B=51/255=0.2.
Linearize:
R: ((0.102+0.055)/1.055)^2.4 = (0.157/1.055)^2.4 = (0.1488)^2.4.
ln(0.1488) = -1.905, *2.4 = -4.572, exp = 0.01034.
G: ((0.133+0.055)/1.055)^2.4 = (0.188/1.055)^2.4 = (0.1782)^2.4.
ln(0.1782) = -1.725, *2.4 = -4.14, exp = 0.0159.
B: ((0.2+0.055)/1.055)^2.4 = (0.255/1.055)^2.4 = (0.2417)^2.4.
ln(0.2417) = -1.420, *2.4 = -3.408, exp = 0.0331.
L = 0.2126*0.01034 + 0.7152*0.0159 + 0.0722*0.0331
= 0.002198 + 0.011372 + 0.002389 = 0.01596.

White L = 1.0.
Contrast = (1.0 + 0.05)/(0.01596 + 0.05) = 1.05/0.06596 = 15.9. 

Featured card badge: "Most popular". Let me use a badge background that has good contrast with its text.

Featured card could have a different accent. Let me make featured card with a top border in an accent color, and badge.

Let me pick accent: a good accessible blue or indigo. Let me use #2563eb (blue) for the featured border/badge. Text on blue badge: white text. Contrast of white on #2563eb.

#2563eb = rgb(37, 99, 235).
R=37/255=0.145, G=99/255=0.388, B=235/255=0.922.
R linear: ((0.145+0.055)/1.055)^2.4 = (0.2/1.055)^2.4 = (0.1896)^2.4.
ln(0.1896) = -1.663, *2.4 = -3.991, exp = 0.0185.
G: ((0.388+0.055)/1.055)^2.4 = (0.443/1.055)^2.4 = (0.42)^2.4.
ln(0.42) = -0.8675, *2.4 = -2.082, exp = 0.1247.
B: ((0.922+0.055)/1.055)^2.4 = (0.977/1.055)^2.4 = (0.9262)^2.4.
ln(0.9262) = -0.0767, *2.4 = -0.184, exp = 0.832.
L = 0.2126*0.0185 + 0.7152*0.1247 + 0.0722*0.832
= 0.003933 + 0.089185 + 0.060070 = 0.15319.
White on blue: (1.05)/(0.15319+0.05) = 1.05/0.20319 = 5.17. That's ≥ 4.5 for AA normal text. Good for badge text (white, normal size). Actually badge text might be small; let me make it normal. 5.17 passes AA for normal text. Good.

For the featured card, maybe use a slightly different background to make it stand out but keep contrast. Let me keep featured card white with blue top border and badge.

Let me also ensure the `.price` text has good contrast. Use #1a2233 for price heading, good.

Features list text: #334155. Contrast on white:
#334155 = rgb(51, 65, 85).
R=51/255=0.2, G=65/255=0.255, B=85/255=0.333.
R linear: ((0.2+0.055)/1.055)^2.4 = (0.255/1.055)^2.4 = (0.2417)^2.4 = 0.0331 (computed above).
G: ((0.255+0.055)/1.055)^2.4 = (0.31/1.055)^2.4 = (0.2938)^2.4.
ln(0.2938) = -1.225, *2.4 = -2.94, exp = 0.0529.
B: ((0.333+0.055)/1.055)^2.4 = (0.388/1.055)^2.4 = (0.3678)^2.4.
ln(0.3678) = -0.9995, *2.4 = -2.399, exp = 0.0908.
L = 0.2126*0.0331 + 0.7152*0.0529 + 0.0722*0.0908
= 0.007037 + 0.037834 + 0.006556 = 0.051427.
Contrast white bg: (1.05)/(0.051427+0.05) = 1.05/0.101427 = 10.35. 

Now let me think about the CTA button. Non-featured cards CTA: background #1a2233, text white. Featured card CTA: background #2563eb, text white. Both pass.

Wait, but requirement 5: each `.cta` at least 44px tall and wide. I'll set min-height 44px, min-width 44px, display inline-block/block.

Let me also handle focus states for accessibility (outline).

Now, no horizontal scroll at 320px. Use box-sizing border-box, max-width container, padding. The `.pricing` container should have padding. Cards use width 100% within grid. With gaps, ensure it fits. At 320px with 1 column, card width should be ≥90% of `.pricing`. Since card is a grid item spanning full column, it'll be ~100% minus padding. Good.

Let me set `.pricing` with a max-width and centered, with padding.

Let me write the CSS.

```css
*, *::before, *::after {
  box-sizing: border-box;
}

:root {
  --bg: #eef2f8;
  --card-bg: #ffffff;
  --ink: #1a2233;
  --body: #334155;
  --accent: #2563eb;
  --border: #d6dce8;
}

body {
  margin: 0;
  background: var(--bg);
  color: var(--ink);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
}

main {
  max-width: 1080px;
  margin: 0 auto;
  padding: clamp(1.5rem, 4vw, 3.5rem) 1.25rem;
}

h1 {
  text-align: center;
  margin: 0 0 0.25em;
  font-size: clamp(1.75rem, 4vw, 2.5rem);
  color: var(--ink);
}

.pricing {
  display: grid;
  grid-template-columns: 1fr;
  gap: 1.5rem;
  align-items: stretch;
}

@media (min-width: 640px) {
  .pricing {
    grid-template-columns: repeat(2, 1fr);
  }
}

@media (min-width: 1024px) {
  .pricing {
    grid-template-columns: repeat(3, 1fr);
  }
}

.card {
  display: flex;
  flex-direction: column;
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-top-width: 2px; /* thinner than 3px for non-featured */
  border-radius: 14px;
  padding: 1.75rem;
  min-height: 0;
}

.card h2 {
  margin: 0 0 0.25em;
  font-size: 1.4rem;
  color: var(--ink);
}

.price {
  margin: 0 0 1rem;
  font-size: 2rem;
  font-weight: 800;
  color: var(--ink);
}

.price small {
  font-size: 1rem;
  font-weight: 600;
  color: var(--body);
}

.card ul {
  margin: 0 0 1.5rem;
  padding-left: 1.2rem;
  flex: 1 1 auto;
}

.card li {
  margin: 0.4rem 0;
  color: var(--body);
}

.cta {
  margin-top: auto;
  display: inline-block;
  min-height: 44px;
  min-width: 44px;
  padding: 0.75rem 1.1rem;
  text-align: center;
  text-decoration: none;
  font-weight: 700;
  border-radius: 10px;
  background: var(--ink);
  color: #ffffff;
  transition: filter 0.15s ease;
}

.cta:hover {
  filter: brightness(1.08);
}

.cta:focus-visible {
  outline: 3px solid #0b3ea8;
  outline-offset: 2px;
}

/* Featured */
.card.featured {
  border-top-width: 4px;
  border-top-color: var(--accent);
  box-shadow: 0 12px 30px rgba(20, 40, 90, 0.12);
}

.card.featured .cta {
  background: var(--accent);
  color: #ffffff;
}

.badge {
  display: inline-block;
  margin: 0 0 0.75rem;
  padding: 0.3rem 0.85rem;
  background: var(--accent);
  color: #ffffff;
  font-size: 0.85rem;
  font-weight: 700;
  border-radius: 999px;
  align-self: flex-start;
}

@media (prefers-reduced-motion: reduce) {
  * { transition: none !important; }
}
```

Wait, I need to double check the border-top-width. Non-featured: I set `border-top-width: 2px` in `.card`. Featured overrides to 4px. Good, 2 < 3 and 4 ≥ 3.

But wait — there's a subtlety. The `.card` has `border: 1px solid var(--border)` which sets all borders to 1px, then `border-top-width: 2px` overrides top to 2px. Good.

Now the featured card uses flex column with badge at top, then h2, price, ul, cta. The badge uses `align-self: flex-start`.

Let me make sure the price small text contrast. #334155 on white = 10.35, good.

Now let me verify the grid for 2-column: Basic (col1 row1), Pro (col2 row1), Team (col1 row2). Yes.

Equal height: grid stretches rows; within a row all cards equal height. But requirement says equal width ±2px and equal height ±2px for 3-col layout. Since all cards have same content structure but different feature counts? Let me make feature counts similar so heights match even with different content. Actually heights depend on content. To ensure equal height ±2px, I should make content equal. Let me give each card the same number of features (4 each) so they naturally equalize via grid stretch. Since grid stretches to equal height anyway, content differences won't matter for the box height — the box stretches to tallest. So all three in a row have identical height regardless. Good. Width: repeat(3,1fr) gives equal widths. Gap uniform. Good.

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
  <main>
    <h1>Pricing</h1>
    <div class="pricing" role="region" aria-labelledby="pricing-title">
      <article class="card">
        <h2>Basic</h2>
        <p class="price">€9 <small>/ month</small></p>
        <ul>
          <li>1 project</li>
          <li>5 GB storage</li>
          <li>Email support</li>
          <li>Basic analytics</li>
        </ul>
        <a class="cta" href="#signup-basic">Choose Basic</a>
      </article>

      <article class="card featured">
        <span class="badge">Most popular</span>
        <h2>Pro</h2>
        <p class="price">€19 <small>/ month</small></p>
        <ul>
          <li>Unlimited projects</li>
          <li>100 GB storage</li>
          <li>Priority support</li>
          <li>Advanced analytics</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>

      <article class="card">
        <h2>Team</h2>
        <p class="price">€49 <small>/ month</small></p>
        <ul>
          <li>Everything in Pro</li>
          <li>Unlimited storage</li>
          <li>Dedicated manager</li>
          <li>SSO &amp; audit logs</li>
        </ul>
        <a class="cta" href="#signup-team">Choose Team</a>
      </article>
    </div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Wait, requirement says `<p class="price">` (e.g. "€9 / month"). I used `<small>` inside. That's fine, still shows "€9 / month". But the text content "€9 / month" — the small is a child. The text is "€9 / month". Good. Actually let me reconsider—maybe simpler to just put "€9 / month" directly. But the small tag is fine and accessible. Let me keep it but ensure it reads well. Actually to be safe and match example exactly, I'll keep the small for styling the "/ month" part.

Hmm, but requirement: "a `<p class="price">` (e.g. "€9 / month")". The example suggests the price text. Having a nested small is fine; the visible text is "€9 / month". Good.

Now app.js. Task says JavaScript optional. I'll add a small enhancement that doesn't break anything—maybe nothing, or a minimal accessible enhancement. Let me add a small script that adds nothing harmful. Actually, to keep it safe, I'll add a minimal script that does something useful, like handling in-page anchor smooth scroll or just a no-op console. But requirement 7 accessibility and 6 no scroll. Let me add a small enhancement: ensure anchor links scroll smoothly. But that could be optional. I'll include a minimal, safe script.

Actually, I'll keep app.js minimal but functional—maybe add a small enhancement to set a data attribute or handle focus. Let me just include a harmless, useful script.

Let me add script that adds aria-current or just logs. I'll do a small enhancement: smooth scroll for in-page anchors.

```js
// Progressive enhancement: smooth in-page scrolling for anchor links.
document.addEventListener("click", function (e) {
  const link = e.target.closest && e.target.closest("a[href^='#']");
  if (!link) return;
  const id = link.getAttribute("href").slice(1);
  const target = document.getElementById(id);
  if (target) {
    e.preventDefault();
    target.scrollIntoView({ behavior: "smooth", block: "start" });
    target.focus?.({ preventScroll: true });
  }
});
```

This is safe and optional.

Now let me double-check contrast for the focus outline color #0b3ea8 on white — not critical since it's a focus ring, but fine.

Let me verify no horizontal scroll at 320px. Body has no fixed width. main max-width 1080, padding 1.25rem each side. At 320px, main width = min(1080, 320) - 2.5 = 317.5. .pricing full width. Card 1fr. Good, no overflow. The clamp padding might be large on big screens but at 320 it's clamp(1.5rem,4vw,3.5rem) → 4vw of 320 = 12.8px ≈ 1.26rem, so padding ~1.5rem. Good.

Let me verify the viewport meta is present. Yes.

Now, one concern: requirement 4 says "each card at least 90% of the `.pricing` width" below 640px. With grid-template-columns: 1fr and gap, the single column card width = 100% of pricing minus 0 gaps. So 100% ≥ 90%. Good.

Also "viewport 1024px and wider: 3 columns on one row, cards of equal width (±2px) and equal height (±2px)". repeat(3,1fr) equal widths. Heights equal via stretch. Good.

Let me also ensure the featured card has top border at least 3px (4px) and others thinner (2px). Good.

I think it's complete. Let me also double check the badge is visible and the featured card clearly distinguished.

One more: accessibility — ensure headings order: h1 then h2s. Good. Provide lang="en". Good.

Let me also add aria-label to region? I used role="region" aria-labelledby pointing to h1 id. But h1 has no id. Let me add id="pricing-title" to h1 and reference. Or simpler: add aria-label. I'll add id to h1.

Let me finalize.

Actually, the `<main>` with h1 — I'll add id to h1 for aria-labelledby.

Let me write final files.

I'll double-check the price element: `<p class="price">€9 <small>/ month</small></p>`. Renders "€9 / month". Good.

Let me reconsider whether the small inside price affects contrast—small uses var(--body) #334155, contrast 10.35. Good.

Finalize.