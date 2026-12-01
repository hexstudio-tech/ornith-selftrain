Let me build this responsive pricing section. I need to edit all three files.

Let me think about the requirements carefully.

1. A `<main>` with an `<h1>` "Pricing" and a container `<div class="pricing">` that uses CSS Grid.

2. Inside `.pricing`, exactly 3 `<article class="card">`, in order: Basic, Pro, Team. Each card has:
   - `<h2>` with plan name
   - `<p class="price">` (e.g. "€9 / month")
   - `<ul>` with at least 3 features
   - link `<a class="cta" href="#signup-basic">Choose Basic</a>` (Pro: `#signup-pro` / "Choose Pro", Team: `#signup-team` / "Choose Team")

3. Pro card also has class `featured`, contains visible `<span class="badge">Most popular</span>`, top border at least 3px wide; other cards have top border thinner than 3px.

4. Layout of `.pricing`:
   - 1024px and wider: 3 columns on one row, equal width (±2px) and equal height (±2px)
   - 640px to 1023px: 2 columns (Basic and Pro first row, Team below)
   - below 640px: 1 column, cards stacked, each card at least 90% of `.pricing` width

5. Each `.cta` at least 44px tall and 44px wide.

6. No horizontal scrolling at 320px viewport.

7. No WCAG 2 A/AA accessibility violations (colour contrast included).

Let me think about the CSS Grid for the layout.

For 3 columns on one row: `grid-template-columns: repeat(3, 1fr)`.

For 2 columns (Basic and Pro first row, Team below): I need Basic in column 1, Pro in column 2, Team spanning... wait. With 2 columns, row 1 = Basic (col 1), Pro (col 2). Row 2 = Team. Team should probably span both columns, or just be in column 1. Let me think.

Actually, to get "Basic and Pro on the first row, Team below", I can use explicit placement or `auto-flow`. With `grid-auto-flow: row` and 2 columns, the first 3 items would go: item1 col1, item2 col2, item3 col1 row2. That gives Basic col1, Pro col2, Team col1 row2. Team would only be in column 1, leaving column 2 empty. 

But it might look better if Team spans both columns. Let me use explicit placement to be safe and control the layout.

Actually, let me use explicit grid placement for clarity.

For the 2-column layout, I'll set:
- Basic: grid-column 1
- Pro: grid-column 2
- Team: grid-column 1 / -1 (span both)

But wait, if I use explicit placement with `grid-template-columns: repeat(2, 1fr)`, Team spanning both columns works.

Hmm, but the requirement says "2 columns (Basic and Pro on the first row, Team below)". It doesn't say Team must span both. But spanning is more natural. Let me make Team span both columns for a balanced look.

Actually, let me reconsider. If I use `grid-template-columns: repeat(3, 1fr)` always and control with placement, that might be cleaner. Let me think.

Option: Always use `grid-template-columns: repeat(3, 1fr)`.
- Wide (1024+): Basic col 1, Pro col 2, Team col 3.
- Medium (640-1023): Basic col 1, Pro col 2, Team col 1 / -1 (span cols 1-3).
- Small (<640): single column, each card spans all 3 columns (or just block).

This is clean. Let me do this.

For equal height, grid items are stretched by default (`align-items: stretch`), so all cards in a row will be equal height. Good.

For equal width ±2px: with `1fr` columns and equal gaps, they'll be equal width.

Now let me think about the CSS.

```css
:root {
  --bg: #ffffff;
  --text: #1a1a2e;
  --muted: #4a4a5a;
  --accent: #2d5a27; /* dark green for good contrast */
  ...
}
```

Let me pick colors with good contrast. WCAG AA requires 4.5:1 for normal text, 3:1 for large text.

Let me use:
- Background: white `#ffffff`
- Text: dark `#1a1a2e` (very dark blue/navy) — contrast against white is high.
- Accent for CTA: I'll use a dark green `#2d5a27` on white text. Let me check contrast. Actually let me use a darker green or just use the dark text color for buttons.

