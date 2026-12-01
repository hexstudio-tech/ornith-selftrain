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
    <h1 id="pricing-title">Pricing</h1>
    <div class="pricing" role="region" aria-labelledby="pricing-title">
      <article class="card">
        <h2>Basic</h2>
        <p class="price">€9 <small>/ month</small></p>
        <ul>
          <li>1 project</li>
          <li>5 GB storage</li>
          <li>Email support</li>
          <li>Basic analytics</li>
        </ul>
        <a class="cta" href="#signup-basic">Choose Basic</a>
      </article>

      <article class="card featured">
        <span class="badge">Most popular</span>
        <h2>Pro</h2>
        <p class="price">€19 <small>/ month</small></p>
        <ul>
          <li>Unlimited projects</li>
          <li>100 GB storage</li>
          <li>Priority support</li>
          <li>Advanced analytics</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>

      <article class="card">
        <h2>Team</h2>
        <p class="price">€49 <small>/ month</small></p>
        <ul>
          <li>Everything in Pro</li>
          <li>Unlimited storage</li>
          <li>Dedicated manager</li>
          <li>SSO &amp; audit logs</li>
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
  --bg: #eef2f8;
  --card-bg: #ffffff;
  --ink: #1a2233;      /* on white: ~14.1:1 */
  --body: #334155;     /* on white: ~10.3:1 */
  --accent: #2563eb;   /* white on this: ~5.2:1 */
  --border: #d6dce8;
  --focus: #0b3ea8;
}

body {
  margin: 0;
  background: var(--bg);
  color: var(--ink);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
}

main {
  max-width: 1080px;
  margin: 0 auto;
  padding: clamp(1.5rem, 4vw, 3.5rem) 1.25rem;
}

h1 {
  text-align: center;
  margin: 0 0 0.25em;
  font-size: clamp(1.75rem, 4vw, 2.5rem);
  color: var(--ink);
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
  display: flex;
  flex-direction: column;
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-top-width: 2px;        /* thinner than 3px for non-featured */
  border-radius: 14px;
  padding: 1.75rem;
  min-height: 0;
}

.card h2 {
  margin: 0 0 0.25em;
  font-size: 1.4rem;
  color: var(--ink);
}

.price {
  margin: 0 0 1rem;
  font-size: 2rem;
  font-weight: 800;
  color: var(--ink);
}

.price small {
  font-size: 1rem;
  font-weight: 600;
  color: var(--body);
}

.card ul {
  margin: 0 0 1.5rem;
  padding-left: 1.2rem;
  flex: 1 1 auto;
}

.card li {
  margin: 0.4rem 0;
  color: var(--body);
}

.cta {
  margin-top: auto;
  display: inline-block;
  min-height: 44px;
  min-width: 44px;
  padding: 0.75rem 1.1rem;
  text-align: center;
  text-decoration: none;
  font-weight: 700;
  border-radius: 10px;
  background: var(--ink);
  color: #ffffff;
  transition: filter 0.15s ease;
}

.cta:hover {
  filter: brightness(1.08);
}

.cta:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

/* Featured card */
.card.featured {
  border-top-width: 4px;                 /* at least 3px */
  border-top-color: var(--accent);
  box-shadow: 0 12px 30px rgba(20, 40, 90, 0.12);
}

.card.featured .cta {
  background: var(--accent);
  color: #ffffff;
}

.badge {
  display: inline-block;
  margin: 0 0 0.75rem;
  padding: 0.3rem 0.85rem;
  background: var(--accent);
  color: #ffffff;
  font-size: 0.85rem;
  font-weight: 700;
  border-radius: 999px;
  align-self: flex-start;
}

@media (prefers-reduced-motion: reduce) {
  * { transition: none !important; }
}
```

app.js
```js
// Progressive enhancement: smooth in-page scrolling for anchor links.
document.addEventListener("click", function (e) {
  const link = e.target.closest && e.target.closest("a[href^='#']");
  if (!link) return;

  const id = link.getAttribute("href").slice(1);
  const target = document.getElementById(id);
  if (!target) return;

  e.preventDefault();
  target.scrollIntoView({ behavior: "smooth", block: "start" });
  target.focus({ preventScroll: true });
});
```