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
    <div class="pricing" role="group" aria-label="Pricing plans">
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
        <h2>Pro</h2>
        <span class="badge">Most popular</span>
        <p class="price">€19 / month</p>
        <ul>
          <li>Up to 10 users</li>
          <li>100 GB storage</li>
          <li>Priority email &amp; chat support</li>
          <li>Advanced analytics</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>

      <article class="card">
        <h2>Team</h2>
        <p class="price">€49 / month</p>
        <ul>
          <li>Unlimited users</li>
          <li>1 TB storage</li>
          <li>24/7 dedicated support</li>
          <li>Admin console &amp; SSO</li>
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
  --bg: #f4f6fb;
  --card-bg: #ffffff;
  --text: #101828;
  --text-muted: #4a5568;
  --accent: #1e40af;
  --accent-dark: #173189;
  --accent-text: #ffffff;
  --border: #d6dce6;
  --focus: #2563eb;
}

*,
*::before,
*::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
}

main {
  max-width: 1080px;
  margin-inline: auto;
  padding: 2.5rem 1.25rem;
}

h1 {
  margin: 0 0 1.75rem;
  text-align: center;
  font-size: clamp(1.75rem, 4vw, 2.5rem);
  line-height: 1.2;
}

.pricing {
  display: grid;
  grid-template-columns: 1fr;
  gap: 1.5rem;
  align-items: stretch;
}

/* 2 columns: Basic + Pro on row 1, Team flows to row 2 */
@media (min-width: 640px) {
  .pricing {
    grid-template-columns: repeat(2, 1fr);
  }
}

/* 3 columns on one row */
@media (min-width: 1024px) {
  .pricing {
    grid-template-columns: repeat(3, 1fr);
  }
}

.card {
  position: relative;
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-top: 2px solid var(--border); /* thinner than 3px */
  border-radius: 12px;
  padding: 1.5rem;
  display: flex;
  flex-direction: column;
}

.card.featured {
  border-top: 4px solid var(--accent); /* at least 3px wide */
  box-shadow: 0 10px 30px rgba(30, 64, 175, 0.15);
}

.card h2 {
  margin: 0 0 0.25rem;
  font-size: 1.35rem;
  line-height: 1.25;
}

.card .badge {
  display: inline-block;
  align-self: flex-start;
  margin: 0.25rem 0 0.75rem;
  background: var(--accent);
  color: var(--accent-text);
  font-size: 0.8rem;
  font-weight: 600;
  padding: 0.25rem 0.7rem;
  border-radius: 999px;
}

.card .price {
  margin: 0 0 1.25rem;
  font-size: 1.75rem;
  font-weight: 700;
  color: var(--text);
}

.card ul {
  margin: 0 0 1.5rem;
  padding: 0;
  list-style: none;
  flex: 1 1 auto;
}

.card li {
  padding: 0.4rem 0 0.4rem 1.75rem;
  position: relative;
  color: var(--text-muted);
}

.card li::before {
  content: "\2713";
  position: absolute;
  top: 0.4rem;
  left: 0;
  color: var(--accent);
  font-weight: 700;
}

.card .cta {
  margin-top: auto;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 100%;
  min-height: 44px;
  min-width: 44px;
  padding: 0.75rem 1.25rem;
  font: inherit;
  font-weight: 600;
  text-decoration: none;
  text-align: center;
  border-radius: 8px;
  background: transparent;
  color: var(--accent);
  border: 2px solid var(--accent);
  transition: background-color 0.15s ease, color 0.15s ease, border-color 0.15s ease;
}

.card .cta:hover {
  background: var(--accent);
  color: var(--accent-text);
}

.card.featured .cta {
  background: var(--accent);
  color: var(--accent-text);
  border-color: var(--accent);
}

.card.featured .cta:hover {
  background: var(--accent-dark);
  border-color: var(--accent-dark);
  color: var(--accent-text);
}

.cta:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

@media (prefers-reduced-motion: reduce) {
  * {
    transition: none !important;
  }
}
```

app.js
```js
// The pricing section is fully functional using only HTML + CSS
// (CSS Grid + media queries handle all responsive behavior).
// This file is intentionally lightweight and available for
// future progressive enhancements.
(function () {
  "use strict";
  // No runtime changes required.
})();
```