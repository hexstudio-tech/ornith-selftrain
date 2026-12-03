Let me build this pricing section. Let me carefully go through all the requirements.

1. A `<main>` with an `<h1>` "Pricing" and a container `<div class="pricing">` that uses CSS Grid.

2. Inside `.pricing`, exactly 3 `<article class="card">`, in order: Basic, Pro, Team. Each card has:
   - `<h2>` with plan name
   - `<p class="price">` (e.g. "€9 / month")
   - `<ul>` with at least 3 features
   - link `<a class="cta" href="#signup-basic">Choose Basic</a>`

3. Pro card also has class `featured`, contains `<span class="badge">Most popular</span>`, top border at least 3px; other cards top border thinner than 3px.

4. Layout:
   - 1024px+: 3 columns on one row, equal width (±2px), equal height (±2px)
   - 640-1023px: 2 columns (Basic and Pro first row, Team below)
   - below 640px: 1 column, stacked, each card at least 90% of `.pricing` width

5. Each `.cta` at least 44px tall and wide.

6. No horizontal scrolling at 320px viewport.

7. No WCAG 2 A/AA violations (color contrast).

Let me think about the grid layout.

For 3 columns with equal width on one row, I want the cards to be equal width. Using `grid-template-columns: repeat(3, 1fr)` gives equal columns. But I need to control the order for the 2-column layout.

For the 2-column layout (640-1023px): Basic and Pro on first row, Team below. With `grid-template-columns: repeat(2, 1fr)` and 3 items, the natural order would place Basic at position 1, Pro at position 2, Team at position 3 (which wraps to start of row 2). That works naturally! So no need for explicit placement.

For 1-column: `grid-template-columns: 1fr`.

For equal height: grid items stretch by default (`align-items: stretch`), so all cards in a row have equal height. Good.

Now, the equal width ±2px requirement. With `repeat(3, 1fr)` they should be exactly equal. Let me make sure there's no gap causing issues. Actually gaps are fine, they're distributed equally.

Let me think about the min-width for 320px viewport. With `repeat(3, 1fr)` and gap, at 320px width, each card would be about (320 - 2*gap)/3. If gap is 20px, that's (320-40)/3 = 93px. That might be too tight but shouldn't cause horizontal scroll as long as content doesn't overflow. The price text "€9 / month" is short. Feature text might wrap. Let me make sure text wraps properly.

Actually, to avoid horizontal scroll, I should ensure `box-sizing: border-box` and that content wraps. Let me use `min-width: 0` on grid items to allow text wrapping.

Let me write the CSS.

```css
:root {
  --bg: #0f172a;
  --card-bg: #ffffff;
  --text: #1e293b;
  --muted: #475569;
  --accent: #2563eb;
  --accent-dark: #1d4ed8;
  --featured-bg: #1e293b;
  --featured-text: #f1f5f9;
  --badge-bg: #f59e0b;
  --badge-text: #1e293b;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
}

main {
  max-width: 1080px;
  margin: 0 auto;
  padding: 3rem 1rem;
}

h1 {
  text-align: center;
  font-size: clamp(1.75rem, 4vw, 2.5rem);
  margin-bottom: 2rem;
}

.pricing {
  display: grid;
  grid-template-columns: 1fr;
  gap: 1.5rem;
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
  background: var(--card-bg);
  color: var(--text);
  border-radius: 12px;
  padding: 1.5rem;
  border-top: 1px solid transparent;
  display: flex;
  flex-direction: column;
  min-width: 0;
}

.card h2 {
  margin: 0 0 0.5rem;
  font-size: 1.25rem;
}

.price {
  font-size: 2rem;
  font-weight: 700;
  margin: 0 0 1rem;
}

.card ul {
  list-style: none;
  padding: 0;
  margin: 0 0 1.5rem;
  flex: 1;
}

.card li {
  padding: 0.4rem 0;
  color: var(--muted);
}

.cta {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 44px;
  min-width: 44px;
  padding: 0.75rem 1.25rem;
  text-decoration: none;
  color: #ffffff;
  background: var(--accent);
  border-radius: 8px;
  margin-top: auto;
  text-align: center;
}

.cta:hover {
  background: var(--accent-dark);
}

/* Featured card */
.card.featured {
  border-top: 4px solid var(--badge-bg);
  background: var(--featured-bg);
  color: var(--featured-text);
  position: relative;
}

.card.featured h2,
.card.featured .price {
  color: #ffffff;
}

.card.featured li {
  color: #cbd5e1;
}

.card.featured .cta {
  background: var(--badge-bg);
  color: var(--badge-text);
}

.card.featured .cta:hover {
  background: #d97706;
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
  padding: 0.25rem 0.75rem;
  border-radius: 999px;
}
```