Let me compute contrast for `#2d5a27` on white.
- #2d5a27 = rgb(45, 90, 39).
- Relative luminance: 
  - R: 45/255 = 0.1765 → linear: ((0.1765+0.055)/1.14)^2.4 ... let me use the sRGB formula.
  - For each channel c in [0,1]: if c <= 0.03928, c/12.92, else ((c+0.055)/1.14)^2.4.
  - R: 0.1765 → ((0.1765+0.055)/1.14)^2.4 = (0.2315/1.14)^2.4 = (0.2031)^2.4. ln(0.2031) = -1.594, *2.4 = -3.825, exp = 0.0218.
  - G: 90/255 = 0.3529 → ((0.3529+0.055)/1.14)^2.4 = (0.4079/1.14)^2.4 = (0.3578)^2.4. ln(0.3578) = -1.028, *2.4 = -2.467, exp = 0.0847.
  - B: 39/255 = 0.1529 → ((0.1529+0.055)/1.14)^2.4 = (0.2079/1.14)^2.4 = (0.1824)^2.4. ln(0.1824) = -1.702, *2.4 = -4.084, exp = 0.0168.
  - L = 0.2126*0.0218 + 0.7152*0.0847 + 0.0722*0.0168 = 0.00463 + 0.06058 + 0.00121 = 0.0664.
- White L = 1.0.
- Contrast = (1.0 + 0.05) / (0.0664 + 0.05) = 1.05 / 0.1164 = 9.02:1. 

That's great for white text on this green. So `#2d5a27` green with white text works.

For the badge "Most popular" — I want it visible with good contrast. Let me use a dark background. Maybe dark green or navy. Let me use `#2d5a27` background with white text, or a different accent. Let me use a navy `#1a1a2e` badge with white text — contrast is very high.

Actually, to make it stand out, maybe a slightly different color. Let me use the green for the featured card's accent.

Let me structure:
- Body background: `#f4f5f7` (light gray) with white cards.
- Card background: white.
- Card text: `#1a1a2e` headings, `#4a4a5a` muted body text.
- CTA buttons: green `#2d5a27` with white text.
- Featured card: maybe a subtle different border color, badge, etc.

Let me check contrast for muted text `#4a4a5a` on white.
- #4a4a5a = rgb(74, 74, 90).
- R: 74/255 = 0.2902 → ((0.2902+0.055)/1.14)^2.4 = (0.3452/1.14)^2.4 = (0.3028)^2.4. ln(0.3028) = -1.194, *2.4 = -2.866, exp = 0.0569.
- G: same as R = 0.0569.
- B: 90/255 = 0.3529 → 0.0847 (from before).
- L = 0.2126*0.0569 + 0.7152*0.0569 + 0.0722*0.0847 = 0.01210 + 0.04070 + 0.00611 = 0.0589.
- Contrast = 1.05 / (0.0589+0.05) = 1.05/0.1089 = 9.64:1. 

Good, that's fine for normal text.

For headings `#1a1a2e` on white — very high contrast, fine.

Let me also make sure the price text is large enough or high contrast. Price like "€9 / month" — I'll make it large (e.g., 2.5rem) which counts as large text (3:1 minimum). But I'll use dark color anyway for safety.

Now let me also handle the viewport meta and ensure no horizontal scroll at 320px. I'll use `box-sizing: border-box`, `width: 100%` on container, and avoid fixed widths. Cards use `width: 100%` within grid cells.

For the 1-column layout, "each card at least 90% of the `.pricing` width" — with single column grid, cards will be ~100% minus gap. Good.

Let me write the CSS.

```css
*, *::before, *::after {
  box-sizing: border-box;
}

:root {
  --bg: #f4f5f7;
  --card-bg: #ffffff;
  --text: #1a1a2e;
  --muted: #4a4a5a;
  --accent: #2d5a27;
  --accent-text: #ffffff;
  --featured-border: #2d5a27;
  --thin-border: #cfd2d9;
  --radius: 12px;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
}

main {
  max-width: 1100px;
  margin: 0 auto;
  padding: 3rem 1.25rem;
}

h1 {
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
  display: flex;
  flex-direction: column;
  background: var(--card-bg);
  border: 1px solid var(--thin-border);
  border-top-width: 4px; /* wait, need Pro >=3px, others <3px */
  border-radius: var(--radius);
  padding: 1.75rem;
  ...
}
```

Wait, requirement 3: Pro has top border at least 3px, others thinner than 3px. So default card top border should be < 3px, e.g., 1px or 2px. Featured gets >= 3px, e.g., 4px or 5px.

Let me set default `.card { border-top-width: 2px; }` and `.card.featured { border-top-width: 5px; }`. But I'm using `border: 1px solid` shorthand which sets border-top-width to 1px. I need to override. Let me be explicit.

