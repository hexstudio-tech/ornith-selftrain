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
    <p class="subtitle">Choose the plan that fits your needs.</p>

    <div class="pricing">
      <article class="card">
        <h2 class="card__title">Basic</h2>
        <p class="price">€9 / month</p>
        <ul class="features">
          <li>1 user account</li>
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
          <li>Up to 10 user accounts</li>
          <li>100 GB storage</li>
          <li>Priority email &amp; chat support</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>

      <article class="card">
        <h2 class="card__title">Team</h2>
        <p class="price">€49 / month</p>
        <ul class="features">
          <li>Unlimited user accounts</li>
          <li>1 TB storage</li>
          <li>Dedicated 24/7 support</li>
        </ul>
        <a class="cta" href="#signup-team">Choose Team</a>
      </article>
    </div>

    <p id="live-status" class="live-status" aria-live="polite"></p>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --bg: #eef2f6;
  --card-bg: #ffffff;
  --text: #16242f;
  --muted: #3f4d5a;
  --border: #d3dbe3;
  --accent: #0d47a1;
  --accent-dark: #093a80;
  --focus: #111827;
}

* { box-sizing: border-box; }

html, body { margin: 0; padding: 0; }

body {
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  color: var(--text);
  background: var(--bg);
  line-height: 1.5;
}

.page {
  max-width: 1120px;
  margin: 0 auto;
  padding: 2.5rem 1rem;
}

.heading {
  text-align: center;
  margin: 0 0 0.25rem;
  font-size: clamp(1.75rem, 4vw, 2.5rem);
  line-height: 1.2;
}

.subtitle {
  text-align: center;
  margin: 0 0 2rem;
  color: var(--muted);
  font-size: 1.05rem;
}

.pricing {
  display: grid;
  grid-template-columns: 1fr;
  gap: 1.5rem;
  align-items: stretch;
}

.card {
  position: relative;
  display: flex;
  flex-direction: column;
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-top-width: 2px;
  border-radius: 12px;
  padding: 1.5rem;
}

.card.featured {
  border-top-width: 5px;
  border-top-color: var(--accent);
}

.badge {
  position: absolute;
  top: -0.9rem;
  right: 1rem;
  background: var(--accent);
  color: #ffffff;
  font-size: 0.8rem;
  font-weight: 700;
  padding: 0.25rem 0.75rem;
  border-radius: 999px;
  white-space: nowrap;
}

.card__title {
  margin: 0.5rem 0 0.25rem;
  font-size: 1.4rem;
  line-height: 1.2;
}

.price {
  margin: 0 0 1rem;
  font-size: 1.75rem;
  font-weight: 800;
}

.features {
  list-style: none;
  margin: 0 0 1.5rem;
  padding: 0;
  flex: 1 0 auto;
}

.features li {
  padding: 0.4rem 0 0.4rem 1.7rem;
  position: relative;
  color: var(--muted);
}

.features li::before {
  content: "\2713";
  position: absolute;
  left: 0;
  color: var(--accent);
  font-weight: 700;
}

.cta {
  display: inline-block;
  min-height: 44px;
  min-width: 44px;
  width: 100%;
  text-align: center;
  text-decoration: none;
  background: var(--accent);
  color: #ffffff;
  border: none;
  border-radius: 8px;
  font-size: 1rem;
  font-weight: 600;
  cursor: pointer;
  margin-top: auto;
}

.cta:hover,
.cta:focus-visible {
  background: var(--accent-dark);
  text-decoration: underline;
}

.cta:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

.live-status:empty { display: none; }

.live-status {
  margin: 1.25rem 0 0;
  text-align: center;
  color: var(--text);
  font-weight: 600;
  min-height: 1.5em;
}

@media (min-width: 640px) {
  .pricing {
    grid-template-columns: repeat(2, 1fr);
  }
  .card:nth-child(3) {
    grid-column: span 2;
  }
}

@media (min-width: 1024px) {
  .pricing {
    grid-template-columns: repeat(3, 1fr);
  }
  .card:nth-child(3) {
    grid-column: auto;
  }
}

@media (prefers-reduced-motion: reduce) {
  * { animation: none !important; transition: none !important; }
}
```

app.js
```js
// The CTAs link to #signup-* anchors that do not exist on this page.
// Intercept the clicks so the browser does not jump to a missing target,
// and announce the selection to assistive-technology users.
document.addEventListener('click', function (event) {
  var target = event.target.closest && event.target.closest('a.cta');
  if (!target) {
    return;
  }
  event.preventDefault();

  var status = document.getElementById('live-status');
  if (status) {
    status.textContent = target.textContent.trim() + ' selected.';
  }
});
```