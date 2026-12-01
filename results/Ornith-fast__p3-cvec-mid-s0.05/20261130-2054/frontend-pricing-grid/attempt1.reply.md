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
    <h1>Pricing</h1>
    <p class="subtitle">Choose the plan that fits your needs.</p>

    <div class="pricing">
      <article class="card">
        <h2>Basic</h2>
        <p class="price">€9<small>/ month</small></p>
        <ul>
          <li><span class="check" aria-hidden="true">✓</span> 1 user account</li>
          <li><span class="check" aria-hidden="true">✓</span> 5 GB storage</li>
          <li><span class="check" aria-hidden="true">✓</span> Email support</li>
        </ul>
        <a class="cta" href="#signup-basic">Choose Basic</a>
      </article>

      <article class="card featured">
        <span class="badge">Most popular</span>
        <h2>Pro</h2>
        <p class="price">€29<small>/ month</small></p>
        <ul>
          <li><span class="check" aria-hidden="true">✓</span> 5 user accounts</li>
          <li><span class="check" aria-hidden="true">✓</span> 50 GB storage</li>
          <li><span class="check" aria-hidden="true">✓</span> Priority support</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>

      <article class="card">
        <h2>Team</h2>
        <p class="price">€79<small>/ month</small></p>
        <ul>
          <li><span class="check" aria-hidden="true">✓</span> Unlimited users</li>
          <li><span class="check" aria-hidden="true">✓</span> 500 GB storage</li>
          <li><span class="check" aria-hidden="true">✓</span> Dedicated manager</li>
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
  --text: #1a2233;
  --muted: #4a5568;
  --border: #dfe4ee;
  --accent: #4f46e5;
  --accent-dark: #4338ca;
  --transition-duration: 0.15s;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
}

main.page {
  max-width: 1100px;
  margin: 0 auto;
  padding: 48px 20px;
}

h1 {
  text-align: center;
  font-size: clamp(1.75rem, 4vw, 2.5rem);
  margin: 0 0 8px;
}

.subtitle {
  text-align: center;
  color: var(--muted);
  margin: 0 0 40px;
}

.pricing {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 24px;
  align-items: stretch;
}

.card {
  display: flex;
  flex-direction: column;
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-top: 2px solid var(--border);
  border-radius: 14px;
  padding: 28px 24px;
  box-shadow: 0 6px 20px rgba(20, 30, 60, 0.08);
  position: relative;
  min-width: 0;
}

.card h2 {
  margin: 0 0 8px;
  font-size: 1.4rem;
}

.price {
  font-size: 2rem;
  font-weight: 700;
  margin: 0 0 20px;
  color: var(--text);
}

.price small {
  font-size: 1rem;
  font-weight: 500;
  color: var(--muted);
}

.card ul {
  list-style: none;
  margin: 0 0 24px;
  padding: 0;
  flex: 1;
}

.card li {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 0;
  color: var(--muted);
  border-bottom: 1px solid var(--border);
}

.card li:last-child {
  border-bottom: none;
}

.check {
  color: var(--accent);
  font-weight: 700;
  flex: 0 0 auto;
}

.cta {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 48px;
  min-width: 120px;
  padding: 12px 20px;
  margin-top: auto;
  background: var(--accent);
  color: #ffffff;
  font-size: 1.05rem;
  font-weight: 600;
  text-decoration: none;
  border-radius: 10px;
  transition: background var(--transition-duration) ease;
}

.cta:hover {
  background: var(--accent-dark);
}

.cta:focus-visible {
  outline: 3px solid var(--text);
  outline-offset: 2px;
}

/* Featured (Pro) card */
.card.featured {
  border-top: 4px solid var(--accent);
  box-shadow: 0 10px 28px rgba(79, 70, 229, 0.18);
}

.badge {
  position: absolute;
  top: -14px;
  left: 50%;
  transform: translateX(-50%);
  background: var(--accent);
  color: #ffffff;
  font-size: 0.8rem;
  font-weight: 700;
  padding: 6px 16px;
  border-radius: 999px;
  white-space: nowrap;
  box-shadow: 0 4px 10px rgba(79, 70, 229, 0.3);
}

/* Tablet: 2 columns (Basic + Pro on first row, Team below) */
@media (max-width: 1023px) {
  .pricing {
    grid-template-columns: repeat(2, 1fr);
  }
}

/* Mobile: 1 column, each card >= 90% of .pricing width */
@media (max-width: 639px) {
  main.page {
    padding: 40px 16px;
  }

  .pricing {
    grid-template-columns: 1fr;
    gap: 20px;
  }

  .card {
    width: 92%;
    margin: 0 auto;
  }
}
```

app.js
```javascript
// Minimal enhancement — no frameworks required.
(function () {
  'use strict';

  const ctas = document.querySelectorAll('.cta');

  ctas.forEach(function (cta) {
    cta.addEventListener('click', function (e) {
      const target = cta.getAttribute('href');
      console.log('Selected plan:', target);
    });
  });

  // Respect prefers-reduced-motion.
  const mq = window.matchMedia('(prefers-reduced-motion: no-preference)');
  function applyMotion(e) {
    document.documentElement.style.setProperty(
      '--transition-duration',
      e.matches ? '0.15s' : '0s'
    );
  }
  mq.addEventListener('change', applyMotion);
  applyMotion(mq);
})();
```