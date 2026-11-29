Let me build this responsive pricing section. I need to edit three files: index.html, style.css, and app.js.

Let me think through the requirements carefully:

1. A `<main>` with an `<h1>` "Pricing" and a container `<div class="pricing">` that uses CSS Grid.

2. Inside `.pricing`, exactly 3 `<article class="card">`: Basic, Pro, Team. Each has:
   - `<h2>` plan name
   - `<p class="price">` (e.g. "€9 / month")
   - `<ul>` with at least 3 features
   - link `<a class="cta" href="#signup-basic">Choose Basic</a>`

3. Pro card also has class `featured`, contains `<span class="badge">Most popular</span>`, top border at least 3px; others thinner than 3px.

4. Layout:
   - 1024px and wider: 3 columns, equal width (±2px) and equal height (±2px)
   - 640px to 1023px: 2 columns (Basic and Pro first row, Team below)
   - below 640px: 1 column, stacked, each card at least 90% of `.pricing` width

5. Each `.cta` at least 44px tall and 44px wide.

6. No horizontal scrolling at 320px viewport.

7. WCAG 2 A/AA accessibility (colour contrast).

Let me think about the grid layout. For the 2-column layout with Basic and Pro on the first row and Team below, I need to think about how grid handles this. If I use `grid-template-columns: repeat(2, 1fr)` and place cards in order, then:
- Card 1 (Basic) -> cell 1
- Card 2 (Pro) -> cell 2
- Card 3 (Team) -> starts at cell 3, which would be on the next row, spanning... well it would just be in column 1 of row 2.

That works naturally with auto-placement. So Team would be in the first column of the second row. Good.

For equal width and height in the 3-column layout, `display: grid` with `repeat(3, 1fr)` gives equal widths. For equal heights, grid items are stretched by default (`align-items: stretch`), so all cards in a row have equal height. But wait, in the 3-column layout all 3 are on one row so they'd all be equal height. Good.

Let me make sure the cards have equal height. With grid stretch (default), yes.

Now let me think about accessibility. WCAG 2.x AA colour contrast requires:
- Text and graphics against background: 4.5:1 for normal text, 3:1 for large text (18pt or 14pt bold).
- Link colour must be distinguishable.

I need to pick colours that meet contrast. Let me use a light background with dark text, or a dark theme with light text. Let me be careful.

