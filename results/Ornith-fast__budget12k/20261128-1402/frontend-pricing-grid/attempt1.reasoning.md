Let me analyze this task carefully.

I need to build a responsive pricing section using plain HTML and CSS. Let me go through all the requirements:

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

Let me start building.

For accessibility (WCAG 2 AA), I need good color contrast. Let me choose colors carefully.

Let me think about the color scheme:
- Background: white or light
- Text: dark (e.g., #1a1a2e or similar)
- Accent color for featured card and CTA buttons

Let me use a clean palette:
- Body background: #f5f7fa
- Card background: #ffffff
- Text color: #1f2937 (dark gray, good contrast on white)
- Primary/accent: #2563eb (blue) - need to check contrast
- For featured card, maybe a darker accent

Let me check contrast ratios. WCAG AA requires 4.5:1 for normal text and 3:1 for large text.

Let me pick:
- Text on white: #1f2937 - contrast ratio is quite high, about 11.4:1. Good.
- White text on blue #2563eb: Let me compute. #2563eb has RGB (37, 99, 235). White text #ffffff. 

Luminance of #2563eb:
- R: 37/255 = 0.145, linearized: ((0.145+0.055)/1.055)^2.4 = (0.2/1.055)^2.4 = (0.1896)^2.4. Let me compute: ln(0.1896) = -1.663, *2.4 = -3.99, e^-3.99 = 0.0185
- G: 99/255 = 0.388, linearized: ((0.388+0.055)/1.055)^2.4 = (0.443/1.055)^2.4 = (0.42)^2.4. ln(0.42) = -0.867, *2.4 = -2.08, e^-2.08 = 0.125
- B: 235/255 = 0.922, linearized: ((0.922+0.055)/1.055)^2.4 = (0.977/1.055)^2.4 = (0.926)^2.4. ln(0.926) = -0.0769, *2.4 = -0.184, e^-0.184 = 0.832

Luminance = 0.2126*0.0185 + 0.7152*0.125 + 0.0722*0.832 = 0.00393 + 0.0894 + 0.0601 = 0.1534

White luminance = 1.0
Contrast = (1.0 + 0.05) / (0.1534 + 0.05) = 1.05 / 0.2034 = 5.16

So white on #2563eb is about 5.16:1, which passes AA for normal text. Good.

For the featured card, I might use a darker blue or a different accent. Let me use #2563eb for buttons and it works.

Actually, let me make the featured card stand out with a different background or border. Let me use a top border that's prominent.

Let me design:
- Basic card: white background, thin top border (2px) in a muted color
- Pro card: featured, top border 4px in accent blue, maybe slightly different background
- Team card: same as Basic

Let me think about the badge. It should be "visible". Let me give it a background and text with good contrast.

Let me now write the HTML.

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
        <h2 class="card__name">Basic</h2>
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
        <h2 class="card__name">Pro</h2>
        <p class="price">€19 / month</p>
        <ul class="features">
          <li>Unlimited projects</li>
          <li>100 GB storage</li>
          <li>Priority support</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>
      <article class="card">
        <h2 class="card__name">Team</h2>
        <p class="price">€49 / month</p>
        <ul class="features">
          <li>Everything in Pro</li>
          <li>Team collaboration</li>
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

Now the CSS. Let me think about the grid layout.

```css
:root {
  --bg: #f5f7fa;
  --card-bg: #ffffff;
  --text: #1f2937;
  --muted: #4b5563;
  --accent: #2563eb;
  --accent-dark: #1d4ed8;
  --border: #d1d5db;
  --top-border-basic: #cbd5e1;
  --top-border-featured: #2563eb;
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

.page {
  max-width: 1100px;
  margin: 0 auto;
  padding: 2rem 1rem;
}

.page__title {
  text-align: center;
  margin-bottom: 2rem;
  font-size: clamp(1.75rem, 4vw, 2.5rem);
}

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

Wait, for the 640-1023 case, I need Basic and Pro on the first row, Team below. With `grid-template-columns: repeat(2, 1fr)` and the natural document order (Basic, Pro, Team), the grid will place Basic in cell 1, Pro in cell 2, Team in cell 3 (which wraps to the next row). That's exactly what we want. 

For equal width and height in the 3-column layout, using `repeat(3, 1fr)` gives equal widths. For equal heights, grid items stretch by default (`align-items: stretch`), so all cards in a row will have equal height. Good.

But wait, the requirement says "cards of equal width (±2px) and equal height (±2px)". With `1fr` columns, widths are equal. With stretch, heights are equal. But if cards have different content, the tallest card determines the row height, and all stretch to that. Good.

However, there's a subtlety. The `.pricing` container itself - should it have equal height? The cards stretch to fill. Good.

Now for the card styling:

```css
.card {
  position: relative;
  display: flex;
  flex-direction: column;
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-top: 2px solid var(--top-border-basic);
  border-radius: 12px;
  padding: 1.5rem;
}

.card.featured {
  border-top: 4px solid var(--top-border-featured);
}
```

Wait, the requirement says "the other cards have a top border thinner than 3px". So Basic and Team need top border < 3px. Let me use 2px. And featured needs >= 3px, so 4px. Good.

But I also have `border: 1px solid` which sets all borders to 1px, then `border-top: 2px` overrides the top. That works. Actually, let me be careful with shorthand. `border: 1px solid var(--border)` sets border-top-width to 1px. Then `border-top: 2px solid ...` overrides it to 2px. Good.

For the featured card, I want it to stand out. Let me give it a slightly different treatment - maybe a subtle background or shadow. But I need to keep contrast good.

Let me add a badge:

```css
.badge {
  display: inline-block;
  align-self: flex-start;
  background: var(--accent);
  color: #ffffff;
  font-size: 0.8rem;
  font-weight: 600;
  padding: 0.25rem 0.75rem;
  border-radius: 999px;
  margin-bottom: 0.5rem;
}
```

White on #2563eb is 5.16:1, passes AA. Good.

Now the price:

```css
.price {
  font-size: 2rem;
  font-weight: 700;
  margin: 0.5rem 0 1rem;
  color: var(--text);
}
```

The features list:

```css
.features {
  list-style: none;
  margin: 0 0 1.5rem;
  padding: 0;
  flex: 1;
}

.features li {
  padding: 0.5rem 0;
  border-bottom: 1px solid var(--border);
  color: var(--muted);
}
```

Hmm, #4b5563 on white - contrast? Let me check. #4b5563 = RGB (75, 85, 99).
- R: 75/255 = 0.294, linear: ((0.294+0.055)/1.055)^2.4 = (0.349/1.055)^2.4 = (0.3307)^2.4. ln(0.3307) = -1.107, *2.4 = -2.657, e^-2.657 = 0.0702
- G: 85/255 = 0.333, linear: ((0.333+0.055)/1.055)^2.4 = (0.388/1.055)^2.4 = (0.3679)^2.4. ln(0.3679) = -0.999, *2.4 = -2.398, e^-2.398 = 0.0909
- B: 99/255 = 0.388, linear: ((0.388+0.055)/1.055)^2.4 = (0.443/1.055)^2.4 = (0.42)^2.4 = 0.125 (from before)

Luminance = 0.2126*0.0702 + 0.7152*0.0909 + 0.0722*0.125 = 0.01493 + 0.06501 + 0.009025 = 0.08896

Contrast with white = (1.0+0.05)/(0.08896+0.05) = 1.05/0.13896 = 7.56

So #4b5563 on white is 7.56:1. That's fine for normal text (needs 4.5:1). Good. But it's used as list item text. That's fine.

Actually, let me reconsider. The list items might be better in the main text color for clarity. But muted is fine at 7.56:1.

Now the CTA button:

```css
.cta {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 44px;
  min-width: 44px;
  margin-top: auto;
  padding: 0.75rem 1.5rem;
  text-decoration: none;
  font-weight: 600;
  border-radius: 8px;
  background: var(--accent);
  color: #ffffff;
  transition: background 0.15s ease;
}

.cta:hover,
.cta:focus {
  background: var(--accent-dark);
}

.cta:focus-visible {
  outline: 3px solid #1a1a2e;
  outline-offset: 2px;
}
```

Wait, for the featured card, I want the CTA to be a different style maybe. Let me make featured card's CTA solid and others outline, or keep them consistent. Let me keep consistent for simplicity but maybe invert the featured. Actually, let me make the featured card's button a solid accent and others a filled style too. To keep it simple and consistent, I'll make all the same.

Actually, let me differentiate slightly: featured card could have a white button with blue text. Let me check contrast: #2563eb on white = 5.16:1, passes AA. And white on #2563eb = 5.16:1. Both fine.

Let me make the featured card button inverted (white background, blue text) to stand out:

```css
.card.featured .cta {
  background: var(--accent);
  color: #fff;
}
```

Hmm, that's the same. Let me think. Actually for visual distinction, let me make featured card have a light background and the button solid. Let me just keep all buttons the same solid accent color for consistency and reliability. The featured distinction comes from the top border and badge.

Actually, to make it look nicer, let me give the featured card a very light blue background and a solid button. Let me test contrast of the featured background.

Let me use a very subtle approach. Actually, let me keep it clean:

- All cards white background
- Featured has blue top border (4px) and badge
- All buttons solid accent

This is simplest and safest for contrast.

Now, for focus visibility, I need `:focus-visible` styling. Let me make sure focus is visible. The default outline might be fine, but let me add explicit.

For the focus outline color, I should pick something that contrasts. Let me use a dark outline.

Now let me handle the responsive width requirement: "each card at least 90% of the `.pricing` width" below 640px. In 1-column mode, the card is a full grid column which is 100% of .pricing width minus gaps. Actually with 1 column, the card takes the full width of the grid container. The gap doesn't reduce card width in single column. So card width = .pricing width. That's >= 90%. Good.

But wait, `.pricing` might have padding? No, I didn't add padding to .pricing. The `.page` has padding. So .pricing width = page content width. Cards are 100% of that. Good.

Actually, let me double check: in single column grid, `grid-template-columns: 1fr` means one column taking full available width. The card stretches to fill it. Card width = .pricing width. 

For 320px viewport no horizontal scroll: I need to ensure nothing overflows. Let me use `overflow-x: hidden` on body? No, that's hacky. Better to ensure content fits. With responsive layout going to 1 column at 320px, and using `box-sizing: border-box`, content should fit. Let me make sure the page max-width and padding don't cause issues. At 320px, page padding is 1rem each side = 2rem = 32px, so content area = 288px. Card width = 288px. Should be fine.

Let me also ensure the title uses clamp so it doesn't overflow.

Let me also think about whether `.pricing` needs `min-width` handling. At small viewports, single column, fine.

Now let me reconsider the equal height requirement more carefully. "viewport 1024px and wider: 3 columns on one row, cards of equal width (±2px) and equal height (±2px)". 

With CSS grid and `align-items: stretch` (default), all cards in the row stretch to the same height. Since all 3 are on one row, they all have equal height. Good.

But there's a subtlety: if the cards have different content heights, the tallest one determines the row height, and all stretch. So they'd be equal. Good.

Equal width: `repeat(3, 1fr)` gives equal columns. With gaps, each column = (total - 2*gap)/3. All equal. Good.

Let me make sure the container width is consistent. I'll set `.pricing` with no fixed width, it fills the page.

Now let me also add `min-width: 0` to grid items to prevent overflow of content (like long words). Actually with box-sizing border-box and flex column, should be fine. But to be safe with any inline content, I could add `overflow-wrap`. Let me add `word-wrap` / `overflow-wrap: break-word` to card content just in case. Actually, let me not over-engineer.

Let me reconsider the requirement about focus and accessibility more. WCAG 2 AA:
- Color contrast: text >= 4.5:1 (normal), buttons/large text >= 3:1.
- Focus indicators visible.
- Semantic HTML: I'm using main, h1, h2, article, ul, li, a. Good.
- Alt text: no images.
- Language: html lang="en". Good.

Let me make sure the heading hierarchy is fine: h1 then h2 in each card. Good.

Let me also add a visually-hidden skip or just ensure links are distinguishable. The CTA links have text and background. Good.

Now, should I use JavaScript? The task says optional. I could add a small enhancement but it's not required. Let me add a minimal, harmless JS that does something useful, or leave it empty. Actually, let me add a small enhancement - maybe nothing needed. I'll leave app.js with a small enhancement that doesn't break anything. Actually, to be safe, let me keep app.js minimal but functional. Perhaps I'll add nothing or a tiny enhancement.

Hmm, the task says "JavaScript optional". Let me add a small enhancement that improves accessibility or UX without breaking requirements. For example, I could add keyboard support or a subtle interaction. But to minimize risk, let me keep it very simple or empty. 

Actually, let me add a small enhancement: ensure the featured card is announced, or add a "current plan" selection. That might over-complicate. Let me just leave app.js with a minimal no-op or a small enhancement.

Let me add a small enhancement: a subtle "selected state" isn't needed. Let me just leave an empty script or a comment. Actually, providing an empty file is fine. But let me add something minimal that could be useful, like a console log or nothing. I'll keep it minimal but present.

Let me reconsider - maybe I should add a small JS enhancement that makes the section work without relying solely on CSS, but CSS handles everything. I'll leave app.js mostly empty with a comment, or add a tiny enhancement. Let me add a small enhancement: nothing breaks. I'll add a minimal script that does nothing harmful.

Actually, I'll make app.js add a small enhancement: it could set the aria-current or handle the badge. But no need. Let me just keep it empty with a comment.

Wait, let me reconsider. I want the solution to be robust. Let me add a tiny bit of JS that demonstrates good practice but doesn't interfere. I'll leave it empty actually to avoid any risk. Hmm, but an empty file is fine.

Let me reconsider the whole thing once more and finalize.

Actually, I realize I should double-check the contrast for the focus outline. Let me use a dark navy outline #1e293b or similar that contrasts with both white and blue backgrounds. On white card, dark outline is visible. On blue button, dark outline... might not contrast well with blue. Let me use a white outline with dark shadow, or use a contrasting color.

For focus-visible on the CTA (blue background), a white outline would be visible. For focus on other elements (white background), a dark outline would be visible. Let me use two different focus styles, or just use the default browser outline which is usually fine.

Actually, let me set a focus-visible outline that works. For buttons, I'll use a white outline. Let me check: white outline on blue button - visible. For links elsewhere, maybe not needed.

Let me keep it simple:
```css
.cta:focus-visible {
  outline: 3px solid #fff;
  outline-offset: 2px;
  border-radius: 8px;
}
```
Wait, but if the button has a border, the outline offset... Let me just do this.

Actually, for accessibility, having a clear focus ring is important. Let me use a dark outline for the focus ring on the button. Hmm, on blue, dark outline isn't great. Let me use white.

Alternatively, I can use a combination: a solid outline. Let me go with white outline on buttons.

Let me also make sure the focus ring is at least somewhat thick (3px is good).

Now let me reconsider the featured card background. To make it visually distinct while keeping WCAG, I could give it a very light tint. But that adds complexity. Let me keep cards white and rely on the top border + badge + maybe a subtle shadow for the featured card.

Let me add a subtle box-shadow to the featured card to make it pop:
```css
.card.featured {
  box-shadow: 0 10px 30px rgba(37, 99, 235, 0.15);
}
```
That's fine.

Now let me write the final CSS.

Let me reconsider the layout for the 640-1023 case. "2 columns (Basic and Pro on the first row, Team below)". With `grid-template-columns: repeat(2, 1fr)` and natural flow, Basic → col1 row1, Pro → col2 row1, Team → col1 row2. 

But wait, is there any issue with the featured card being in the second position? No, it's fine.

Let me also verify: below 640px, 1 column. `grid-template-columns: 1fr`. Good.

Now, one concern: the requirement says at 1024px+ "3 columns on one row, cards of equal width (±2px) and equal height (±2px)". My grid with repeat(3,1fr) and stretch gives this. Good.

Let me also ensure the cards don't have different heights due to the badge. The badge is inside the card, so it adds to card content height, and since all cards stretch to equal height, it's fine.

Let me now also think: should `.pricing` have a min-width for the 3-column layout so it doesn't get too cramped? At 1024px, three columns with gaps. That's fine. Below 1024 it switches to 2 columns. Good.

Let me finalize the CSS with nice styling.

Let me write it out:

```css
:root {
  --bg: #f4f6fb;
  --card-bg: #ffffff;
  --text: #1f2937;
  --muted: #475569;
  --accent: #2563eb;
  --accent-hover: #1d4ed8;
  --border: #e2e8f0;
  --focus: #0b1f4a;
}

*,
*::before,
*::after {
  box-sizing: border-box;
}

html {
  -webkit-text-size-adjust: 100%;
}

body {
  margin: 0;
  min-height: 100vh;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--text);
  line-height: 1.6;
}

