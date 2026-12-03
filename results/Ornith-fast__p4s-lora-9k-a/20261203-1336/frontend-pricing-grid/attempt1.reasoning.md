Let me build this pricing section. Let me carefully go through all the requirements.

1. A `<main>` with an `<h1>` "Pricing" and a container `<div class="pricing">` that uses CSS Grid.

2. Inside `.pricing`, exactly 3 `<article class="card">`, in order: Basic, Pro, Team. Each card has:
   - `<h2>` with plan name
   - `<p class="price">` (e.g. "€9 / month")
   - `<ul>` with at least 3 features
   - a link `<a class="cta" href="#signup-basic">Choose Basic</a>`

3. Pro card has class `featured`, contains `<span class="badge">Most popular</span>`, top border at least 3px; other cards top border thinner than 3px.

4. Layout:
   - 1024px and wider: 3 columns on one row, equal width (±2px) and equal height (±2px)
   - 640px to 1023px: 2 columns (Basic and Pro first row, Team below)
   - below 640px: 1 column, stacked, each card at least 90% of `.pricing` width

5. Each `.cta` at least 44px tall and 44px wide.

6. No horizontal scrolling at 320px viewport.

7. No WCAG 2 A/AA accessibility violations (colour contrast included).

Let me think about the grid layout. For equal height, CSS Grid with `align-items: stretch` is default, so all cards in a row will be equal height. For equal width, `grid-template-columns: repeat(3, 1fr)` gives equal widths.

For the 2-column layout with Basic and Pro on first row and Team below, I can use `grid-template-columns: repeat(2, 1fr)` and let the items flow naturally. Since there are 3 items, the third (Team) will go to the next row. That works.

For the 1-column layout, `grid-template-columns: 1fr` and each card at least 90% width. Actually with `1fr` it fills the container which is >= 90%. But to be safe, I could set `max-width: 90%`... wait, "at least 90% of the `.pricing` width". So the card should be at least 90% wide. With `1fr` it's 100% which is fine. But maybe they want it centered or something. Let me just use `1fr` which gives 100%. Actually, let me think - maybe they want the card to be a specific width. Let me use `grid-template-columns: 1fr` and the card fills it. That's 100% >= 90%. Good.

Actually, wait. Let me reconsider. For the 1-column case, if I want each card to be "at least 90% of the .pricing width", using `1fr` makes it 100%. That satisfies the requirement. But maybe there's a subtlety - if the card has padding and box-sizing isn't border-box, it could overflow. Let me use `box-sizing: border-box` to be safe.

Let me think about equal width ±2px. With `repeat(3, 1fr)`, all three are exactly equal. Good.

Equal height ±2px: Grid stretches items by default (`align-items: stretch`), so all cards in a row have the same height. Good. But I need to make sure the cards don't have explicit heights that break this. I'll leave height auto.

Now for accessibility and color contrast. Let me pick colors with good contrast.

Let me use a light background with dark text. For the featured card, maybe a different background.

Let me think about contrast ratios. WCAG 2 AA requires 4.5:1 for normal text, 3:1 for large text.

Let me choose:
- Background: #ffffff (white)
- Text: #1a1a1a (near black) - contrast with white is very high (~16:1)
- Card background: #ffffff
- Featured card background: maybe a light tint. Let me use #f0f4ff or something. Text on it needs contrast.

Actually, let me keep it simple and safe. Let me use:
- Body background: #f5f7fa
- Card background: #ffffff
- Text color: #1f2933 (dark slate)
- Heading color: #101828

For the CTA button:
- Background: #1a56db (blue) with white text. Contrast of white on #1a56db... let me check. #1a56db is a medium blue. White (#fff) on #1a56db: The luminance of #1a56db... Let me estimate. Actually a darker blue would be safer. Let me use #174ed6 or #1a4e89.

