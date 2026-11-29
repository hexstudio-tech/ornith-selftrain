I'll build the pricing section meeting all requirements: CSS Grid with responsive breakpoints, accessible color contrast, proper semantic structure, and tap-sized CTAs.

Here are the complete files:

index.html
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

style.css
```css
/* ---------- Base ---------- */
*,
*::before,
*::after {
  box-sizing: border-box;
}

:root {
  --bg:        #eef2f7;   /* body background */
  --surface:   #ffffff;   /* card background */
  --border:    #e5e7eb;   /* subtle card border */
  --text:      #111827;   /* near-black text (huge contrast) */
  --muted:     #374151;   /* feature text (contrast ~10:1) */
  --accent:    #2563eb;   /* buttons/badge (white text ~5.2:1) */
  --accent-hover: #1d4ed8;
  --focus:     #1e3a8a;   /* visible focus ring */
  --featured-bg: #f8fbff;
}

html,
body {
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

h1 {
  font-size: clamp(1.75rem, 1.2rem + 2vw, 2.5rem);
  text-align: center;
  margin: 0 0 1.5rem;
  color: var(--text);
}

main {
  max-width: 1080px;
  margin-inline: auto;
  padding: 3rem 1.5rem 4rem;
}

/* ---------- Grid layout ---------- */
.pricing {
  display: grid;
  grid-template-columns: 1fr;   /* mobile: 1 column */
  gap: 1.5rem;
}

/* 640px – 1023px: 2 columns (Basic + Pro on row 1, Team below) */
@media (min-width: 640px) {
  .pricing {
    grid-template-columns: repeat(2, 1fr);
  }
}

/* 1024px and wider: 3 columns on one row, equal width/height */
@media (min-width: 1024px) {
  .pricing {
    grid-template-columns: repeat(3, 1fr);
  }
}

/* ---------- Card ---------- */
.card {
  position: relative;
  display: flex;
  flex-direction: column;
  background: var(--surface);
  border: 1px solid var(--border);
  border-top: 2px solid var(--border);   /* < 3px for non-featured */
  border-radius: 12px;
  padding: 1.75rem 1.5rem;
  box-shadow: 0 1px 2px rgba(17, 24, 39, 0.06), 0 4px 12px rgba(17, 24, 39, 0.06);
}

.card h2 {
  font-size: 1.35rem;
  margin: 0 0 0.5rem;
  color: var(--text);
}

.price {
  font-size: clamp(1.5rem, 1.2rem + 1.2vw, 1.75rem);
  font-weight: 800;
  margin: 0 0 1rem;
  color: var(--text);
  overflow-wrap: break-word;
  word-break: break-word;
}

.card ul {
  margin: 0 0 1.5rem;
  padding-left: 1.2rem;
  flex: 1 1 auto;   /* push the CTA to the bottom */
}

.card li {
  margin: 0.4rem 0;
  color: var(--muted);
}

/* ---------- Call to action ---------- */
.cta {
  display: inline-block;
  width: 100%;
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
  background: var(--accent);
  border: none;
  border-radius: 8px;
  cursor: pointer;
  transition: background-color 0.15s ease-in-out;
}

.cta:hover {
  background: var(--accent-hover);
}

.cta:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

/* ---------- Featured card ---------- */
.card.featured {
  border-top: 4px solid var(--accent);   /* >= 3px */
  background: var(--featured-bg);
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
  background: var(--accent);
  border-radius: 999px;
}

/* ---------- Small screens ---------- */
@media (max-width: 639px) {
  main {
    padding: 2rem 1rem 3rem;
  }
  .pricing {
    gap: 1.25rem;
  }
}
```

app.js
```js
// No JavaScript is required for this task.
// The responsive layout, featured card, and accessibility
// (semantic headings, focus-visible ring, WCAG 2 AA color contrast)
// are all handled with HTML and CSS.
```

Notes on how the requirements are met:

- **Structure** (`<main>`, `<h1>`, `.pricing` grid, 3 `<article class="card">` in Basic/Pro/Team order) — all present.
- **Pro card** has class `featured`, the `span.badge`, and `border-top: 4px` (≥3px) while the others use `2px` (<3px).
- **Grid breakpoints**: `1fr` → `repeat(2,1fr)` at 640px → `repeat(3,1fr)` at 1024px. Default auto-placement puts Basic+Pro on row 1 and Team on row 2 in the 2-column layout.
- **Equal width/height**: `1fr` columns give equal widths; default `align-items: stretch` gives equal heights (all three in one row at ≥1024px).
- **CTA**: `min-height: 44px; min-width: 44px; width: 100%`.
- **No horizontal scroll at 320px**: `box-sizing: border-box`, a `max-width` centered container, and `overflow-wrap` prevent overflow.
- **Accessibility**: high-contrast palette (text ~14:1, CTAs/badges ~5.2:1), visible `:focus-visible` ring, and correct heading hierarchy.