.page {
  max-width: 1120px;
  margin: 0 auto;
  padding: 2.5rem 1.25rem 3.5rem;
}

.page__title {
  margin: 0 0 2rem;
  text-align: center;
  font-size: clamp(1.75rem, 1.2rem + 2vw, 2.75rem);
  line-height: 1.2;
}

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

.card {
  position: relative;
  display: flex;
  flex-direction: column;
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-top-width: 2px;
  border-top-color: var(--accent);
  border-radius: 14px;
  padding: 1.75rem 1.5rem;
  overflow-wrap: break-word;
}

.card.featured {
  border-top-width: 4px;
  box-shadow: 0 12px 30px rgba(37, 99, 235, 0.16);
}

.card__name {
  margin: 0;
  font-size: 1.35rem;
}

.badge {
  align-self: flex-start;
  margin: 0 0 0.75rem;
  padding: 0.3rem 0.8rem;
  font-size: 0.8rem;
  font-weight: 700;
  letter-spacing: 0.02em;
  color: #ffffff;
  background: var(--accent);
  border-radius: 999px;
}

.price {
  margin: 0.25rem 0 1rem;
  font-size: clamp(1.9rem, 1.4rem + 2vw, 2.4rem);
  font-weight: 800;
  line-height: 1.1;
}