Wait, let me check color contrast.

For the featured card, background is `#1e293b` (dark slate). Text color `#ffffff` (white) on `#1e293b`: contrast ratio is high, good.

The `.cta` for featured has background `#f59e0b` (amber) and text `#1e293b`. Contrast of `#1e293b` on `#f59e0b`: Let me compute. Actually amber #f59e0b is a medium color. Let me check contrast with dark text #1e293b.

#f59e0b: RGB (245, 158, 11)
#1e293b: RGB (30, 41, 59)

Luminance calculation... Let me approximate. The amber is fairly bright. Dark text on amber should pass AA for large text but for normal text we need 4.5:1.

Let me compute more precisely.

Relative luminance:
For each channel, normalize to [0,1], apply inverse sRGB.

Amber #f59e0b:
R = 245/255 = 0.9608
G = 158/255 = 0.6196
B = 11/255 = 0.0431

Linearize:
R: ((0.9608+0.055)/1.055)^2.4 = (1.0158/1.055)^2.4 = (0.9629)^2.4
ln(0.9629) = -0.0378, *2.4 = -0.0907, exp = 0.9133
G: ((0.6196+0.055)/1.055)^2.4 = (0.6746/1.055)^2.4 = (0.6394)^2.4
ln(0.6394) = -0.4473, *2.4 = -1.0735, exp = 0.3417
B: ((0.0431+0.055)/1.055)^2.4 = (0.0981/1.055)^2.4 = (0.0930)^2.4
ln(0.0930) = -2.375, *2.4 = -5.70, exp = 0.00334

L_amber = 0.2126*0.9133 + 0.7152*0.3417 + 0.0722*0.00334
= 0.1941 + 0.2443 + 0.00024
= 0.4387

Dark text #1e293b:
R = 30/255 = 0.1176
G = 41/255 = 0.1608
B = 59/255 = 0.2314

Linearize:
R: ((0.1176+0.055)/1.055)^2.4 = (0.1726/1.055)^2.4 = (0.1636)^2.4
ln(0.1636) = -1.810, *2.4 = -4.344, exp = 0.01297
G: ((0.1608+0.055)/1.055)^2.4 = (0.2158/1.055)^2.4 = (0.2046)^2.4
ln(0.2046) = -1.587, *2.4 = -3.808, exp = 0.02221
B: ((0.2314+0.055)/1.055)^2.4 = (0.2864/1.055)^2.4 = (0.2715)^2.4
ln(0.2715) = -1.304, *2.4 = -3.130, exp = 0.04371

L_dark = 0.2126*0.01297 + 0.7152*0.02221 + 0.0722*0.04371
= 0.002757 + 0.01589 + 0.003156
= 0.02180

Contrast ratio = (L_light + 0.05) / (L_dark + 0.05)
= (0.4387 + 0.05) / (0.02180 + 0.05)
= 0.4887 / 0.07180
= 6.80

That's above 4.5, so AA passes for the featured CTA. Good.

Now the regular CTA: white text on `#2563eb` (blue).
#2563eb: R=37, G=99, B=235
R = 37/255 = 0.1451
G = 99/255 = 0.3882
B = 235/255 = 0.9216

Linearize:
R: ((0.1451+0.055)/1.055)^2.4 = (0.2001/1.055)^2.4 = (0.1897)^2.4
ln(0.1897) = -1.662, *2.4 = -3.990, exp = 0.01851
G: ((0.3882+0.055)/1.055)^2.4 = (0.4432/1.055)^2.4 = (0.4201)^2.4
ln(0.4201) = -0.8674, *2.4 = -2.082, exp = 0.1247
B: ((0.9216+0.055)/1.055)^2.4 = (0.9766/1.055)^2.4 = (0.9257)^2.4
ln(0.9257) = -0.07726, *2.4 = -0.1854, exp = 0.8308

