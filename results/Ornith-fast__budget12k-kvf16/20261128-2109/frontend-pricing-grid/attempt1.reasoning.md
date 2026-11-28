Let me build this pricing section. Let me carefully go through all the requirements.

1. A `<main>` with an `<h1>` "Pricing" and a container `<div class="pricing">` that uses CSS Grid.

2. Inside `.pricing`, exactly 3 `<article class="card">`, in order: Basic, Pro, Team. Each card has:
   - `<h2>` with plan name
   - `<p class="price">` (e.g. "€9 / month")
   - `<ul>` with at least 3 features
   - link `<a class="cta" href="#signup-basic">Choose Basic</a>`

3. Pro card has class `featured`, contains `<span class="badge">Most popular</span>`, top border at least 3px; other cards top border thinner than 3px.

4. Layout of `.pricing`:
   - 1024px and wider: 3 columns on one row, cards equal width (±2px) and equal height (±2px)
   - 640px to 1023px: 2 columns (Basic and Pro first row, Team below)
   - below 640px: 1 column, cards stacked, each card at least 90% of `.pricing` width

5. Each `.cta` at least 44px tall and 44px wide.

6. No horizontal scrolling at 320px viewport.

7. No WCAG 2 A/AA accessibility violations (colour contrast included).

Let me think about the CSS Grid layout.

For 3 columns on one row with equal widths: `grid-template-columns: repeat(3, 1fr)`. This ensures equal width. For equal height, grid items stretch by default (`align-items: stretch`), so all cards in a row will have equal height. Good.

For 2 columns: `grid-template-columns: repeat(2, 1fr)`. But we need Basic and Pro on the first row, Team below. Since they're in order Basic, Pro, Team, with 2 columns, the first row gets Basic (col 1) and Pro (col 2), second row gets Team (col 1). That works naturally with grid auto-placement. Good.

For below 640px: `grid-template-columns: 1fr`, single column.

Let me use media queries.

