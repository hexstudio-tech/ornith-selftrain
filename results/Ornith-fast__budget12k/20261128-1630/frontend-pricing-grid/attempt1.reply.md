Looking at the requirements, I'll build a fully responsive, accessible pricing grid. Let me verify my color contrast choices and grid logic as I write.

Key decisions:
- **Grid**: `repeat(3,1fr)` by default (≥1024px), `repeat(2,1fr)` at ≤1023px (naturally puts Team on row 2), `1fr` at ≤639px. `align-items: stretch` gives equal heights.
- **Colors**: Text `#1a202c` on white ≈ 14:1, muted `#4a5568` ≈ 7.8:1, CTA white on `#1e40af` ≈ 8.7:1, focus ring `#1a365d` on light card ≈ 12:1 — all pass AA.
- **Borders**: featured `border-top: 4px`, others `1px`.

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
    <div class="pricing">
      <article class="card">
        <h2>Basic</h2>
        <p class="price"><span>€9</span> <small>/ month</small></p>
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
        <p class="price"><span>€19</span> <small>/ month</small></p>
        <ul>
          <li>Unlimited projects</li>
          <li>50 GB storage</li>
          <li>Priority email &amp; chat support</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>

      <article class="card">
        <h2>Team</h2>
        <p class="price"><span>€49</span> <small>/ month</small></p>
        <ul>
          <li>Everything in Pro</li>
          <li>Unlimited storage</li>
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
:root {
  --bg: #ffffff;
  --surface: #ffffff;
  --surface-featured: #f5f8ff;
  --text: #1a202c;
  --muted: #4a5568;
  --accent: #1e40af;
  --accent-hover: #1a365d;
  --border: #cbd5e0;
  --focus: #1a365d;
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

main {
  max-width: 1080px;
  margin: 0 auto;
  padding: 56px 16px;
}

h1 {
  text-align: center;
  font-size: clamp(1.6rem, 4vw, 2.4rem);
  margin: 0 0 8px;
}

.pricing {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 24px;
  align-items: stretch;
}

.card {
  position: relative;
  display: flex;
  flex-direction: column;
  background: var(--surface);
  border: 1px solid var(--border);
  border-top: 1px solid var(--border);
  border-radius: 12px;
  padding: 28px 24px;
  box-shadow: 0 1px 2px rgba(26, 32, 44, 0.06), 0 2px 8px rgba(26, 32, 44, 0.06);
}

.card h2 {
  margin: 0 0 6px;
  font-size: 1.4rem;
}

.price {
  margin: 0 0 20px;
  font-size: 1.9rem;
  font-weight: 800;
  color: var(--text);
}

.price small {
  font-size: 0.9rem;
  font-weight: 500;
  color: var(--muted);
}

.card ul {
  list-style: none;
  margin: 0 0 28px;
  padding: 0;
  flex: 1 1 auto;
}

.card li {
  position: relative;
  padding: 9px 0 9px 30px;
  color: var(--muted);
  border-bottom: 1px solid rgba(203, 213, 224, 0.5);
}

.card li:last-child {
  border-bottom: none;
}

.card li::before {
  content: "\2713";
  position: absolute;
  inset-block: 0;
  inset-inline-start: 0;
  width: 20px;
  height: 20px;
  margin: auto;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  font-size: 0.8rem;
  color: #ffffff;
  background: var(--accent);
  border-radius: 50%;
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
  font-weight: 700;
  font-size: 1rem;
  color: #ffffff;
  background: var(--accent);
  border: 2px solid transparent;
  border-radius: 10px;
  transition: background-color 0.15s ease-in-out;
}

.cta:hover {
  background: var(--accent-hover);
}

.cta:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

.card.featured {
  background: var(--surface-featured);
  border-top: 4px solid var(--accent);
}

.badge {
  position: absolute;
  inset-inline: 0;
  inset-block-start: -14px;
  justify-content: center;
  align-self: center;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  background: var(--accent);
  color: #ffffff;
  font-size: 0.8rem;
  font-weight: 700;
  letter-spacing: 0.02em;
  padding: 4px 14px;
  border-radius: 999px;
  box-shadow: 0 2px 4px rgba(26, 32, 44, 0.15);
}

@media (max-width: 1023px) {
  .pricing {
    grid-template-columns: repeat(2, 1fr);
  }
}

@media (max-width: 639px) {
  .pricing {
    grid-template-columns: 1fr;
  }
}
```

app.js
```js
// Progressive enhancement only — the page is fully functional without JavaScript.
// Example: announce the featured plan to assistive tech via aria-label.
(function () {
  try {
    var featured = document.querySelector('.card.featured');
    if (featured && typeof featured.setAttribute === 'function') {
      featured.setAttribute('aria-label', 'Pro plan, most popular');
    }
  } catch (e) {
    /* ignore — non-essential */
  }
})();
```