L_blue = 0.2126*0.01851 + 0.7152*0.1247 + 0.0722*0.8308
= 0.003935 + 0.08919 + 0.05999
= 0.1531

White L = 1.0
Contrast = (1.0 + 0.05)/(0.1531 + 0.05) = 1.05/0.2031 = 5.17

Above 4.5, AA passes. Good.

Now the muted text on white card: `#475569` on `#ffffff`.
#475569: R=71, G=85, B=105
R = 71/255 = 0.2784
G = 85/255 = 0.3333
B = 105/255 = 0.4118

Linearize:
R: ((0.2784+0.055)/1.055)^2.4 = (0.3334/1.055)^2.4 = (0.3160)^2.4
ln(0.3160) = -1.152, *2.4 = -2.766, exp = 0.06293
G: ((0.3333+0.055)/1.055)^2.4 = (0.3883/1.055)^2.4 = (0.3681)^2.4
ln(0.3681) = -0.9994, *2.4 = -2.398, exp = 0.09093
B: ((0.4118+0.055)/1.055)^2.4 = (0.4668/1.055)^2.4 = (0.4425)^2.4
ln(0.4425) = -0.8154, *2.4 = -1.957, exp = 0.1413

L_muted = 0.2126*0.06293 + 0.7152*0.09093 + 0.0722*0.1413
= 0.01338 + 0.06503 + 0.01020
= 0.08861

White = 1.0
Contrast = 1.05/(0.08861+0.05) = 1.05/0.13861 = 7.57

Good, passes AA.

Now the body background is dark `#0f172a` with text... wait, the cards are white so text on cards is fine. But the main background is dark. The h1 is on the dark background. Let me set h1 color to white or light.

h1 color: Let me use white `#ffffff` on `#0f172a`. That's high contrast. Good.

Actually, let me reconsider the body text color. The body has dark background. The cards are white. The h1 should be light. Let me set h1 to white.

Let me also make sure the featured card text (li) color `#cbd5e1` on `#1e293b`:
#cbd5e1: R=203, G=213, B=225
R = 203/255 = 0.796
G = 213/255 = 0.835
B = 225/255 = 0.882

Linearize:
R: ((0.796+0.055)/1.055)^2.4 = (0.851/1.055)^2.4 = (0.8066)^2.4
ln(0.8066) = -0.215, *2.4 = -0.516, exp = 0.597
G: ((0.835+0.055)/1.055)^2.4 = (0.890/1.055)^2.4 = (0.8436)^2.4
ln(0.8436) = -0.1702, *2.4 = -0.4085, exp = 0.6647
B: ((0.882+0.055)/1.055)^2.4 = (0.937/1.055)^2.4 = (0.8882)^2.4
ln(0.8882) = -0.1185, *2.4 = -0.2844, exp = 0.7526

L_cbd = 0.2126*0.597 + 0.7152*0.6647 + 0.0722*0.7526
= 0.1269 + 0.4754 + 0.05434
= 0.6566

Dark bg #1e293b L = 0.02180 (computed earlier)
Contrast = (0.6566+0.05)/(0.02180+0.05) = 0.7066/0.07180 = 9.84

Great, passes.

Now let me think about the min-width 90% requirement for the 1-column layout. "each card at least 90% of the `.pricing` width". With `grid-template-columns: 1fr` and gap, the single column takes full width minus... actually with one column, the gap doesn't reduce it (gap is between tracks, only one track so no gap). So the card is 100% of pricing width minus padding/border. That's ≥90%. Good. But wait, I need to make sure the card doesn't have margins that reduce it. It shouldn't.

Actually, let me reconsider. With `grid-template-columns: 1fr`, the single track fills the container. The card stretches to fill it. So it's 100%. Good.

Now for the equal width ±2px at 1024px+. With `repeat(3, 1fr)` and gap 1.5rem (24px), the total gap is 2*24 = 48px. Each track = (container - 48)/3. All equal. Good. But the container has max-width 1080px. At exactly 1024px viewport with padding 1rem each side, container width = 1024 - 32 = 992px. Each track = (992-48)/3 = 944/3 = 314.67px. Equal. Good.