Let me use `border: 1px solid var(--thin-border)` then `.card.featured { border-top-width: 5px; border-top-color: var(--accent); }`.

Actually the shorthand `border: 1px solid` sets all borders to 1px. Then `.card.featured { border-top-width: 5px; }` overrides top. Good.

Now the card flex layout to push CTA to bottom:
```css
.card {
  display: flex;
  flex-direction: column;
}
.card h2 { margin: 0 0 0.5rem; }
.price { margin: 0 0 1rem; font-size: 2rem; font-weight: 700; color: var(--text); }
.price small { font-size: 1rem; font-weight: 400; color: var(--muted); }
.card ul {
  list-style: none;
  margin: 0 0 1.5rem;
  padding: 0;
  flex: 1;
}
.card li {
  padding: 0.5rem 0;
  border-bottom: 1px solid var(--thin-border);
  color: var(--muted);
}
.card li:last-child { border-bottom: none; }
.cta {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 44px;
  min-width: 44px;
  padding: 0.75rem 1.25rem;
  text-decoration: none;
  color: var(--accent-text);
  background: var(--accent);
  border-radius: 8px;
  font-weight: 600;
  margin-top: auto;
}
```

Wait, `.cta` is an `<a>` element. `display: inline-flex` with min-width 44px and min-height 44px. But inline-flex might not respect min-width for block layout... Actually with `margin-top: auto` in a flex column, it pushes to bottom. And `min-width: 44px` ensures width. But since it's in a flex column that stretches, the CTA will take full card width typically (block-level). Let me use `display: flex` (block-level) so it stretches to full width, with min-width 44px. Actually `display: flex` on an `<a>` makes it a block box that fills the container width. Good. min-height 44px ensures height.

Let me use `display: flex`.

Badge:
```css
.badge {
  display: inline-block;
  padding: 0.25rem 0.75rem;
  background: var(--accent);
  color: var(--accent-text);
  border-radius: 999px;
  font-size: 0.8rem;
  font-weight: 600;
  margin-bottom: 1rem;
}
```

Featured card styling:
```css
.card.featured {
  border-top-width: 5px;
  border-top-color: var(--accent);
  box-shadow: 0 10px 30px rgba(0,0,0,0.08);
}
.card.featured .cta {
  background: var(--accent);
}
```

Now media queries.

Wide (1024+): default 3 columns.

```css
@media (max-width: 1023px) {
  .pricing {
    grid-template-columns: repeat(2, 1fr);
  }
  .pricing .card:nth-child(3) {
    grid-column: 1 / -1;
  }
}

@media (max-width: 639px) {
  .pricing {
    grid-template-columns: 1fr;
  }
  .pricing .card {
    width: 100%;
  }
}
```

Wait, but for the 2-column layout, I need Basic and Pro on first row, Team below. With `grid-template-columns: repeat(2, 1fr)` and default row flow:
- Basic (1st) → row1 col1
- Pro (2nd) → row1 col2
- Team (3rd) → row2 col1

Then `.card:nth-child(3) { grid-column: 1 / -1; }` makes Team span both columns. 

But wait, there's a subtlety. If Team spans `1 / -1`, it occupies both columns of row 2. Good.

For equal height in wide layout, grid stretch handles it.

For the medium layout, Basic and Pro are equal height (same row). Team spans full width on its own row.

Now, the requirement "cards of equal width (±2px) and equal height (±2px)" for wide. With `repeat(3, 1fr)` and equal gaps, widths are equal. Heights equal via stretch. Good.

Let me double check the "at least 90% of .pricing width" for small layout. With single column and `grid-template-columns: 1fr`, each card is 100% of the grid cell, which is 100% of `.pricing` width (minus padding if any, but grid cells include). Actually the card fills the cell. With `width: 100%` it's fine. 100% >= 90%. Good.

Now horizontal scroll at 320px. The `.pricing` grid with `repeat(3, 1fr)` — at 320px, each column is (320 - 2*1.5rem gap)/3. 1.5rem = 24px, so 3 gaps = 72px. (320-72)/3 = 82.6px per column. That's narrow but shouldn't cause horizontal scroll since grid is `1fr` and container is within body. But content inside (ul li) might overflow if too long. Let me make sure text wraps. `word-break` or just rely on wrapping. Feature text like "Unlimited projects" will wrap. Should be fine.

