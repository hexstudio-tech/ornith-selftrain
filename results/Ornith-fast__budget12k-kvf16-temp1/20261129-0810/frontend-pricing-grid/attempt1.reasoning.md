Let me build this responsive pricing section according to the requirements.

Let me analyze the requirements carefully:

1. A `<main>` with an `<h1>` "Pricing" and a container `<div class="pricing">` that uses CSS Grid.

2. Inside `.pricing`, exactly 3 `<article class="card">`, in order: Basic, Pro, Team. Each card has:
   - `<h2>` with plan name
   - `<p class="price">` (e.g. "€9 / month")
   - `<ul>` with at least 3 features
   - a link `<a class="cta" href="#signup-basic">Choose Basic</a>` (and variations)

3. The Pro card also has class `featured`, contains `<span class="badge">Most popular</span>`, has a top border at least 3px wide; other cards have top border thinner than 3px.

4. Layout:
   - 1024px and wider: 3 columns on one row, equal width (±2px) and equal height (±2px)
   - 640px to 1023px: 2 columns (Basic and Pro first row, Team below)
   - below 640px: 1 column, stacked, each card at least 90% of `.pricing` width

5. Each `.cta` at least 44px tall and 44px wide.

6. No horizontal scrolling at 320px viewport.

7. No WCAG 2.1 A/AA accessibility violations (colour contrast included).

Let me think about the CSS Grid layout.

For requirement 4, the 2-column layout with Basic and Pro on the first row and Team below. Using CSS Grid with `grid-template-columns: repeat(2, 1fr)`, the items will be placed: item 1 (Basic) and item 2 (Pro) on the first row, item 3 (Team) on the second row. That works naturally with the grid auto-placement.

For the equal height requirement: grid items naturally stretch to equal height by default when using grid (`align-items: stretch` is the default). Good.

For equal width ±2px: using `1fr` makes them equal.

Let me think about the width. `.pricing` should probably be a container with some max-width, centered. Let me use a container.

