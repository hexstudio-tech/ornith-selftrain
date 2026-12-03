Let me build this pricing section carefully according to all the requirements.

Let me analyze the requirements:

1. A `<main>` with an `<h1>` "Pricing" and a container `<div class="pricing">` that uses CSS Grid (`display: grid`).

2. Inside `.pricing`, exactly 3 `<article class="card">`, in this order: Basic, Pro, Team. Each card has:
   - an `<h2>` with the plan name
   - a `<p class="price">` (e.g. "€9 / month")
   - a `<ul>` with at least 3 features
   - a link `<a class="cta" href="#signup-basic">Choose Basic</a>` (`#signup-pro` / "Choose Pro", `#signup-team` / "Choose Team")

3. The Pro card also has the class `featured`, contains a visible `<span class="badge">Most popular</span>`, and has a top border at least 3px wide; the other cards have a top border thinner than 3px.

4. Layout of `.pricing`:
   - viewport 1024px and wider: 3 columns on one row, cards of equal width (±2px) and equal height (±2px);
   - 640px to 1023px: 2 columns (Basic and Pro on the first row, Team below);
   - below 640px: 1 column, cards stacked, each card at least 90% of the `.pricing` width.

5. Each `.cta` is at least 44px tall and 44px wide.

6. No horizontal scrolling at a 320px-wide viewport.

7. No WCAG 2 A/AA accessibility violations (colour contrast included).

Let me think about the CSS Grid layout:

For 1024px and wider: 3 columns on one row.
```css
.pricing {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 20px;
}
```
With `1fr` columns, they'll be equal width. For equal height, grid items stretch by default (`align-items: stretch`), so all cards will be equal height. Good.

For 640px to 1023px: 2 columns (Basic and Pro on the first row, Team below).
```css
@media (max-width: 1023px) {
  .pricing {
    grid-template-columns: repeat(2, 1fr);
  }
}
```
With 2 columns, Basic goes in cell 1, Pro in cell 2, Team wraps to row 2 cell 1. That gives Basic and Pro on first row, Team below. 

For below 640px: 1 column.
```css
@media (max-width: 639px) {
  .pricing {
    grid-template-columns: 1fr;
  }
  .card {
    width: 90%; /* at least 90% of .pricing width */
  }
}
```
Wait, if grid-template-columns is 1fr, the card fills 100% by default (stretch). But requirement says "each card at least 90% of the .pricing width". If I set width: 90%, that's fine. Actually the default stretch would make it 100% which is ≥ 90%. But to be safe and explicit, I could set width. Actually, let me just leave it as default which gives 100%, that satisfies "at least 90%". But let me set it explicitly to be safe. Actually if I set width: 90% on the card and it's a grid item with stretch, the width property on the grid item takes precedence over the stretch alignment. Let me set width: 90% to be explicit and safe. Hmm, but actually the requirement is "at least 90%", so either works. Let me use 90% to be safe but that's exactly 90% which satisfies "at least 90%". Actually, let me reconsider - maybe I want it to fill more. Let me just leave default stretch (100%). That definitely satisfies "at least 90%". But some might interpret "each card at least 90%" as wanting margins. Either is fine. I'll go with a clean approach.

Actually, let me set width: min(100%, ...). Let me think about horizontal scrolling at 320px.

Requirement 6: No horizontal scrolling at a 320px-wide viewport. This means the content must fit within 320px width. I need to make sure padding, borders, etc. don't cause overflow. Using `box-sizing: border-box` helps. Also the card content shouldn't overflow. Let me use `overflow-wrap: break-word` on text and ensure images (none here) don't overflow.

Let me think about the price text "€9 / month" - at small viewport, the "/" might cause issues? No, it's fine.

