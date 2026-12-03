index.html
```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Pricing — Choose your plan</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <main>
    <h1>Pricing</h1>

    <div class="pricing">
      <article class="card">
        <h2>Basic</h2>
        <p class="price">€9<small> / month</small></p>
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
        <p class="price">€19<small> / month</small></p>
        <ul>
          <li>Unlimited projects</li>
          <li>100 GB storage</li>
          <li>Priority support</li>
          <li>Advanced analytics</li>
          <li>Custom domains</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>

      <article class="card">
        <h2>Team</h2>
        <p class="price">€39<small> / month</small></p>
        <ul>
          <li>Everything in Pro</li>
          <li>Unlimited members</li>
          <li>Dedicated account manager</li>
          <li>SLA &amp; uptime guarantee</li>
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
:root {
  --bg: #f4f6fa;
  --card-bg: #ffffff;
  --text: #1f2933;
  --muted: #4a5568;
  --accent: #0a4d68;
  --accent-text: #ffffff;
  --border: #d6dce4;
  --focus: #1a73e8;
}

* {
  box-sizing: border-box;
}

html {
  overflow-x: hidden;
}

body {
  margin: 0;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
}

main {
  max-width: 1120px;
  margin: 0 auto;
  padding: 2.5rem 1rem;
}

h1 {
  text-align: center;
  margin: 0 0 1.75rem;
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
  padding: 1.5rem;
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.05);
}

.card.featured {
  border-top: 4px solid var(--accent);
  box-shadow: 0 4px 14px rgba(10, 77, 104, 0.18);
}

.badge {
  position: absolute;
  top: -15px;
  left: 50%;
  transform: translateX(-50%);
  background: var(--accent);
  color: var(--accent-text);
  font-size: 0.8rem;
  font-weight: 700;
  padding: 0.25rem 0.8rem;
  border-radius: 999px;
  white-space: nowrap;
}

.card h2 {
  margin: 0.5rem 0 0.25rem;
  font-size: 1.35rem;
}

.price {
  margin: 0 0 1rem;
  font-size: 2rem;
  font-weight: 800;
  color: var(--text);
}

.price small {
  font-size: 0.95rem;
  font-weight: 500;
  color: var(--muted);
}

.card ul {
  list-style: none;
  margin: 0 0 1.25rem;
  padding: 0;
  flex: 1;
}

.card li {
  padding: 0.4rem 0 0.4rem 1.7rem;
  position: relative;
  color: var(--muted);
}

.card li::before {
  content: "✓";
  position: absolute;
  left: 0;
  color: var(--accent);
  font-weight: 700;
}

.cta {
  display: inline-block;
  min-height: 44px;
  min-width: 44px;
  margin-top: auto;
  padding: 0.75rem 1.25rem;
  text-align: center;
  text-decoration: none;
  border-radius: 8px;
  font-weight: 700;
  transition: background-color 0.15s ease, color 0.15s ease;
}

.card .cta {
  background: transparent;
  color: var(--accent);
  border: 2px solid var(--accent);
}

.card.featured .cta {
  background: var(--accent);
  color: var(--accent-text);
  border: 2px solid var(--accent);
}

.cta:hover,
.cta:focus {
  background: var(--accent);
  color: var(--accent-text);
}

.card .cta:hover,
.card .cta:focus {
  color: var(--accent-text);
}

.cta:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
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

  .card {
    width: 100%;
  }
}

@media (prefers-reduced-motion: reduce) {
  .cta {
    transition: none;
  }
}
```

app.js
```js
// No JavaScript is required for the pricing layout.
// This file is intentionally kept minimal and harmless.
(function () {
  "use strict";

  // Ensure focus styles remain usable for keyboard users even if a browser
  // does not support :focus-visible natively.
  document.addEventListener("keydown", function (e) {
    if (e.key === "Tab") {
      document.body.classList.add("keyboard-nav");
    }
  });
})();
```