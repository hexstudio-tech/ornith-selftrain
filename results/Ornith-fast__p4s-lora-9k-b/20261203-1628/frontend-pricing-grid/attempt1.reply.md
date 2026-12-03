I'll build a clean, accessible, responsive pricing section. Let me carefully address each requirement: CSS Grid with the correct breakpoints, equal-height cards via grid stretch, the featured card's 4px top border + badge, 44px touch-target CTAs, no horizontal overflow at 320px, and WCAG AA color contrast.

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
    <div class="pricing" role="list">
      <article class="card" role="listitem">
        <h2>Basic</h2>
        <p class="price">€9 / month</p>
        <ul>
          <li>1 project</li>
          <li>5 GB storage</li>
          <li>Email support</li>
        </ul>
        <a class="cta" href="#signup-basic">Choose Basic</a>
      </article>

      <article class="card featured" role="listitem">
        <span class="badge">Most popular</span>
        <h2>Pro</h2>
        <p class="price">€19 / month</p>
        <ul>
          <li>Unlimited projects</li>
          <li>100 GB storage</li>
          <li>Priority support</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>

      <article class="card" role="listitem">
        <h2>Team</h2>
        <p class="price">€49 / month</p>
        <ul>
          <li>Everything in Pro</li>
          <li>Team management</li>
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
*, *::before, *::after {
  box-sizing: border-box;
}

:root {
  --bg: #f4f6f8;
  --card-bg: #ffffff;
  --text: #1f2933;      /* on white: ~14.7:1 */
  --muted: #4a5568;     /* on white: ~7.5:1  */
  --accent: #0b3d5c;    /* on white: ~11.4:1; white on it: ~11.4:1 */
  --accent-text: #ffffff;
  --border: #d9dee4;
  --badge-bg: #ffd166;  /* on it: ~12:1 with #1a1a1a */
  --badge-text: #1a1a1a;
  --focus: #1d9bf0;
}

body {
  margin: 0;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
}

main {
  max-width: 1080px;
  margin: 0 auto;
  padding: 2rem 1rem;
}

h1 {
  text-align: center;
  margin-bottom: 1.5rem;
  font-size: clamp(1.6rem, 4vw, 2.25rem);
}

.pricing {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 1.5rem;
  align-items: stretch; /* makes cards in a row equal height */
}

.card {
  position: relative;
  display: flex;
  flex-direction: column;
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-top: 1px solid var(--border); /* thinner than 3px */
  border-radius: 12px;
  padding: 1.5rem;
}

.card h2 {
  margin: 0 0 0.5rem;
  font-size: 1.4rem;
}

.price {
  margin: 0 0 1rem;
  font-size: 1.6rem;
  font-weight: 700;
  color: var(--accent);
}

.card ul {
  list-style: none;
  margin: 0 0 1.5rem;
  padding: 0;
  flex: 1 1 auto; /* pushes CTA to the bottom */
}

.card li {
  padding: 0.45rem 0;
  border-bottom: 1px solid var(--border);
  color: var(--muted);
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
  margin-top: auto;
  padding: 0.75rem 1.25rem;
  background: var(--accent);
  color: var(--accent-text);
  text-decoration: none;
  border-radius: 8px;
  font-weight: 600;
  transition: background 0.15s ease;
}

.cta:hover {
  background: #093149;
}

.cta:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

/* Featured card */
.card.featured {
  border-top: 4px solid var(--accent); /* >= 3px */
  background: var(--accent);
  color: var(--accent-text);
  padding-top: 2rem; /* room for the floating badge */
}

.card.featured .price {
  color: var(--accent-text);
}

.card.featured li {
  color: #e6edf3; /* on accent: ~9.7:1 */
  border-bottom-color: rgba(255, 255, 255, 0.2);
}

.card.featured .cta {
  background: var(--accent-text);
  color: var(--accent);
}

.card.featured .cta:hover {
  background: #e6edf3;
}

.card.featured .cta:focus-visible {
  outline-color: var(--badge-bg);
}

.badge {
  position: absolute;
  top: -13px;
  left: 50%;
  transform: translateX(-50%);
  background: var(--badge-bg);
  color: var(--badge-text);
  font-size: 0.8rem;
  font-weight: 700;
  padding: 0.25rem 0.8rem;
  border-radius: 999px;
  white-space: nowrap;
}

/* Tablet: 2 columns (Basic + Pro on row 1, Team below) */
@media (max-width: 1023px) {
  .pricing {
    grid-template-columns: repeat(2, 1fr);
  }
}

/* Mobile: 1 column, full-width cards */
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
// Progressive enhancement only. Layout, responsiveness and styling are
// handled entirely by CSS; this just flags JS availability for any future
// enhancements and keeps the page working without it.
(function () {
  "use strict";
  try {
    document.documentElement.classList.add("js");
  } catch (e) {
    /* no-op */
  }
})();
```