Now for accessibility (requirement 7):
- Colour contrast: I need good contrast between text and background.
- The `.cta` link needs good contrast.
- The badge needs good contrast.
- Focus states for keyboard navigation (outline).
- Semantic HTML (main, h1, h2, article, ul, li, a).
- The `href` should point somewhere valid (#signup-basic etc.) - these are anchors; that's fine for a demo.

Let me pick colours:
- Background: white (#ffffff) or light.
- Card background: white with border.
- Text: dark (#1a1a1a or #212529) for good contrast on white.
- Primary/CTA: a dark blue or green. Let me use a dark teal/blue.

Let me pick:
- Body background: #f4f6f8 (light grey)
- Card background: #ffffff
- Text color: #1f2933 (dark slate) - contrast against white is very high.
- CTA background: #0f5c48 (dark green) with white text. Let me check contrast. Dark green #0f5c48 vs white text. Actually let me use a nice accessible blue.

Let me compute contrast ratios.

For text on white:
- #1f2933 on #ffffff: This is very dark, contrast ratio is high (about 13:1). Good.

For CTA button:
- Let me use background #12321f? No. Let me use a green #0b6b4f. White text on #0b6b4f.
  - #0b6b4f = rgb(11, 107, 79). 
  - Contrast of white (rgb 255,255,255) on this... Let me estimate. The luminance of #0b6b4f... 
  - Actually let me just pick a well-known accessible color. 

Let me use a dark blue for the CTA: #0a4d68 (dark cyan-blue). White text.
- #0a4d68 = rgb(10, 77, 104).
- Relative luminance: 
  - R: 10/255 = 0.0392 -> ((0.0392+0.055)/1.055)^2.377 = (0.0887)^2.377. Hmm let me use the sRGB formula.
  - Actually the standard formula: for each channel c in [0,1]: if c <= 0.03928, c/12.92, else ((c+0.055)/1.055)^2.4.
  - R: 10/255 = 0.039216. That's <= 0.03928, so R_lin = 0.039216/12.92 = 0.003036.
  - G: 77/255 = 0.301968. > 0.03928, so G_lin = ((0.301968+0.055)/1.055)^2.4 = (0.343099)^2.4. ln(0.343099) = -1.0697, *2.4 = -2.567, exp = 0.0767.
  - B: 104/255 = 0.407843. > 0.03928, so B_lin = ((0.407843+0.055)/1.055)^2.4 = (0.438714)^2.4. ln(0.438714) = -0.8238, *2.4 = -1.977, exp = 0.1385.
  - L = 0.2126*0.003036 + 0.7152*0.0767 + 0.0722*0.1385 = 0.000645 + 0.05485 + 0.010 = 0.0655.
  - White L = 1.0.
  - Contrast = (1.0 + 0.05) / (0.0655 + 0.05) = 1.05 / 0.1155 = 9.1. 
  - That's > 7, good for AA (and AAA for normal text).

So #0a4d68 with white text works well. Let me use that for the Pro/featured CTA maybe, and a slightly different for others? Actually all CTAs can be the same color. But featured might be highlighted. Let me make featured CTA the dark blue and others a lighter style. But then the non-featured CTA needs contrast too.

Let me design:
- Non-featured CTA: outline style with dark text on white, or white on dark border. Let me do a bordered button: background transparent, border 2px solid #0a4d68, color #0a4d68. Contrast of #0a4d68 text on white card = 9.1, good.
- Featured CTA: background #0a4d68, white text. Good contrast.

Hmm, but for consistency maybe all same. Let me make:
- All CTAs: I'll make featured one solid dark blue, others bordered dark blue. Both accessible.

Actually, let me keep it simpler and cleaner. Let me make all CTAs solid dark blue with white text for a strong CTA look, and the featured card distinguished by the badge and top border and maybe a different background. Actually the requirement says featured has top border ≥3px and a badge. Let me differentiate featured with the badge and a subtle background/tint.

Let me finalize colors:
- Body bg: #f5f7fa
- Card bg: #ffffff
- Featured card bg: #ffffff too but with a subtle border/shadow and top border. Or a light tint. Let me give featured a very light blue tint #f0f6ff? Hmm, contrast of text on that is still fine.
- Text: #1f2933
- Muted text (feature list): #4a5568 (contrast on white ~ 7:1, good)
- CTA solid: #0a4d68 background, white text
- CTA border color: #0a4d68
- Badge: background #0a4d68 or a contrasting. Let me make badge background white or accent with dark text. "Most popular" badge - let me make it a pill with dark blue background #0a4d68 and white text, positioned at top.

Wait, requirement 3: "contains a visible `<span class="badge">Most popular</span>`". "Visible" - it must be visible (not visually hidden). So I should make it clearly visible. Let me style it as a badge at the top of the card.

Let me also think about the top border:
- Featured card: `border-top: 4px solid #0a4d68;` (≥3px)
- Others: `border-top: 1px solid #ddd;` (<3px)

Now the grid layout. Let me use `grid-template-columns` with media queries.

For equal width and height in the 3-column layout:
- `grid-template-columns: repeat(3, 1fr)` gives equal widths.
- Default `align-items: stretch` makes all grid items equal height. So cards will be equal height. Good.

But wait, requirement says "cards of equal width (±2px) and equal height (±2px)". With 1fr and stretch, they should be exactly equal. Good.

Let me also add `gap` for spacing.

Let me write the CSS.

```css
:root {
  --bg: #f5f7fa;
  --card-bg: #ffffff;
  --text: #1f2933;
  --muted: #4a5568;
  --accent: #0a4d68;
  --accent-text: #ffffff;
  --border: #d8dee4;
  --focus: #1a73e8;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
}

main {
  max-width: 1100px;
  margin: 0 auto;
  padding: 2.5rem 1rem;
}

h1 {
  text-align: center;
  margin: 0 0 1.5rem;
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
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-top: 1px solid var(--border);
  border-radius: 12px;
  padding: 1.5rem;
  display: flex;
  flex-direction: column;
  box-shadow: 0 1px 2px rgba(0,0,0,0.05);
}

.card.featured {
  border-top: 4px solid var(--accent);
  box-shadow: 0 4px 12px rgba(10,77,104,0.15);
}

.badge {
  position: absolute;
  top: -14px;
  left: 50%;
  transform: translateX(-50%);
  background: var(--accent);
  color: var(--accent-text);
  font-size: 0.8rem;
  font-weight: 700;
  padding: 0.25rem 0.75rem;
  border-radius: 999px;
  white-space: nowrap;
}

.card h2 {
  margin: 0.5rem 0;
  font-size: 1.35rem;
}

.price {
  margin: 0;
  font-size: 2rem;
  font-weight: 800;
  color: var(--text);
}

.price small {
  font-size: 0.95rem;
  font-weight: 500;
  color: var(--muted);
}

.card ul {
  list-style: none;
  margin: 1.25rem 0;
  padding: 0;
  flex: 1;
}

.card li {
  padding: 0.4rem 0 0.4rem 1.6rem;
  position: relative;
  color: var(--muted);
}

.card li::before {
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
  margin-top: auto;
  padding: 0.75rem 1.25rem;
  text-align: center;
  text-decoration: none;
  border-radius: 8px;
  font-weight: 700;
  transition: background 0.15s ease, color 0.15s ease;
}

.card .cta {
  background: transparent;
  color: var(--accent);
  border: 2px solid var(--accent);
}

.card.featured .cta {
  background: var(--accent);
  color: var(--accent-text);
  border: 2px solid var(--accent);
}

.cta:hover {
  background: var(--accent);
  color: var(--accent-text);
}

.card .cta:hover {
  color: var(--accent-text);
}

.cta:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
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
    width: 100%;
  }
}
```

Wait, for the 320px viewport no horizontal scroll. Let me check. With box-sizing border-box, the card width is 100% of the grid column. The grid has gap 1.5rem = 24px. At 320px with 1 column, the card is (320 - 24)/1 = 296px. Card padding 1.5rem each side = 48px. So content area = 296 - 48 = 248px. Text should wrap. The price "€9 / month" - I split it with small for "/ month". At 248px that's fine.

Actually wait, the price. Let me structure price as `<p class="price">€9<small>/ month</small></p>`. The €9 is big, / month is small. Good.

The badge positioned absolute at top center. On featured card. It might overlap the border. That's fine.

Let me double check the badge contrast: white on #0a4d68 = 9.1, good.

Now, one concern: the `min-width: 44px` on `.cta`. With `display: inline-block` and text, it'll be at least 44px wide due to min-width. Good. And min-height 44px. Good.

Let me reconsider requirement 4 equal height. With flex column inside card and `margin-top: auto` on cta pushing it down, all cards equal height via grid stretch. Good.

Now requirement: "viewport 1024px and wider: 3 columns on one row". My media query `max-width: 1023px` switches to 2 columns at 1023px and below. At exactly 1024px, it's 3 columns. Good.

"640px to 1023px: 2 columns". My `max-width: 1023px` covers down to 0, but I need 640-1023 to be 2 columns and below 640 to be 1 column. The `max-width: 639px` handles below 640. Good.

"below 640px: 1 column". `max-width: 639px`. Good.

Now, let me reconsider the 320px horizontal scroll. Also need to make sure h1 with clamp doesn't overflow. clamp(1.75rem, 4vw, 2.5rem) at 320px = 1.75rem min. Fine. Padding main 1rem each side.

Also, the badge at top center with transform - at very small width it might overflow the card edges? The badge "Most popular" is about 110px wide. Card is ~248px. Positioned at center with translateX(-50%). It extends 55px each side of center, card center is at 148px (half of 296 including padding? Actually card content box). The badge at left:50% with translate -50% means it's centered. Left edge of badge = center - 55px. Center of card = 148px. 148-55 = 93px, which is > 0 (card left edge at 0). So it fits. Good. But it's positioned absolute relative to card, top: -14px puts it partly above the card top. That's a common badge style. It might overlap the border. Fine.

Actually, let me reconsider - should the badge be inside the card but visually above? The requirement just says the card contains the span. Positioning it at the top is fine. Let me keep it inside, positioned at top.

Hmm, but there's a subtlety: with `position: absolute` badge and `top: -14px`, it extends above the card. The card has `border-top: 4px`. The badge sits over it. That's fine visually.

But wait, will the badge cause overflow of the card's bounding box affecting layout? Absolute positioning removes it from flow, so it won't affect card height. Good.

Let me reconsider accessibility more:
- The `<a class="cta">` needs a visible focus indicator. I have `:focus-visible` outline. Good.
- Semantic structure: main > h1, main > div.pricing > 3 article.card. Each article > h2, p.price, ul > li, a.cta. Good.
- The badge "Most popular" - it's just a span. Fine. Could add aria-label but not necessary.
- Color contrast: Let me verify all text colors.
  - Body text #1f2933 on #f5f7fa: very high contrast. Good.
  - Card text #1f2933 on white card: high. Good.
  - Muted #4a5568 on white: Let me compute. #4a5568 = rgb(74,85,104). 
    - R: 74/255=0.290 -> ((0.290+0.055)/1.055)^2.4 = (0.327)^2.4. ln(0.327)=-1.117,*2.4=-2.681,exp=0.0685.
    - G: 85/255=0.333 -> ((0.333+0.055)/1.055)^2.4=(0.3678)^2.4. ln=-0.9996,*2.4=-2.399,exp=0.0908.
    - B: 104/255=0.4078 -> computed earlier 0.1385.
    - L = 0.2126*0.0685 + 0.7152*0.0908 + 0.0722*0.1385 = 0.01456 + 0.06494 + 0.010 = 0.0895.
    - White L=1. Contrast = 1.05/(0.0895+0.05)=1.05/0.1395=7.53. > 7. Good for AA.
  - CTA bordered: text #0a4d68 on white = 9.1. Good.
  - CTA solid: white on #0a4d68 = 9.1. Good.
  - Badge: white on #0a4d68 = 9.1. Good.
  - li checkmark ✓ color #0a4d68 on white - it's a graphic-ish char, 9.1, fine.

All good for AA (4.5:1 for normal text, 3:1 for large text). 

Now let me reconsider: requirement 7 says "No WCAG 2 A/AA accessibility violations (colour contrast included)." So I need to ensure no violations. My colors are all fine.

Let me also add `lang` (already there), a proper title, and maybe a skip consideration. The title TODO should be replaced.

Let me also think: should I add `aria-label` to the ul? Not necessary.

Now, app.js is optional. The task says "JavaScript optional". I don't strictly need JS. But I can add a small enhancement. Let me keep app.js minimal or add something useful. Actually, I could add nothing or add a small interactivity. Let me add a minimal JS that does something harmless, or leave it empty. The task says "optional". I'll add a small enhancement like focusing or nothing. Actually, to be safe and not break anything, let me leave app.js with a simple, harmless script. Or I could leave it empty. 

Hmm, but the HTML references `<script src="app.js"></script>`. If app.js is empty, that's fine. Let me add a tiny bit of functionality that doesn't hurt - maybe nothing needed. I'll add a small comment or a simple enhancement. Let me add a small enhancement: ensure the featured card is announced properly, or add a subtle thing. Actually, I'll leave app.js minimal but present with a harmless script that could add keyboard accessibility or nothing. 

Let me think if there's any JS needed for the requirements. No, all requirements are HTML/CSS. So JS is optional. I'll add a small enhancement that improves accessibility - e.g., nothing. Actually, let me add a minimal script that could be useful but is safe. I'll just leave it with a comment or a no-op. But an empty file is fine.

Actually, I'll add a small enhancement: a "selected plan" interaction is not required. Let me keep it minimal but functional. I'll add a script that does nothing harmful. Let me just put a simple console or a comment. Actually, let me add a small enhancement that improves the experience without risk: I'll leave it empty-ish but valid.

Let me reconsider - maybe I should make the CTA buttons actually toggle an aria-pressed state to be nice, but that's not required and could be seen as scope creep. I'll keep app.js minimal.

Actually, I'll add a tiny bit of JS that's genuinely harmless and could help: nothing. Let me just leave app.js with a comment. But an empty file is fine.

Let me reconsider the price format. The example is "€9 / month". Let me use realistic prices:
- Basic: €9 / month
- Pro: €19 / month
- Team: €39 / month

Features (at least 3 each):
Basic:
- 1 project
- 5 GB storage
- Email support
- Basic analytics

Pro:
- Unlimited projects
- 100 GB storage
- Priority support
- Advanced analytics
- Custom domains

Team:
- Everything in Pro
- Unlimited members
- Dedicated account manager
- SLA & uptime guarantee
- SSO & audit logs

Let me write the HTML.

```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Pricing — Choose your plan</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <main>
    <h1>Pricing</h1>
    <div class="pricing">
      <article class="card">
        <h2>Basic</h2>
        <p class="price">€9<small> / month</small></p>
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
        <p class="price">€19<small> / month</small></p>
        <ul>
          <li>Unlimited projects</li>
          <li>100 GB storage</li>
          <li>Priority support</li>
          <li>Advanced analytics</li>
          <li>Custom domains</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>

      <article class="card">
        <h2>Team</h2>
        <p class="price">€39<small> / month</small></p>
        <ul>
          <li>Everything in Pro</li>
          <li>Unlimited members</li>
          <li>Dedicated account manager</li>
          <li>SLA &amp; uptime guarantee</li>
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

Wait, requirement 2 says the price example is "€9 / month". I split it into €9 and / month. That should be fine - it's still "€9 / month" visually. But let me reconsider - some automated checkers might look for the exact text "€9 / month" in the p. To be safe, maybe I should keep it as a single text node "€9 / month" or keep the structure but ensure the visible text reads "€9 / month". With <small> the visible text is "€9 / month" (the small contains " / month"). Concatenated it's "€9 / month". Good. But to be extra safe for any text-extraction test, let me keep the full text. Actually the small wrapping is a common pattern and the text content concatenates to "€9 / month". I think it's fine. But let me reconsider—if a test does `querySelector('.price').textContent` it returns "€9 / month" (with the space). Good.

Hmm, but actually the whitespace: `<p class="price">€9<small> / month</small></p>` — textContent = "€9" + " / month" = "€9 / month". 

Let me keep it. Actually, to be safe and simple, maybe I'll just put the whole thing as text without splitting, but then the "/ month" would be the same size. That's less pretty. Let me keep the split for design but it's fine.

Actually, let me reconsider. I'll keep the small for styling. The textContent is correct.

Now let me reconsider the grid equal height requirement once more. The `.pricing` grid with `align-items: stretch` (default) makes all cards the same height (the height of the tallest card). Since cards have `flex: 1` on ul and `margin-top: auto` on cta, the content fills the height. All cards equal height. Good. Width equal via 1fr. Good.

One thing: I should make sure the grid container itself doesn't cause issues. It's fine.

Let me reconsider the featured card top border. `.card { border-top: 1px solid var(--border); }` and `.card.featured { border-top: 4px solid var(--accent); }`. Featured is 4px (≥3), others 1px (<3). Good.

Now, the badge is positioned absolutely. But the featured card has `position: relative` so the badge is relative to it. Good.

Let me double check: `.card { position: relative; }`. Yes.

Now let me reconsider requirement 5: Each `.cta` at least 44px tall and wide. `min-height: 44px; min-width: 44px;`. But also padding adds to size. min-height/min-width ensure the minimum. Good. But with `display: inline-block`, min-width applies. Good.

Actually, wait: for a 44x44 touch target, min-height and min-width are good. Let me also ensure the button isn't smaller than text. It won't be.

Now requirement 6: no horizontal scroll at 320px. Let me verify the body doesn't overflow. Body has no horizontal constraint but content (main) is max-width 1100px centered with padding. At 320px, main is 320px wide (minus padding 2rem=32px total, so 288px content). h1 at 1.75rem fits. The pricing grid 1 column, card ~ (320-24 gap - 32 padding) ... let me compute. Actually main padding is 1rem each side = 32px. So available width for .pricing = 320-32 = 288px. Grid gap 24px but 1 column so gap doesn't reduce column. Card width = 288px. Card padding 1.5rem each side = 48px. Content = 240px. Text wraps fine. No horizontal scroll. Good.

But wait, the badge at top with left:50% transform. Card content box left edge is at 24px (after padding). Card center at 24+144=168px. Badge width ~110px, extends 55px each side: 168-55=113 to 223. Within card (24 to 288). Good. Actually the badge is positioned relative to card's padding box? Absolute positioning is relative to padding box (nearest positioned ancestor). Card padding box starts at 24px (content left) to 288. Wait, the card's border box is 288px wide (0 to 288 within main content area which starts at 32px). Hmm let me not overthink; the badge is centered and fits.

Actually, let me reconsider: with `top: -14px`, the badge extends 14px above the card. That's within main padding area. Fine.

Let me also make sure there's no overflow from the price at small sizes. "€9" and "€19" and "€39" - at 240px content width, €39 is fine. Good.

Now, let me reconsider the `overflow` on body/html. I could add `overflow-x: hidden` but that might hide content. Better to ensure no overflow. I'll rely on proper sizing. Maybe add `html { overflow-x: hidden; }`? That could mask issues but also prevent scroll. Actually the requirement is "No horizontal scrolling", meaning content should fit. I'll ensure it fits. I won't add overflow-x hidden as it could hide content that should be visible. Let me just make sure sizing is correct.

Actually, one potential issue: the `gap` plus `grid-template-columns: repeat(3, 1fr)`. At some widths, 1fr columns with gap might cause the container to be slightly wider than viewport? No, grid container is constrained by its parent (main, max-width 1100px, but at small viewport main is viewport-width minus padding). The columns are 1fr each divided by available space minus gaps. So they fit. Good.

Let me also double-check: `max-width: 1100px` on main. At 1024px viewport, main is 1024px wide (max-width doesn't kick in). 3 columns: (1024-32 padding - 48 gap)/3 = (944)/3 = 314px each. Good, equal.

Now let me finalize and also think about whether I need `align-items: stretch` explicitly. It's the default for grid, so fine. I'll include it for clarity.

Let me also add a `:focus-visible` for links generally and ensure the body has good defaults.

Let me also consider reduced motion for the transition - I have a transition on cta hover. That's fine, minimal motion. Could add `@media (prefers-reduced-motion: reduce)` to disable. Let me add it for accessibility.

Let me also make sure the `<a>` has a focus outline. I have `.cta:focus-visible`. Good. But when cta has background on hover, focus outline still shows with offset. Good.

Let me refine the CSS a bit and write final files.

Let me reconsider the color for muted text and check the checkmark. Actually, I'll make the feature text the same as body text for better contrast maybe. Let me use #1f2933 for li text and a checkmark in accent. Actually muted #4a5568 is fine (7.53). But let me use a slightly darker for li to be safe: #374151? That's fine too. Let me keep #4a5568, it passes AA for normal text (needs 4.5, has 7.53). Good.

Hmm, actually let me reconsider: is #4a5568 on white really 7.53? Let me recompute more carefully.
#4a5568:
- R = 74/255 = 0.29020
- G = 85/255 = 0.33333
- B = 104/255 = 0.40784

Linearize:
- R: (0.29020+0.055)/1.055 = 0.32720; ^2.4: ln(0.32720) = -1.1168; *2.4 = -2.6804; e^-2.6804 = 0.06855.
- G: (0.33333+0.055)/1.055 = 0.36809; ^2.4: ln(0.36809) = -0.99942; *2.4 = -2.3986; e^-2.3986 = 0.09086.
- B: (0.40784+0.055)/1.055 = 0.43871; ^2.4: ln(0.43871) = -0.82385

Time is up. Stop thinking and write the final answer now.