.price {
  color: var(--text);
}

.features {
  margin: 0 0 1.5rem;
  padding: 0;
  list-style: none;
  flex: 1 1 auto;
}

.features li {
  padding: 0.55rem 0 0.55rem 1.9rem;
  position: relative;
  color: var(--muted);
}

.features li::before {
  content: "";
  position: absolute;
  left: 0.25rem;
  top: 0.95rem;
  width: 0.5rem;
  height: 0.3rem;
  border-left: 2px solid var(--accent);
  border-bottom: 2px solid var(--accent);
  transform: rotate(-45deg);
}

.cta {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 48px;
  min-width: 44px;
  margin-top: auto;
  padding: 0.8rem 1.25rem;
  font: inherit;
  font-weight: 700;
  color: #ffffff;
  background: var(--accent);
  border: none;
  border-radius: 10px;
  text-decoration: none;
  cursor: pointer;
  transition: background-color 0.15s ease-in-out;
}

.cta:hover {
  background: var(--accent-hover);
}

.cta:focus-visible {
  outline: 3px solid #ffffff;
  outline-offset: 3px;
}

@media (prefers-reduced-motion: reduce) {
  * {
    transition: none !important;
  }
}
```

Wait, I have the focus outline as white, but on the featured card the button is blue so white outline works. But if there were focus on non-button elements... the only interactive elements are the CTA links. So white outline on blue button is fine. But let me double check: is a white outline visible enough on blue? Yes, white on #2563eb has good contrast. Good.

Hmm, but actually, let me reconsider. For `:focus-visible`, a white outline with offset is visible on the blue button. Good.

But wait, what about when the button is focused - the outline is white, offset 3px. The button background is blue. White outline visible. Good.

Now, the ::before checkmark - let me make sure it's visible and not a contrast issue. It's a border in accent color on white card background. That's decorative. The text is the important part. Fine.

Actually, let me reconsider using a checkmark with border - it might render inconsistently. Let me use a simpler approach - maybe just a check character ✓. But that could have font rendering issues. Let me use a pseudo-element with a checkmark. Actually, the rotated border approach is common and works. But let me simplify to avoid rendering issues. Let me use content: "✓" with color. Hmm, but the check character availability depends on font. system-ui usually has it. Let me use the border approach but ensure it's visible.

Actually, let me reconsider - do I even need the check marks? Not required. Let me keep features simple without checkmarks to avoid any rendering issues. But checkmarks look nice. Let me keep them but make them robust. The rotated border checkmark is standard. Let me keep it.

Hmm, wait. Let me reconsider the li padding-left of 1.9rem with the ::before at left 0.25rem. The checkmark is at 0.25rem, text starts at 1.9rem. That gives room. Good.

Now let me reconsider accessibility of the badge. It's inside the Pro card, before the h2. Screen readers will read "Most popular, Pro". That's fine. Actually, order matters - badge is before h2, so it reads "Most popular Pro". Good.

Let me also add `aria-label` or ensure the price is clear. It's fine.

Now, one more consideration: the requirement says "No WCAG 2 A/AA accessibility violations (colour contrast included)." Let me verify all text contrasts:
- Body text #1f2937 on #f4f6fb: very high contrast. Good.
- Card text #1f2937 on white card: high contrast. Good.
- Muted #475569 on white: let me check. #475569 = RGB (71, 85, 105).
  - R: 71/255=0.278, linear: ((0.278+0.055)/1.055)^2.4 = (0.333/1.055)^2.4 = (0.3156)^2.4. ln(0.3156)=-1.153,*2.4=-2.768,e^-2.768=0.0628
  - G: 85/255=0.333, linear: 0.0909 (from before, 0.333→0.0909)

  Wait let me recompute. Earlier I had 85/255=0.333 → 0.0909. Let me recompute: (0.333)... actually earlier for #4b5563, G was 85/255=0.333 giving 0.0909. Let me redo: linear(0.333): since 0.333 > 0.03928, use ((0.333+0.055)/1.055)^2.4 = (0.388/1.055)^2.4 = (0.3678)^2.4. ln(0.3678) = -0.9995, *2.4 = -2.399, e^-2.399 = 0.0908. OK 0.0908.
  - B: 105/255 = 0.4118, linear: ((0.4118+0.055)/1.055)^2.4 = (0.4668/1.055)^2.4 = (0.4425)^2.4. ln(0.4425) = -0.8155, *2.4 = -1.957, e^-1.957 = 0.1413.
  
  Luminance = 0.2126*0.0628 + 0.7152*0.0908 + 0.0722*0.1413 = 0.01335 + 0.06494 + 0.01020 = 0.08849
  Contrast with white = 1.05/(0.08849+0.05) = 1.05/0.13849 = 7.58. Good, > 4.5.

- White on accent #2563eb: 5.16:1 (computed earlier). Good for buttons.
- White on accent-hover #1d4ed8: darker, higher contrast. Good.

- Badge text white on #2563eb: 5.16:1. Good.

- Title #1f2937 on #f4f6fb: high. Good.

All contrasts pass AA. 

Now, the checkmark border in accent on white - decorative, not text. Fine.

Let me also double check: the `.price` font-size is large (>= 19px bold or 24px regular) so it counts as large text (3:1 required). #1f2937 on white is way above 3:1 anyway. Good.

Now let me reconsider the `min-width: 44px` on the CTA. Buttons should be at least 44x44. I set min-height 48px and min-width 44px. Since it's a block-level inline-flex that spans full width (margin-top: auto, and it's the only flex item at the bottom), it'll be as wide as the card. So width >= 44px easily. Height 48px >= 44px. Good.

Wait, actually with `margin-top: auto` in a flex column, the button is pushed to the bottom. Its width is the full card width (flex item default align-items: stretch across the cross axis... wait, flex-direction: column, so the main axis is vertical, cross axis is horizontal. By default align-items: stretch, so the button stretches to full card width. So button width = card inner width. That's >= 44px. Good. Height is min 48px. Good.

Actually, `display: inline-flex` with stretch - does it stretch to full width? For a flex item with align-items: stretch (default) and the item's own width not set, it stretches to fill the cross axis. Yes, it'll be full width. Good. But to be safe, let me set `width: 100%` on the button? Hmm, but min-width 44px and it stretches. Let me add `width: 100%` to be safe. Actually with inline-flex and stretch, it fills. But let me be explicit and not set width:100% because min-height already ensures 44px. Actually, let me keep it clean.

Hmm, wait. There's a subtle issue. If I set `display: inline-flex`, the stretch behavior still applies for the cross axis (horizontal in column layout). So it fills the width. Good.

Let me reconsider: should the button be `display: flex` instead of `inline-flex`? Either works. inline-flex is fine.

Now, let me reconsider the no-horizontal-scroll at 320px. Let me check: at 320px viewport, body has no horizontal overflow. The `.page` has max-width 1120px and padding 1.25rem each side. Content width = min(320, 1120) - 2.5rem = 320 - 40 = 280px. Cards are 280px wide (single column). Title uses clamp min 1.75rem = 28px, fits. Price uses clamp min 1.9rem, fits. Features text - "Dedicated manager" etc. fit? At 280px width, "Dedicated manager" is about 15 chars. At ~16px font, each char ~8px, 15 chars ~120px. Fits. Good. No overflow.

But what about the checkmark and padding? li padding-left 1.9rem = 30px. Content area = 280 - 30 = 250px. Text fits. Good.

Let me also make sure `box-sizing: border-box` is applied so padding doesn't add to width. Yes, applied.

Now, one concern: at very small widths, could the card's padding cause the content to overflow? With border-box, card width = 280px includes padding. Content area = 280 - 2*1.75rem (padding) = 280 - 56 = 224px for the card content. The flex column: name, price, features, button. All should fit vertically. Good.

Let me also verify there's no `white-space: nowrap` anywhere that could cause overflow. None. Good.

Now let me reconsider the JS. I'll leave it minimal. Let me add a small enhancement that's safe. Actually, I'll add a tiny bit that enhances but doesn't break. Let me think if there's value. 

One idea: add a `tabindex` or focus management. Not needed.

Another: The task mentions app.js is editable but JS is optional. I'll provide a minimal, well-commented file that does nothing harmful, or perhaps a small enhancement like setting aria attributes. Let me keep it truly minimal to avoid breaking anything:

```js
// No JavaScript is required for this pricing section.
// The layout and interactivity are fully handled with HTML and CSS.
```

That's safe. But maybe I should demonstrate some JS. Let me add a small enhancement: a "Most popular" badge is already in HTML. 

Actually, let me add a small, genuinely useful enhancement: nothing breaks. I'll keep it minimal.

Hmm, let me reconsider. Perhaps I'll add a small enhancement that toggles something, but it's risky. Let me keep app.js minimal with just a comment. That's acceptable since JS is optional.

Wait, actually, let me reconsider whether I should make the JS do something meaningful to show it's "used". But the requirement doesn't demand JS. An empty/comment file is fine. Let me add a minimal enhancement that's safe: maybe add a subtle animation on load via JS? No, keep it simple.

Let me finalize with a minimal app.js.

Actually, let me add a small, safe enhancement: I'll add focus management or a tiny bit. No, let me keep it as a comment-only file. That's cleanest.

Hold on, let me reconsider one thing about the grid and equal heights. The requirement is specifically about 1024px+. Let me make sure the cards have equal heights. With grid `align-items: stretch` (default), yes. But I should make sure I don't override it. I don't. Good.

Also, "cards of equal width (±2px)". With repeat(3, 1fr), each column is exactly equal. Good.

Let me also double check the "2 columns" case doesn't accidentally put Team in a weird spot. Grid auto-placement: Basic → (1,1), Pro → (2,1), Team → (1,2). So Team is below Basic. Requirement: "Basic and Pro on the first row, Team below". Correct.

Now let me reconsider the featured card top border. `.card` has `border-top-width: 2px; border-top-color: var(--accent)`. Featured overrides to 4px. So featured = 4px (>= 3px ✓), others = 2px (< 3px ✓). Good.

But wait, the requirement says "the other cards have a top border thinner than 3px". 2px < 3px. Good. And featured "at least 3px wide" - 4px >= 3px. Good.

Let me also make sure the badge is "visible" - it has white text on blue, clearly visible. Good.

Now, let me reconsider: the requirement says the Pro card "contains a visible `<span class="badge">Most popular</span>`". I placed it inside the Pro article before h2. Good.

Let me also verify the order of cards: Basic, Pro, Team. Yes.

Let me reconsider the price format: "€9 / month". I'll use "€9 / month", "€19 / month", "€49 / month". Good.

Let me finalize.

Actually, let me reconsider the checkmark ::before. Let me reconsider if it might look odd. The rotated border creates a checkmark. Let me verify: a 0.5rem x 0.3rem box with border-left and border-bottom, rotated -45deg. That creates a checkmark "✓" shape. Should look okay. But let me make it more robust. Actually, let me simplify and just use a solid circle or nothing. Hmm.

Let me reconsider. To avoid any rendering inconsistency, let me use a simpler indicator. I could use content: "✓" (U+2713). system-ui fonts typically include it. Let me use that with proper color. Actually, the risk is if the font lacks the glyph. system-ui should have it. But to be safe, let me use the border-based checkmark which is more reliable across fonts.

Actually, let me just keep the border checkmark. It's a common pattern.

Wait, let me reconsider the dimensions. width 0.5rem, height 0.3rem, border 2px. Rotated -45deg. The checkmark would be about 0.5rem wide. At left 0.25rem, top 0.95rem. Text padding-left 1.9rem. Hmm, the checkmark center should align with text middle. Text line-height 1.6, font ~16px, so line height ~25px. Middle ~12px from top. Checkmark at top 0.95rem = 15px with height ~9px (0.5rem... wait 0.5rem = 8px). Centered around 15px+4 = 19px. Text middle ~12-13px. Slightly off but acceptable. Let me adjust: top 0.8rem. Let me set top: 0.85rem. Eh, it's minor. Let me keep it reasonable.

Actually, let me simplify the checkmark to be cleaner:
```css
.features li::before {
  content: "";
  position: absolute;
  left: 0.35rem;
  top: 50%;
  transform: translateY(-50%) rotate(-45deg);
  width: 0.55rem;
  height: 0.3rem;
  margin-top: 0.1rem;
  border-left: 2px solid var(--accent);
  border-bottom: 2px solid var(--accent);
}
```
This centers it vertically. Good. And li padding-left should be enough: 1.9rem. Good.

Hmm, the margin-top with translateY is a bit odd. Let me just use top: 50% and accept slight offset. Let me simplify:
```css
.features li::before {
  content: "";
  position: absolute;
  left: 0.35rem;
  top: calc(50% - 0.15rem);
  width: 0.5rem;
  height: 0.28rem;
  border-left: 2px solid var(--accent);
  border-bottom: 2px solid var(--accent);
  transform: rotate(-45deg);
}
```
This centers it. Good enough.

Now let me write the final files.

Let me reconsider the page background vs card background to ensure cards stand out. Body #f4f6fb (light blue-gray), cards white. Good contrast between card and body. The card border #e2e8f0 is subtle. Good.

Let me also add a subtle hover for cards? Not required. Skip.

Let me reconsider focus-visible for the CTA once more. I set white outline. But what if the browser doesn't support focus-visible and falls back to focus? The `:focus` isn't styled separately, so default outline applies on focus for older browsers. That's fine. For modern, focus-visible gives white outline. Good.

Actually, let me add a `:focus` too for safety, or rely on focus-visible. Modern browsers support focus-visible. Let me keep focus-visible. But to be safe for the requirement "no WCAG violations", a visible focus indicator is needed. focus-visible provides it. Good.

Hmm, but one issue: if a user clicks the button (mouse), focus-visible won't show a ring (correct behavior). If they tab to it, the ring shows. That's the correct WCAG behavior. Good.

Let me also make sure the outline color contrasts with the button. White on blue = good. But let me double-check the offset doesn't cause issues with border-radius. outline-offset 3px is fine.

Now, let me reconsider: should I use `#0b1f4a` (var(--focus)) anywhere? I defined it but didn't use it. Let me remove it or use it. Actually, let me not define unused variables. Let me remove --focus. Or use it for the focus outline. Hmm, but white outline on blue button is what I want. Let me just remove --focus variable to keep clean. Actually, let me keep the code clean and remove unused vars.

Wait, actually, let me reconsider the focus outline color. On the blue button, white outline is good. But some might argue a darker outline is more "visible". White is fine and standard. Let me keep white.

Let me remove unused --focus.

Let me also reconsider: do I need `min-height: 100vh` on body? It makes the page at least full height. Not required. Let me keep it for nicer appearance. Actually, it might cause issues if content is short and they check viewport. It's fine. Let me keep it but it's optional. Actually, let me remove it to keep things minimal and avoid any height weirdness. Hmm, min-height:100vh is harmless. Let me keep it for a fuller look. Actually, let me remove it to keep things minimal. I'll leave body without min-height.

Let me finalize.

Let me reconsider the title. `<h1 class="page__title">Pricing</h1>`. Good.

Let me write final HTML:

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
        <h2 class="card__name">Basic</h2>
        <p class="price">€9 / month</p>
        <ul class="features">
          <li>1 active project</li>
          <li>5 GB storage</li>
          <li>Email support</li>
        </ul>
        <a class="cta" href="#signup-basic">Choose Basic</a>
      </article>

     

Time is up. Stop thinking and write the final answer now.