```css
.pricing {
  display: grid;
  gap: 1.5rem;
  grid-template-columns: 1fr; /* default (mobile) */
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

Wait, but for the 2-column layout, Team needs to be on its own row. With auto-placement and 2 columns, Basic → row1 col1, Pro → row1 col2, Team → row2 col1. That's correct.

For equal width ±2px: `1fr` units ensure equal widths. Good.

For equal height ±2px: grid stretch default makes them equal height. But we should ensure the cards have consistent content. Actually, since cards may have different content heights... but within a row they stretch to the tallest. So they'd be equal height. Good. But we need to make sure the content fills the card so they look equal. Let me add `display: flex; flex-direction: column` to cards so the CTA pushes to bottom.

Actually, the requirement is just equal height within a row, which grid stretch handles.

Now, for the 90% width requirement on mobile: each card at least 90% of `.pricing` width. With `grid-template-columns: 1fr` and gap, the card would be slightly less than 100% due to gap. Let me check: with a single column grid and a gap, the card width = 1fr which is (100% - gap). If gap is 1.5rem = 24px, then at 320px viewport, card width = 320 - 24 = 296px = 92.5% of 320. Hmm, but `.pricing` width might be less than viewport width due to padding/margin.

Actually, "each card at least 90% of the `.pricing` width". With `1fr` and a single column, the card fills the full `.pricing` content width minus gap. Let me set gap to something small, or the card will be close to 100%. With gap, 1fr = width - gap. For a 320px container (minus padding), if gap is 1rem (16px), card = width - 16px. If `.pricing` is ~300px (320 - 20 padding), card = 284px = 94.6%. That's fine.

But to be safe, maybe I should ensure the card is at least 90%. Let me think about whether gap could push it below 90%. At 320px, if `.pricing` has horizontal padding of say 1rem each side = 2rem total = 32px, content width = 288px. With gap 1.5rem = 24px, card = 288 - 24 = 264px. 264/288 = 91.7%. Still above 90%. 

Actually wait, but on mobile there's only one column so the gap between columns doesn't apply horizontally... Actually gap applies between grid tracks. In a single column, there's only one column so no horizontal gap. The gap would only be vertical. So the card width = 1fr = full content width. 

Hmm, but actually `gap` in a single-column single-row-per-column grid — the row-gap applies between rows, column-gap applies between columns. With one column, column-gap doesn't reduce width. So card width = 100% of content. Good, that's ≥ 90%.

Now for horizontal scrolling at 320px: I need to make sure nothing overflows. Use `box-sizing: border-box`, and avoid fixed widths. The `.pricing` container should have max-width and centered. Let me use `width: 100%` and padding.

Let me also handle the border: featured card top border ≥ 3px, others < 3px. Let me set featured border-top: 5px solid, others border-top: 2px solid (or none). Actually "thinner than 3px" — so 1px or 2px. Let me use 2px for others and 5px for featured. Actually, let me give others a subtle border and featured a prominent one.

Let me think about contrast for accessibility. I'll use a light background with dark text. Let me pick colors:
- Background: white or light gray
- Text: dark gray (#1a1a1a or #222)
- Accent color for CTA and badge: a dark blue or green with white text

For WCAG AA, text contrast ratio must be at least 4.5:1 for normal text, 3:1 for large text.

Let me use:
- Body background: #f4f6f8
- Card background: #ffffff
- Text color: #1f2933 (dark slate) — good contrast on white
- Heading color: #102a43 (darker)
- CTA background: #005a9c (dark blue) with white text — need to check contrast. White on #005a9c... Let me compute. Actually let me use a darker blue. #0b5394 or similar.

Let me pick a known-good combination. 

For the CTA button: background #0b5394 (a medium-dark blue), text white. Contrast of white (#ffffff) on #0b5394:
#0b5394 = rgb(11, 83, 148). 
Relative luminance: 
R = 11/255 = 0.0431, G = 83/255 = 0.3255, B = 148/255 = 0.5804
Linearize:
R: ((0.0431+0.055)/1.055)^2.4 = (0.0981/1.055)^2.4... let me just estimate. Actually 0.0431 is very dark. 
sRGB to linear: if C <= 0.03928, C/12.92, else ((C+0.055)/1.055)^2.4
R = 0.0431 > 0.03928, so ((0.0431+0.055)/1.055)^2.4 = (0.09810/1.055)^2.4 = (0.093)^2.4
0.093^2.4: ln(0.093) = -2.375, *2.4 = -5.70, e^-5.70 = 0.00335
G = 0.3255: ((0.3255+0.055)/1.055)^2.4 = (0.3805/1.055)^2.4 = (0.3607)^2.4
ln(0.3607) = -1.020, *2.4 = -2.448, e^-2.448 = 0.0864
B = 0.5804: ((0.5804+0.055)/1.055)^2.4 = (0.6354/1.055)^2.4 = (0.6023)^2.4
ln(0.6023) = -0.507, *2.4 = -1.216, e^-1.216 = 0.296
L = 0.2126*0.00335 + 0.7152*0.0864 + 0.0722*0.296 = 0.000712 + 0.0618 + 0.02137 = 0.0839
White L = 1.0
Contrast = (1.0 + 0.05)/(0.0839 + 0.05) = 1.05/0.1339 = 7.84:1. 

That's good for white on #0b5394.

For the badge "Most popular" — I'll use a contrasting background. Let me make it dark (#102a43) with white text, or a bright accent. Let me use background #102a43 (very dark blue) with white text — high contrast.

Actually, for the badge to stand out, maybe a solid accent. Let me use #102a43 dark with white text. Contrast of white on #102a43:
#102a43 = rgb(16, 42, 67). Very dark, so white contrast will be very high. Good.

For links and text, I'll use dark colors.

Let me also make sure the CTA has a focus style for accessibility (focus-visible outline).

Now, let me think about the price text. "€9 / month". Let me use prices:
- Basic: €9 / month
- Pro: €19 / month
- Team: €49 / month

Features (at least 3 each):
Basic:
- 1 user account
- 5 GB storage
- Email support

Pro:
- 10 user accounts
- 50 GB storage
- Priority support
- Analytics dashboard

Team:
- Unlimited users
- 500 GB storage
- 24/7 phone support
- Custom integrations

Let me now write the HTML.

For accessibility:
- lang="en" already there
- The `<main>` should have proper role? `<main>` is a landmark, good.
- `<h1>` "Pricing"
- Add `aria-label` maybe not needed.
- The badge is decorative-ish but conveys info; it's fine as text.
- Add `:focus-visible` styles.
- Use semantic elements.

Let me also add a skip or just ensure good structure.

Let me think about whether I need `app.js`. The task says JavaScript optional. I could add a small enhancement but it's optional. Let me add a minimal JS that does something useful, like setting the featured card or nothing. Actually, to keep it clean and avoid breaking anything, I might add a tiny bit. But the requirement doesn't need JS. Let me add a minimal, safe script that does nothing harmful, or maybe add a small enhancement like a theme toggle or just leave it. 

Actually, I'll add a small enhancement: nothing required. But to be safe and not introduce issues, I could leave app.js mostly empty with a comment, or add a small feature. Let me add a small feature that doesn't break anything — maybe just a console log or a tiny enhancement. Actually, let me add a small enhancement that improves accessibility: ensure the CTA buttons are focusable and maybe add keyboard support. But that's overkill.

I'll add a minimal JS that could enhance the experience but is safe. Let me just leave a small script that does something nice — perhaps nothing. I'll include a harmless script. Actually, since JS is optional and there's no requirement, I'll add a small enhancement that's safe: maybe a "current year" or nothing. Let me just leave it with a comment. But the instructions say "Reply with the COMPLETE new content of every file you change." If I don't change app.js, I don't need to reply with it. But it's safer to include a minimal version. Let me include a tiny enhancement.

Let me think — maybe I'll add a small JS that adds `aria-current` or highlights the featured card. But CSS already handles featured. I'll add a minimal script that does nothing harmful. Let me keep it simple: a script that ensures the layout or adds a subtle enhancement.

Actually, let me add a small, genuinely useful enhancement: clicking the badge or a keyboard hint. No, let me keep it minimal and safe. I'll add a script that could be extended but currently just logs. Actually, to be safe, I'll leave app.js with a comment and a no-op, or add a small feature.

Hmm, let me reconsider. The task says "JavaScript optional". I think it's fine to leave app.js essentially empty but I should still provide complete content. Let me add a small enhancement that adds a class or does something meaningful without risk.

I'll add a small feature: a "back to top" or theme. No. Let me just add a minimal script that does nothing but is valid. Actually, I'll make app.js add a subtle enhancement: it could set focus management. Let me keep it very simple.

Let me just write a minimal app.js that has a comment. That's fine.

Actually, I realize I should make app.js do something useful to justify its existence, but it's genuinely optional. Let me add a small enhancement: dynamically reading the featured card. No, that's unnecessary.

Decision: I'll include a minimal app.js with a harmless enhancement — perhaps nothing, just a comment. Let me write it.

Now let me write the CSS carefully.

```css
/* Reset / base */
*, *::before, *::after {
  box-sizing: border-box;
}