Equal height ±2px: grid stretches items by default. Since all cards have the same content structure (h2, price, ul with 3 li, a), they should be equal height. But if feature text length differs, the ul might have different heights. Let me make the feature text similar length, or better, use `align-items: stretch` (default) so they all equal the tallest. Since grid stretches by default, all cards in a row get the same height = max height. So ±2px is satisfied. Good.

Now let me handle the CTA min-width 44px. Inline-flex with min-height 44px and padding. The text "Choose Basic" is longer, so width will be >44px. Good. But I set min-width 44px which is fine.

Now, no horizontal scroll at 320px. Let me check the 1-column mobile layout. Card is 1fr = full width. Content wraps. Should be fine. Let me make sure `overflow-x` isn't an issue. Body has `margin: 0`. The main has padding. Let me add `overflow-x: hidden` to body just in case? Actually better to not force it. Let me ensure content wraps. With `min-width: 0` on cards and text wrapping, it should be fine.

Let me also consider the `.cta` text might be long. "Choose Team" etc. At 320px single column, card width ~320px minus padding 3rem (48px) = 272px. CTA text "Choose Team" fits. Good.

Now let me think about accessibility:
- lang="en" ✓
- semantic main, article, h1, h2 ✓
- alt? No images.
- Color contrast ✓ (checked)
- Focus states for CTA? Let me add visible focus for accessibility. Add `:focus-visible`.
- The badge is a span, fine.

Let me add focus-visible styles.

Also, I should make sure links have visible focus rings.

Let me add:
```css
.cta:focus-visible {
  outline: 3px solid #fbbf24;
  outline-offset: 2px;
}
```

Now, about the JavaScript. The task says JavaScript optional. But there's an app.js file. I could add a small enhancement, like updating the price or something. But it's optional. Let me add a minimal, useful enhancement that doesn't break anything. Maybe I'll leave app.js minimal or add a small enhancement.

Actually, let me add a small enhancement: a "selected plan" indicator or dynamic year in price. But the requirement says prices like "€9 / month". Let me keep it simple. I could add a subtle enhancement where clicking a CTA shows a confirmation. But that might be overkill. Let me add a minimal JS that does something accessible, like setting aria-current or logging.

Actually, to be safe and not introduce issues, let me add a small enhancement that's clearly beneficial: a keyboard-accessible enhancement or a small feature. Let me add a "Most popular" is already in HTML. 

Hmm, let me think. The task says "JavaScript optional". I'll add a minimal enhancement to app.js that enhances the section without breaking requirements. For example, I could add a feature where the featured card is announced, or add a simple "select plan" behavior.

Let me add a small enhancement: clicking a CTA updates a visually-hidden status message. That's a nice accessible pattern. But it requires markup. Alternatively, I keep app.js minimal but functional.

Actually, I'll add a subtle enhancement that doesn't affect the layout requirements: a small script that adds a `data-plan` attribute or handles focus. Let me keep it simple but meaningful.

Let me add a "plan selector" enhancement where clicking a card selects it (adds aria-pressed or a class) — but that changes layout potentially. Let me avoid changing the card classes.

I think the safest is to add a minimal enhancement: a live region that announces when a plan is chosen. Let me add a `<p role="status" aria-live="polite">` in main, hidden until content. And app.js sets its text on CTA click.

But wait — I shouldn't add markup that breaks requirements. Adding a live region is fine and improves accessibility. Let me do that.

Actually, let me reconsider whether to touch app.js at all. The instructions say "JavaScript optional". If I add JS, I need to make sure it doesn't break anything. A minimal enhancement is fine. Let me add the live region approach.

Let me finalize the HTML:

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
    <p class="sr-only" id="plan-status" role="status" aria-live="polite"></p>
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
          <li>100 GB storage</li>
          <li>Priority support</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>
      <article class="card">
        <h2>Team</h2>
        <p class="price">€49 / month</p>
        <ul>
          <li>Everything in Pro</li>
          <li>Admin dashboard</li>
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

Wait, the badge is inside the featured article. The badge has `position: absolute`. The featured card has `position: relative`. So the badge is positioned relative to the card. Good. But the badge with top: -14px will stick out above the card. That's fine visually.

