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
  <main class="page">
    <h1 class="heading">Pricing</h1>
    <p class="subtitle">Choose the plan that fits your needs. Cancel anytime.</p>

    <div class="pricing">
      <article class="card">
        <h2 class="card__title">Basic</h2>
        <p class="price">€9 / month</p>
        <ul class="features">
          <li>1 active project</li>
          <li>5 GB storage</li>
          <li>Email support</li>
        </ul>
        <a class="cta" href="#signup-basic">Choose Basic</a>
      </article>

      <article class="card featured">
        <span class="badge">Most popular</span>
        <h2 class="card__title">Pro</h2>
        <p class="price">€19 / month</p>
        <ul class="features">
          <li>Unlimited projects</li>
          <li>100 GB storage</li>
          <li>Priority support</li>
          <li>Analytics dashboard</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>

      <article class="card">
        <h2 class="card__title">Team</h2>
        <p class="price">€49 / month</p>
        <ul class="features">
          <li>Everything in Pro</li>
          <li>Unlimited members</li>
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
:root {
  --bg: #ffffff;
  --text: #16181d;
  --muted: #4a4f57;
  --card-bg: #ffffff;
  --card-border: #d7dbe3;
  --accent: #1d4ed8;
  --accent-hover: #193fc0;
  --cta-text: #ffffff;
  --featured-bg: #111827;
  --featured-border: #1f2937;
  --featured-text: #f9fafb;
  --featured-muted: #e5e7eb;
  --accent-check: #fbbf24;
  --badge-bg: #f59e0b;
  --badge-text: #1a1712;
  --focus: #f59e0b;
  --gap: 24px;
}

*, *::before, *::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
  -webkit-font-smoothing: antialiased;
  text-rendering: optimizeLegibility;
}

.page {
  max-width: 1120px;
  margin: 0 auto;
  padding: 48px 20px;
}

.heading {
  font-size: clamp(1.75rem, 4vw, 2.5rem);
  line-height: 1.15;
  margin: 0 0 8px;
  text-align: center;
  color: var(--text);
}

.subtitle {
  text-align: center;
  color: var(--muted);
  margin: 0 0 40px;
  font-size: 1.05rem;
}

.pricing {
  display: grid;
  grid-template-columns: 1fr;
  gap: var(--gap);
  align-items: stretch;
}

.card {
  position: relative;
  display: flex;
  flex-direction: column;
  background: var(--card-bg);
  border: 1px solid var(--card-border);
  border-top: 1px solid var(--card-border); /* thinner than 3px */
  border-radius: 14px;
  padding: 28px 24px;
  min-width: 0; /* allow safe shrinking, no horizontal overflow */
}

.card__title {
  margin: 0 0 8px;
  font-size: 1.4rem;
}

.price {
  margin: 0 0 20px;
  font-size: 2rem;
  font-weight: 700;
  color: var(--text);
}

.features {
  list-style: none;
  margin: 0 0 28px;
  padding: 0;
  flex: 1 0 auto;
}

.features li {
  padding: 9px 0 9px 30px;
  position: relative;
}

.features li::before {
  content: "\2713"; /* check */
  position: absolute;
  left: 0;
  top: 9px;
  font-weight: 700;
  color: var(--accent);
}

.cta {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 100%;
  min-height: 48px; /* >= 44px */
  min-width: 44px;  /* >= 44px */
  margin-top: auto;
  padding: 12px 20px;
  border-radius: 10px;
  text-decoration: none;
  font-weight: 600;
  font-size: 1rem;
  background: var(--accent);
  color: var(--cta-text);
  transition: background 0.15s ease;
}

.cta:hover {
  background: var(--accent-hover);
}

.cta:active {
  transform: translateY(1px);
}

.cta:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 3px;
}

/* Featured card */
.card.featured {
  background: var(--featured-bg);
  border: 1px solid var(--featured-border);
  border-top: 4px solid var(--badge-bg); /* at least 3px */
}

.card.featured .card__title {
  color: var(--featured-text);
}

.card.featured .price {
  color: #ffffff;
}

.card.featured .features li {
  color: var(--featured-muted);
}

.card.featured .features li::before {
  color: var(--accent-check);
}

.card.featured .cta {
  background: var(--badge-bg);
  color: var(--badge-text);
}

.card.featured .cta:hover {
  background: #e08f09;
}

.card.featured .cta:focus-visible {
  outline-color: #ffffff;
}

.badge {
  align-self: center;
  display: block;
  margin: 0 auto 12px;
  background: var(--badge-bg);
  color: var(--badge-text);
  font-size: 0.8rem;
  font-weight: 700;
  letter-spacing: 0.02em;
  padding: 5px 16px;
  border-radius: 999px;
  white-space: nowrap;
}

/* 640px to 1023px: 2 columns (Basic + Pro, Team below) */
@media (min-width: 640px) and (max-width: 1023px) {
  .pricing {
    grid-template-columns: repeat(2, 1fr);
  }
}

/* 1024px and wider: 3 equal columns on one row */
@media (min-width: 1024px) {
  .pricing {
    grid-template-columns: repeat(3, 1fr);
  }
}

/* below 640px: single column, each card at least 90% of .pricing width */
@media (max-width: 639px) {
  .card {
    min-width: 90%;
  }
}
```

app.js
```javascript
// Progressive enhancement only. No frameworks, no external dependencies.
(function () {
  'use strict';

  // Announce the highlighted plan to assistive technology.
  var featured = document.querySelector('.card.featured');
  if (featured) {
    featured.setAttribute('aria-label', 'Pro plan, most popular choice');
  }

  // Smooth, accessible in-page scrolling for hash links (no-op if target missing).
  document.querySelectorAll('a[href^="#"]').forEach(function (link) {
    link.addEventListener('click', function (event) {
      var id = link.getAttribute('href').slice(1);
      var target = id ? document.getElementById(id) : null;

      if (target) {
        event.preventDefault();
        target.scrollIntoView({ behavior: 'smooth' });
        if (!target.hasAttribute('tabindex')) {
          target.setAttribute('tabindex', '-1');
        }
        target.focus({ preventScroll: true });
      }
    });
  });
})();
```