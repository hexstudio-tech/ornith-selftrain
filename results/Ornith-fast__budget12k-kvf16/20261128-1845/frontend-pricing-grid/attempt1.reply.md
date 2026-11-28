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
    <div class="pricing" role="region" aria-label="Pricing plans">
      <article class="card">
        <h2>Basic</h2>
        <p class="price">€9 / month</p>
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
        <p class="price">€19 / month</p>
        <ul>
          <li>Unlimited projects</li>
          <li>100 GB storage</li>
          <li>Priority email &amp; chat support</li>
          <li>Analytics dashboard</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>

      <article class="card">
        <h2>Team</h2>
        <p class="price">€49 / month</p>
        <ul>
          <li>Everything in Pro</li>
          <li>Unlimited team members</li>
          <li>Admin console &amp; roles</li>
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
*,
*::before,
*::after {
  box-sizing: border-box;
}

:root {
  --bg: #f4f6f8;
  --card-bg: #ffffff;
  --ink: #1a1a2e;
  --ink-strong: #111827;
  --muted: #374151;
  --line: #d1d5db;
  --accent: #1e40af;
  --accent-hover: #12296b;
  --badge: #111827;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--ink);
  line-height: 1.5;
  padding: 40px 16px;
}

main {
  max-width: 1080px;
  margin: 0 auto;
}

h1 {
  text-align: center;
  font-size: clamp(1.75rem, 4vw, 2.5rem);
  margin: 0 0 8px 0;
  color: var(--ink-strong);
}

.pricing {
  display: grid;
  gap: 24px;
  grid-template-columns: 1fr; /* below 640px: single column */
}

@media (min-width: 640px) {
  .pricing {
    grid-template-columns: repeat(2, 1fr); /* 640px–1023px: two columns */
  }
}

@media (min-width: 1024px) {
  .pricing {
    grid-template-columns: repeat(3, 1fr); /* 1024px+: three columns */
  }
}

/* Center Team on its own row in the two-column layout. */
@media (min-width: 640px) and (max-width: 1023px) {
  .pricing .card:last-child {
    grid-column: 1 / -1;
    width: min(100%, calc(50% - 12px));
    margin-inline: auto;
  }
}

.card {
  position: relative;
  display: flex;
  flex-direction: column;
  background: var(--card-bg);
  border: 1px solid var(--line);
  border-top-width: 1px; /* thinner than 3px */
  border-radius: 12px;
  padding: 28px 24px;
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.05);
}

.card:hover {
  box-shadow: 0 6px 16px rgba(0, 0, 0, 0.08);
}

/* Featured card: top border at least 3px wide. */
.card.featured {
  border-top-width: 4px;
  border-top-color: var(--accent);
}

.badge {
  display: inline-block;
  align-self: flex-start;
  background: var(--badge);
  color: #ffffff;
  font-size: 0.72rem;
  font-weight: 700;
  letter-spacing: 0.04em;
  text-transform: uppercase;
  padding: 4px 10px;
  border-radius: 999px;
  margin-bottom: 14px;
}

.card h2 {
  margin: 0 0 6px;
  font-size: 1.35rem;
  color: var(--ink-strong);
}

.price {
  margin: 0 0 18px;
  font-size: 1.75rem;
  font-weight: 800;
  color: var(--ink-strong);
}

.card ul {
  list-style: none;
  margin: 0 0 22px;
  padding: 0;
  flex: 1 0 auto;
}

.card li {
  position: relative;
  padding: 9px 0 9px 28px;
  color: var(--muted);
  border-bottom: 1px solid #eef0f3;
}

.card li:last-child {
  border-bottom: 0;
}

.card li::before {
  content: "\2713"; /* check mark */
  position: absolute;
  left: 4px;
  top: 9px;
  color: var(--accent);
  font-weight: 700;
}

.cta {
  display: block;
  width: 100%;
  min-height: 44px;
  min-width: 44px;
  margin-top: auto;
  padding: 12px 16px;
  text-align: center;
  text-decoration: none;
  font-weight: 600;
  font-size: 1rem;
  line-height: 1.2;
  color: #ffffff;
  background: var(--accent);
  border: 2px solid transparent;
  border-radius: 8px;
  transition: background-color 0.15s ease-in-out;
}

.cta:hover {
  background: var(--accent-hover);
}

.cta:focus-visible {
  outline: 3px solid #fbbf24;
  outline-offset: 2px;
}
```

app.js
```js
// Progressive enhancement for the pricing section.
// The section is fully functional with HTML + CSS alone. This script only
// improves UX: it stops the browser from jumping to the top of the page when a
// "Choose" link points at a signup anchor (#signup-basic, etc.) that does not
// exist on the page yet.
(function () {
  'use strict';

  function preventEmptyAnchorJump(event) {
    if (!event.target.closest('.cta')) {
      return;
    }
    event.preventDefault();
  }

  function init() {
    var pricing = document.querySelector('.pricing');
    if (pricing) {
      pricing.addEventListener('click', preventEmptyAnchorJump);
    }
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
```