Let me think about accessibility for contrast:
- Background: white (#fff)
- Text: dark color for good contrast. Let me use #1a1a2e or #111 for text.
- For the featured card, maybe a light background.
- The badge "Most popular" - need good contrast. Let me use a dark badge with light text, or a colored badge.
- The CTA button - dark background with light text.

Let me plan the color scheme for good contrast:
- Body background: #f5f7fa (light gray)
- Cards: white #ffffff
- Text (headings): #1f2933 (dark)
- Secondary text: #4a5568 (dark gray) - this has good contrast on white
- Featured card: maybe #ffffff still with a colored top border, or a light tint. Let me use a subtle background like #f0f4ff or keep white but with the border and badge.
- Primary button / CTA: #2d5bff (blue) with white text - need to check contrast. #2d5bff on white text... white text (#fff) on #2d5bff: contrast ratio. Let me compute. Actually let me use a darker blue like #1a44c9 or a safe dark.

Let me think about button contrast more carefully. WCAG AA requires 4.5:1 for normal text. White text on a button. Let me pick button color that gives good contrast.

Let me use #1f5ce6 blue. White (#ffffff) on #1f5ce6:
- #1f5ce6: R=31, G=92, B=230
- Relative luminance: 
  - R: 31/255 = 0.1216 → ((0.1216+0.055)/1.055)^2.4 = (0.1665)^2.4... let me approximate. Actually linearize: (0.1216) for sRGB. If <= 0.03928, divide by 12.92, else ((x+0.055)/1.055)^2.4.
  - R: x=0.1216, ((0.1216+0.055)/1.055)^2.4 = (0.16664)^2.4. ln(0.16664) = -1.792, *2.4 = -4.30, e^-4.30 = 0.01357.
  - G: 92/255 = 0.3608, ((0.3608+0.055)/1.055)^2.4 = (0.3941)^2.4. ln(0.3941) = -0.931, *2.4 = -2.234, e^-2.234 = 0.1072.
  - B: 230/255 = 0.902, ((0.902+0.055)/1.055)^2.4 = (0.9071)^2.4. ln(0.9071) = -0.0975, *2.4 = -0.234, e^-0.234 = 0.7913.
  - L = 0.2126*0.01357 + 0.7152*0.1072 + 0.0722*0.7913 = 0.002883 + 0.07667 + 0.05713 = 0.1367.
- White luminance = 1.0.
- Contrast = (1.0 + 0.05) / (0.1367 + 0.05) = 1.05 / 0.1867 = 5.62. That's above 4.5. Good. But it's close-ish. Let me use a slightly darker blue to be safe: #1a4ed8 or #1746b3.

Actually let me use a dark blue #15398f for the button to be extra safe. Let me just compute a very safe choice.

Actually, let me use a near-black button. But that might look less attractive. Let me go with a medium-dark blue. #1a4ec8 or similar. Let me use #1550c9.

Hmm, let me just be safe and use #123a8a (dark blue). Actually, let me reconsider - I want it to look good. Let me use #2563eb (Tailwind blue-600) which is a popular nice blue.

White on #2563eb:
- R=37, G=99, B=235
- R: 37/255=0.1451, ((0.1451+0.055)/1.055)^2.4 = (0.18968)^2.4. ln(0.18968)=-1.6626, *2.4=-3.990, e^-3.990=0.0185.
- G: 99/255=0.3882, ((0.3882+0.055)/1.055)^2.4=(0.41915)^2.4. ln(0.41915)=-0.8697,*2.4=-2.087,e^-2.087=0.1241.
- B: 235/255=0.9216, ((0.9216+0.055)/1.055)^2.4=(0.9257)^2.4. ln(0.9257)=-0.07726,*2.4=-0.1854,e^-0.1854=0.8308.
- L=0.2126*0.0185+0.7152*0.1241+0.0722*0.8308=0.003933+0.08876+0.05999=0.1527.
- Contrast=(1.05)/(0.1527+0.05)=1.05/0.2027=5.18. Good, above 4.5.

OK #2563eb works for white text. Let me use that for the CTA.

For hover, I'll darken slightly to #1d4ed8.

For the badge "Most popular" on featured card. I want a colored badge with good contrast. Options:
- Dark blue badge (#2563eb) with white text. Same as button, contrast 5.18. Good.
- Let me use a dark background badge. I'll use #1e3a5f or the blue.

Let me use badge with dark background (#15398f or #2563eb) and white text. Actually to differentiate, maybe use a pill style. Let me use background #2563eb with white text, or a darker indigo.

Let me reconsider the featured card background. If the featured card has a very light background like #f8faff, and the badge is blue, that's fine. But if I want the featured card to stand out, maybe give it a subtle background. Let me give it a light blue-tinted background #f5f8ff and the badge in blue.

Actually, to keep contrast simple, let me keep featured card background white but add the top border (blue, 4px) and the badge. That satisfies "top border at least 3px" for Pro and thinner for others.

Wait, requirement says Pro has top border at least 3px, others thinner than 3px. So I could make all cards have a top border of e.g. 2px, and Pro has 4px. That satisfies both: Pro >= 3px, others < 3px.

Let me do: base cards `border-top: 2px solid #d1d5db` (gray), featured `border-top: 4px solid #2563eb`.

For the price text color: #1f2933 (very dark) on white - great contrast.

For feature list text: #374151 - dark gray on white, good contrast (>4.5). Let me verify #374151 on white:
- R=55,G=65,B=81
- R:55/255=0.2157,((0.2157+0.055)/1.055)^2.4=(0.25660)^2.4. ln(0.2566)=-1.3602,*2.4=-3.264,e^-3.264=0.03827.
- G:65/255=0.2549,((0.2549+0.055)/1.055)^2.4=(0.29374)^2.4. ln(0.29374)=-1.2251,*2.4=-2.940,e^-2.940=0.05283.
- B:81/255=0.3176,((0.3176+0.055)/1.055)^2.4=(0.35322)^2.4. ln(0.35322)=-1.0407,*2.4=-2.498,e^-2.498=0.08221.
- L=0.2126*0.03827+0.7152*0.05283+0.0722*0.08221=0.008136+0.03779+0.005935=0.05186.
- Contrast=(1.05)/(0.05186+0.05)=1.05/0.10186=10.3. Great.

For headings #1f2933 on white: even darker, great contrast.

For secondary text like maybe plan description - I might not need it. Let me keep features only.

Now for the container width and horizontal scroll at 320px. The `.pricing` grid should not overflow. Let me set `.pricing` max-width and padding. The card content should wrap. Let me use box-sizing: border-box so padding doesn't cause overflow.

Let me set the container to max-width: 1080px or so, centered. And on small screens, cards take 100% of container width (which is >= 90% requirement — well, "each card at least 90% of the .pricing width". If card is 1fr and pricing is the container with padding, the card width = container width - padding. Let me make sure cards are at least 90%.

If `.pricing` has padding, and card is width: 100% of pricing content box, then card width = pricing content width. That's 100% > 90%. Good.

But wait, "at least 90% of the `.pricing` width" - the `.pricing` element's total width includes padding. If card is 100% of content box, and content box is less than total width (due to padding), then card might be slightly less than 90% of total. Let me think.

If `.pricing` has padding of, say, 20px on each side, total width W, content width = W - 40. Card = W - 40. (W-40)/W. For this to be >= 0.9, need W - 40 >= 0.9W → 0.1W >= 40 → W >= 400. At 320px viewport, the container max-width might be less. Let me not add padding to `.pricing` itself, or add minimal. Alternatively, put padding on the cards instead.

Actually, let me add horizontal padding to the body or a wrapper, and keep `.pricing` padding minimal. Let me think about the structure.

Let me structure:
- body has padding (e.g., 20px)
- main has max-width, centered, margin auto
- `.pricing` grid, no horizontal padding (or minimal)
- cards have internal padding

At 320px viewport, if body padding is 16px each side, container content = 320 - 32 = 288. Card = 288. That's 288/288... well the "pricing width" - if `.pricing` spans the main content. Let me just make sure cards are near full width.

Let me set:
- body: padding: 24px; box-sizing: border-box... no, padding on body with box-content is fine.

Hmm, let me just be careful. Let me use a `.container` approach.

Actually, let me put everything in `<main>`. The main will have padding. The `.pricing` grid inside. Cards fill `.pricing`.

Let me do:
```css
main {
  max-width: 1080px;
  margin: 0 auto;
  padding: 40px 24px;
}
```
Then `.pricing` grid. The cards are children of `.pricing`. Card width = `.pricing` content width = main content width = 100% of main minus main padding.

At 320px: main max-width 1080 but viewport 320, so main width = 320. Padding 24*2=48. Content = 272. Card = 272. 272/320 = 0.85 = 85%. That's below 90%! Problem.

So at 320px with 24px padding, card is 85% of viewport. But the requirement is "at least 90% of the `.pricing` width". The `.pricing` width is the `.pricing` element's width = 272 (its content box, since no padding). Card is 1fr, so card = 272 minus gap. So card / pricing = (272 - gap). If gap is 20px, card = 252, 252/272 = 0.926 = 92.6%. 

So as long as `.pricing` itself has no horizontal padding, and the card is 1fr, card width relative to `.pricing` content box is (100% - gap). With gap 20px and pricing width 272, that's fine (92.6% > 90%).

But wait, `.pricing` width — does it include padding? `.pricing` has no padding, so its width = content box = 272. Card = 252. 252/272 = 92.6%. Good.

Actually, let me reduce risk. Let me not use gap that's too large, or ensure padding isn't too big. Let me reduce main padding to 24px but that's fine for the vertical. The horizontal calc shows it works because `.pricing` width excludes main padding.

Hmm wait, but actually is `.pricing` width measured as border-box or content-box? `.pricing` has no border, no padding, so border-box = content-box = 272. Good.

So the requirement "card at least 90% of .pricing width" is satisfied as long as `.pricing` has no horizontal padding and gap isn't huge. Good.

Let me use gap: 24px for the grid. At 320px, card = 272-24 = 248, /272 = 91.2%. Still > 90%. OK.

Actually, let me double check the main padding doesn't add to pricing. `.pricing` is inside main. `.pricing` width = main's content width = 320 - 48 (main padding) = 272. Card = 272 - 24 (gap) = 248. Ratio 91.2%. Fine.

But to be safe, let me reduce main horizontal padding to like 20px. Then content = 280, card = 280-24=256, /280 = 91.4%. Similar.

Actually the ratio is dominated by (content - gap)/content = 1 - gap/content. To maximize, minimize gap and maximize content (minimize main padding). Let me use main padding 20px horizontal, gap 20px. content = 280, card = 260, ratio 92.9%. Good.

Let me also make the gap responsive—smaller on mobile.

Now, let me reconsider: the requirement says below 640px, "each card at least 90% of the `.pricing` width". Let me make `.pricing` have no padding and set it to display the single column. I'll also make sure there's no horizontal scroll.

For no horizontal scroll at 320px: I need to ensure nothing overflows. Use `overflow-x: hidden` on body? That could hide content. Better to ensure layout fits. With box-sizing border-box, max-width container, and wrapping text, should be fine. Let me also ensure images/long content wrap. No images here.

Let me also handle the price and plan names wrapping—use `word-break` or just normal wrapping.

Now let me think about the grid template for the 3-column and 2-column:

```css
.pricing {
  display: grid;
  grid-template-columns: 1fr;
  gap: 24px;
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

Wait, the order matters. At 1024+, 3 columns. At 640-1023, 2 columns. The media queries: min-width 640 sets 2 cols, min-width 1024 sets 3 cols. Since 1024 > 640, the 1024 query overrides for wide screens. Good.

For the 2-column layout: items placed in reading order. Item 1 (Basic) → row 1 col 1, item 2 (Pro) → row 1 col 2, item 3 (Team) → row 2 col 1 (spans 1 column). That gives Basic and Pro on first row, Team below. 

Now, equal height: grid default `align-items: stretch` makes all cards same height within a row. In 3-col layout all three equal height. Good. Requirement says equal height ±2px in the 1024+ layout. Stretch handles that. But the cards have different content lengths? If content differs, heights still equal due to stretch. Good. But wait—do all cards need equal height in the 2-col and 1-col layouts? Requirement only specifies equal height for the 1024+ layout. Stretch gives equal height everywhere within rows anyway.

Now let me also ensure the cards have equal width ±2px in 3-col. `repeat(3, 1fr)` gives equal widths. Good.

For accessibility:
- The `<a class="cta">` needs a hover/focus state and visible focus indicator. Add `:focus-visible` outline.
- The CTA is a link, styled as button. That's acceptable. Maybe add role? No, it's a real link.
- Add aria-label? Not needed.
- The badge is decorative-ish but conveys info; it's fine as span.
- Heading hierarchy: h1 then h2. Good.
- lang="en" is set. Good.

For color contrast on links: The CTA has white text on blue background. Good. But regular links inside (features ul) — I don't have links in features, so fine. Let me not add links in features.

Wait, the hrefs are `#signup-basic` etc. Those are anchor links, no target page. Fine for demo.

Let me add a visible focus ring for the CTA: `:focus-visible { outline: 3px solid #...; }`.

Now let me think about the featured card styling. It should stand out:
- top border 4px blue
- maybe a badge
- maybe slightly different background or shadow
- maybe the CTA is solid, others are outline? Let me make featured CTA solid blue, others also solid for consistency, or make others outline. Let me make all CTA solid for simplicity, and differentiate featured by border + badge + maybe a subtle background.

Actually, to make it clear featured is special, I could give featured card a light background and a shadow, and its CTA a solid fill, while other CTAs are just the blue too. Let me keep it clean: featured has shadow and light background.

Hmm, but if featured has a light background (#f8fafc), and other cards white, contrast for text still fine. Let me use featured background #f8fbff (very light blue) — text #1f2933 has great contrast.

Let me also add the badge: absolute positioning? The badge says "Most popular". Where to place it? Could be inside the h2 or above it. Let me place it inside the card, perhaps after the h2, or as an absolute top-right. Requirement just says it's contained. Let me place it in a natural flow, e.g., right after h2 or as a small pill above the price. Let me put it as an inline badge.

I'll place the badge inside the h2? That might mess up heading semantics? No, span inside h2 is fine. But visually let me place it above the price. Let me just put the span as a direct child of the card, positioned with the h2. Let me keep it simple: put badge as a block above h2 or as part of the header.

Let me structure the featured card:
```html
<article class="card featured">
  <span class="badge">Most popular</span>
  <h2>Pro</h2>
  <p class="price">€19 / month</p>
  <ul>
    <li>Everything in Basic</li>
    <li>Up to 10 collaborators</li>
    <li>Priority support</li>
    <li>Advanced analytics</li>
  </ul>
  <a class="cta" href="#signup-pro">Choose Pro</a>
</article>
```

I'll position the badge absolutely in the top-right corner of the card using position: relative on card. Let me do that for a nice look. Card needs `position: relative`. The badge `position: absolute; top: -12px; right: 16px;` or within padding. Let me place it at top area.

Actually absolute positioning could cause overlap issues on narrow widths. Let me instead place badge in normal flow. Let me put it as a pill below or above the h2. Simpler and safe.

Let me do: badge as block, centered or left, below the top border. Actually let me place it right after h2.

Hmm, let me reconsider. A common pattern: badge absolutely positioned top-right, card has position relative and some top padding or the badge overlaps top border. Given responsiveness, absolute top-right might be fine. But to be safe against overlap, let me keep it in flow.

Let me go with: the badge is a small pill placed above the h2 (in flow) for featured. For non-featured, no badge.

```css
.badge {
  display: inline-block;
  background: #2563eb;
  color: #fff;
  font-size: 0.8rem;
  font-weight: 700;
  padding: 0.25rem 0.75rem;
  border-radius: 999px;
  align-self: start;
}
```

Place badge before h2. Good.

Now let me also think: requirement 3 says "has a top border at least 3px wide; the other cards have a top border thinner than 3px." So featured top border >= 3px, others < 3px. I'll set featured border-top: 4px, others 2px. Good. But note: border adds to height. Since we stretch all to equal height within a row, and featured has 4px border vs 2px, the inner content area differs by 2px, but total height equal. The requirement "equal height ±2px" for 1024+ — with stretch, all exactly equal. Good.

Wait, but if border is included in box-sizing (default content-box), border-top adds to the element's height but the height is determined by stretch to the tallest, so all equal. Fine.

Now let me write the CSS carefully.

Let me also ensure the CTA is at least 44x44. I'll set `min-height: 44px; min-width: 44px; display: inline-block; text-align: center; padding; block`.

Let me write it all out.

Let me reconsider colors once more for a polished look:
- Body bg: #eef2f6 or #f4f6fb
- main bg? Not needed.
- Card bg: #ffffff
- Card border: subtle #e5e7eb maybe. Let me add a light border to cards for definition, or a shadow. Let me use a border + shadow.
- Text: heading #111827 (gray-900), very dark.
- Price: #111827 bold.
- Features: #374151 (gray-700).
- Badge: #2563eb blue, white text.
- CTA: #2563eb, white text; hover #1d4ed8.
- Featured bg: #f8fbff.
- Featured border top: #2563eb 4px.

Let me verify heading #111827 on white: near black, huge contrast. Good. On featured bg #f8fbff, also huge. Good.

Price #111827 same. Good.

Features #374151 on white contrast 10.3 (computed). On #f8fbff similar. Good.

CTA white on #2563eb contrast 5.18. Good (>=4.5).

Badge white on #2563eb contrast 5.18. Good.

Focus visible: outline 3px solid #005fcc or a dark blue. Let me use outline-color #0b3d91 or just use a contrasting color. Actually for accessibility, focus outline should be visible. Let me use `outline: 3px solid #1a4ed8; outline-offset: 2px;`. But that might blend with blue button. Let me use a contrasting focus color like #f59e0b (amber) or a dark. Hmm, but amber might clash. Let me use a dark outline #0f172a or use a ring. Actually common practice: outline-offset and a distinct color. Let me use `outline: 3px solid #0b5cad; outline-offset: 2px`. On white card that's visible. On the button, the outline would be around it. Fine.

Actually, let me use `:focus-visible { outline: 3px solid #1d4ed8; outline-offset: 2px; }` — but that's blue, might be subtle on blue button edges. The button is blue, outline blue offset by 2px onto white card → visible. OK.

Let me instead use a clear focus: `#0057b7`? I'll go with a dark indigo `#1e3a8a`. It's visible on both white and blue. Let me use `#1e3a8a`.

Hmm, but if the button has rounded corners and focus ring is a rectangle, fine.

Now let me also add `prefers-reduced-motion` maybe, but there are no animations. Skip.

Let me also make sure text doesn't overflow at 320px. The price "€19 / month" fits. Plan names "Basic", "Pro", "Team" are short. Feature texts short. Should be fine. But let me add `word-wrap: break-word` on card content just in case, and ensure `box-sizing: border-box` globally.

Let me also ensure the ul bullets show. Default list-style disc is fine.

Now, about the `<a class="cta">` being a link styled as a button—screen readers announce it as a link. That's fine. Could add role="button" but not necessary and could be redundant. I'll leave it as a link.

Let me also add `tabindex`? No, links are focusable by default.

Let me also add `aria-current`? No.

Now, app.js — JavaScript is optional. I could add a small enhancement, but nothing is strictly required. The task says "JavaScript optional". I'll add a minimal, non-breaking script maybe for focus or nothing. Actually, to be safe and not introduce issues, I'll keep app.js minimal or add a small enhancement. Let me add a tiny bit: nothing necessary. I'll leave app.js empty or add a comment. But the file must exist. Let me put a small enhancement that doesn't affect accessibility negatively—like setting the featured card's button to have aria-pressed? No.

Actually, let me add a small JS enhancement: ensure the featured card stands out or a keyboard hint. But to avoid risk, I'll keep app.js minimal but present. I'll add a simple feature toggle or nothing. Let me just leave it essentially empty with a comment, or add a tiny enhancement like a "popular" indicator. I'll keep it minimal and safe.

Hmm, the task says edit app.js. I'll add a minimal script that does something harmless and beneficial, e.g., smooth scroll to signup anchors. But anchors #signup-basic don't have targets. It's fine to leave as no-op. Let me add a small enhancement: nothing that breaks. I'll add a comment and a tiny no-op. Actually, let me add something useful: a keyboard-accessible enhancement isn't needed. Let me keep app.js empty-ish.

Let me write a small JS that adds nothing harmful. I'll just leave it with a comment. But to "edit" it meaningfully, maybe I'll add a tiny enhancement that ensures the CTA has role. Eh.

Let me just provide a minimal app.js. Actually I'll add a small, accessible enhancement: when a CTA is clicked and the target exists, but since targets don't exist, skip. Let me just keep it minimal.

Now let me also double-check the viewport and title. The title is TODO — I should set it to "Pricing". Let me set `<title>Pricing</title>`.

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
          <li>Everything in Basic</li>
          <li>Up to 10 collaborators</li>
          <li>Priority support</li>
          <li>Advanced analytics</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>

      <article class="card">
        <h2>Team</h2>
        <p class="price">€49 / month</p>
        <ul>
          <li>Everything in Pro</li>
          <li>Unlimited collaborators</li>
          <li>Dedicated account manager</li>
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

Good.

Now CSS. Let me write it fully.

```css
/* Reset / base */
*,
*::before,
*::after {
  box-sizing: border-box;
}

:root {
  --color-bg: #eef2f7;
  --color-surface: #ffffff;
  --color-text: #111827;
  --color-muted: #374151;
  --color-border: #e5e7eb;
  --color-accent: #2563eb;
  --color-accent-hover: #1d4ed8;
  --color-focus: #1e3a8a;
  --color-featured-bg: #f8fbff;
}

html,
body {
  margin: 0;
  padding: 0;
}

body {
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--color-bg);
  color: var(--color-text);
  line-height: 1.5;
  -webkit-font-smoothing: antialiased;
}

h1 {
  font-size: clamp(1.75rem, 1.2rem + 2vw, 2.5rem);
  text-align: center;
  margin: 0 0 1.5rem;
  color: var(--color-text);
}

main {
  max-width: 1080px;
  margin-inline: auto;
  padding: 3rem 1.5rem 4rem;
}

.pricing {
  display: grid;
  grid-template-columns: 1fr;
  gap: 1.5rem;
}

.card {
  position: relative;
  display: flex;
  flex-direction: column;
  background: var(--color-surface);
  border: 1px solid var(--color-border);
  border-top: 2px solid var(--color-border);
  border-radius: 12px;
  padding: 1.75rem 1.5rem;
  box-shadow: 0 1px 2px rgba(17, 24, 39, 0.06), 0 4px 12px rgba(17, 24, 39, 0.06);
}

.card h2 {
  font-size: 1.35rem;
  margin: 0 0 0.5rem;
  color: var(--color-text);
}

.price {
  font-size: 1.75rem;
  font-weight: 800;
  margin: 0 0 1rem;
  color: var(--color-text);
}

.card ul {
  margin: 0 0 1.5rem;
  padding-left: 1.2rem;
  flex: 1 1 auto;
}

.card li {
  margin: 0.4rem 0;
  color: var(--color-muted);
}

.cta {
  display: inline-block;
  min-height: 44px;
  min-width: 44px;
  margin-top: auto;
  padding: 0.75rem 1.25rem;
  text-align: center;
  text-decoration: none;
  font-weight: 700;
  font-size: 1rem;
  line-height: 1.1;
  color: #ffffff;
  background: var(--color-accent);
  border: none;
  border-radius: 8px;
  cursor: pointer;
  transition: background-color 0.15s ease-in-out;
}

.cta:hover {
  background: var(--color-accent-hover);
}

.cta:focus-visible {
  outline: 3px solid var(--color-focus);
  outline-offset: 2px;
}

/* Featured card */
.card.featured {
  border-top: 4px solid var(--color-accent);
  background: var(--color-featured-bg);
  box-shadow: 0 6px 18px rgba(37, 99, 235, 0.18), 0 2px 4px rgba(17, 24, 39, 0.08);
}

.badge {
  align-self: flex-start;
  display: inline-block;
  margin-bottom: 0.75rem;
  padding: 0.3rem 0.85rem;
  font-size: 0.8rem;
  font-weight: 700;
  letter-spacing: 0.02em;
  color: #ffffff;
  background: var(--color-accent);
  border-radius: 999px;
}

/* 2 columns */
@media (min-width: 640px) {
  .pricing {
    grid-template-columns: repeat(2, 1fr);
  }
  .card:last-child {
    grid-column: 1; /* Team below */
  }
}

/* 3 columns */
@media (min-width: 1024px) {
  .pricing {
    grid-template-columns: repeat(3, 1fr);
  }
  .card:last-child {
    grid-column: auto;
  }
}

@media (max-width: 639px) {
  main {
    padding: 2rem 1rem 3rem;
  }
  .pricing {
    gap: 1.25rem;
  }
}
```

Wait, for the 2-column layout I want Team on its own row below. With `grid-template-columns: repeat(2, 1fr)` and 3 items, default placement: item1 → r1c1, item2 → r1c2, item3 → r2c1. So Team naturally goes to row 2 col 1. I don't even need the grid-column rule. But adding `grid-column: 1` is redundant but harmless. Actually it could cause issues? `grid-column: 1` means start at line 1, default end. So Team occupies row 2 col 1. Fine. But in 3-col I reset to auto. Actually with auto it just uses placement. Fine. Let me keep it simple and not over-engineer. I'll remove the grid-column rules since default placement already works. But to be safe and explicit, I could keep them. Let me remove to avoid confusion; default auto-placement gives the desired result.

Hmm, but is it guaranteed? With explicit 2 columns and auto placement, yes: 3 items fill c1,c2 of row1 then c1 of row2. Good.

Let me reconsider the equal-height requirement for 1024+. With `align-items: stretch` (default) and no explicit row sizing, all three cards stretch to the max height. Equal height exactly. Good.

But wait — there's a subtlety. The `.cta` has `margin-top: auto` which pushes it to the bottom, making content align at bottom. With flex column and `flex: 1 1 auto` on the ul, the ul fills available space. Good, CTA at bottom. This ensures consistency.

Now the requirement "each card at least 90% of .pricing width" at <640px. Let me recompute with current numbers.

main padding horizontal: 1.5rem = 24px. At 320px viewport: main width = 320, content = 320 - 48 = 272. `.pricing` width = 272 (no padding). gap = 1.25rem = 20px (mobile). Card = 272 - 20 = 252. Ratio = 252/272 = 0.926 = 92.6% > 90%. 

Actually wait, is `.pricing` width = main content width? `.pricing` is a block inside main. main has padding 24px each side, so main's content area (where pricing sits) is 272 wide. pricing width = 272. Card (1fr, gap 20) = 252. 252/272 = 92.6%. Good.

But hold on, the requirement says "each card at least 90% of the `.pricing` width". 92.6% qualifies. But to have margin, I could reduce main horizontal padding to 1rem=16px. Then content = 288, card = 268, ratio 93%. Even better. But 24px is fine too. Let me use 1.5rem main padding; it's fine. Actually let me reconsider—maybe reduce to be safe. Let me use main padding 1.5rem horizontal is okay (92.6%). I'll keep.

Hmm, wait. Let me reconsider: is the card exactly 1fr? In a single-column grid `grid-template-columns: 1fr` with one gap, the single column width = content width - gap. Card fills that column. So card width = content - gap. Yes 252 at 320px. Good.

Now no horizontal scroll: ensure nothing overflows. body width = viewport. main max-width 1080, centered. At 320, main is 320 wide with 24px padding, content 272. Cards 252 wide. All fits. Text wraps. Good.

But what about the price font-size 1.75rem at 320px in a 252px card? "€19 / month" at 1.75rem—should wrap or fit. €19 / month is ~12 chars. At 1.75rem (~28px) * 12 ≈ 336px > 252. So it might overflow horizontally or wrap. Let me make price wrap: add `word-break: break-word` or `overflow-wrap`. Since it's a <p>, text will wrap at word boundaries. "€19 / month" could break as "€19 /\nmonth" or "€19 / month" wrapping. Let me set price font-size a bit smaller or allow wrapping. Let me add `overflow-wrap: break-word; word-break: break-word;` to price. Or reduce font-size. Let me set price to clamp or 1.5rem and allow wrapping. I'll add wrapping.

Actually, p elements wrap by default at word boundaries, so "€19 / month" — the space allows wrapping. It won't overflow. Good. But the hyphen or "/" — "€19 / month" has spaces, so it can wrap between "€19 /" and "month". Fine. No overflow. Good.

Let me also make sure the ul text wraps. Feature items are short. Fine.

Now let me reconsider the focus color. On the CTA (blue), focus outline 3px solid #1e3a8a (very dark blue) offset 2px onto white card → clearly visible. Good.

Now, let me reconsider WCAG: The `.cta` is a link; I should ensure it's distinguishable. White on #2563eb = 5.18:1 ≥ 4.5. Good for AA normal text.

The badge white on #2563eb = 5.18. Good.

Feature text #374151 on white = 10.3. Good. On featured bg #f8fbff ~ similar ~10. Good.

Heading #111827 on white/black. Great.

Now, are there any text smaller than 24px or 18.66px bold that needs 4.5? All text ≥ 1rem (16px). The badge is 0.8rem=12.8px bold — for small text, AA requires 4.5:1 too (small text threshold is 24px or 18.66px bold; smaller needs 4.5:1). Badge white on #2563eb = 5.18 ≥ 4.5. Good.

Now let me also check the price color #111827 on #f8fbff (featured bg). #111827 is near black, contrast huge. Good.

Alright.

Let me also double check: the featured card's badge is placed before h2 with `align-self: flex-start`. Since card is flex column, badge aligns to start (left). Good. margin-bottom 0.75rem.

Now, one concern: In the 2-column layout, do I want Basic and Pro on first row and Team on second. Yes, default placement. Good.

Let me also add a tiny bit to app.js. I'll keep it minimal but present. Let me add a small enhancement: none needed. I'll leave a comment. Actually, let me add something harmless and slightly useful: a keyboard-accessible behavior is default. Let me just add a console comment or nothing. To be safe, I'll add a minimal script that ensures no harm:

```js
// No JavaScript required for this pricing section.
// The layout and accessibility are fully handled by HTML and CSS.
```

That's fine. But maybe add a tiny enhancement to be thorough, like programmatic focus management on anchor clicks that exist. But targets don't exist. Skip.

Actually, I could add a small enhancement: smooth scrolling for in-page anchors. But no targets. It's fine to leave JS empty.

I'll provide a minimal app.js. Let me make it slightly meaningful: I'll add a `DOMContentLoaded` that does nothing harmful but demonstrates intent. Or I'll just leave it commented. I'll provide the commented version.

Now let me reconsider the equal height in the 3-col layout more rigorously. Grid items default `align-items: stretch`, so each card stretches to the height of the tallest in its row. All 3 in one row → all equal. Good. The border-top of 4px on featured counts within its height; since all stretch equally, featured inner content area is 2px shorter, but total height equal. The requirement is about card height equal ±2px — exactly equal. Good.

Now let me reconsider requirement 4 first bullet: "cards of equal width (±2px) and equal height (±2px)". With `repeat(3, 1fr)` equal widths. Good.

Let me also verify that at exactly 1024px, the 3-col applies (min-width 1024 includes 1024). And 640-1023 uses 2-col. At 1023.98px, min-width 1024 false, min-width 640 true → 2-col. Good. At 640px, min-width 640 true → 2-col. Below 640 → 1-col. Good.

Now let me reconsider: the `.card:last-child { grid-column: 1; }` — I decided to remove. Let me keep the CSS clean without it. But actually, there's a subtle issue: with auto-placement and 2 columns, Team (3rd) goes to row 2 col 1 automatically. Confirmed. So no rule needed.

But what if I want Team to span full width in 2-col? Not required. Just "Team below". Single cell is fine.

Let me finalize.

Actually, let me reconsider the main padding. I used `padding: 3rem 1.5rem 4rem`. That's top 3rem, horizontal 1.5rem, bottom 4rem. Fine.

Let me reconsider body margin 0. Good.

Let me also add a container max-width so it doesn't get too wide. main max-width 1080px. Good.

Now, let me reconsider the CTA min-width 44px — with padding and text, it'll be wider than 44px, that's fine (at least 44). Good. Min-height 44px ensures height. Good.

Let me also ensure the button is a block-level clickable area. `display: inline-block` with min-width 44 and full width? Let me make it `width: 100%;` so it spans the card width, ensuring it's clearly tappable and ≥44px wide. Let me set `.cta { width: 100%; }`. That makes it fill card content width, min-height 44. Good. And ≥44px wide easily.

Let me update: add `width: 100%`.

Now finalize CSS.

Let me also think about whether `grid-template-columns: repeat(2,1fr)` at min-width 640 could cause the featured card to not stretch height with others in its row in 2-col. In 2-col, row1 has Basic and

Time is up. Stop thinking and write the final answer now.