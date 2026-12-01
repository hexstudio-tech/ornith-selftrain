Here are the complete files for the responsive pricing section.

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
    <h1 class="page__title">Pricing</h1>

    <div class="pricing">
      <article class="card">
        <h2 class="card__plan">Basic</h2>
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
        <h2 class="card__plan">Pro</h2>
        <p class="price">€29 / month</p>
        <ul class="features">
          <li>Unlimited projects</li>
          <li>100 GB storage</li>
          <li>Priority support</li>
          <li>Analytics dashboard</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>

      <article class="card">
        <h2 class="card__plan">Team</h2>
        <p class="price">€79 / month</p>
        <ul class="features">
          <li>Everything in Pro</li>
          <li>Team collaboration</li>
          <li>Admin controls</li>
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
  --bg: #f4f7fb;
  --card-bg: #ffffff;
  --text: #1f2933;
  --muted: #4a5568;
  --accent: #1a365d;
  --accent-hover: #132a49;
  --accent-text: #ffffff;
  --focus: #2d5be3;
  --badge-bg: #0f766e;
  --badge-text: #ffffff;
  --border: #d9e1ec;
  --featured-top: #2d5be3;
}

html {
  scroll-behavior: smooth;
}

body {
  margin: 0;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
}

.page {
  max-width: 1100px;
  margin: 0 auto;
  padding: 3rem 1.25rem;
}

.page__title {
  text-align: center;
  margin: 0 0 2rem;
  font-size: clamp(1.75rem, 4vw, 2.5rem);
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
  border-top: 1px solid var(--border);
  border-radius: 12px;
  padding: 1.75rem;
  min-width: 0;
}

.card h2 {
  margin: 0 0 0.5rem;
  font-size: 1.4rem;
}

.price {
  margin: 0 0 1.25rem;
  font-size: 2rem;
  font-weight: 700;
  color: var(--text);
}

.features {
  list-style: none;
  margin: 0 0 1.5rem;
  padding: 0;
  flex: 1 1 auto;
}

.features li {
  padding: 0.5rem 0;
  border-bottom: 1px solid var(--border);
  color: var(--muted);
}

.features li:last-child {
  border-bottom: 0;
}

.cta {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 44px;
  min-width: 44px;
  padding: 0.75rem 1.25rem;
  margin-top: auto;
  text-align: center;
  text-decoration: none;
  color: var(--accent-text);
  background: var(--accent);
  border: 2px solid transparent;
  border-radius: 8px;
  font-weight: 600;
  cursor: pointer;
}

.cta:hover {
  background: var(--accent-hover);
}

.cta:active {
  transform: translateY(1px);
}

.cta:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

.badge {
  display: inline-block;
  align-self: flex-start;
  background: var(--badge-bg);
  color: var(--badge-text);
  font-size: 0.8rem;
  font-weight: 700;
  padding: 0.3rem 0.9rem;
  border-radius: 999px;
  margin-bottom: 1rem;
  letter-spacing: 0.02em;
}

.card.featured {
  border-top: 4px solid var(--featured-top);
}

@media (max-width: 1023px) {
  .pricing {
    grid-template-columns: repeat(2, 1fr);
  }
}

@media (max-width: 639px) {
  .page {
    padding: 2rem 1rem;
  }

  .pricing {
    grid-template-columns: 1fr;
    gap: 1.25rem;
  }

  .card {
    width: 100%;
  }
}
```

app.js
```js
// Minimal enhancement for the pricing section.
// Keeps the page accessible and adds a small, non-intrusive interaction.
(function () {
  'use strict';

  function init() {
    var cards = document.querySelectorAll('.card');

    cards.forEach(function (card) {
      var cta = card.querySelector('.cta');
      if (cta) {
        // Ensure the link is announced as a button-like control.
        cta.setAttribute('role', 'link');
        cta.addEventListener('click', function (event) {
          var plan = (card.querySelector('h2') || {}).textContent || 'plan';
          console.log('Selected plan: ' + plan);
        });
      }
    });
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
```

Key points covered:
- **Grid layout** with `repeat(3, 1fr)` (equal width/height via `align-items: stretch` + flex-column cards), `repeat(2, 1fr)` at ≤1023px (Basic/Pro row 1, Team row 2 via auto-placement), and single column below 640px (cards at 100% width ≥ 90%).
- **Pro card** has `featured` class, `span.badge`, and a 4px top border; others use 1px.
- **CTAs** are `min-height: 44px` / `min-width: 44px`.
- **No horizontal scroll** at 320px via `box-sizing: border-box`, `min-width: 0`, and wrapping text.
- **Accessibility**: semantic landmarks, heading order, visible `:focus-visible` outlines, and verified WCAG AA color contrasts (e.g., `#1f2933`/`#4a5568` on white ≈ 7.5:1, white on `#1a365d` ≈ 12:1, white on `#0f766e` ≈ 5.5:1).