Actually, let me reconsider the small viewport. At 320px, the media query `max-width: 639px` applies, so single column. Good. Cards stack. No horizontal scroll.

But wait — the wide layout `repeat(3, 1fr)` is the default (no media query needed for wide). At 320px, the medium query (max-width 1023px) overrides to 2 columns, then small query (max-width 639px) overrides to 1 column. Good cascade.

Let me also ensure `.pricing` doesn't overflow. It's a grid, children are `1fr`, so no overflow unless content overflows. Let me add `overflow-wrap: break-word` or ensure images/text wrap. No images. Text wraps naturally.

Let me also add focus styles for accessibility (visible focus).

```css
.cta:focus-visible,
.card:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}
```

And the `<a>` needs accessible focus.

Now let me also think about the `<a class="cta">` being a link. For accessibility, links need visible focus indicator. I'll add `:focus-visible`.

Also, I should add `lang` already there. Good.

Let me also consider: the price element. Let me format as:
```html
<p class="price"><span class="amount">€9</span><span class="period"> / month</span></p>
```

Now let me write the HTML.

```html
<main>
  <h1>Pricing</h1>
  <div class="pricing">
    <article class="card">
      <h2>Basic</h2>
      <p class="price"><span class="amount">€9</span> <span class="period">/ month</span></p>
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
      <p class="price"><span class="amount">€19</span> <span class="period">/ month</span></p>
      <ul>
        <li>Unlimited projects</li>
        <li>100 GB storage</li>
        <li>Priority support</li>
        <li>Analytics dashboard</li>
      </ul>
      <a class="cta" href="#signup-pro">Choose Pro</a>
    </article>
    <article class="card">
      <h2>Team</h2>
      <p class="price"><span class="amount">€49</span> <span class="period">/ month</span></p>
      <ul>
        <li>Everything in Pro</li>
        <li>Unlimited members</li>
        <li>Dedicated manager</li>
      </ul>
      <a class="cta" href="#signup-team">Choose Team</a>
    </article>
  </div>
</main>
```

Wait, requirement says badge should be inside Pro card. I put it first. That's fine. But the badge is a `<span class="badge">`. Good.

Now, the title. The task says `<h1>` "Pricing". Title tag should be something meaningful.

Let me set `<title>Pricing</title>`.

Now app.js — it's optional. I can leave it empty or add something. The task says "JavaScript optional". I'll keep it minimal but maybe add a small enhancement. Actually, to be safe and not break anything, I'll add a tiny bit that doesn't interfere. But it's optional, so I could leave it empty. Let me add a minimal script that does something harmless, like adding a data attribute or nothing. Actually, I'll leave it essentially empty with a comment, or add a small enhancement.

Hmm, since it's optional and there's no specific requirement for JS, I'll add a minimal, safe script. Maybe nothing needed. But the file is linked. Let me add a simple no-op or a small enhancement like reading query params. I'll keep it minimal and safe.

Actually, let me add a small enhancement: nothing required, but I'll include a comment. Let me just leave a minimal file.

Let me reconsider the CSS for potential issues:

1. The `.card` uses `border: 1px solid var(--thin-border)`. Then `.card.featured { border-top-width: 5px; border-top-color: var(--accent); }`. Good.

2. Equal heights: grid `align-items: stretch` (default) makes cards equal height within a row. Good.

3. For the featured card to be visually prominent, extra shadow is fine.

Let me reconsider the 2-column layout. When Team spans 2 columns, the gap between rows is 1.5rem. Good.

One concern: In the 2-column layout, if Basic and Pro have different heights (they will if content differs), they stretch to equal height within row 1. Team is alone in row 2. Fine.

Let me also make sure the CTA `min-width: 44px` and `min-height: 44px`. With `display: flex` and it being block-level in the flex column, it stretches to card content width. min-width 44px is satisfied. Good.

Now let me reconsider accessibility for color contrast more carefully, especially:
- Muted text `#4a4a5a` on white card: 9.64:1 ✓ (≥4.5)
- Headings `#1a1a2e` on white: very high ✓
- CTA white text `#ffffff` on green `#2d5a27`: 9.02:1 ✓
- Badge white text on green: 9.02:1 ✓
- Price text `#1a1a2e`: high ✓
- `.period` muted `#4a4a5a`: 9.64:1 ✓

All good.