Let me think about a clean design. I'll go with a light theme:
- Background: white or very light
- Card background: white
- Text: dark grey (#1a1a1a or similar) for good contrast
- Accent colour for the CTA and featured card: a colour with enough contrast

Let me pick a deep indigo/blue for the featured card and CTA buttons.

Let me consider contrast ratios.

For a button with a coloured background and white text:
- White text (#ffffff) on a colour needs that colour to be dark enough.
- The contrast ratio of white (#fff) against a colour is determined by the luminance of that colour.

Let me compute. Relative luminance formula:
For each of R, G, B (0-255), normalize to 0-1: c/255. If c <= 0.03928, use c/12.92, else use ((c+0.055)/1.055)^2.4.
L = 0.2126*R + 0.7152*G + 0.0722*B.
Contrast ratio = (L1 + 0.05)/(L2 + 0.05) where L1 is lighter.

White = L 1.0.

Let me pick a deep blue. Let's try #2563eb (a common blue, Tailwind blue-600).
R=37, G=99, B=235.
R: 37/255 = 0.145 -> ((0.145+0.055)/1.055)^2.4 = (0.2/1.055)^2.4 = (0.1896)^2.4. ln(0.1896) = -1.663, *2.4 = -3.99, exp = 0.0185.
G: 99/255 = 0.388 -> ((0.388+0.055)/1.055)^2.4 = (0.443/1.055)^2.4 = (0.420)^2.4. ln(0.420) = -0.867, *2.4 = -2.08, exp = 0.124.
B: 235/255 = 0.922 -> ((0.922+0.055)/1.055)^2.4 = (0.977/1.055)^2.4 = (0.926)^2.4. ln(0.926) = -0.0769, *2.4 = -0.184, exp = 0.832.
L = 0.2126*0.0185 + 0.7152*0.124 + 0.0722*0.832 = 0.00393 + 0.0887 + 0.0601 = 0.1527.
Contrast with white: (1.0 + 0.05)/(0.1527 + 0.05) = 1.05/0.2027 = 5.18. That's above 4.5. 

So white text on #2563eb gives ~5.18:1. That passes AA for normal text. Good.

But the CTA button text is normal size, so 4.5:1 is needed. 5.18 passes.

For the featured card, I could use a light background with dark accents. Let me think about the badge. "Most popular" badge — I'll make it a pill. Let me use #2563eb background with white text, or a dark background.

Actually, let me design a cohesive theme. Let me use:
- Body background: #f4f6fb (light grey-blue)
- Card background: #ffffff
- Primary text: #1f2933 (dark slate) — good contrast on white
- Muted text: #4a5568 or similar — need to check contrast on white. #4a5568: R=74,G=85,B=104. That's fairly dark. Luminance... let me estimate. Actually #4a5568 is a medium-dark grey. Contrast with white should be around 7:1. Let me verify roughly. It's fine, it's dark enough.
- Accent blue: #2563eb for buttons and featured
- Featured card: maybe white background with a blue top border and blue accents, plus badge.

Let me check #1f2933 contrast on white:
R=31,G=41,B=51.
R: 31/255=0.1216 -> ((0.1216+0.055)/1.055)^2.4=(0.1766/1.055)^2.4=(0.1674)^2.4. ln(0.1674)=-1.787,*2.4=-4.29,exp=0.0137.
G: 41/255=0.1608 -> ((0.1608+0.055)/1.055)^2.4=(0.2158/1.055)^2.4=(0.2046)^2.4. ln=-1.587,*2.4=-3.81,exp=0.0221.
B: 51/255=0.2 -> ((0.2+0.055)/1.055)^2.4=(0.255/1.055)^2.4=(0.2417)^2.4. ln=-1.420,*2.4=-3.41,exp=0.0330.
L=0.2126*0.0137+0.7152*0.0221+0.0722*0.0330=0.00291+0.01581+0.00238=0.0211.
Contrast white: (1.05)/(0.0211+0.05)=1.05/0.0711=14.77. Excellent, near black.

Good.

For muted text like feature list, let me use #374151 (dark slate). Contrast:
R=55,G=65,B=81.
R:55/255=0.2157->((0.2157+0.055)/1.055)^2.4=(0.2707/1.055)^2.4=(0.2566)^2.4. ln=-1.360,*2.4=-3.26,exp=0.0384.
G:65/255=0.2549->((0.2549+0.055)/1.055)^2.4=(0.3099/1.055)^2.4=(0.2937)^2.4. ln=-1.225,*2.4=-2.94,exp=0.0529.
B:81/255=0.3176->((0.3176+0.055)/1.055)^2.4=(0.3726/1.055)^2.4=(0.3532)^2.4. ln=-1.041,*2.4=-2.50,exp=0.0821.
L=0.2126*0.0384+0.7152*0.0529+0.0722*0.0821=0.00816+0.03784+0.00593=0.0519.
Contrast:1.05/(0.0519+0.05)=1.05/0.1019=10.3. Good.

So I'll use #374151 for feature text — nice contrast.

Now for the CTA button hover, I might darken to #1d4ed8. That's fine.

Let me also consider the link colour for accessibility. Links are usually underlined and a distinct colour. I'll style .cta as a button-like link. The default link colour might need to be set. I'll set a: colour to a dark blue #1d4ed8 for contrast on white.

Actually the main interactive element is .cta. Let me make sure it has good contrast. White on #2563eb = 5.18:1. Good.

Now, let me also think about focus states for keyboard accessibility — add :focus-visible outline.

Let me think about the badge. "Most popular" — I'll place it at the top of the Pro card. It should be visible. Let me make it a small pill with contrasting text. I'll use background #2563eb and white text, or maybe an inverted approach. Let me use a light blue background #dbeafe with dark text #1e40af? Let me check contrast of #1e40af on #dbeafe.

Actually simpler: badge background #2563eb, white text. White on #2563eb = 5.18:1. Good.

But then the badge sits on the card. If the featured card has a white background, the badge is a blue pill. Good.

Now let me think about the top border requirement:
- Pro card: top border at least 3px (I'll use 4px or 5px).
- Others: thinner than 3px (I'll use 1px or 2px).

Let me use border-top: 5px solid #2563eb for featured, and border-top: 1px solid #e5e7eb for others. Actually, to make cards stand out, maybe give all cards a subtle border but the featured one a thicker coloured top border. Let me give cards a border: 1px solid #e5e7eb and featured gets border-top: 5px solid #2563eb. Wait, but then featured also has border-bottom/left/right 1px. That's fine. Actually let me just set border-top on featured to 5px and others to 1px.

Hmm, but I want the featured card to look elevated. Let me add a box-shadow to featured. That's optional.

Let me reconsider: the requirement says "has a top border at least 3px wide; the other cards have a top border thinner than 3px." So:
- .card { border-top: 1px solid ...; } (default, thinner than 3px)
- .card.featured { border-top: 5px solid ...; } (at least 3px)

Good.

Now the grid. Let me write CSS:

```css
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
```

Wait, but for the 2-column layout, I need Basic and Pro on the first row and Team below. With auto-placement in a 2-column grid, card 1 (Basic) goes to row 1 col 1, card 2 (Pro) goes to row 1 col 2, card 3 (Team) goes to row 2 col 1. That's exactly what's wanted. 

For equal widths in 3-column: `repeat(3, 1fr)` gives equal widths. Plus gap. The requirement says "cards of equal width (±2px)". With 1fr each, they're equal. Good. But the gap is between them, not part of card width. Equal widths means each card's width is equal. With 1fr, yes.

For equal heights (±2px): grid stretch makes all items in a row equal height. In 3-column, all 3 on one row, equal height. Good. But wait — do I want the cards to have equal height across the layout or just within a row? The requirement says "cards of equal width (±2px) and equal height (±2px)". In the 3-column layout, all 3 are on one row so stretch makes them equal. Good.

Now for the mobile layout (below 640px): 1 column, stacked, each card at least 90% of `.pricing` width. In a 1-column grid, each card naturally takes full width (100%). That's ≥90%. But maybe they want some padding? If `.pricing` has padding, the card is still 100% of the content box. To ensure "at least 90% of the .pricing width", full width works. But if I add box-sizing border-box and the card has padding, it's still within. Let me just make it 100%. Actually, to be safe and meet "at least 90%", I could set width to 100%. But if there's a border/padding, 100% of content box. Fine.

Hmm, actually let me reconsider. Maybe they want the card to be centered with max-width and a min-width of 90%? Let me just make it fill the column which is 100% of the grid area. That satisfies ≥90%.

Wait, but there's a subtlety. The `.pricing` container might have padding. The card inside a 1-column grid spans the full grid track width, which equals `.pricing` content width. So card width = `.pricing` content width (minus any gap, but there's only 1 column so no gap horizontally). So 100%. Good.

Now let me handle the no-horizontal-scroll at 320px. I need to make sure nothing overflows. Use `box-sizing: border-box`, and ensure the container has `max-width: 100%` and appropriate padding. Also the body shouldn't overflow. Let me set `html, body { overflow-x: hidden; }`? No, better to prevent overflow. Set `.pricing` and cards to not overflow. With `width: 100%` and border-box, and padding on body, it should be fine.

Let me add a max-width container for the main content and center it, with responsive padding.

Let me now write the HTML.

```html
<main class="page">
  <h1 class="title">Pricing</h1>
  <div class="pricing">
    <article class="card">
      <h2 class="card__title">Basic</h2>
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
      <h2 class="card__title">Pro</h2>
      <p class="price">€19 / month</p>
      <ul class="features">
        <li>Unlimited projects</li>
        <li>100 GB storage</li>
        <li>Priority support</li>
        <li>Analytics dashboard</li>
      </ul>
      <a class="cta" href="#signup-pro">Choose Pro</a>
    </article>
    <article class="card">
      <h2 class="card__title">Team</h2>
      <p class="price">€49 / month</p>
      <ul class="features">
        <li>Everything in Pro</li>
        <li>Team collaboration</li>
        <li>Admin controls</li>
      </ul>
      <a class="cta" href="#signup-team">Choose Team</a>
    </article>
  </div>
</main>
```

Wait, the requirement says the price is "e.g. €9 / month". So format with the euro sign and " / month". Let me use "€9 / month".

Now, the order requirement: Basic, Pro, Team. Good.

The `.cta` links: `#signup-basic` / "Choose Basic", `#signup-pro` / "Choose Pro", `#signup-team` / "Choose Team". Good.

Now let me think about accessibility more. WCAG 2 AA:
- Colour contrast: text ≥ 4.5:1 (normal), ≥ 3:1 (large).
- Link must be distinguishable from non-link text (underlined or distinct colour + focus state).
- Heading structure: h1 then h2. Good.
- Language attribute: html lang="en". Good.
- Viewport: width=device-width, initial-scale=1. Good (already there).
- Alt text: no images here.
- Focus visible: add :focus-visible.
- The badge "Most popular" — semantic? It's a span. That's fine as decorative-ish but it carries info. Could be a span. Fine.

Let me also add a visually-hidden or proper label? Not needed.

Let me consider: the CTA is a link. For accessibility, links should have distinct styling. I'll style .cta distinctly (button-like) so it's clear it's clickable. Also add :focus-visible outline.

Now, one concern: WCAG 2.4.7 Focus Visible — the :focus-visible outline must have sufficient contrast. A 2px outline on the button. Let me use a dark outline or a contrasting one. On white background, an outline of #1d4ed8 with a white halo? Simpler: use `outline: 3px solid #1d4ed8; outline-offset: 2px;`. That should be visible enough. Actually focus-visible contrast: the outline colour should contrast with adjacent colours. Let me use a solid outline that's clearly visible. #1d4ed8 on white is fine.

Let me now write the CSS fully.

```css
:root {
  --bg: #f4f6fb;
  --card-bg: #ffffff;
  --text: #1f2933;
  --muted: #374151;
  --accent: #2563eb;
  --accent-dark: #1d4ed8;
  --border: #e5e7eb;
  --radius: 12px;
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

.page {
  max-width: 1120px;
  margin: 0 auto;
  padding: 2.5rem 1.25rem 4rem;
}

.title {
  text-align: center;
  font-size: clamp(1.75rem, 4vw, 2.5rem);
  margin: 0 0 2rem;
  color: var(--text);
}

.pricing {
  display: grid;
  grid-template-columns: 1fr;
  gap: 1.5rem;
  align-items: start;
}

.card {
  position: relative;
  display: flex;
  flex-direction: column;
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-top: 1px solid var(--border);
  border-radius: var(--radius);
  padding: 1.75rem 1.5rem;
  box-shadow: 0 1px 2px rgba(15, 23, 42, 0.06);
}

.card__title {
  margin: 0 0 0.5rem;
  font-size: 1.35rem;
  color: var(--text);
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
  flex: 1 0 auto;
}

.features li {
  padding: 0.5rem 0 0.5rem 1.75rem;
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
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 44px;
  min-width: 44px;
  width: 100%;
  padding: 0.75rem 1rem;
  margin-top: auto;
  border: 2px solid transparent;
  border-radius: 8px;
  background: var(--accent);
  color: #ffffff;
  font-size: 1rem;
  font-weight: 600;
  text-decoration: none;
  cursor: pointer;
  transition: background-color 0.15s ease, transform 0.05s ease;
}

.cta:hover {
  background: var(--accent-dark);
}

.cta:active {
  transform: translateY(1px);
}

.cta:focus-visible {
  outline: 3px solid var(--accent-dark);
  outline-offset: 2px;
}

/* Featured card */
.card.featured {
  border-top: 5px solid var(--accent);
  box-shadow: 0 8px 24px rgba(37, 99, 235, 0.18);
}

.badge {
  position: absolute;
  top: -0.85rem;
  left: 50%;
  transform: translateX(-50%);
  background: var(--accent);
  color: #ffffff;
  font-size: 0.8rem;
  font-weight: 700;
  letter-spacing: 0.03em;
  padding: 0.3rem 0.9rem;
  border-radius: 999px;
  box-shadow: 0 2px 6px rgba(37, 99, 235, 0.3);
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
```

Wait, I need to double check the equal-height requirement in the 3-column layout. With `align-items: start` on the grid, cards would NOT stretch — they'd be top-aligned but could have different heights based on content. That breaks the "equal height ±2px" requirement!

I need `align-items: stretch` (the default) so all cards in a row have equal height. But then the `.cta` with `margin-top: auto` pushes it to the bottom, so card contents align. But if I set align-items: stretch, all cards become equal height, and with flex column + margin-top auto on cta, the CTA aligns to bottom. Good.

But wait, if I set `align-items: start`, heights differ. Let me remove `align-items: start` so it defaults to stretch. Actually, let me be explicit: `align-items: stretch`.

Hmm, but there's a subtlety. The requirement for equal height is specifically for the 1024px+ layout (3 columns on one row). With stretch, all 3 equal height. Good.

But actually, if align-items is stretch, in the 2-column layout, row 1 has Basic and Pro (equal height), row 2 has just Team (its own height). That's fine — the requirement about equal height is only for the 3-column case.

Let me set `align-items: stretch` explicitly. Actually default is stretch, but let me be explicit for clarity.

Wait, but there's a concern: with stretch, the card's height is determined by the tallest sibling. Since I use flex column with `margin-top: auto` on .cta, the CTA always sits at the bottom regardless of content differences. Good.

Let me reconsider the mobile layout and the "90% width" requirement. In 1-column grid, card is 100% of the grid track. The grid track width = `.pricing` content box width. So card = 100% of `.pricing` content width ≥ 90%. Good. But should I worry that `.pricing` might have a different width than intended? No.

Actually, wait. Let me reconsider whether to add explicit width to cards. In grid, items stretch to fill the track by default (with align-items stretch). So card width = track width = 100%. Good.

Now let me reconsider the "equal width ±2px" for 3-column. With `repeat(3, 1fr)` and equal gap, each track is exactly equal. Cards fill tracks (100% of track). So equal width. Good.

Now, no horizontal scroll at 320px. Let me check: body has no horizontal overflow. The `.page` has max-width 1120px and padding 1.25rem each side. At 320px, page width = 320px, content = 320 - 2.5 = 317.5px. `.pricing` 1 column, card width = 317.5px minus gap (0). Card padding 1.75+1.5 = 3.25rem = 52px, border-box so content fits. Should be fine. The price font-size 2rem might be wide but it's within. Let me check the price "€19 / month" at 2rem — that's 32px font. The string width... "€19 / month" is 12 chars at 32px ≈ maybe 240px. Card content width at 320px viewport: 317.5 - 52 = 265px. 240 < 265, fits. But on very small it might wrap. Let me use clamp for price to be safe, or ensure it wraps. Actually if it overflows, that's a horizontal scroll problem. Let me set `.price` to `white-space: normal` (default) and maybe reduce font size. Let me use clamp(1.5rem, 3vw, 2rem). Actually let me just make it responsive.

Hmm, but the requirement says the price is "e.g. €9 / month". The exact font size isn't specified. Let me use a size that fits. Let me use `font-size: clamp(1.5rem, 2.5vw, 2rem)`. At 320px, 2.5vw = 8px, so 1.5rem = 24px. Good.

Also the `.features li` text with padding-left 1.75rem — at small widths, long feature names might wrap. That's fine (vertical scroll, not horizontal). Let me ensure no horizontal scroll by allowing wrapping.

Let me also double-check: the badge uses `position: absolute` with `left: 50%; transform: translateX(-50%)`. The featured card is `position: relative`. The badge sits at top center, overlapping the border-top. Good, visible.

Now app.js — the task says JavaScript optional. I can add a small enhancement, like smooth scrolling or nothing. But to keep it safe and not break anything, I could add a minimal script. Actually, the requirement doesn't require JS. But the file is listed. Let me add a minimal, harmless enhancement. Maybe nothing needed. But since they say "JavaScript optional", I'll add a small script that does something useful and accessible, like ensuring the CTA buttons work. Actually, let me keep it minimal but present. I could add focus management or a console log. 

Let me add a small enhancement: a script that adds a subtle behavior — maybe nothing that could cause issues. I'll add a small progressive enhancement that's safe. For example, prevent default on the anchor clicks to smooth scroll, or just leave it. 

Actually, to be safe and not introduce bugs, I'll add a minimal script that does nothing harmful. Let me add a small enhancement that highlights the featured card or adds aria. Hmm.

Let me think — the task says "JavaScript optional; no frameworks". So app.js can be empty or have minimal content. I'll add a small, safe enhancement: smooth scroll behavior via CSS actually (scroll-behavior: smooth on html). That's CSS. For JS, I'll add a tiny script that could add a "selected" state or just be a no-op with a comment. 

Actually, let me add a genuinely useful small enhancement: clicking a CTA scrolls to the corresponding signup section. But there are no signup sections (#signup-basic etc.). The hrefs point to anchors that don't exist yet. That's fine per requirements (they just need the href attributes). I won't add sections.

Let me keep app.js minimal but functional. I'll add a script that ensures the grid is accessible and adds nothing risky. Perhaps I'll leave it with a small enhancement that toggles nothing. 

I think the cleanest is to add a small script that adds keyboard support or just logs. But to be genuinely useful and safe, let me add smooth scrolling via JS as a fallback and a console message. Actually `scroll-behavior: smooth` in CSS handles it. 

I'll write app.js to be a harmless progressive enhancement: it adds a class or does nothing. Let me add a minimal script that sets up nothing but is valid. Actually, let me add a small enhancement that makes the page slightly nicer: a "back to top" is overkill.

Let me just add a minimal, safe script. I'll add an event listener that, when a CTA is clicked, could be used later. But since anchors don't resolve, default behavior is fine. I'll add nothing that prevents default.

Decision: I'll add a small, safe app.js that enhances accessibility by adding `aria-current` handling or just a no-op with a comment. Actually, let me add something genuinely useful: a script that reads the plan from the button text and could be extended. But minimal.

I'll write:

```js
// Minimal progressive enhancement for the pricing section.
(function () {
  'use strict';

  function init() {
    var ctas = document.querySelectorAll('.cta');
    ctas.forEach(function (btn) {
      btn.addEventListener('click', function () {
        // Placeholder for future signup integration.
        // The anchors (#signup-basic, #signup-pro, #signup-team)
        // can be wired up to forms here.
      });
    });
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
```

Wait, but the script is at the end of body, so DOM is loaded. But keeping the readyState check is safe. Actually the script tag is inside body at the end, before body close. DOM is ready. But the check is harmless.

Hmm, but adding a click handler that does nothing is pointless. Let me make it do something minimal and useful without breaking. Maybe I'll add smooth scroll. Actually CSS scroll-behavior covers it.

Let me reconsider. Maybe I should make app.js do something meaningful but safe: e.g., add `aria-hidden` or set focus. I think the safest is to leave a clean, minimal, well-commented script. I'll keep the click handler but give it a tiny useful effect: update the document title or console. That's not useful to users.

Alternatively, I could make the CTA buttons actually enhance: add keyboard support — but links already support Enter/Space.

I'll keep app.js minimal and safe. Let me make it add a subtle enhancement: when the page loads, ensure the featured card is announced. Actually, let me just add a small, safe enhancement that doesn't change behavior: nothing. 

I'll write a clean minimal script. It's fine to have a small script. Let me make it do a harmless but real thing: add a data attribute or ensure the grid. I'll keep it simple.

Actually, you know what, let me make app.js genuinely do something nice and safe: implement smooth scrolling for the anchor links as a fallback and add a tiny "selected plan" visual feedback that resets. Hmm, that might be over-engineering.

Let me keep it truly minimal and safe:

```js
// app.js — optional progressive enhancement.
(function () {
  'use strict';

  // Smooth scrolling for in-page anchor links (fallback where CSS
  // `scroll-behavior` is unsupported). Harmless if the browser
  // already handles it natively.
  document.addEventListener('click', function (event) {
    var target = event.target.closest && event.target.closest('a.cta');
    if (!target) return;
    var id = target.getAttribute('href');
    if (!id || id.charAt(0) !== '#') return;
    var el = document.querySelector(id);
    if (el) {
      event.preventDefault();
      el.scrollIntoView({ behavior: 'smooth' });
    }
  });
})();
```

This is safe: it only acts if the anchor target exists. Since targets don't exist, it does nothing. If they add signup sections later, it smooth-scrolls. Harmless.

But wait — `event.target.closest` — event.target could be an SVG or text node inside the link. Using `.closest` on the target works if target is an element. If target is a text node, closest won't exist. Let me guard: `if (!target || !event.target.closest) return;`. Actually `event.target.closest('a.cta')` — if event.target is a text node, closest is undefined, calling it throws. Let me guard.

Let me rewrite:

```js
document.addEventListener('click', function (event) {
  var node = event.target;
  if (!(node instanceof Element)) return;
  var link = node.closest('a.cta');
  if (!link) return;
  var id = link.getAttribute('href');
  if (!id || id.charAt(0) !== '#') return;
  var el = document.querySelector(id);
  if (el) {
    event.preventDefault();
    el.scrollIntoView({ behavior: 'smooth' });
  }
});
```

This is safe. Good.

Now let me reconsider the CSS for potential issues.

1. `align-items: stretch` — I'll set it. Actually default grid align-items is stretch. But I wrote `align-items: start` earlier; let me change to stretch or remove. Let me remove the align-items line so it defaults to stretch. Or set explicitly `align-items: stretch`. I'll set explicitly.

Wait, but with stretch and the card being a flex column, the card stretches to full height. Inside, flex column with `margin-top: auto` on .cta pushes cta to bottom. Good.

But one issue: the `.badge` is absolutely positioned, so it doesn't affect card height. Good. But it overlaps the top border. The card has `border-top: 5px` for featured. Badge at top: -0.85rem. It'll sit partly above the card top. That's a common design. Fine.

Actually, with `align-items: stretch`, the card height = tallest card. The badge hangs above the top edge. That's fine visually.

2. Let me reconsider `box-sizing: border-box` globally — good, prevents padding from causing overflow.

3. The `.page` padding at 320px: 1.25rem each side = 40px. Content = 280px. Card padding 1.75rem left+right = 56px. Content box = 224px. Price at clamp(1.5rem,...) = 24px min. "€19 / month" at 24px ≈ maybe 150px. Fits. Good.

Actually wait, `.card` padding is `1.75rem 1.5rem` = top/bottom 1.75rem, left/right 1.5rem = 48px. Card width = 280px. Content = 280 - 48 = 232px. Price text fits. Features text fits. Good.

4. Let me double-check the feature checkmark `::before` content "✓". That's a unicode char. Fine.

5. Contrast: Let me re-verify all text colours:
- Body text #1f2933 on #f4f6fb (body bg)? Wait, cards are white, but h1 is directly on body bg #f4f6fb. Let me check #1f2933 on #f4f6fb.
  #f4f6fb: R=244,G=246,B=251. All near white. L ≈ (0.957+0.965+0.985)/... let me compute.
  R:244/255=0.957->((0.957+0.055)/1.055)^2.4=(1.012/1.055)^2.4=(0.959)^2.4. ln(0.959)=-0.0419,*2.4=-0.1005,exp=0.9044.
  G:246/255=0.9647->((0.9647+0.055)/1.055)^2.4=(1.0197/1.055)^2.4=(0.9666)^2.4. ln=-0.034,*2.4=-0.0816,exp=0.9216.
  B:251/255=0.9843->((0.9843+0.055)/1.055)^2.4=(1.0393/1.055)^2.4=(0.9851)^2.4. ln=-0.015,*2.4=-0.036,exp=0.9646.
  L=(0.2126*0.9044+0.7152*0.9216+0.0722*0.9646)=0.1923+0.6591+0.0696=0.921.
  Contrast #1f2933 (L=0.0211) on #f4f6fb (L=0.921): (0.921+0.05)/(0.0211+0.05)=0.971/0.0711=13.66. Great.

- Card white #ffffff background:
  - Title #1f2933: 14.77:1. Good.
  - Price #1f2933: 14.77:1 (large text, but still good). Good.
  - Features #374151: 10.3:1. Good.
  - Checkmark #2563eb on white: let me check. #2563eb L=0.1527 (computed). White L=1.0. Contrast=(1.0+0.05)/(0.1527+0.05)=1.05/0.2027=5.18. The checkmark is a graphic/text. As text it's ~13px (0.8125rem? default li font-size 1rem=16px, checkmark inherits 16px). 16px is not "large" (large is ≥18pt=24px or ≥14pt bold=18.66px). 16px regular needs 4.5:1. 5.18 passes. Good. But it's a symbol, might be considered decorative. Either way passes.
  - CTA white on #2563eb: 5.18:1. Good (normal text 16px).
  - Badge white on #2563eb: 5.18:1. Good (text ~12.8px, needs 4.5:1, passes).

All good.

6. Focus visible: `.cta:focus-visible { outline: 3px solid var(--accent-dark); outline-offset: 2px; }`. #1d4ed8 on white button — the outline is around the button, adjacent to white card and body bg. #1d4ed8 contrast: it's darker than #2563eb. Luminance of #1d4ed8: R=29,G=78,B=216.
  R:29/255=0.1137->((0.1137+0.055)/1.055)^2.4=(0.1687/1.055)^2.4=(0.1599)^2.4. ln=-1.833,*2.4=-4.40,exp=0.0123.
  G:78/255=0.3059->((0.3059+0.055)/1.055)^2.4=(0.3609/1.055)^2.4=(0.3422)^2.4. ln=-1.072,*2.4=-2.57,exp=0.0765.
  B:216/255=0.847->((0.847+0.055)/1.055)^2.4=(0.902/1.055)^2.4=(0.855)^2.4. ln=-0.1566,*2.4=-0.376,exp=0.6866.
  L=0.2126*0.0123+0.7152*0.0765+0.0722*0.6866=0.0026+0.0547+0.0496=0.1069.
  Outline on white: (1.0+0.05)/(0.1069+0.05)=1.05/0.1569=6.69:1. Good contrast for focus indicator.

7. Also, should the h1 have a distinct style? It's fine.

8. One more WCAG consideration: 1.4.1 Non-text Contrast — the badge and checkmarks are non-text graphical objects that convey info. The checkmark colour #2563eb on white = 5.18:1 > 3:1. Good. The badge is a coloured shape with text; the shape itself... it has text so it's fine.

9. Link distinguishability: .cta has distinct background colour and is button-like. Good. Also default browser link styling overridden.

10. Should I add `type` to buttons? They're `<a>`, fine.

Let me also reconsider: the requirement says "No WCAG 2 A/AA accessibility violations (colour contrast included)." I think I've covered contrast. Let me also ensure the page has a single h1 (yes), and headings nested properly (h1 > cards' h2). Good.

Let me also add a skip link? Not required. Skip links are WCAG 2.4.1 Bypass Blocks (A). Hmm, "No WCAG 2 A/AA violations" — 2.4.1 is level A. Do I need a skip link? A skip link is recommended but not strictly required unless there are blocks to bypass. Many validators flag missing skip link. To be safe, I could add a skip link. But it might be over-engineering. Let me add a skip link to be safe for 2.4.1.

Actually, 2.4.1 Bypass Blocks (Level A): "A bypass block is provided to allow user agents to bypass blocks of content that are repeated across multiple Web pages." This is about providing a mechanism to bypass repeated content. A skip link is the common implementation. Whether a pricing page has "blocks" that need bypassing... The header/nav would. There's no nav here. So maybe not strictly needed. But some automated checkers (like axe) do flag missing skip link only if there's a nav. There's no nav. So I'll skip the skip link to avoid complexity. Actually, axe doesn't require skip link by default I think. Let me not add it.

Hmm, but to be thorough for "no A/AA violations", let me consider 2.4.7 Focus Visible (AA) — covered. 2.4.11 Focus Not Obscured (AA) — the focused element shouldn be fully hidden by sticky content. There's no sticky content. Fine.

2.5.8 Target Size (Minimum) (AA) — interactive elements at least 44x44 CSS px. My .cta is min-height 44px and width 100% (≥44px). Good. The checkmarks aren't interactive. Good.

4.1.2 Name, Role, Value (A) — links have name "Choose Basic" etc. Good. Role link. Good.

1.4.3 Contrast (Minimum) (AA) — covered.

1.3.1 Info and Relationships (A) — the list is a real <ul>, features associated. Good. The price is a <p>. Good.

I think we're good.

Let me reconsider the equal height requirement once more. In the 3-column view, with `align-items: stretch`, all three cards stretch to the same height (the max content height). Since I use flex column with `margin-top: auto` on .cta, the content (title, price, features) flows from top and CTA sits at bottom. So even if one card has more features, they all end up same height with CTAs aligned. 

But wait — does `align-items: stretch` work when the grid item is a flex container? Yes. The grid item (article) stretches vertically to fill the row height. Inside, flex column layout distributes. Good.

Let me also make sure the cards don't have different intrinsic heights causing issues — with stretch they're forced equal. Good.

Now, one concern: in the 2-column layout (640-1023), row 1 = Basic + Pro (stretched equal), row 2 = Team alone (its own height). That's fine, requirement only mandates equal height in 3-col layout.

Let me also double check: "viewport 1024px and wider: 3 columns on one row, cards of equal width (±2px) and equal height (±2px)". My grid `repeat(3, 1fr)` with gap. Each track equal width. Cards stretch to equal height. 

But hold on — the gap. Does "equal width" account for gap? The gap is between cards, not within. Each card's content+padding area equals its track width. All tracks equal. So cards equal width. Good.

Now let me also verify no horizontal scroll. The `.pricing` grid with `repeat(3,1fr)` — total = 100% of `.pricing` content width + 2 gaps. Wait, grid auto-columns `1fr` distribute available space minus gaps. Total track width + gaps = container content width. So cards fit exactly, no overflow. Good.

Let me also ensure `html { overflow-x: hidden }`? I won't add that as it can hide real overflow. Instead I ensure layout fits. With border-box and 1fr tracks, no horizontal overflow. Good.

Let me reconsider the mobile: `grid-template-columns: 1fr`. Card width = 1fr = 100% of grid content. Good, ≥90%.

Now let me finalize. Let me also add a bit of spacing/visual polish.

Let me reconsider the `.price` font and the euro symbol. "€9 / month". Good.

Let me reconsider whether to include the features checkmark via ::before. That's fine and adds no external dependency.

Let me also make sure the CTA is a link styled as button. `<a class="cta" href="#signup-basic">Choose Basic</a>`. Good.

Let me write the final files.

Actually, let me reconsider the `align-items` on grid. I want stretch. Let me set it explicitly.

Also, I realize I should double check: with `align-items: stretch` and cards being flex columns, and `.cta` having `margin-top: auto`, the cta pushes to bottom. But if a card is shorter and stretches to match a taller card, the cta still goes to bottom. Good.

However, there's a subtle issue: the featured card has a badge that hangs over the top. When stretched, the featured card's content area is the same height as others. The badge is absolute, positioned relative to the card. It hangs above. Fine.

Let me also make the featured card stand out more — maybe a subtle different background? The requirement doesn't require it, but the top border + badge already distinguish it. I'll keep white background but add a shadow. Actually, let me give the featured card a very light blue tint to distinguish, but ensure contrast. A light blue bg like #f8fafc is basically white. Let me keep white to keep contrast simple. Actually a tint could help visual. Let me use `background: #ffffff` for all, and featured gets border + shadow. Keep it clean.

Hmm, but then the only visual distinction is the top border and badge. That's per the requirement. Good enough.

Let me reconsider: should the featured card have a different background to make the badge area cleaner? The badge is on the border. Fine.

Let me finalize the CSS. Let me also add `min-width: 0` to flex/grid items to prevent overflow of long content in flex context. Actually with border-box and wrapping text, not an issue. But to be safe for the price, I could add `overflow-wrap`. Text wraps by default. Fine.

Let me write it all out now.

One more: the requirement says "a `<p class="price">` (e.g. "€9 / month")". I'll do "€9 / month", "€19 / month", "€49 / month".

Let me also reconsider: "a `<ul>` with at least 3 features". Basic: 3, Pro: 4, Team: 3. Good.

Let me also make sure the CTA text matches: "Choose Basic", "Choose Pro", "Choose Team". Good.

Now, let me reconsider the JS file. I'll keep the safe smooth-scroll fallback. Actually, since CSS `scroll-behavior: smooth` on `html` handles it, the JS is redundant but harmless. But to avoid the click listener potentially interfering, let me make it robust. Actually, let me simplify: I'll add `scroll-behavior: smooth` to html in CSS and make app.js do a minimal, safe enhancement. 

Let me reconsider whether app.js should do anything at all. The task lists it as editable and says JS optional. I'll provide a small, safe, well-documented script. I'll go with the smooth-scroll fallback that's guarded. It's genuinely useful as a fallback.

Actually, let me reconsider — if I add `scroll-behavior: smooth` AND the JS, there could be double behavior but no conflict. Fine. But to keep it clean, maybe I'll rely on JS only and not CSS. Or CSS only. Let me do CSS `scroll-behavior: smooth` and keep app.js as a separate minimal enhancement that doesn't touch scrolling to avoid redundancy. 

Hmm, let me make app.js do something meaningful: add `aria-label` or enhance. Actually, let me keep app.js minimal with a comment and a small enhancement that adds a class for potential JS styling, or nothing.

I'll go with: app.js adds a tiny enhancement — it ensures the featured card gets proper announcement by not interfering, and provides a console log. That's not user-facing. 

Let me just make app.js a clean, safe progressive enhancement that smooth-scrolls to anchors, guarded. And remove CSS scroll-behavior to avoid redundancy. Final decision.

Wait, but if the anchor doesn't exist, `document.querySelector(id)` returns null, and I skip. So clicking "Choose Basic" (href="#signup-basic") does nothing since #signup-basic doesn't exist. That's fine — the requirement only needs the href attribute present. Good.

Let me finalize.

Actually, I want to reconsider one thing about accessibility: the `<a>` elements with `href="#signup-basic"` where the target doesn't exist. Some a11y checkers might note dead links, but that's not a WCAG violation per se, and the requirement explicitly mandates these hrefs. So fine.

Let me also add `rel` or nothing. Fine.

Let me write everything.

Let me reconsider the title: `<title>TODO</title>` → change to "Pricing" or "Pricing Plans". I'll set "Pricing Plans".

Let me also add meta description? Not required. Skip.

Now, let me reconsider the body padding and max-width. I set `.page { max-width: 1120px; margin: 0 auto; padding: 2.5rem 1.25rem 4rem; }`. Good.

Let me reconsider `clamp` for title and price to be responsive without media queries. Good.

Let me write final CSS carefully.

Also, I should double check: does `align-items: stretch` cause the card's border-radius to clip content? No.

Let me also ensure the featured card's `border-top: 5px` doesn't get clipped by border-radius. The card has `border-radius: 12px`. A thick top border with rounded corners — the top border will also be rounded at the top corners. That's fine visually. Actually, the border-radius applies to the border too, so the 5px top border curves at corners. That's acceptable. Alternatively I could use a separate top accent bar. But border-top is simpler and meets the requirement ("top border"). I'll keep border-top.

Hmm, but with border-radius on the card and a border-top, the top-left and top-right corners of the border will be rounded (12px radius), which might look a bit odd with a 5px border but is fine. Actually it could look slightly cut. Let me keep it; it's acceptable.

Alternatively, I could give the featured card a distinct look with a top accent using a pseudo-element. But the requirement says "top border", so border-top is the literal interpretation. I'll use border-top.

Let me finalize.

Let me reconsider: the requirement says featured has "a top border at least 3px wide". border-top: 5px. Good. Others "top border thinner than 3px" — border-top: 1px. Good. Note: I set `.card { border: 1px solid var(--border); border-top: 1px solid var(--border); }`. The explicit border-top:1px ensures it's 1px. Good. Actually `border` already sets border-top to 1px, so the explicit line is redundant but harmless. Let me keep just `border: 1px solid var(--border)` and then override featured. Simpler:

```css
.card {
  border: 1px solid var(--border);
  border-top: 1px solid var(--border); /* explicit: thinner than 3px */
}
.card.featured {
  border-top: 5px solid var(--accent);
}
```

Fine.

Now let me write the final answer.

Let me reconsider the mobile card width requirement: "each card at least 90% of the `.pricing` width". With 1fr grid, card = 100% of grid content width. But is grid content width = `.pricing` width? The grid is the `.pricing` element's content area. Cards fill it. So card = `.pricing` content width = `.pricing` width minus its padding (none). So 100%. Good. ≥90%. 

But wait, do I need to worry that the card might be exactly the grid track which is slightly less than `.pricing` width due to... no, single column, no gap. Card = full content width. Good.

Let me also double-check the 320px no-scroll with the price. At 320px: page content width = 320 - 2*1.25rem(40px) = 280px. Card = 280px. Card padding left/right = 1.5rem*2 = 48px. Content = 232px. Price font clamp(1.5rem, 2.5vw, 2rem): at 320px, 2.5vw=8px, so 1.5rem=24px. "€19 / month" at 24px. Let me estimate width: characters ~ € 1 9 space / space m o n t h = 12 chars. Average char width at 24px sans-serif ≈ 0.55em = 13.2px. 12*13.2 = 158px. Plus maybe euro is wider. ~170px < 232px. Fits without wrapping. Good, no horizontal scroll.

Features at 16px: "Unlimited projects" ~18 chars * 8.8px = 158px < 232. Fits. "Admin controls" fits. Good.

Now let me also check the largest viewport doesn't overflow: max-width 1120px page. Fine.

Alright, writing final.

Let me reconsider font stack: `system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif`. Good, no external.

Let me write the files.

For app.js, let me finalize the guarded smooth scroll. Actually, I realize there might be an even simpler and safer approach: leave app.js with a small enhancement that doesn't interfere. But the smooth-scroll is fine and guarded. Let me keep it but make it not preventDefault when target missing (it doesn't reach that code). Good.

Actually, let me reconsider: should I even preventDefault? If the target exists, yes smooth scroll. If not, let default happen (which does nothing since no target). My code: if el exists, preventDefault + scrollIntoView. If el doesn't exist, do nothing (default link behavior: since href is "#...", it would scroll to top of page or do nothing). Hmm, if href="#signup-basic" and no such element, default behavior scrolls to top (because empty/invalid fragment? Actually "#anything" with no matching element — browser may scroll to top). That's a minor UX thing but not a violation. To avoid that, I could preventDefault always for these internal anchors. But that changes behavior. Since targets don't exist, let me just leave it. It's fine.

Actually, to be safe and avoid the browser scrolling to top on click, let me preventDefault for all .cta clicks when href starts with "#". Let me restructure:

```js
document.addEventListener('click', function (event) {
  var node = event.target;
  if (!(node instanceof Element)) return;
  var link = node.closest('a.cta');
  if (!link) return;
  var id = link.getAttribute('href');
  if (!id || id.charAt(0) !== '#') return;
  event.preventDefault();
  var el = id === '#' ? null : document.querySelector(id);
  if (el) el.scrollIntoView({ behavior: 'smooth' });
});
```

This prevents default and only scrolls if target exists. Clean. Good.

Now finalize.

Let me reconsider whether to include `role` or anything. Links are semantic. Good.

Let me write out all three files.

Final CSS — let me make sure I include everything and it's clean.

I'll also add a subtle hover/focus for the card? Not required. Keep minimal.

Let me also make sure `.cta` has `min-width: 44px`. Since it's `width: 100%`, on any card it's ≥44px. But requirement says "at least 44px tall and 44px wide" — min-height:44px and min-width:44px ensure that even if width were 0. With width:100% it's fine, but min-width:44px is a safety. Good.

Let me write.

Actually, I want to double-check the contrast of the checkmark once more and also ensure the checkmark isn't too small. The li font-size inherits 1rem (16px). Checkmark at 16px on white = 5.18:1. Passes AA for non-text? For non-text it's 3:1, for text 4.5:1. 16px text needs 4.5:1, 5.18 passes. Good.

Alright.

Let me also reconsider: should the price include the plan? "€9 / month" — fine.

Writing final answer now.

Let me reconsider the HTML structure for the featured card: badge should be inside the article, before or after h2. I'll put it first (after opening article) so it renders at top. Good.

Also, I should ensure the badge is visible and not overlapping text badly. It's positioned absolute at top center, above the card. The card has padding-top 1.75rem, so content starts below. Badge at top:-0.85rem hangs above the top border. Good, doesn't overlap content.

Wait, but with `align-items: stretch`, the featured card height = tallest card. The badge hangs above the top edge of the card. That's fine.

Let me also make sure the badge doesn't get clipped by the page padding or anything. It hangs above the card top; the page has padding-top 2.5rem, so there's room. Good.

Final answer below.

Let me reconsider one more time the requirement: "below 640px: 1 column, cards stacked, each card at least 90% of the `.pricing` width." My 1fr grid gives 100%. But should I explicitly set width to avoid any edge case? Grid items stretch to fill by default. With `grid-template-columns: 1fr`, the single column is 100% of the grid container content width, and the item stretches to fill it. So card = 100%. I could add `width: 100%` to cards to be explicit, but it's redundant. I'll leave default stretch. Actually, to be safe and explicit about "at least 90%", I could set `.card { width: 100%; }`. But in a 3-col grid, width:100% would make each card try to be 100% of container, but grid tracks are 1fr each, and stretch fills the track. Setting width:100% on the card means 100% of the track (grid item's content box), which is fine. Actually in grid, the item's width is the track size; setting width:100% of the item's margin box... it's the same. Let me not set width to avoid confusion; stretch handles it.

Hmm, but to be safe for the "≥90%" check, let me be explicit. Actually the cleanest: the grid already makes them fill. I'll trust it. If a checker measures card width vs .pricing width in mobile, it'll be ~100%. Good.

OK final.

Let me write the code blocks.

For index.html, keep the structure, fill in main, keep script tag.

Let me produce final.