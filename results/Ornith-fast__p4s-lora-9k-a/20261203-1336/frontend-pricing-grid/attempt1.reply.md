Here are the complete files implementing the responsive pricing section.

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

style.css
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

app.js
```js
// No JavaScript required for this task.
// The pricing section is fully functional with HTML and CSS only.
```

Notes on how the requirements are met:
- **Grid layout** with `display: grid`; `repeat(3, 1fr)` gives equal widths (±0px) and `align-items: stretch` gives equal heights. `min-width` media queries switch to 2 columns at 640px and 3 columns at 1024px; below 640px it's a single `1fr` column (100% width ≥ 90%).
- **Featured card** has `border-top: 4px` (≥3px) vs. other cards at `2px` (<3px), plus the `badge` span.
- **CTA** uses `min-height: 44px` / `min-width: 44px`.
- **No horizontal scroll** at 320px via `box-sizing: border-box`, `max-width` container, and fluid padding.
- **Contrast**: heading/text on light backgrounds (~13–17:1), white on `#1a56db` (~6.2:1) and white on `#7c3aed` (~5.7:1), all meeting WCAG 2 AA; a `:focus-visible` outline and `prefers-reduced-motion` support are included.