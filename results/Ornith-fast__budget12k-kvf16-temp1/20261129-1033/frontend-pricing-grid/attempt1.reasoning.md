Let me build this responsive pricing section. Let me carefully go through the requirements.

1. A `<main>` with an `<h1>` "Pricing" and a container `<div class="pricing">` that uses CSS Grid (`display: grid`).

2. Inside `.pricing`, exactly 3 `<article class="card">`, in this order: Basic, Pro, Team. Each card has:
   - an `<h2>` with the plan name,
   - a `<p class="price">` (e.g. "€9 / month"),
   - a `<ul>` with at least 3 features,
   - and a link `<a class="cta" href="#signup-basic">Choose Basic</a>` (`#signup-pro` / "Choose Pro", `#signup-team` / "Choose Team").

3. The Pro card also has the class `featured`, contains a visible `<span class="badge">Most popular</span>`, and has a top border at least 3px wide; the other cards have a top border thinner than 3px.

4. Layout of `.pricing`:
   - viewport 1024px and wider: 3 columns on one row, cards of equal width (±2px) and equal height (±2px);
   - 640px to 1023px: 2 columns (Basic and Pro on the first row, Team below);
   - below 640px: 1 column, cards stacked, each card at least 90% of the `.pricing` width.

5. Each `.cta` is at least 44px tall and 44px wide.

6. No horizontal scrolling at a 320px-wide viewport.

7. No WCAG 2 A/AA accessibility violations (colour contrast included).

Let me think about the accessibility requirements:
- The badge must be "visible" - so it needs to be visually visible.
- Colour contrast must be adequate (at least 4.5:1 for text, 3:1 for large text).
- Links must have distinguishable colour from surrounding text.

Let me think about the CSS Grid layout.

For 3 columns:
```css
.pricing {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 20px;
}
```

For 640px to 1023px: 2 columns (Basic and Pro on first row, Team below). With `repeat(2, 1fr)`, the items flow: item 1 (Basic), item 2 (Pro), item 3 (Team). So first row = Basic + Pro, second row = Team + empty. That works naturally.

For below 640px: 1 column.

Equal height requirement: CSS Grid makes all cells in a row equal height by default (stretch is the default align-items value). So cards in the same row will have equal height. Good.

But wait, requirement 4 says for 1024px and wider: "cards of equal width (±2px) and equal height (±2px)". With `repeat(3, 1fr)` and default stretch, all cards are equal width and equal height. Good.

Let me think about the "each card at least 90% of the `.pricing` width" for below 640px. With 1 column and the card being a grid item, it will stretch to fill the container width. So it should be 100% minus gaps. That's fine, at least 90%.

Actually, let me make sure. The card inside a grid item stretches to the full width of the grid column. The grid column is the full width minus gaps. So card width ≈ 100% - gap. That's well over 90%.

Now for the border. Pro card has `border-top: 4px solid ...` (at least 3px). Others have `border-top: 2px solid ...` (thinner than 3px).

Let me now think about accessibility and colour contrast. I'll use a light background with dark text.

Let me design:
- Body background: #ffffff (white)
- Card background: #ffffff with a border/shadow
- Text: #1a1a1a (very dark, good contrast)
- Primary button (cta): dark background, light text. E.g., background #111827, text #ffffff. Good contrast.
- Featured card: maybe a different background to stand out, like #f8fafc or a light tint.

Let me pick colors carefully for contrast.

For the CTA button: If I use a light text on dark bg, need dark bg. Let me use:
- CTA default: background #1f2937 (dark gray), text #ffffff. Contrast: #ffffff on #1f2937. #1f2937 is quite dark, contrast is high (around 11:1). Good.
- CTA featured (Pro): could be a brand color. Let me use #2563eb (blue) with white text. #2563eb on #fff... contrast of #2563eb (#37, #99, #eb) on white. Luminance of #2563eb: Let me estimate. It's a medium blue, contrast on white is about 3.9:1 for text. That might be too low for normal text but large text is fine. Hmm, for a button with medium text size, 3.9:1 is below 4.5:1. Let me check more carefully.

Actually let me just use darker colors to be safe.

Let me reconsider. I want good contrast. Let me use:
- CTA: background #111827 (near black), text white. Very high contrast.
- Featured card background: maybe a subtle tint. Let me use #f0f9ff (very light blue) or keep it same but add badge.

