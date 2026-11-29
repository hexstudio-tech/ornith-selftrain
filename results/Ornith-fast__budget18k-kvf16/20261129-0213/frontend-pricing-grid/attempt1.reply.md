Here are the complete updated files.

index.html
```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Pricing Plans</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <main class="page">
    <h1 class="title">Pricing</h1>

    <div class="pricing">
      <article class="card">
        <h2 class="card__title">Basic</h2>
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
:root {
  --bg: #f4f6fb;
  --card-bg: #ffffff;
  --text: #1f2933;      /* ~14.8:1 on white / ~13.7:1 on body bg */
  --muted: #374151;     /* ~10.3:1 on white */
  --accent: #2563eb;    /* white text ~5.2:1 */
  --accent-dark: #1d4ed8;
  --border: #e5e7eb;
  --radius: 12px;
}

*, *::before, *::after {
  box-sizing: border-box;
}

html, body {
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

.page {
  max-width: 1120px;
  margin: 0 auto;
  padding: 2.5rem 1.25rem 4rem;
}

.title {
  text-align: center;
  font-size: clamp(1.75rem, 4vw, 2.5rem);
  margin: 0 0 2rem;
  color: var(--text);
}

.pricing {
  display: grid;
  grid-template-columns: 1fr;
  gap: 1.5rem;
  align-items: stretch; /* equal heights within a row */
}

.card {
  position: relative;
  display: flex;
  flex-direction: column;
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-top: 1px solid var(--border); /* thinner than 3px */
  border-radius: var(--radius);
  padding: 1.75rem 1.5rem;
  box-shadow: 0 1px 2px rgba(15, 23, 42, 0.06);
}

.card__title {
  margin: 0 0 0.5rem;
  font-size: 1.35rem;
  color: var(--text);
}

.price {
  margin: 0 0 1.25rem;
  font-size: clamp(1.5rem, 2.5vw, 2rem);
  font-weight: 700;
  color: var(--text);
}

.features {
  list-style: none;
  margin: 0 0 1.5rem;
  padding: 0;
  flex: 1 0 auto;
}

.features li {
  padding: 0.5rem 0 0.5rem 1.75rem;
  position: relative;
  color: var(--muted);
}

.features li::before {
  content: "\2713"; /* check mark */
  position: absolute;
  left: 0;
  color: var(--accent);
  font-weight: 700;
}

.cta {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 44px;
  min-width: 44px;
  width: 100%;
  padding: 0.75rem 1rem;
  margin-top: auto; /* push to bottom when cards stretch */
  border: 2px solid transparent;
  border-radius: 8px;
  background: var(--accent);
  color: #ffffff;
  font-size: 1rem;
  font-weight: 600;
  text-decoration: none;
  cursor: pointer;
  transition: background-color 0.15s ease, transform 0.05s ease;
}

.cta:hover {
  background: var(--accent-dark);
}

.cta:active {
  transform: translateY(1px);
}

.cta:focus-visible {
  outline: 3px solid var(--accent-dark);
  outline-offset: 2px;
}

/* Featured card */
.card.featured {
  border-top: 5px solid var(--accent); /* at least 3px */
  box-shadow: 0 8px 24px rgba(37, 99, 235, 0.18);
}

.badge {
  position: absolute;
  top: -0.85rem;
  left: 50%;
  transform: translateX(-50%);
  background: var(--accent);
  color: #ffffff;
  font-size: 0.8rem;
  font-weight: 700;
  letter-spacing: 0.03em;
  padding: 0.3rem 0.9rem;
  border-radius: 999px;
  box-shadow: 0 2px 6px rgba(37, 99, 235, 0.3);
}

/* 2 columns: Basic + Pro on row 1, Team on row 2 (auto placement) */
@media (min-width: 640px) {
  .pricing {
    grid-template-columns: repeat(2, 1fr);
  }
}

/* 3 columns on one row, equal width & height */
@media (min-width: 1024px) {
  .pricing {
    grid-template-columns: repeat(3, 1fr);
  }
}
```

app.js
```js
// app.js — optional progressive enhancement (no frameworks).
// Adds smooth scrolling for internal anchor links when the target exists.
(function () {
  'use strict';

  function onClick(event) {
    var node = event.target;
    if (!(node instanceof Element)) return;

    var link = node.closest('a.cta');
    if (!link) return;

    var id = link.getAttribute('href');
    if (!id || id.charAt(0) !== '#') return;

    event.preventDefault();

    var target = id === '#' ? null : document.querySelector(id);
    if (target) {
      target.scrollIntoView({ behavior: 'smooth' });
    }
  }

  document.addEventListener('click', onClick);
})();
```