Let me compute contrast for white on #1a56db.
#1a56db = rgb(26, 86, 219)
Relative luminance: 
R = 26/255 = 0.102, linearize: ((0.102+0.055)/1.055)^2.4 = (0.1488)^2.4. ln(0.1488) = -1.905, *2.4 = -4.57, exp = 0.01036
G = 86/255 = 0.337, ((0.337+0.055)/1.055)^2.4 = (0.3716)^2.4. ln(0.3716) = -0.990, *2.4 = -2.376, exp = 0.0929
B = 219/255 = 0.859, ((0.859+0.055)/1.055)^2.4 = (0.8664)^2.4. ln(0.8664) = -0.1434, *2.4 = -0.344, exp = 0.7088
L = 0.2126*0.01036 + 0.7152*0.0929 + 0.0722*0.7088 = 0.0022 + 0.0664 + 0.0512 = 0.1198

White L = 1.0
Contrast = (1.0 + 0.05) / (0.1198 + 0.05) = 1.05 / 0.1698 = 6.19:1. That's above 4.5:1. Good, white on #1a56db passes AA.

For the badge "Most popular", let me use a background that contrasts well with its text. Let me use background #1a56db with white text, or a dark background. Let me use a distinct color. Maybe background #7c3aed (purple) with white text? Let me check contrast white on #7c3aed.
#7c3aed = rgb(124, 58, 237)
R = 124/255 = 0.486, ((0.486+0.055)/1.055)^2.4 = (0.5128)^2.4. ln(0.5128) = -0.668, *2.4 = -1.603, exp = 0.2013
G = 58/255 = 0.2275, ((0.2275+0.055)/1.055)^2.4 = (0.2678)^2.4. ln(0.2678) = -1.317, *2.4 = -3.16, exp = 0.0424
B = 237/255 = 0.929, ((0.929+0.055)/1.055)^2.4 = (0.9327)^2.4. ln(0.9327) = -0.0697, *2.4 = -0.167, exp = 0.846
L = 0.2126*0.2013 + 0.7152*0.0424 + 0.0722*0.846 = 0.0428 + 0.0303 + 0.0611 = 0.1342
Contrast white = 1.05/(0.1342+0.05) = 1.05/0.1842 = 5.70:1. Good.

Let me use purple for the featured/badge to distinguish it.

Now, let me think about the featured card. It has a top border at least 3px. Let me give it a 4px top border in purple. The other cards have thinner border, say 1px or 2px.

Wait, requirement 3 says "has a top border at least 3px wide; the other cards have a top border thinner than 3px." So featured >= 3px, others < 3px. Let me use 4px for featured, 1px for others. Actually, let me make others 2px to be safe (2 < 3). Or 1px. Let me use 2px for others and 4px for featured. Hmm, but actually let me reconsider - maybe give the non-featured cards no top border or a subtle one. Let me use 2px.

Actually, to be really safe with the "thinner than 3px" requirement, let me use 2px for non-featured. 2 < 3. Good.

Now let me think about the grid layout more carefully.

For 1024px and wider: `grid-template-columns: repeat(3, 1fr)`.
For 640-1023px: `grid-template-columns: repeat(2, 1fr)`.
For below 640px: `grid-template-columns: 1fr`.

Let me use max-width media queries.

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

This gives:
- below 640px: 1 column
- 640-1023px: 2 columns
- 1024px+: 3 columns

For the 2-column case, the items flow: Basic (col 1), Pro (col 2), Team (row 2 col 1). That matches "Basic and Pro on the first row, Team below". 

For equal width in the 3-column case: `repeat(3, 1fr)` gives exactly equal widths. Good.

For equal height: Grid default `align-items: stretch` makes all cards in a row the same height. Good.