Actually, to make the Pro card "featured" visually, I'll:
- Add a badge "Most popular" at the top (visible, maybe with a distinct background like #2563eb blue and white text, or a gold/orange).
- Add border-top 4px.
- Maybe a subtle background difference.
- Maybe a shadow.

Let me make the badge background a darker color for contrast. E.g., badge background #111827 with white text, or a deep purple. Let me use #4338ca (indigo) with white text — good contrast.

Wait, the badge is "visible". It must not be visually hidden. Let me make it prominent.

Let me think about the whole design again. Let me keep it clean and professional.

Palette:
- Background: #ffffff
- Text: #1f2937 (dark slate) — good on white.
- Muted text: #4b5563 — contrast on white ~ 7:1. Good.
- Card border: #e5e7eb
- Featured badge bg: #111827, text #ffffff (or a brand accent)
- CTA bg: #111827, text #ffffff
- CTA featured bg: #1d4ed8 (deeper blue), text #ffffff

Let me verify contrasts:
- #1f2937 on #ffffff: #1f2937 = (31, 41, 55). Relative luminance... Let me just trust it's high (~12:1). Good.
- #4b5563 on #ffffff: (75, 85, 99). Contrast ~ 7:1. Good.
- #ffffff on #111827: (17, 24, 39). Very dark, white text ~ 14:1. Good.
- #ffffff on #1d4ed8: (29, 78, 216). This is a strong blue. Contrast ~ 4.6:1. Should be OK for AA. Let me verify.

Let me compute the contrast ratio for #ffffff on #1d4ed8.

For #ffffff: R=255, G=255, B=255.
Linearize: each channel = (c/255)^2.2 approx, or use sRGB formula:
For c <= 0.03928: c/12.92, else ((c+0.055)/1.055)^2.4.
255/255 = 1.0 -> ((1+0.055)/1.055)^2.4 = 1.0. L_white = 1.0.

For #1d4ed8: R=29, G=78, B=216.
R: 29/255 = 0.1137 -> ((0.1137+0.055)/1.055)^2.4 = (0.1601)^2.4. ln(0.1601) = -1.831, *2.4 = -4.394, exp = 0.01235.
G: 78/255 = 0.3059 -> ((0.3059+0.055)/1.055)^2.4 = (0.3421)^2.4. ln(0.3421) = -1.0724, *2.4 = -2.574, exp = 0.0761.
B: 216/255 = 0.847 -> ((0.847+0.055)/1.055)^2.4 = (0.8549)^2.4. ln(0.8549) = -0.1568, *2.4 = -0.3763, exp = 0.6864.

L = 0.2126*0.01235 + 0.7152*0.0761 + 0.0722*0.6864
= 0.002625 + 0.05443 + 0.04956
= 0.1066.

Contrast = (1.0 + 0.05) / (0.1066 + 0.05) = 1.05 / 0.1566 = 6.70. 

So #ffffff on #1d4ed8 is ~6.7:1. Great, well above AA.

Actually, let me double check with a simpler well-known value. #2563eb on white is about 3.9:1. So white on #1d4ed8 (darker) would be higher. 6.7:1 sounds reasonable. Good.

Now the badge. Let me use a deep color. Let me use #111827 (near black) with white text, or maybe a nice indigo #4338ca. Let me compute #4338ca:
Actually simpler to use a dark color for the badge. Let me use #1e293b (slate-800) with white text — high contrast. Or I could make it a blue. Let me use #2563eb blue with white text — but that's only 3.9:1 which fails AA for normal text. So use darker blue #1e40af maybe.

#1e40af on white: Let me just use white text on #1e40af. That's a darker blue. Contrast ~ 6.9:1? Let me not overthink; I'll use #111827 (near black) for the badge to be safe, but that's less "brand". 

Hmm, let me make the badge stand out with a color but keep contrast. Let me use background #4338ca (indigo-700) with white text.

Compute #4338ca = (67, 56, 202).
R: 67/255 = 0.2627 -> ((0.2627+0.055)/1.055)^2.4 = (0.3012)^2.4. ln(0.3012)=-1.2, *2.4=-2.88, exp=0.0561.
G: 56/255 = 0.2196 -> ((0.2196+0.055)/1.055)^2.4 = (0.2603)^2.4. ln(0.2603)=-1.3455, *2.4=-3.229, exp=0.0397.
B: 202/255 = 0.792 -> ((0.792+0.055)/1.055)^2.4 = (0.8028)^2.4. ln(0.8028)=-0.2197, *2.4=-0.5273, exp=0.5901.
L = 0.2126*0.0561 + 0.7152*0.0397 + 0.0722*0.5901
= 0.01193 + 0.02839 + 0.04261 = 0.08293.
Contrast white on #4338ca = 1.05/0.13293 = 7.9. Good, that's fine.

So badge bg #4338ca, text white → 7.9:1. 

Now the featured card — I want it to look special. Let me give it a slightly different background like #f5f3ff (light indigo tint) and a border. And the CTA becomes the blue #1e40af or #1d4ed8.

Let me finalize colors:
- body background: #ffffff
- card background: #ffffff
- card border: #e5e7eb (1px)
- text color: #111827 (very dark slate, high contrast on white)
- muted/feature text: #374151 (dark slate) contrast on white ~ 10:1. Good.
- badge bg: #4338ca, text white
- featured card bg: #f5f3ff (light indigo) — badge white on #4338ca fine.
- CTA default bg: #111827, text white
- CTA featured bg: #4338ca, text white (or keep consistent). Let me make featured CTA bg #1e40af to distinguish. Actually, let me make the featured CTA the same brand but maybe the border-top color. Hmm.

Actually let me keep it simpler and cleaner:
- CTA default: bg #111827, text #ffffff.
- CTA featured: bg #4338ca, text #ffffff. (indigo)
- Featured card: bg #f5f3ff, border-top 4px solid #4338ca, badge #4338ca white.

Wait, but the featured CTA with indigo bg #4338ca and text white — contrast 7.9:1. Good.

Let me make sure the default CTA (bg #111827) looks fine vs the featured one. Yes, they'll look different.

Now for hover/focus states — I should add focus styles for accessibility (keyboard focus). Let me add `:focus-visible` outline.

Let me also ensure the links (CTA) are distinguishable. Dark bg with white text is clearly distinguishable.

Now let me think about the badge positioning. The requirement says "contains a visible `<span class="badge">Most popular</span>`". It should be visible. Let me place it at the top of the card, maybe as an absolutely positioned pill at the top, or just a span at the top of the card content. To be safe and ensure it's "visible" and takes up space, I'll put it at the top inside the card. Let me make it a pill that sits at the top center or top left.

Actually, a common pattern is an absolutely positioned badge at the top of the card. But if I use absolute positioning, it might overflow or be positioned relative to the card. Let me make the card `position: relative` and position the badge at top. But that could cause layout issues with equal heights. Let me instead just put the badge inline at the top of the card with margin, or use a flex layout within the card.

Let me use a flex column layout for the card:
```css
.card {
  display: flex;
  flex-direction: column;
}
```
Then h2, price, ul, cta. The badge can go right after opening tag, before h2.

Actually, let me put the badge as the first child, styled as a pill at the top.

Let me write the CSS.

```css
* {
  box-sizing: border-box;
}

:root {
  --bg: #ffffff;
  --text: #111827;
  --muted: #374151;
  --card-border: #e5e7eb;
  --accent: #4338ca;
  --accent-dark: #1e40af;
  --featured-bg: #f5f3ff;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  color: var(--text);
  background: var(--bg);
  line-height: 1.5;
}

main {
  max-width: 1080px;
  margin: 0 auto;
  padding: 3rem 1.25rem;
}

h1 {
  text-align: center;
  font-size: 2rem;
  margin: 0 0 2rem;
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
  background: var(--bg);
  border: 1px solid var(--card-border);
  border-top: 2px solid var(--card-border);
  border-radius: 12px;
  padding: 1.5rem;
}

.card h2 {
  margin: 0 0 0.5rem;
  font-size: 1.35rem;
}

.price {
  font-size: 2rem;
  font-weight: 700;
  margin: 0 0 1rem;
}

.card ul {
  list-style: none;
  margin: 0 0 1.5rem;
  padding: 0;
  flex: 1;
}

.card li {
  padding: 0.5rem 0;
  color: var(--muted);
  border-top: 1px solid var(--card-border);
}

.card li:first-child {
  border-top: none;
}

.cta {
  display: inline-block;
  min-height: 44px;
  min-width: 44px;
  text-align: center;
  padding: 0.75rem 1.25rem;
  margin-top: auto;
  border-radius: 8px;
  text-decoration: none;
  color: #ffffff;
  background: var(--text);
  font-weight: 600;
  border: 2px solid transparent;
}

.cta:hover { background: #000000; }
.cta:focus-visible { outline: 3px solid var(--accent); outline-offset: 2px; }

/* Featured */
.card.featured {
  background: var(--featured-bg);
  border-top: 4px solid var(--accent);
}

.card .badge {
  position: absolute;
  top: -14px;
  left: 50%;
  transform: translateX(-50%);
  background: var(--accent);
  color: #ffffff;
  font-size: 0.8rem;
  font-weight: 700;
  padding: 0.25rem 0.75rem;
  border-radius: 999px;
  white-space: nowrap;
}

.card.featured .cta {
  background: var(--accent);
}
.card.featured .cta:hover { background: var(--accent-dark); }

/* Responsive */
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
```

Wait, there's an issue with the badge being `position: absolute` with `top: -14px`. This would make it overflow the card's top edge. This is fine visually but let me make sure it doesn't cause clipping. The card doesn't have overflow hidden, so it's fine. But with the border-top, the badge sits over the border area. Let me adjust. Actually let me reconsider whether to use absolute positioning.

The requirement says the badge is visible. Absolute positioning at top: -14px would make it overlap the border-top area and stick out above. That's a common design. But it might look odd with equal height requirement. Actually since it's absolutely positioned, it doesn't affect the card's height in the grid, so equal height is maintained. Good.

But wait, if I set `position: relative` on the card and the badge is absolutely positioned, it could overlap the border. Let me instead position it within the card at the top without overflowing, to be safe. Let me use a simpler approach: put the badge as a flex item at the top of the card.

Actually, let me reconsider. A badge that sits at the top center overlapping the border is a nice touch and common. But to be safe with the "visible" requirement and layout, let me just place it inline at the top of the card with margin. This guarantees visibility and no overflow issues.

Let me restructure the card to have the badge as first element:

```html
<article class="card">
  <span class="badge">Most popular</span>   <!-- only on featured -->
  <h2>Pro</h2>
  <p class="price">€19 / month</p>
  <ul>
    <li>...</li>
  </ul>
  <a class="cta" href="#signup-pro">Choose Pro</a>
</article>
```

For non-featured cards, no badge span. That's fine.

But then the badge takes up space at the top of the featured card, making it taller than others, which breaks equal height! Requirement 4 says equal height for 1024px+. Hmm.

Wait, the equal height requirement is within the grid — all cards in a row get the same height via stretch. Even if the featured card has more content (badge), all cards in the row stretch to the max height. So the featured card's badge just adds content that flows within the stretched height. The cards will all be equal height because grid stretches them. So it's fine.

Actually wait, let me reconsider. Grid items stretch to fill the row height by default (align-items: stretch). So even if content differs, all cards are the same height. The featured card with the badge will have its content flow to fill, which is fine as long as content isn't too long to overflow. With equal content mostly, it's fine.

But to be safe about equal heights, let me consider the absolute-positioned badge so it doesn't affect the flow and thus content heights. Actually, both approaches work because grid stretches. Let me keep it simple and use the absolute positioning for the badge so it overlays nicely and doesn't change content flow. That way the height is naturally equal and the badge is a nice overlay.

Hmm, but with `top: -14px`, the badge overlaps the border-top of the card. For non-featured cards there's no border-top accent, so no badge. Fine.

Let me reconsider the equal-width requirement: "cards of equal width (±2px)". With `repeat(3, 1fr)` and gaps, each card gets equal width. Grid items stretch to equal width within a row. Good.

Now let me reconsider the min-width 44px for cta. `min-width: 44px` and padding gives it width. But the requirement "at least 44px wide" — with text content, the cta will be wider than 44px. That's fine, "at least". And min-height: 44px ensures at least 44px tall. Good. But I set `display: inline-block`. The width will be based on content + padding. That's ≥ 44px. Good.

Actually, let me make cta `display: block` or keep inline-block with full width? The requirement is just min 44x44. Let me keep it as is but maybe make it stretch to full width for nicer look: `width: 100%` with min-width 44px. Actually if width:100%, it fills the card which is ≥ 44px wide. That's fine and looks better. But then min-width:44px is automatically satisfied. Let me set width: 100% on cta so it fills the card width. That guarantees ≥44px in all viewports (card is at least ~90% of container or 1fr which is wide). Actually at very narrow, 1fr could be small... but card is min ~ some width. Let me keep min-width:44px and width:100%.

Hmm wait, but if cta is width:100% and margin-top:auto, it pushes to bottom of card. Good for alignment.

Let me reconsider: should cta be aligned to bottom? Using margin-top:auto in a flex column pushes it down. That makes all cards' CTAs align at the bottom, which looks nice. Good.

Now, requirement 6: No horizontal scrolling at 320px viewport. Let me ensure the card width doesn't cause overflow. With grid 1fr and padding, and box-sizing border-box, cards should fit. The max-width on main helps. But at 320px, main is full width, pricing grid is 1 column, card fills width minus gaps. Card has padding 1.5rem each side = 3rem = 48px. At 320px viewport, card content width = 320 - 2*1.25rem(main padding=40) - gap(1.5rem=24) - 48 padding = 320-40-24-48 = 208px. Content fits. Good. No horizontal scroll.

But I should ensure no element exceeds viewport width. Let me add `overflow-x: hidden`? No, that's a hack. Let me just ensure box-sizing border-box and proper widths. Also the badge with white-space nowrap at top: -14px could overflow horizontally if card is narrow? The badge text "Most popular" is short, width maybe ~100px, centered. At top: -14px it might extend beyond card edges but that's vertical overflow upward, not horizontal scroll. Actually horizontal could be an issue if badge extends beyond viewport. Badge centered with translateX(-50%), so it extends equally both sides. If card is narrow and badge wider than card, it could extend beyond viewport edges → horizontal scroll. Let me guard: at narrow viewports, reduce or hide badge, or ensure it doesn't overflow. 

Hmm. Let me think. At 320px, card content width ~208px. Badge "Most popular" in 0.8rem (~12.8px) font, padding 0.75rem*2=16px... roughly 120px + maybe. Less than 208px, so fine. And it's centered, extends ~24px each side. Card is centered in main, so it won't reach viewport edge. Fine.

But to be safe, I could add overflow handling. Let me not over-engineer; the badge is fine.

Actually, wait — `top: -14px` means the badge is partly above the card. On a card with border-radius, the badge sits at top center. That's fine.

Let me reconsider: is absolute positioning the badge going to be "visible"? Yes, it's positioned and has background color. Good.

Now let me also double check: the requirement says Pro card has class `featured` AND contains the badge span. Both. Good.

Now the order: Basic, Pro, Team. Grid with 3 columns: row = Basic, Pro, Team. Good.
With 2 columns (640-1023): row1 = Basic, Pro; row2 = Team. Good (natural flow).
With 1 column: stacked Basic, Pro, Team. Good.

Now features — at least 3 per card. Let me write 3-4 features each.

Basic:
- 1 product
- 10GB storage
- Email support
- Up to 3 users

Let me do 3-4.

Basic:
- 1 project
- 5 GB storage
- Community support
- Up to 2 members

Pro:
- Unlimited projects
- 100 GB storage
- Priority email support
- Up to 20 members
- Analytics dashboard

Team:
- Everything in Pro
- Unlimited storage
- Dedicated account manager
- Unlimited members
- SSO & audit logs

Good, at least 3 each.

Prices: Basic "€9 / month", Pro "€19 / month", Team "€49 / month".

Now let me write the full HTML.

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
          <li>5&nbsp;GB storage</li>
          <li>Community support</li>
          <li>Up to 2 members</li>
        </ul>
        <a class="cta" href="#signup-basic">Choose Basic</a>
      </article>

      <article class="card featured">
        <span class="badge">Most popular</span>
        <h2>Pro</h2>
        <p class="price">€19 / month</p>
        <ul>
          <li>Unlimited projects</li>
          <li>100&nbsp;GB storage</li>
          <li>Priority email support</li>
          <li>Up to 20 members</li>
          <li>Analytics dashboard</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>

      <article class="card">
        <h2>Team</h2>
        <p class="price">€49 / month</p>
        <ul>
          <li>Everything in Pro</li>
          <li>Unlimited storage</li>
          <li>Dedicated account manager</li>
          <li>Unlimited members</li>
          <li>SSO &amp; audit logs</li>
        </ul>
        <a class="cta" href="#signup-team">Choose Team</a>
      </article>
    </div>
  </main>
  <script src="app.js"></script>
</body>
</html>```

Now app.js — it's optional. I can leave it empty or add a small enhancement. The task says "JavaScript optional". Let me add a minimal, harmless script that doesn't break anything, or leave empty. Since the task says edit app.js, I could add a small enhancement like setting aria attributes or a theme toggle, but it's optional. Let me add a small, safe enhancement: nothing required. But to "edit" it, I'll add a minimal script. Actually, leaving it empty is valid. But let me add a tiny bit of functionality that improves accessibility or UX without breaking anything. 

Maybe I'll add a simple script that ensures the CTA buttons have proper behavior, or a no-op. Let me keep it minimal and safe. I'll add a small enhancement: focus management or nothing. Actually, I'll just add a minimal script that does nothing harmful, or leave it empty. The instructions say reply with complete content of every file I change. If I don't change app.js, I don't need to include it. But it's cleaner to include a small enhancement.

Let me add a small, useful enhancement: when clicking a CTA, it's fine. I'll leave app.js essentially empty but with a comment, or add a small accessibility improvement. Let me add a script that adds a subtle enhancement: it sets the featured card's focus. Actually, simplest: leave a minimal no-op with a comment. 

Hmm, let me add something genuinely useful but safe: I could add keyboard accessibility or a "current plan" highlight. But that risks introducing issues. Let me keep it truly minimal — an empty IIFE or a comment. Actually, an empty file is fine. But the prompt says "Edit index.html, style.css and app.js." I'll include all three with final content.

Let me add a tiny, safe script that enhances accessibility — e.g., ensuring the page works. I'll write a small script that just logs or does nothing. Let me do:

```js
// Minimal enhancement: nothing required for the pricing section.
(function () {
  // The pricing section is fully functional with HTML and CSS only.
})();
```

That's safe.

Now let me reconsider the CSS for potential issues.

1. Equal height in grid: grid default align-items is stretch, so all cards stretch to row height. Good. But I also have `align-items: stretch` explicitly — fine.

2. The featured card with badge absolutely positioned — the badge doesn't affect height. Content flow fine.

3. Border-top: featured 4px, others 2px. "at least 3px" for featured ✓ (4px). "thinner than 3px" for others ✓ (2px). Good.

Wait, but I set `border-top: 2px solid var(--card-border)` on all cards, then override featured to 4px. But I also have `border: 1px solid var(--card-border)`. The border shorthand then border-top override: border-top sets just the top border to 4px, border-left/right/bottom stay 1px. Good.

Actually order matters: I set `border: 1px solid ...` then `border-top: 2px solid ...`. The border-top comes after, so top is 2px. Then featured override sets border-top to 4px. Good.

4. Focus-visible outline on cta. Good for keyboard accessibility.

5. The `<html lang="en">` is there. Good.

6. The `<title>` should be descriptive: "Pricing". Good.

7. Links have clear contrast — white on dark/indigo. Good.

8. Should I add aria-label to the nav/section? There's no nav. The main has h1. Good.

Let me reconsider accessibility requirement 7: "No WCAG 2 A/AA accessibility violations (colour contrast included)." 

Let me double-check all text contrast:
- h1 "Pricing": #111827 on #ffffff. #111827 = (17,24,39). Very dark. Contrast ~ 16:1. ✓
- h2 plan names: #111827 on white (or #f5f3ff for featured). On white ✓. On featured bg #f5f3ff, #111827 still very dark, ✓.
- price: #111827 on white/featured. ✓
- features (li): I set color var(--muted) = #374151. On white ~ 10:1 ✓. On featured #f5f3ff ~ 10:1 ✓.
- badge text white on #4338ca: 7.9:1 ✓.
- cta text white on #111827: ~15:1 ✓. On featured cta #4338ca: 7.9:1 ✓.
- li border-top 1px #e5e7eb: that's a decorative line, fine.

All good.

Let me reconsider the muted color #374151 contrast. #374151 = (55,65,81). Luminance... contrast on white around 9-10:1. ✓.

Now, one more: the li has a top border separating features. That's cosmetic. The li color is muted. Good.

Let me reconsider whether I need the badge to have `position: absolute`. If I keep card `position: relative`, badge absolute works. Let me ensure the card is `position: relative`. Yes I set it.

But there's a subtlety: with `top: -14px`, the badge is positioned 14px above the card's top border. The card has border-radius 12px. The badge sits at top center. The border-top of featured is 4px accent. The badge overlaps that region. That looks fine.

Actually, let me reconsider the vertical position. If top: -14px and badge height ~ 26px (0.5rem padding top+bottom = 8+8=16, +font... line-height ~ 1.2*12.8=15, total ~31px). Half is ~15px. Centered at top:-14px means center 14px above card top. The badge spans from -14-15.5 to -14+15.5 = -29.5 to +1.5. So it extends 29.5px above card top and 1.5px into card top. That's a pill straddling the top edge. Common and fine.

Hmm, actually to make it centered nicely on the top edge, maybe top should be such that the pill is centered on the border. Let me set top to ~ -50% transform and top: 50%? That's more complex. Let me just do a cleaner approach:

```css
.card .badge {
  position: absolute;
  top: 0;
  left: 50%;
  transform: translate(-50%, -50%);
  ...
}
```
This centers the badge vertically on the card's top edge. That's cleaner. The badge will straddle the top border. Good.

Let me use that.

Now let me also double check that the badge doesn't cover the h2 title. With transform translate(-50%, -50%) and top:0, the badge is centered on the top edge, so it's above the h2. Good, as long as card padding-top (1.5rem=24px) > half badge height (~15px). Yes, 24 > 15, so badge is above the content. Good.

Actually wait, the badge centered at top:0 (card's padding box top). The card content starts at padding-top=24px. The badge bottom edge is at 0 + 15.5 = 15.5px, which is within the padding area (above 24px). So badge sits in the padding region, above the h2. Good. And it extends ~14.5px above the card top edge. Fine.

Let me finalize.

One concern: the `border-top: 4px` on featured and the badge centered at top:0 — the badge overlaps the 4px border. Visually fine.

Let me also make sure grid gap doesn't cause equal-width issue. `repeat(3, 1fr)` with gap. All three columns equal width by definition of fr. Cards stretch to column width. Equal width within ±2px ✓.

Let me also reconsider: "equal height (±2px)". Grid stretches all rows to the tallest item's height, and within a row all items get that height. So equal height ✓ (0px difference, well within ±2px).

Now, let me write the final CSS with good comments and polish.

Let me reconsider body/font and the main max-width. At 1024px+, with 3 columns and gap 1.5rem and main max-width 1080px and padding 1.25rem, each card ~ (1080 - 2*20 - 24)/3 = (1080-40-24)/3 = 1016/3 = 338px. Good, reasonable card width.

Let me also add a subtle shadow to cards for polish, and maybe a hover effect. Optional. Let me add a light shadow and a hover lift for polish but keep it subtle and ensure it doesn't break contrast. I'll add box-shadow.

Actually, keep it clean. Let me add a subtle shadow to featured card to distinguish.

Let me also handle the `:focus-visible` — good.

Let me reconsider: should the CTA have `border: 2px solid transparent`? That prevents layout shift on focus outline. Not necessary but fine. Actually with outline-offset it's fine without. Let me remove the border to keep it clean, or keep for stability. I'll keep border for no-shift. Actually outline doesn't cause layout shift. Let me remove border for cleanliness. Eh, I'll leave a minimal border transparent to avoid shift. It doesn't hurt.

Let me reconsider the hover for cta default: background #000000 (pure black) on... the cta text is white, so white on black is max contrast, fine. Hover darkens #111827 → #000. Fine.

Featured cta hover: #4338ca → #1e40af (darker). White text contrast still fine.

Let me also add hover for cards: subtle shadow. Optional. I'll add a gentle hover.

Let me write final.

Actually, let me reconsider requirement 5 more carefully: "Each `.cta` is at least 44px tall and 44px wide." min-height:44px ensures height. For width, I set width:100% so it fills card width (which is >44px at all breakpoints). But to be safe at very narrow, I keep min-width:44px. With width:100% and min-width:44px, the effective width is max(100%, 44px) = 100% (since 100% > 44px in our layout). Actually width:100% means it takes full container width which is > 44px, so width ≥ 44px. And min-width:44px is a floor. Good. Both satisfied.

Wait, if width:100% and the card is, say, 338px wide, cta is 338px wide minus padding... Actually cta is inside card with padding, so cta width 100% of card's content box. Fine, > 44px.

Hmm, but if I set width:100%, the cta might be very wide (fills card). That's fine and common for pricing buttons. Good.

Let me finalize CSS.

Let me also double check the `align-self`/stretch. Default align-items: stretch. Good.

Let me write it all out now.

Let me reconsider the media query breakpoints:
- 1024px and wider: 3 columns → default (no media query) or min-width:1024px. My default is 3 columns. For 640-1023: `@media (max-width: 1023px)` → 2 columns. Good, at exactly 1024, max-width:1023 doesn't apply, so 3 columns. ✓
- 640 to 1023: 2 columns. max-width:1023px covers up to 1023. ✓
- below 640: 1 column. `@media (max-width: 639px)` → 1 column. ✓ At 640, max-width:639 doesn't apply, so 2 columns. ✓

Good.

Let me reconsider: the requirement "640px to 1023px: 2 columns". My max-width:1023 applies for width ≤ 1023. At exactly 640, it applies (640 ≤ 1023). ✓. Below 640, the second media query overrides to 1 column. ✓.

Now, let me write everything.

Actually, one more accessibility consideration: the `<main>` element provides a landmark. The h1 is the page title. Good. Each card is an article with heading. Good structure.

Let me also make sure I'm not using any external resources. All inline. Good.

Let me also add `min-width: 0` to grid items? Not needed.

Let me also consider: the li has `border-top: 1px solid var(--card-border)`. The first li has no border-top. Features separated by lines. Fine.

Let me write the final files.

For app.js, I'll add a small enhancement that improves accessibility: ensuring the featured card is announced or something. Actually, let me add a small, genuinely useful enhancement: a "current selection" isn't needed. Let me just add a minimal, safe script. I'll make it do nothing harmful but present. Perhaps I'll add a small enhancement that focuses the CTA on hover via keyboard — no, that's accessibility-breaking.

Let me add a minimal script that just ensures the page is ready, with a comment. Or I could make it genuinely useful: prevent default on the anchor links? No, those are in-page anchors to #signup-*. Default behavior is fine.

I'll keep app.js minimal and safe. Let me include it with a comment explaining the section works without JS, plus maybe a tiny enhancement to set aria-current or nothing.

Actually, let me add a small enhancement: after load, we could set `aria-current` — but there's no current. Skip.

Let me just include a minimal safe script.

Final answer below.

Let me reconsider one thing: the requirement says "contains a visible `<span class="badge">Most popular</span>`". "visible" likely means it should be shown (not display:none, not visually hidden, has sufficient contrast). My badge is visible with good contrast. ✓.

Also "the other cards have a top border thinner than 3px" — 2px < 3px ✓.

Let me also make sure I don't accidentally give non-featured cards a 4px border. Default border-top 2px, featured override 4px. ✓.

Let me write it out.

Let me reconsider the featured card background #f5f3ff and the default #ffffff. Distinct enough. And featured has accent border-top and badge. Good.

Now, let me also ensure the price and h2 contrast on featured bg #f5f3ff. Text #111827 on #f5f3ff: #f5f3ff is very light, so contrast still very high. ✓.

Let me finalize.

I'll also add `scroll-margin` for anchors? Not needed.

Let me write the CSS with variables and clean structure.

Let me reconsider whether to include box-shadow. I'll add subtle shadow to cards for polish:
```css
.card { box-shadow: 0 1px 2px rgba(0,0,0,0.05), 0 2px 4px rgba(0,0,0,0.05); }
```
Featured: slightly stronger shadow. And hover lift. This is polish, doesn't affect requirements. Let me add gently.

Actually, shadows could be considered fine for accessibility (they're not text). Keep subtle.

Let me write final.

For the cta, let me reconsider min-width. If width:100%, min-width:44px is redundant but safe. Keep it.

Let me write everything now.

Let me reconsider: I want the CTA to not be too wide filling the entire card — actually filling is fine and standard. But some might prefer centered button. I'll leave full width, it's standard and meets requirements.

Alright, finalizing.

Let me reconsider the `main` max-width and centering — good for readability.

Let me produce the final answer.

One more: I should double check that there is no `overflow-x` horizontal scroll. The widest element: badge at top:0 centered. At 320px, card content ~208px, badge "Most popular" width: font 0.8rem=12.8px * 12 chars ≈ 153px + padding 24px = 177px, less than 208px, centered, so extends ~15px each side within card, within viewport. No horizontal scroll. Good.

Also the li text wraps if long? "SSO & audit logs" fits. "Unlimited projects" fits in 208px at ~1rem? "Unlimited projects" ~18 chars * ~0.6rem ≈ 108px, fits. Good. No wrap issues, definitely no horizontal overflow.

Let me set li to allow wrapping (default). Good.

Final answer.

Let me write the files.