Now, the sr-only class. Let me add it to CSS:
```css
.sr-only {
  position: absolute;
  width: 1px;
  height: 1px;
  padding: 0;
  margin: -1px;
  overflow: hidden;
  clip: rect(0, 0, 0, 0);
  white-space: nowrap;
  border: 0;
}
```

Now app.js:
```js
// Enhance the pricing section: announce selected plan to screen readers.
document.addEventListener("DOMContentLoaded", function () {
  const status = document.getElementById("plan-status");
  const links = document.querySelectorAll(".cta");
  links.forEach(function (link) {
    link.addEventListener("click", function (event) {
      if (status) {
        status.textContent = "You chose " + link.textContent.trim() + ".";
      }
    });
  });
});
```

Hmm, but the href is `#signup-basic` which would jump. That's fine. Actually the click handler doesn't preventDefault, so it'll navigate to the anchor. That's acceptable. But maybe I should preventDefault since there's no signup section. Actually it doesn't matter much. Let me leave navigation working since href points to anchors. Actually, to avoid the page jumping, maybe preventDefault. But the requirement doesn't mention signup sections. I'll leave it as is; clicking will jump to a non-existent anchor, harmless.

Actually, let me keep it simpler and just enhance. It's fine.

Wait, but should I even add the status region? It adds an accessible live region which is good. But let me make sure it doesn't affect layout. sr-only hides it. Good.

Let me reconsider the equal-height requirement more carefully. Grid items stretch by default via `align-items: stretch`. So all three cards in a row have equal height. Good. But I should make sure I'm not setting `align-self` or something that breaks it. I'm not. Good.

One concern: the badge is absolutely positioned, so it doesn't affect the card's height. Good. The card height is determined by content.

Let me reconsider the top border requirement: "top border at least 3px wide" for Pro, "other cards have a top border thinner than 3px". My featured card has `border-top: 4px solid`. Others have `border-top: 1px solid transparent`. 4px ≥ 3px ✓. 1px < 3px ✓. Good.

But wait, the badge is positioned at top: -14px, overlapping the border area. That's fine.

Now let me double check the 2-column layout order. Grid auto-placement, row-major. Item 1 (Basic) → row 1, col 1. Item 2 (Pro) → row 1, col 2. Item 3 (Team) → row 2, col 1. So Basic and Pro on first row, Team below. ✓ Matches requirement.

Now, the equal width requirement only applies to 1024px+ (3 columns). In 2-column, widths are equal too (repeat(2,1fr)) but not required. Fine.

Let me verify no horizontal scroll. At 320px: main has padding 1rem each side = 32px. Content width = 320-32 = 288px. Card 1fr = 288px. CTA "Choose Team" — let me estimate width. Font size default ~16px, "Choose Team" ~11 chars. At 16px, each char ~8px, 11 chars ~88px + padding 2.5rem (40px) = 128px. Fits in 288px. Good.

Price "€49 / month" at 2rem (32px) font — that's the price, large. "€49 / month" ~ 12 chars at 32px = ~384px? That could overflow! Let me check. At 32px font, average char width is roughly half the font size for proportional fonts, so ~16px per char. 12 chars * 16px = 192px. Plus the card width 288px. Fits. But "€" might be wide. Let me use `overflow-wrap: break-word` or ensure wrapping. Actually prices with spaces will wrap: "€49 / month" has spaces so it can wrap. With word-break, it wraps at spaces. Should be fine. But to be safe, let me add `overflow-wrap: anywhere` to price or the card.

Actually, let me be careful. Let me add `overflow-wrap: break-word` to `.card` or specific elements to prevent overflow. Actually the price "€49 / month" — the spaces allow wrapping. The word "month" at 32px is ~5 chars * 16px = 80px, fits. So wrapping at spaces works. I think it's fine. But to be extra safe, I'll add `word-break: break-word` or `overflow-wrap` on the card.

Hmm, but `word-break: break-all` could make text look bad. Let me use `overflow-wrap: break-word` which only breaks long words that don't fit. Since spaces exist, normal wrapping handles it. I'll add it to be safe.