Now, for the 1-column case, "each card at least 90% of the .pricing width". With `1fr`, each card is 100% of the grid column, which is 100% of `.pricing` (minus gap, but gap is between items, and with one item there's no gap). So 100%. Good. But wait, I should make sure `.pricing` itself has appropriate width. Let me give `.pricing` a max-width and center it.

Actually, let me think. If `.pricing` has `max-width: 1200px` and `margin: 0 auto`, then at 320px viewport, `.pricing` is 320px minus padding. The card is 100% of that. Good, no horizontal scroll.

Let me make sure there's no horizontal scroll at 320px. I'll use `box-sizing: border-box` everywhere and avoid fixed widths that exceed the viewport. Let me use `width: 100%` where needed and `max-width`.

Let me also add `overflow-x: hidden` to body? No, better to just not cause overflow. Let me be careful with padding.

Let me write the CSS.

```css
*, *::before, *::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  background: #f5f7fa;
  color: #1f2933;
  line-height: 1.5;
  padding: 2rem 1rem;
}

main {
  max-width: 1200px;
  margin: 0 auto;
}

h1 {
  text-align: center;
  font-size: 2rem;
  margin: 0 0 1.5rem;
  color: #101828;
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
  background: #ffffff;
  border: 1px solid #e2e8f0;
  border-top: 2px solid #e2e8f0;
  border-radius: 12px;
  padding: 1.75rem;
  display: flex;
  flex-direction: column;
}

.card.featured {
  border-top: 4px solid #7c3aed;
  border-color: #7c3aed #7c3aed #e2e8f0 #7c3aed; /* hmm */
}
```

Wait, let me be careful with the border. The requirement: featured has top border >= 3px, others < 3px. Let me just set:

```css
.card {
  border-top: 2px solid #cbd5e1;
}

.card.featured {
  border-top: 4px solid #7c3aed;
}
```

That's clean. Featured top border is 4px >= 3px. Others 2px < 3px. Good.

Now the badge. Let me position it. The badge is a span inside the featured card. Let me make it visible. I'll place it near the top. Let me use absolute positioning relative to the card (which needs position: relative).

```css
.card {
  position: relative;
}

.badge {
  position: absolute;
  top: -14px;
  right: 1rem;
  background: #7c3aed;
  color: #ffffff;
  font-size: 0.8rem;
  font-weight: 600;
  padding: 0.25rem 0.75rem;
  border-radius: 999px;
}
```

Hmm, but if the badge is positioned absolutely and sticks out the top, it might get clipped if `.pricing` or `main` has overflow hidden. Let me not set overflow hidden. Also, the badge at top:-14px would overlap the h1 area possibly. Let me reconsider. Maybe just place it inline within the card, above the h2. That's simpler and avoids clipping issues.

Actually, let me place the badge inside the card, before the h2, as an inline element. It's still "visible" and "contains" it. Let me do:

```html
<article class="card featured">
  <span class="badge">Most popular</span>
  <h2>Pro</h2>
  ...
</article>
```

And style the badge as an inline-block pill. That's clean and accessible.

But wait, requirement says "contains a visible `<span class="badge">Most popular</span>`". So it just needs to be present and visible. Inline placement is fine.

Let me reconsider the layout. If badge is inline at top, it takes space. That's fine. Let me style it nicely.

Actually, let me think about whether absolute positioning is better for the "Most popular" badge to make it look like a typical pricing badge. But to avoid clipping and complexity, inline is safer. Let me go inline but style it as a pill.

Hmm, but there might be a concern: the requirement says the featured card has a top border. If I also put a badge at the top, that's fine.

Let me reconsider. Let me use absolute positioning but ensure no clipping. Actually, let me keep it simple with inline. Let me make the badge a pill that sits above the plan name.

Let me now think about the price.

```css
.price {
  font-size: 2rem;
  font-weight: 700;
  color: #101828;
  margin: 0.5rem 0;
}
```

Large text (2rem = 32px) needs 3:1 contrast. #101828 on white is very high contrast. Good.

Features list:

```css
.card ul {
  list-style: none;
  margin: 1rem 0 1.5rem;
  padding: 0;
  flex: 1;
}

.card li {
  padding: 0.4rem 0 0.4rem 1.75rem;
  position: relative;
}

.card li::before {
  content: "✓";
  position: absolute;
  left: 0;
  color: #7c3aed;
  font-weight: 700;
}
```

The checkmark color #7c3aed on white - is that a contrast issue? The checkmark is a decorative glyph. WCAG contrast applies to text. A small checkmark might be considered text. Let me use a darker purple for the checkmark to ensure contrast. Actually, let me use #4c1d95 or keep #7c3aed. #7c3aed on white: 
L for #7c3aed we computed = 0.1342. Contrast with white = 1.05/(0.1342+0.05) = 5.70:1. That's above 3:1 and 4.5:1. So even as text it passes. Good.

CTA button:

```css
.cta {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 44px;
  min-width: 44px;
  padding: 0.75rem 1.5rem;
  border-radius: 8px;
  text-decoration: none;
  font-weight: 600;
  background: #1a56db;
  color: #ffffff;
  margin-top: auto;
}

.cta:hover {
  background: #174ed6;
}

.card.featured .cta {
  background: #7c3aed;
  color: #ffffff;
}
```

Wait, white on #7c3aed = 5.70:1, passes. White on #1a56db = 6.19:1, passes. Good.

min-height: 44px and min-width: 44px satisfies requirement 5.

margin-top: auto pushes the CTA to the bottom, ensuring equal height alignment and consistent layout. Since cards stretch to equal height, this is nice.

Now, let me reconsider the featured card background. Should I give it a slightly different background to distinguish it? The requirement doesn't require it, but it's common. Let me give it a very light purple background #faf5ff or keep white. To keep contrast simple, let me keep white background but maybe add a subtle tint. Let me use #faf5ff for featured. Text #101828 on #faf5ff - contrast? #faf5ff is very light, almost white. Contrast would be slightly lower but still high. Let me check: #faf5ff = rgb(250, 245, 255). 
R = 250/255 = 0.980, linear ~ ((0.980+0.055)/1.055)^2.4 = (0.981)^2.4 ≈ 0.955
G = 245/255 = 0.961, ((0.961+0.055)/1.055)^2.4 = (0.963)^2.4 ≈ 0.926
B = 255/255 = 1.0, linear = 1.0
L = 0.2126*0.955 + 0.7152*0.926 + 0.0722*1.0 = 0.203 + 0.662 + 0.0722 = 0.937
Contrast #101828 on #faf5ff: #101828 = rgb(16, 24, 40).
R = 16/255 = 0.0627, ((0.0627+0.055)/1.055)^2.4 = (0.1116)^2.4. ln(0.1116) = -2.193, *2.4 = -5.26, exp = 0.0052
G = 24/255 = 0.0941, ((0.0941+0.055)/1.055)^2.4 = (0.1413)^2.4. ln(0.1413) = -1.957, *2.4 = -4.697, exp = 0.00913
B = 40/255 = 0.1569, ((0.1569+0.055)/1.055)^2.4 = (0.2008)^2.4. ln(0.2008) = -1.606, *2.4 = -3.854, exp = 0.0212
L = 0.2126*0.0052 + 0.7152*0.00913 + 0.0722*0.0212 = 0.0011 + 0.00653 + 0.00153 = 0.00916
Contrast = (0.937+0.05)/(0.00916+0.05) = 0.987/0.05916 = 16.7:1. 

Now let me think about accessibility more. 

- The page needs a lang attribute - already there (en).
- Heading structure: h1 then h2s. Good.
- Links need sufficient contrast - CTA white on blue/purple passes.
- The badge should have sufficient contrast - white on purple passes.
- Focus states for links - let me add `:focus-visible`.

Let me add focus styles:

```css
.cta:focus-visible {
  outline: 3px solid #1a56db;
  outline-offset: 2px;
}
```

Actually, let me use a consistent focus outline. Let me add:

```css
.cta:focus-visible {
  outline: 3px solid #0a2540;
  outline-offset: 2px;
}
```

Hmm, let me use a dark outline that's visible. #0a2540 on white/blue is fine.

Now, requirement 7: "No WCAG 2 A/AA accessibility violations (colour contrast included)." Let me make sure all text has sufficient contrast. Let me double check the feature text color. I'll use #1f2933 (dark slate) which on white is high contrast.

Let me also make sure the body text color contrasts with background. #1f2933 on #f5f7fa:
#f5f7fa = rgb(245, 247, 250). Very light. Contrast with #1f2933 is high (>10:1). Good.

Now let me think about the title. `<title>TODO</title>` should be replaced with something like "Pricing".

Let me also add a meta description? Not required. Let me keep it minimal.

Now, app.js - the task says JavaScript optional. I don't strictly need it. But let me add something minimal or leave it. Actually, the requirement doesn't require JS. Let me leave app.js empty or add a tiny enhancement. Since it's optional, I'll leave it empty but maybe add a small touch. Actually, to be safe and not introduce issues, let me leave it empty. But the file is linked. An empty JS file is fine.

Hmm, but maybe I should add something to make it "complete". The task says "JavaScript optional". I'll leave app.js empty. Actually, let me add a minimal no-op or a small enhancement like setting focus. Let me just leave it empty to avoid any risk.

Wait, actually, let me reconsider. An empty app.js is fine. Let me leave it as empty.

Let me now write the full HTML.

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
          <li>Analytics dashboard</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>
      <article class="card">
        <h2>Team</h2>
        <p class="price">€49 / month</p>
        <ul>
          <li>Everything in Pro</li>
          <li>Team collaboration</li>
          <li>Admin console</li>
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

Now let me reconsider the equal height requirement. In the 3-column layout, all cards stretch to the same height because of `align-items: stretch` (default). Good. But I need to make sure none of the cards have `align-self: start` or explicit height. They don't. Good.

Wait, but there's a subtlety. The requirement says "cards of equal width (±2px) and equal height (±2px)". With `repeat(3, 1fr)`, widths are exactly equal. Heights are equal due to stretch. Good.

But what about the featured card being taller due to more content? In my HTML, Basic and Team have 3 features, Pro has 4. But since they stretch to equal height, the shorter ones become as tall as the tallest. Good. And `margin-top: auto` on CTA pushes it to bottom.

Let me double-check: does the badge taking space in the featured card cause height issues? No, it just adds content. All cards stretch equally.

Now, let me reconsider the 1-column requirement: "each card at least 90% of the `.pricing` width". With `grid-template-columns: 1fr`, each card is 100% of the column width. The column is 100% of `.pricing`. So 100% >= 90%. Good.

But wait, I should double check: is `.pricing` full width or max-width? I set `main` to max-width 1200px centered. `.pricing` inside main will be full width of main (which is up to 1200px, or less on small screens). At 320px viewport, main is ~320px (minus body padding). `.pricing` is that width. Card is 100% of that. Good, no horizontal scroll.

Let me verify no horizontal scroll at 320px. Body has padding 2rem 1rem. So content area is 320 - 2 = 318px. main max-width 1200, so at 320px it's 318px. `.pricing` grid with 1fr column = 318px minus gap (no gap with single column). Card padding 1.75rem each side = 35px, plus border. With box-sizing border-box, the card's total width = column width = 318px. No overflow. Good.

Actually wait, in the 1-column case there's only one card per row, so gap doesn't reduce the column. The column is full width. Card with border-box = full width. Good.

Let me also consider: what about the 2-column case at exactly the boundary? At 640px, it switches to 2 columns. Each column is ~half. Cards are fine.

Let me reconsider media query breakpoints. Requirement:
- 1024px and wider: 3 columns
- 640px to 1023px: 2 columns
- below 640px: 1 column

My media queries:
- default (no min-width): 1 column → below 640px. Good.
- min-width: 640px: 2 columns → 640px and up.
- min-width: 1024px: 3 columns → 1024px and up.

At exactly 1023px, min-width: 1024px doesn't apply, min-width: 640px applies → 2 columns. Good.
At exactly 640px, min-width: 640px applies → 2 columns. Good.
Below 640px, only default → 1 column. Good.

This matches. 

Now let me refine the CSS for polish and correctness.

Let me reconsider the featured card border. I want the top border to be clearly >= 3px. Let me use 4px. And the other cards 2px. Actually, let me reconsider—maybe make non-featured cards have no top border (0px) or 1px. 2px is fine (< 3px). Let me use 2px.

Hmm, but actually, let me reconsider. If I set `.card { border-top: 2px solid ... }` and `.card.featured { border-top: 4px solid ... }`, that works. But let me make the featured one visually distinct. Let me give featured a light background too.

Let me also think: should the featured card have a different border color on all sides? No, just top border matters. Let me keep side/bottom borders subtle.

Let me finalize.

Actually, let me reconsider the badge placement. If I place it inline (in flow) at the top of the card, it adds ~28px of height. That's fine. But it might look better positioned absolutely overlapping the top border. However, absolute positioning risks clipping. Let me keep it inline for safety and simplicity. It's still "visible".

Actually, let me reconsider. A common pattern is the badge overlapping the top edge. But to be safe with clipping (overflow), inline is safer. Let me go inline.

Wait, but if the badge is inline and the card has `border-top: 4px`, the badge sits below the top padding. That's fine.

Let me reconsider: should the badge be inside the `<article>` before `<h2>`? Yes. It's visible. Good.

Let me also add `aria` considerations. The featured card could have `aria-label` but not necessary. The badge is just text. Fine.

Let me also ensure the `<h1>` is present and there's one h1. Yes.

Now, let me also think about whether I need `role` or anything. No.

Let me write the final CSS.

```css
*,
*::before,
*::after {
  box-sizing: border-box;
}

:root {
  --bg: #f5f7fa;
  --card-bg: #ffffff;
  --text: #1f2933;
  --heading: #101828;
  --muted: #4a5568;
  --border: #cbd5e1;
  --accent: #7c3aed;
  --accent-dark: #1a56db;
  --focus: #0a2540;
}

body {
  margin: 0;
  padding: 2rem 1rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
}

main {
  max-width: 1200px;
  margin: 0 auto;
}

h1 {
  text-align: center;
  font-size: clamp(1.6rem, 4vw, 2.5rem);
  margin: 0 0 2rem;
  color: var(--heading);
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
  position: relative;
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-top: 2px solid var(--border);
  border-radius: 12px;
  padding: 1.75rem;
  display: flex;
  flex-direction: column;
  box-shadow: 0 1px 2px rgba(15, 23, 42, 0.06);
}

.card.featured {
  border-top: 4px solid var(--accent);
  background: #faf5ff;
}

.badge {
  display: inline-block;
  align-self: flex-start;
  background: var(--accent);
  color: #ffffff;
  font-size: 0.8rem;
  font-weight: 600;
  padding: 0.25rem 0.75rem;
  border-radius: 999px;
  margin-bottom: 0.75rem;
}

.card h2 {
  margin: 0;
  font-size: 1.5rem;
  color: var(--heading);
}

.price {
  margin: 0.5rem 0 1rem;
  font-size: 2rem;
  font-weight: 700;
  color: var(--heading);
}

.card ul {
  list-style: none;
  margin: 0 0 1.5rem;
  padding: 0;
  flex: 1;
}

.card li {
  padding: 0.45rem 0 0.45rem 1.75rem;
  position: relative;
}

.card li::before {
  content: "✓";
  position: absolute;
  left: 0;
  top: 0.45rem;
  color: var(--accent);
  font-weight: 700;
}

.cta {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 44px;
  min-width: 44px;
  padding: 0.75rem 1.5rem;
  margin-top: auto;
  border: none;
  border-radius: 8px;
  text-decoration: none;
  font-weight: 600;
  font-size: 1rem;
  background: var(--accent-dark);
  color: #ffffff;
  transition: background-color 0.15s ease;
}

.card.featured .cta {
  background: var(--accent);
}

.cta:hover {
  background: #174ed6;
}

.card.featured .cta:hover {
  background: #6d28d9;
}

.cta:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

@media (prefers-reduced-motion: reduce) {
  .cta {
    transition: none;
  }
}
```

Wait, I need to double check the checkmark color contrast. #7c3aed (accent) on #faf5ff (featured bg) or on #ffffff (normal bg). On white, contrast 5.70:1. On #faf5ff, slightly less but still high. Good. And it's a large-ish glyph. Fine.

Let me reconsider the `align-self: flex-start` on badge - since card is flex column, the

Time is up. Stop thinking and write the final answer now.