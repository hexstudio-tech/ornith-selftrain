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
    <h1 class="title">Pricing</h1>
    <div class="pricing" role="region" aria-label="Pricing plans">
      <article class="card">
        <h2 class="plan">Basic</h2>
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
        <h2 class="plan">Pro</h2>
        <p class="price">€19 / month</p>
        <ul class="features">
          <li>Unlimited projects</li>
          <li>100 GB storage</li>
          <li>Priority support</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>

      <article class="card">
        <h2 class="plan">Team</h2>
        <p class="price">€49 / month</p>
        <ul class="features">
          <li>Everything in Pro</li>
          <li>Team collaboration</li>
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
  --bg: #f3f4f6;
  --card-bg: #ffffff;
  --border: #d1d5db;
  --text: #111827;
  --text-muted: #374151;
  --accent: #2563eb;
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

.page {
  max-width: 1080px;
  margin: 0 auto;
  padding: 2rem 1rem;
}

.title {
  text-align: center;
  margin: 0 0 2rem;
  font-size: clamp(1.75rem, 4vw, 2.5rem);
}

.pricing {
  display: grid;
  gap: 1.5rem;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  align-items: stretch;
}

.card {
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-top-width: 1px;
  border-radius: 12px;
  padding: 1.5rem;
  display: flex;
  flex-direction: column;
}

.card.featured {
  border-top: 4px solid var(--accent);
}

.badge {
  align-self: flex-start;
  margin: 0 0 0.75rem;
  background: var(--accent);
  color: #ffffff;
  font-size: 0.8rem;
  font-weight: 700;
  padding: 0.25rem 0.75rem;
  border-radius: 999px;
}

.plan {
  margin: 0;
  font-size: 1.4rem;
}

.price {
  margin: 0.5rem 0 1rem;
  font-size: 2rem;
  font-weight: 800;
}

.features {
  margin: 0 0 1.5rem;
  padding-left: 1.25rem;
  color: var(--text-muted);
}

.features li {
  margin-bottom: 0.5rem;
}

.cta {
  margin-top: auto;
  display: block;
  min-height: 44px;
  min-width: 44px;
  text-align: center;
  padding: 0.75rem 1.25rem;
  border-radius: 8px;
  font-weight: 600;
  text-decoration: none;
  transition: background 0.15s ease, color 0.15s ease;
}

.card .cta {
  color: var(--text);
  background: transparent;
  border: 2px solid var(--text);
}

.card .cta:hover,
.card .cta:focus-visible {
  background: var(--text);
  color: #ffffff;
}

.card.featured .cta {
  color: #ffffff;
  background: var(--accent);
  border-color: var(--accent);
}

.card.featured .cta:hover,
.card.featured .cta:focus-visible {
  background: #1d4ed8;
  border-color: #1d4ed8;
}

.cta:focus-visible {
  outline: 3px solid #111827;
  outline-offset: 2px;
}

@media (max-width: 1023px) and (min-width: 640px) {
  .pricing {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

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
```javascript
// Progressive enhancement: announce the pricing region to assistive tech.
document.addEventListener("DOMContentLoaded", function () {
  const region = document.querySelector(".pricing");
  if (!region) {
    return;
  }

  region.addEventListener("click", function (event) {
    const link = event.target.closest?.("a.cta");
    if (link) {
      link.setAttribute("data-selected", "");
    }
  });
});
```