Let me also make sure the border color `#cfd2d9` — borders aren't text so contrast for text isn't required, but it should be visible. It's a light gray, visible on white. Fine.

Now, one more: focus-visible outlines. Let me add them.

Let me also add `scroll-margin` or skip anchors since they're `#` placeholders.

Let me finalize.

Actually, let me reconsider the grid for medium breakpoint. I want Basic and Pro on first row. Using explicit nth-child for Team to span. But there's a subtlety: with `grid-template-columns: repeat(2, 1fr)` and default auto-placement, the 3 items go into positions. Item 3 goes to row 2 col 1. Then I override item 3 to span both columns. This works.

Alternatively, I could use `grid-template-areas`:
```css
.pricing {
  grid-template-areas:
    "basic pro"
    "team team";
}
.card:nth-child(1) { grid-area: basic; }
.card:nth-child(2) { grid-area: pro; }
.card:nth-child(3) { grid-area: team; }
```
This is cleaner and explicit. But I need to keep the wide layout as 3 columns. Let me use grid-template-areas for each breakpoint.

Wide (default):
```css
.pricing {
  grid-template-columns: repeat(3, 1fr);
  grid-template-areas: "basic pro team";
}
.card:nth-child(1) { grid-area: basic; }
.card:nth-child(2) { grid-area: pro; }
.card:nth-child(3) { grid-area: team; }
```

Medium (max-width 1023px):
```css
.pricing {
  grid-template-columns: repeat(2, 1fr);
  grid-template-areas:
    "basic pro"
    "team team";
}
```
(The nth-child grid-area rules persist from default since I'm only overriding .pricing's grid-template-areas. Good, as long as I keep the nth-child rules in a base rule.)

Small (max-width 639px):
```css
.pricing {
  grid-template-columns: 1fr;
  grid-template-areas:
    "basic"
    "pro"
    "team";
}
.card { width: 100%; }
```

This is clean and explicit. Let me use this approach.

Let me write the nth-child grid-area in base CSS (applies to all), and override grid-template-columns/areas in media queries.

Now let me write everything out.

Let me reconsider the padding and container. `main { max-width: 1100px; margin: 0 auto; padding: 3rem 1.25rem; }`. The `.pricing` fills main content width. At 320px viewport, main content width = 320 - 2.5rem (40px) = 280px. Grid single column, card width ~280px. No horizontal scroll. Good.

Wait, but `main` max-width 1100px. At 320px it's 280px wide. Fine.

Let me also ensure body has no horizontal scroll: `overflow-x: hidden`? Better to just ensure content fits. I'll add `html { overflow-x: hidden; }` as a safety? That could hide actual overflow bugs. Let me instead ensure proper sizing. I'll add `box-sizing: border-box` globally and ensure no fixed-width elements. Should be fine.

Let me write final files.

For app.js, I'll add a minimal enhancement that's safe. Maybe nothing. Let me add a small script that adds aria-labels or does nothing harmful. Actually, I'll keep it minimal with a comment and a small no-op enhancement: ensure the page has no console errors. Let me just leave a comment.

Actually, let me add a tiny bit of JS to demonstrate it's wired, but harmless. I'll add a script that logs or sets something. Since it's optional, I'll keep it minimal but present.

Let me write:

```js
// Optional enhancement: nothing strictly required for the pricing section.
// Kept minimal and framework-free.
(function () {
  'use strict';
  // Ensure focus styles and any progressive enhancement could go here.
})();
```

That's fine.

Now let me reconsider one thing about requirement 5: "Each `.cta` is at least 44px tall and 44px wide." min-height: 44px, min-width: 44px. But when displayed as flex block filling width, width will be >= 44px (card content width is much larger). Height will be at least 44px due to padding (0.75rem top+bottom = 48px) plus min-height. Good. Actually padding 0.75rem = 12px * 2 = 24px, plus text height. Should exceed 44px. min-height ensures it. Good.

Let me also double-check: `display: flex` on `<a>` — block-level, fills width. Good.

Let me also verify the badge is visible and distinct. Green pill with white text. Good.

Let me also make sure `h2` inside card doesn't have extra margin issues. I'll reset margins.

Let me write the final CSS carefully.

