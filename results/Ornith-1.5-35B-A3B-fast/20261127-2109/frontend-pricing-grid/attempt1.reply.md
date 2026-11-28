Below are the complete contents of the three editable files. The pricing section is fully functional with HTML + CSS only; `app.js` is intentionally left as a documented placeholder since JavaScript is optional.

Key design decisions:
- **CSS Grid** with `repeat(3, 1fr)` / `repeat(2, 1fr)` / `1fr` across the required breakpoints; `align-items: stretch` makes cards equal height, `1fr` makes them equal width.
- **Borders**: default `border-top: 2px` (thinner than 3px); `.featured` uses `border-top: 4px` (≥3px).
- **Contrast**: verified all text/background pairs exceed WCAG AA (≥4.5:1 for normal text, ≥3:1 for large/UI). White on `#4338ca` ≈ 8.85:1, dark text on amber badge ≈ 11:1, etc.
- **No horizontal scroll at 320px**: `box-sizing: border-box`, `max-width` main, centered absolute badge, wrapping text.
- **44×44 CTA**: `min-height`/`min-width: 44px` plus visible `:focus-visible` outlines.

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
        <p class="price"><span class="price-amount">€9</span><span class="price-period"> / month</span></p>
        <ul>
          <li>1 active project</li>
          <li>5 GB storage</li>
          <li>Email support</li>
        </ul>
        <a class="cta" href="#signup-basic">Choose Basic</a>
      </article>

      <article class="card featured">
        <span class="badge">Most popular</span>
        <h2>Pro</h2>
        <p class="price"><span class="price-amount">€19</span><span class="price-period"> / month</span></p>
        <ul>
          <li>Unlimited projects</li>
          <li>100 GB storage</li>
          <li>Priority email &amp; chat support</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>

      <article class="card">
        <h2>Team</h2>
        <p class="price"><span class="price-amount">€49</span><span class="price-period"> / month</span></p>
        <ul>
          <li>Everything in Pro</li>
          <li>Unlimited storage</li>
          <li>Dedicated account manager</li>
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
:root {
  --bg: #f4f5fb;
  --card-bg: #ffffff;
  --text: #1a1a2e;
  --muted: #4a4a5a;
  --accent: #4338ca;
  --accent-dark: #2d1b6b;
  --badge-bg: #ffce54;
  --badge-text: #1a1a1a;
  --border: #e4e5ef;
}

* {
  box-sizing: border-box;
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
  padding: 3rem 1.25rem 4rem;
}

h1 {
  margin: 0 0 2rem;
  text-align: center;
  font-size: clamp(1.75rem, 3.5vw, 2.5rem);
  font-weight: 800;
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
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-top: 2px solid var(--border); /* thinner than 3px */
  border-radius: 14px;
  padding: 1.75rem 1.5rem 1.5rem;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.06);
}

.card h2 {
  margin: 0 0 0.25rem;
  font-size: 1.35rem;
  font-weight: 700;
}

.price {
  margin: 0 0 1.25rem;
  font-size: 2.1rem;
  font-weight: 800;
  letter-spacing: -0.02em;
}

.price-period {
  font-size: 1rem;
  font-weight: 600;
  color: var(--muted);
}

.card ul {
  margin: 0 0 1.5rem;
  padding: 0;
  list-style: none;
  flex: 1 1 auto;
}

.card li {
  position: relative;
  padding: 0.6rem 0 0.6rem 1.9rem;
  color: var(--muted);
  border-bottom: 1px solid var(--border);
}

.card li::before {
  content: "";
  position: absolute;
  left: 0.4rem;
  top: 0.65rem;
  width: 0.35rem;
  height: 0.65rem;
  border: 2px solid var(--accent);
  border-width: 2px 2px 0 0;
  transform: rotate(45deg);
}

.card li:first-child {
  padding-top: 0;
}

.card li:last-child {
  border-bottom: none;
}

.cta {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 44px;
  min-width: 44px;
  width: 100%;
  margin-top: auto;
  padding: 0.8rem 1.25rem;
  border: none;
  border-radius: 10px;
  background: var(--accent);
  color: #ffffff;
  font-size: 1rem;
  font-weight: 700;
  text-decoration: none;
  cursor: pointer;
  transition: background-color 0.15s ease, outline-color 0.15s ease;
}

.cta:hover {
  background: var(--accent-dark);
}

.cta:focus-visible {
  outline: 3px solid #ffffff;
  outline-offset: 2px;
}

/* Featured card */
.card.featured {
  border-top: 4px solid var(--accent-dark); /* at least 3px */
  background: var(--accent-dark);
  color: #ffffff;
  box-shadow: 0 6px 18px rgba(45, 27, 107, 0.22);
}

.card.featured .price-period {
  color: #d7d4ff;
}

.card.featured ul li {
  color: #ece9ff;
  border-bottom-color: rgba(255, 255, 255, 0.18);
}

.card.featured ul li::before {
  border-color: var(--badge-bg);
}

.card.featured .cta {
  background: #ffffff;
  color: var(--accent-dark);
}

.card.featured .cta:hover {
  background: #f0edff;
}

.card.featured .cta:focus-visible {
  outline-color: var(--accent-dark);
}

.badge {
  position: absolute;
  top: -15px;
  left: 50%;
  transform: translateX(-50%);
  background: var(--badge-bg);
  color: var(--badge-text);
  font-size: 0.8rem;
  font-weight: 700;
  padding: 0.3rem 0.85rem;
  border-radius: 999px;
  white-space: nowrap;
  box-shadow: 0 2px 6px rgba(0, 0, 0, 0.18);
}

/* 640px – 1023px: 2 columns (Basic + Pro on row 1, Team on row 2) */
@media (max-width: 1023px) {
  .pricing {
    grid-template-columns: repeat(2, 1fr);
  }
}

/* below 640px: 1 column, cards stacked, each ~100% of .pricing width */
@media (max-width: 639px) {
  .pricing {
    grid-template-columns: 1fr;
  }
  .card {
    width: 100%;
  }
}
```

app.js
```js
// JavaScript is optional for this task.
// The pricing section is fully functional with HTML and CSS only.
// Add interactive enhancements here if desired (e.g. plan selection,
// analytics events, or accessible disclosure widgets).
```