Let me reconsider: at 320px with 1 column, is there really risk? Let me compute more carefully. Actually the viewport is 320px. The card width = 320 - 32 (main padding) = 288px. Actually wait, does main have max-width? Yes max-width 1080px, but at 320px it's 288px content. Card = 288px.

Price font 2rem = 32px. "€49 / month": 
- € : ~16-20px
- 4, 9 : ~16px each
- space, /, space : ~8-10px each
- month : ~80px

Total without wrapping ≈ 18+16+16+8+10+8+80 = ~156px. Fits in 288px. Good, no overflow even without wrapping. Phew.

But on the featured card, price is white on dark, same sizing. Fine.

Actually, let me reduce risk by keeping price at 2rem but ensuring wrapping. I'll add `overflow-wrap: break-word` to the card. Harmless.

Now let me reconsider the featured card border. I set `border-top: 4px solid var(--badge-bg)`. The badge sits at top:-14px centered. Good.

Let me also make sure the featured card's absolute badge doesn't cause the card to not stretch or something. It won't since it's out of flow.

Now, let me reconsider whether the badge should be inside the article (yes, requirement says "contains a visible span.badge"). Good.

Let me also double-check: "The Pro card also has the class featured, contains a visible span.badge, and has a top border at least 3px wide". ✓

Let me also verify the `.cta` min 44x44. min-height 44px, min-width 44px. With padding, actual is larger. ✓

Now let me reconsider the accessibility of the featured badge. It's a span with text "Most popular". Screen readers will read it. Fine. Some might put it before h2 so it's announced first. I put badge before h2. Good order.

Let me also add `aria-label`? Not needed.

Let me finalize colors and make the design clean.

Let me reconsider body text color. Body background dark. The cards contain all text. h1 is on dark bg. Let me set h1 to light color. I'll set h1 color to white.

Also the sr-only status region is fine.

Let me write the final CSS. I want to make sure it's clean and meets all requirements.

Let me reconsider the gap and equal width. Actually, I realize I should double check: requirement says "cards of equal width (±2px) and equal height (±2px)". With CSS grid repeat(3, 1fr), widths are mathematically equal (0px difference). Heights stretched to equal. Good.

Let me also think: should the cards have a consistent look? Yes.

Let me write it all out.

One more: focus-visible for links. Let me add a general focus style.

Let me also ensure the page doesn't have a default body margin causing issues. I set body margin 0.

Let me write final files.

Actually, let me reconsider the `min-width: 0` on `.card`. In a grid, by default grid items have `min-width: auto` which for text content prevents shrinking below content width, potentially causing overflow. Setting `min-width: 0` allows them to shrink and text to wrap. This helps prevent horizontal scroll. Good. I'll keep it.

But wait, with `min-width: 0` and `display: flex flex-direction: column`, the flex container can shrink its children. The CTA has min-width 44px. Text inside wraps. Good.

Let me also add `overflow-wrap: break-word` to be safe.

Let me finalize.

For app.js, let me keep the live region enhancement. Actually, let me reconsider—do I want the click to also not navigate? The href="#signup-basic" — if I preventDefault, the anchor won't work, but there's no signup section anyway. Let me just leave navigation. Actually, to make the enhancement cleaner and avoid the page jumping to nonexistent anchor (which could be jarring), I'll preventDefault. But then the link's default behavior is suppressed. That's fine for a demo. Hmm, but some might argue links should navigate. Since there's no target, I'll preventDefault and announce. Let me do that.

Actually, let me keep it minimal and not preventDefault, to preserve link semantics. The jump to #signup-basic (nonexistent) is harmless. But it might cause a flash. Let me preventDefault to keep the page stable, and rely on the live region for feedback. This is a reasonable enhancement.

Let me write:

```js
document.addEventListener("DOMContentLoaded", function () {
  var status = document.getElementById("plan-status");
  var links = document.querySelectorAll(".pricing .cta");

  links.forEach(function (link) {
    link.addEventListener("click", function (event) {
      event.preventDefault();
      if (status) {
        status.textContent = "You chose " + link.textContent.trim() + ".";
      }
    });
  });
});
```

This is fine. forEach on NodeList works in modern browsers.

Now let me write the final answer with all three files.

Let me

Time is up. Stop thinking and write the final answer now.