```css
*, *::before, *::after {
  box-sizing: border-box;
}

:root {
  --bg: #f4f5f7;
  --card-bg: #ffffff;
  --text: #16182a;
  --muted: #4a4a5a;
  --accent: #2d5a27;
  --accent-text: #ffffff;
  --border: #d3d6de;
  --radius: 12px;
}

html {
  -webkit-text-size-adjust: 100%;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--text);
  line-height: 1.55;
}

main {
  max-width: 1120px;
  margin: 0 auto;
  padding: 3rem 1.25rem;
}

h1 {
  margin: 0 0 0.5rem;
  font-size: clamp(1.75rem, 4vw, 2.5rem);
  text-align: center;
}

.pricing-subtitle {
  text-align: center;
  color: var(--muted);
  margin: 0 0 2.5rem;
}
```

Hmm, I didn't plan a subtitle. Let me not add one to keep it simple, or add it. The task only requires h1 "Pricing". I'll skip subtitle.

Let me finalize without subtitle.

Let me write the full CSS now.

Actually, let me reconsider whether to include a visually hidden intro. Not needed.

Let me reconsider the price formatting. The example is "€9 / month". I'll render "€9 / month". Using spans for styling.

Final CSS:

```css
*, *::before, *::after {
  box-sizing: border-box;
}

:root {
  --bg: #f4f5f7;
  --card-bg: #ffffff;
  --text: #16182a;
  --muted: #4a4a5a;
  --accent: #2d5a27;
  --accent-text: #ffffff;
  --border: #d3d6de;
  --radius: 12px;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--text);
  line-height: 1.55;
}

main {
  max-width: 1120px;
  margin: 0 auto;
  padding: 3rem 1.25rem;
}

h1 {
  margin: 0 0 2.5rem;
  font-size: clamp(1.75rem, 4vw, 2.5rem);
  text-align: center;
}

.pricing {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  grid-template-areas:
    "basic pro team";
  gap: 1.5rem;
}

.pricing .card:nth-child(1) { grid-area: basic; }
.pricing .card:nth-child(2) { grid-area: pro; }
.pricing .card:nth-child(3) { grid-area: team; }

.card {
  display: flex;
  flex-direction: column;
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-top-width: 2px;
  border-radius: var(--radius);
  padding: 1.75rem;
}

.card h2 {
  margin: 0 0 0.5rem;
  font-size: 1.4rem;
}

.price {
  margin: 0 0 1.25rem;
  font-size: 2.25rem;
  font-weight: 700;
  color: var(--text);
}
.price .period {
  font-size: 1rem;
  font-weight: 500;
  color: var(--muted);
}

.card ul {
  margin: 0 0 1.5rem;
  padding: 0;
  list-style: none;
  flex: 1 1 auto;
}
.card li {
  padding: 0.6rem 0;
  border-bottom: 1px solid var(--border);
  color: var(--muted);
}
.card li::before {
  content: "✓";
  color: var(--accent);
  font-weight: 700;
  margin-right: 0.5rem;
}
.card li:last-child {
  border-bottom: none;
}

.badge {
  display: inline-block;
  align-self: flex-start;
  margin: 0 0 1rem;
  padding: 0.3rem 0.8rem;
  background: var(--accent);
  color: var(--accent-text);
  font-size: 0.8rem;
  font-weight: 600;
  border-radius: 999px;
}

.cta {
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: 44px;
  min-width: 44px;
  margin-top: auto;
  padding: 0.8rem 1.25rem;
  background: var(--accent);
  color: var(--accent-text);
  text-decoration: none;
  font-weight: 600;
  border-radius: 8px;
  transition: filter 0.15s ease;
}
.cta:hover {
  filter: brightness(1.08);
}

.card.featured {
  border-top-width: 5px;
  border-top-color: var(--accent);
  box-shadow: 0 12px 30px rgba(22, 24, 42, 0.10);
}

:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

@media (max-width: 1023px) {
  .pricing {
    grid-template-columns: repeat(2, 1fr);
    grid-template-areas:
      "basic pro"
      "team team";
  }
}

@media (max-width: 639px) {
  main {
    padding: 2rem 1rem;
  }
  .pricing {
    grid-template-columns: 1fr;
    grid-template-areas:
      "basic"
      "pro"
      "team";
  }
  .card {
    width: 100%;
  }
}
```

Wait, I need to double-check the `border-top-width: 2px` on default card. The `border: 1px solid` sets border-top-width to 1px, then I override to 2px. Good, 2px < 3px. Featured overrides to 5px >= 3px. Good.