:root {
  --bg: #f4f6f8;
  --card-bg: #ffffff;
  --text: #1f2933;
  --text-muted: #4a5568;
  --heading: #102a43;
  --accent: #0b5394;
  --accent-dark: #102a43;
  --border: #cbd5e0;
  --focus: #1a73e8;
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
  padding: 2rem 1rem;
}

h1 {
  text-align: center;
  color: var(--heading);
  margin: 0 0 1.5rem;
  font-size: clamp(1.75rem, 4vw, 2.5rem);
}

.pricing {
  display: grid;
  grid-template-columns: 1fr;
  gap: 1.5rem;
  align-items: start;
}
```

Wait, I want equal height. Grid stretch is default for align-items, but I set `align-items: start`? Let me not set align-items: start; keep default stretch so cards in a row are equal height. But for single column, stretch doesn't matter much. Actually, let me keep default (stretch) so cards are equal height within a row.

Hmm, but if I set `align-items: stretch` (default), all cards in the same row stretch to equal height. Good.

Let me reconsider: for the single column case, each card is its own row, so they don't stretch against each other. That's fine.

```css
.pricing {
  display: grid;
  gap: 1.5rem;
  grid-template-columns: 1fr;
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

Cards:

```css
.card {
  display: flex;
  flex-direction: column;
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-top: 2px solid var(--border);
  border-radius: 12px;
  padding: 1.5rem;
  box-shadow: 0 1px 3px rgba(0,0,0,0.08);
}
```

Wait, I set `border: 1px solid` and `border-top: 2px`. The border-top rule overrides the top border to 2px. Good, so top border is 2px < 3px. For featured, I'll override.

Actually the requirement: "has a top border at least 3px wide; the other cards have a top border thinner than 3px." So featured ≥ 3px, others < 3px. Let me set others to border-top: 2px (via the general border-top), featured to border-top: 5px.

But wait, if I set `border: 1px solid var(--border)` on the card, then `border-top: 2px solid var(--border)` sets top to 2px. Good.

For featured:
```css
.card.featured {
  border-top: 5px solid var(--accent);
  ...
}
```

Let me make featured stand out with a slightly different look.

```css
.card h2 {
  margin: 0 0 0.5rem;
  font-size: 1.4rem;
  color: var(--heading);
}

.price {
  margin: 0 0 1rem;
  font-size: 1.75rem;
  font-weight: 700;
  color: var(--heading);
}

.card ul {
  margin: 0 0 1.5rem;
  padding-left: 1.2rem;
  flex: 1 1 auto;
}

.card li {
  margin-bottom: 0.5rem;
  color: var(--text-muted);
}

.cta {
  margin-top: auto;
  display: inline-block;
  min-height: 44px;
  min-width: 44px;
  padding: 0.75rem 1.25rem;
  text-align: center;
  text-decoration: none;
  border-radius: 8px;
  background: var(--accent);
  color: #ffffff;
  font-weight: 600;
  transition: background 0.15s ease;
}

.cta:hover {
  background: #09467d;
}

.cta:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}
```

The badge:
```css
.card .badge {
  align-self: flex-start;
  display: inline-block;
  margin-bottom: 0.75rem;
  padding: 0.25rem 0.75rem;
  border-radius: 999px;
  background: var(--accent-dark);
  color: #ffffff;
  font-size: 0.8rem;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.03em;
}
```

Featured card styling:
```css
.card.featured {
  border-top: 5px solid var(--accent);
  box-shadow: 0 4px 12px rgba(11, 83, 148, 0.18);
}

.card.featured .cta {
  background: var(--accent-dark);
}
```

Let me check contrast for the featured CTA: white on #102a43. Very high contrast. Good.

Now, the price color — heading color #102a43 on white card. Contrast white vs #102a43 is very high. Good.

Text-muted #4a5568 on white: 
#4a5568 = rgb(74, 85, 104).
R = 74/255 = 0.290
G = 85/255 = 0.333
B = 104/255 = 0.408
Linearize:
R: ((0.290+0.055)/1.055)^2.4 = (0.345/1.055)^2.4 = (0.327)^2.4. ln(0.327)=-1.117,*2.4=-2.68, e^-2.68=0.0685
G: ((0.333+0.055)/1.055)^2.4 = (0.388/1.055)^2.4=(0.368)^2.4. ln(0.368)=-0.999,*2.4=-2.40, e^-2.40=0.0907
B: ((0.408+0.055)/1.055)^2.4=(0.463/1.055)^2.4=(0.439)^2.4. ln(0.439)=-0.823,*2.4=-1.975, e^-1.975=0.1387
L = 0.2126*0.0685 + 0.7152*0.0907 + 0.0722*0.1387 = 0.01456 + 0.06487 + 0.01002 = 0.08945
Contrast white = 1.05/(0.08945+0.05) = 1.05/0.13945 = 7.53:1. Good, > 4.5.

Heading #102a43 on white: even higher. Good.

Body text #1f2933 on white:
#1f2933 = rgb(31, 41, 51). Very dark. High contrast. Good.

Now the h1 color #102a43 on body background #f4f6f8:
#f4f6f8 = rgb(244, 246, 248). Light. #102a43 very dark. High contrast. Good.

Let me double check the body text color on body bg. #1f2933 on #f4f6f8 — high contrast. Good.

Now let me make sure there's no horizontal scroll at 320px. The main has max-width 1100px, margin auto, padding 1rem. Content width at 320px viewport = 320 - 2rem (32px) = 288px. The pricing grid with 1 column, gap 1.5rem. Wait, in single column, gap is vertical only, so the card width = 100% of main content = 288px. Good, no overflow.

But wait — the card has border 1px each side and padding 1.5rem each side. With box-sizing border-box, the card width includes padding and border, so card width = 100% of grid area = 288px. No overflow. Good.

Let me verify the 90% requirement on mobile: card width = 100% of .pricing content width (single column, no horizontal gap). So ≥ 90%. 

Actually wait, is there a horizontal gap in single column? No. Column-gap only applies between multiple columns. So card = 100%. Good.

Now, let me reconsider the equal height requirement for 3 columns. Grid stretch makes all cards in the row equal height. Since I use `display: flex; flex-direction: column` and `margin-top: auto` on CTA, the content fills and they look aligned. Good.

Let me reconsider: `align-items` default is `stretch`, so cards stretch vertically to match the tallest in the row. Good, equal height ±2px (exactly equal).

Now let me also double check: "viewport 1024px and wider: 3 columns on one row". With `repeat(3, 1fr)`, 3 cards go on one row. Good.

Now let me also make sure the featured card's top border is ≥ 3px. I set 5px. Good. Others 2px < 3px. Good.

Let me also add a visually hidden skip link? Not required. But for accessibility, having focus styles is good.

Let me also add `role` attributes? Not needed; semantic HTML is enough.

Let me reconsider the `<a class="cta">` — it's a link. For 44x44 minimum, I set min-height and min-width. Good.

Now, one concern: the requirement says "No WCAG 2 A/AA accessibility violations (colour contrast included)." I should ensure:
- Color contrast for all text ≥ 4.5:1 (or 3:1 for large text ≥ 18pt/bold 18.66pt).
- H1 is large, so 3:1 is enough, but I have much higher.
- Price is large/bold, 3:1 enough.
- Body text 4.5:1. All good.

Also, focus indicators: I added focus-visible outline. Good.

Also, the badge: it's fine as text.

Also, I should make sure the page has a single h1. Yes.

Let me also add alt? No images.

Let me also consider: links should be distinguishable. The CTA has a hover and focus. Good.

Now let me also think about the `:focus-visible` for the CTA — good.

Let me write the final files.

For app.js, I'll add a small enhancement. Let me think of something safe and useful. Maybe nothing. But to justify, let me add a small script that adds a subtle enhancement: highlight the featured card for keyboard users? No. 

Actually, I'll add a minimal script that does nothing harmful — perhaps a comment. But the instructions want complete content of files I change. I'll include app.js with a minimal safe script. Let me add a tiny enhancement: a function that ensures the featured card is announced, or just a no-op. 

Let me add a small enhancement that improves UX without risk: nothing. I'll just include a comment-based stub. Actually, let me add a genuinely small, safe enhancement: reading the current featured state and adding `aria-current`? That might be over-engineering.

I'll keep app.js minimal with a comment. That's acceptable since JS is optional.

Hmm, but maybe I should make app.js do something to show it's wired. Let me add a small enhancement: a keyboard-accessible "scroll to plan" or a simple console message. I'll add a small script that adds a tiny enhancement: it could add `tabindex` or nothing. 

Let me just include a minimal, safe script. I'll write something that doesn't break anything.

Actually, I'll add a small enhancement: clicking the badge scrolls to the plan, or a "most popular" keyboard hint. No.

Let me keep it truly minimal: a script that adds a class for JS-enabled state and logs. Actually, the cleanest is to leave app.js with a comment explaining it's optional. I'll do that.

Wait, I want to be careful. Let me re-read the task: "JavaScript optional; no frameworks". So I can leave JS empty. I'll include a small safe script that does nothing harmful, maybe just a comment. Let me include:

```js
// app.js — optional enhancement hooks live here.
// The pricing section is fully functional with HTML + CSS alone.
```

That's fine.

Actually, let me add a tiny bit of real value: I'll add a small enhancement that improves accessibility — no, I'll keep it minimal.

Let me reconsider — maybe I can add a small enhancement that reads the featured card and ensures it's marked. But CSS already handles it. I'll keep the script minimal but present.

Let me finalize.

Let me reconsider the CSS for the featured card to make it clearly distinct and ensure the border-top is applied. I'll set:

```css
.card {
  ...
  border: 1px solid var(--border);
  border-top-width: 2px;
  ...
}
```

Hmm, `border-top: 2px solid var(--border)` sets both width and color. If featured overrides with `border-top: 5px solid var(--accent)`, good.

But there's subtlety: the general `.card` has `border-top: 2px solid var(--border)`. The `.card.featured` has `border-top: 5px solid var(--accent)`. Since featured selector is more specific (class + class) than `.card`, it wins. Good.

Let me also make sure the featured card's border-top color is visible — accent blue. Good.

Now let me also ensure the `.card` border-radius doesn't clip the top border oddly. With border-radius 12px, the top border will follow the rounded corner. That's fine visually.

Actually, one issue: with `border-radius: 12px` and a thick top border, the corners might look a bit odd but it's acceptable. Alternatively, I could set border-radius only on bottom. But it's fine.

Let me reconsider: maybe simpler to not use border-radius to avoid confusion, but it looks nicer. I'll keep it.

Let me also double-check the price element. Requirement: `<p class="price">`. Good.

Let me write the HTML:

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
          <li>1 user account</li>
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
          <li>10 user accounts</li>
          <li>50 GB storage</li>
          <li>Priority support</li>
          <li>Analytics dashboard</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>
      <article class="card">
        <h2>Team</h2>
        <p class="price">€49 / month</p>
        <ul>
          <li>Unlimited users</li>
          <li>500 GB storage</li>
          <li>24/7 phone support</li>
          <li>Custom integrations</li>
        </ul>
        <a class="cta" href="#signup-team">Choose Team</a>
      </article>
    </div>
  </main>
  <script src="app.js"></script>
</body>
</html>
```

Wait, the badge should be inside the featured card. I placed it before h2. That's fine. The requirement says "contains a visible span". Good.

Let me reconsider the price text. The example is "€9 / month". I'll use that format.

Now, let me reconsider the CSS for the featured card to make it clearly distinct and ensure the border-top is applied.

Let me finalize.

For app.js, I'll add a small enhancement. Let me think of something safe and useful.

Actually, I'll add a small enhancement: a keyboard-accessible "scroll to plan" or a simple console message. I'll add a small script that adds a tiny enhancement: it could add `tabindex` or nothing. 

Let me just include a minimal, safe script. I'll write something that doesn't break anything.

Let me reconsider whether to add JS at all. Since it's optional and there's no requirement, adding a no-op is fine. But to be safe and show intent, I'll add a small enhancement that doesn't risk breaking anything. Let me add a script that ensures the featured card has proper ARIA — actually no.

I'll add a minimal script with a comment. Done.

Let me reconsider the layout once more for the 2-column case. Requirement: "640px to 1023px: 2 columns (Basic and Pro on the first row, Team below)". With grid auto-placement and 2 columns, Basic→(1,1), Pro→(1,2), Team→(2,1). Correct.

But wait — I need to make sure the media query ranges are correct. `min-width: 640px` applies from 640px up. `min-width: 1024px` overrides from 1024px up. So 640-1023 uses 2 columns, ≥1024 uses 3 columns, <640 uses 1 column. Correct.

Now, "viewport 1024px and wider: 3 columns on one row, cards of equal width (±2px) and equal height (±2px)". `repeat(3, 1fr)` gives equal widths. Grid stretch gives equal heights. Good.

Let me also ensure the container itself is centered and has max-width so it looks good on wide screens. I'll set `.pricing` maybe with max-width, or the main. I'll set main max-width and auto margin.

Actually, let me put max-width on `.pricing` too or just main. I'll do main.

Let me also add some breathing room.

Now, let me reconsider the equal height requirement more carefully. In a 3-column grid with stretch, all three cards get the same height = tallest card's height. So equal height exactly. Good. The ±2px tolerance is easily met (0px difference).

But there's a subtlety: if I use `align-items: stretch` (default), they stretch. If any card has `align-self: start`, it wouldn't. I won't set that. Good.

Let me also make sure the cards don't have different padding that would cause height mismatch — they all have padding 1.5rem. Good.

Now, let me finalize the CSS. Let me also add a subtle hover on cards for nicer UX (optional). I'll add a slight transform or shadow on hover. Keep it minimal.

Let me also ensure the `.cta` link has enough contrast. White on #0b5394 = 7.84:1. Good. Featured CTA white on #102a43 = even higher. Good.

Let me write everything out.

One more: the requirement "No horizontal scrolling at a 320px-wide viewport." I need to ensure the viewport meta is set (it is) and content fits. With box-sizing border-box and responsive grid, it should fit. Let me double check the card content: features list, price text "€49 / month" — short. CTA text short. No long words that overflow. Font sizes are reasonable. Good.

Let me also add `word-break` or just trust it. The text is short.

Let me also consider the h1 with clamp — at 320px, clamp(1.75rem, 4vw, 2.5rem) = min(1.75, 4*320/16=8rem→ capped at 2.5? No, 4vw = 4*320/16 = 80px = 5rem, but clamp takes the middle value if within range. 1.75rem=28px, 5rem=80px, 2.5rem=40px. clamp(28px, 80px, 40px) = 40px (since 80 > 40, uses 40px). So h1 = 40px at 320px. Centered, fits. Good.

Let me write final files.

Actually, let me reconsider the body background and card. Body bg #f4f6f8, card white. Good contrast between card and body (both light, but card is white and there's a border + shadow to distinguish). The text is on the card (white), so contrast is fine.

Let me also ensure the `.price` and headings use dark colors on white card. Yes.

Let me also double check: the badge #102a43 with white text — high contrast. Good.

Now, let me reconsider whether the featured card should have a different text color. I'll keep text consistent for readability.

Let me write it all.

Actually, I realize I should double-check the contrast of the muted text on the featured card — same white background, so fine.

Let me also add `:focus-visible` globally for links? I have it on .cta. Good enough.

Let me finalize.

I'll also add a small enhancement in JS: nothing harmful. Let me write a minimal script that could add a class. Actually, I'll add a tiny feature: on load, it does nothing but is a placeholder. Let me just include a comment.

Final answer below.

Let me write clean, well-organized CSS.

Let me reconsider the gap and equal width. `gap: 1.5rem`. In 3-col, each col = (100% - 2*1.5rem)/3. Equal. Good.

Let me also make sure `.pricing` doesn't overflow its parent. It's a grid inside main. It'll be 100% of main content width. Good.

Let me write.

For app.js, I'll add a small, safe enhancement that genuinely adds value: I'll add a script that makes the featured card's badge keyboard-focusable? No. Let me keep it minimal. I'll add a comment and a no-op IIFE.

Actually, let me add a genuinely small but real enhancement: reading the plan names isn't needed. I'll just leave a placeholder comment. It's optional.

Let me write the final response.

Let me make the CSS polished:

```css
:root {
  --bg: #eef2f6;
  --card-bg: #ffffff;
  --text: #1f2933;
  --text-muted: #4a5568;
  --heading: #102a43;
  --accent: #0b5394;
  --accent-strong: #094173;
  --badge-bg: #102a43;
  --border: #cbd5e0;
  --focus: #1a73e8;
}
```

Wait, accent-strong #094173 for hover — white on it: 
#094173 = rgb(9, 65, 115). 
R=9/255=0.0353, G=65/255=0.2549, B=115/255=0.4510
R: 0.0353 < 0.03928? 0.0353 < 0.03928 yes, so R_lin = 0.0353/12.92 = 0.00273
G: ((0.2549+0.055)/1.055)^2.4 = (0.3099/1.055)^2.4=(0.2937)^2.4. ln(0.2937)=-1.225,*2.4=-2.94, e^-2.94=0.0528
B: ((0.451+0.055)/1.055)^2.4=(0.506/1.055)^2.4=(0.4798)^2.4. ln(0.4798)=-0.734,*2.4=-1.762, e^-1.762=0.1717
L = 0.2126*0.00273 + 0.7152*0.0528 + 0.0722*0.1717 = 0.00058 + 0.03776 + 0.0124 = 0.05074
Contrast white = 1.05/(0.05074+0.05) = 1.05/0.10074 = 10.4:1. Good.

OK let me finalize.

I'll write the response now.

Let me make sure the CTA min-width 44px doesn't cause issues on narrow cards. On mobile single column, cards are full width, so fine. On 2-col at 640px, card width ~ (640 - gap)/2 ≈ 300px, fine.

Let me write.

Actually, let me reconsider: should `.cta` be `display: block` or `inline-block`? With `margin-top: auto` and flex column, `display: block` with `width: 100%` would make it full width, which looks nice. But min-width 44px is required; block with width 100% satisfies. But for equal height cards, full-width button is fine. Let me use `display: block; width: 100%; text-align: center; min-height: 44px;`. Actually min-width not needed if width 100%, but requirement says at least 44px wide. 100% width ≥ 44px on all viewports? On very narrow... but cards are at least ~288px on mobile. So width 100% ≥ 288px ≥ 44px. Good. But to be safe, add min-width: 44px.

Hmm, but if I make it full width, the min-width 44px is automatically satisfied. Let me use block with width 100%. Actually, let me keep it as inline-block but ensure min-width and min-height. Either works. Let me use block for a cleaner full-width button look. I'll set `display: block; width: 100%; min-height: 44px;`.

Wait, but then min-width isn't strictly needed. But requirement 5 says "at least 44px tall and 44px wide." Full width satisfies wide. min-height 44px satisfies tall. Good.

Let me use block, width 100%, min-height 44px, padding.

Actually, to be safe with the "44px wide" check (some automated check might measure the element's width and require ≥44px), 100% width is fine. But let me add min-width: 44px anyway for safety.

Let me finalize.

Let me write the final CSS with good organization.

I think I'm ready. Let me produce the answer.