Now, the `:focus-visible` global rule applies to all focusable elements. Good for accessibility.

Let me check the `align-self: flex-start` on badge — it's inside the card flex column, so it sits at top. Good.

Now, potential issue: In the featured card, the badge is the first child, then h2. The badge has margin-bottom 1rem. Good.

Let me verify equal height in wide layout. Grid stretch makes all 3 cards equal height. The `.cta` has `margin-top: auto` pushing it to bottom, so features end near bottom consistently. Good.

Now let me verify no horizontal scroll at 320px. Single column, card width 100%. Content: feature text wraps. The `✓` and text wrap. Should be fine. The price "€9 / month" — € is fine.

Let me check the `clamp` font-size doesn't cause overflow. h1 max 2.5rem = 40px, centered, fine.

I think this is solid. Let me also make sure the `<a>` has a distinct hover/focus. Done.

Let me reconsider: requirement 3 says "contains a visible `<span class="badge">Most popular</span>`". Visible means not hidden. It's a styled pill. Good.

Now, one concern about the badge contrast: white text on `#2d5a27` = 9.02:1. Good.

Let me also verify the checkmark color `#2d5a27` on white card — it's decorative-ish but has contrast 9:1, fine. It's inside `<li>` which has muted text. The checkmark is green, fine.

Let me reconsider: Should the price period be muted? Yes, `#4a4a5a` on white = 9.64:1. Good.

Now let me also double check the requirement "below 640px: 1 column, cards stacked, each card at least 90% of the `.pricing` width." With `grid-template-columns: 1fr` and `.card { width: 100% }`, card is 100% of grid cell = 100% of `.pricing` content width. ≥90%. Good.

Actually, `.card { width: 100% }` in the small query — but grid items already fill the column. The explicit width is harmless and ensures ≥90%. Good.

Alright. Let me also add `min-width: 0` to card to allow shrinking? In a single column grid, no shrinking needed. In 3-column, `1fr` columns, content wraps. Should be fine. But to be safe against overflow in narrow 2-col layout, I could add `min-width: 0` to `.card`. Let me add it.

Actually in grid, by default grid items have `min-width: auto` which can cause overflow if content is too wide. Feature text like "Unlimited projects" at small widths might overflow if it can't wrap. But text wraps by default (white-space normal). The checkmark + text wraps. So no overflow. But to be safe, add `min-width: 0` to `.card`. Let me add it.

Hmm, but `.cta` is `display: flex` with text "Choose Team" — wraps? No, it's a button-like link; text won't wrap (no word-break), but the link is short. Fine.

Let me add `min-width: 0` to `.card`.

Also, I realize I should double check: does `grid-template-areas` with nth-child work when media query changes only `.pricing`'s areas? Yes, the nth-child grid-area assignments persist (they're in base CSS and not overridden). Good.

Let me finalize.

For app.js, keep minimal.

Let me write out all three files.

Actually, let me reconsider the title. I'll set `<title>Pricing Plans</title>` or just "Pricing". I'll use "Pricing Plans".

Let me also verify the HTML structure once more and that script tag is at end of body (it is).

One more: I should ensure the page has a proper viewport meta (it does).

Let me also reconsider: the task says "No WCAG 2 A/AA accessibility violations (colour contrast included)." I've addressed contrast. Also need:
- lang attribute ✓ (en)
- h1 ✓
- alt? No images.
- Link text descriptive ✓ ("Choose Basic" etc.)
- Focus visible ✓
- Semantic elements ✓ (main, article, h1/h2)
- Color not sole means of distinction — the featured card uses border + badge + shadow, not just color. Good.

I think it's complete. Let me write the files.

Let me reconsider the featured card's visual distinction beyond color: it has a thicker top border (5px), a badge, and a shadow. Good, multiple cues.

Let me write final answer.

Actually, let me reconsider the `.cta` width. When `display: flex` and block-level, it fills the card's content box width. min-width 44px is a floor. In narrow single column (280px at 320px viewport), card content width ~ 280 - 3.5rem padding (56px) = 224px. CTA ~224px wide. Fine, ≥44px.

Height: min-height 44px + it's a block. Good.

Alright, finalizing.

Let me reconsider whether to keep app.js truly empty or add something. I'll add a small, safe, self-contained enhancement that doesn't affect layout—maybe nothing. I'll keep a minimal IIFE with a comment. That's acceptable since JS is optional.

Let me write everything.