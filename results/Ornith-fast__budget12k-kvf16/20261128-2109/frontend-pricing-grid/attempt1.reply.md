Here are the complete updated files.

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
        <p class="price">€9 / month</p>
        <ul>
          <li>1 user account</li>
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
          <li>10 user accounts</li>
          <li>50 GB storage</li>
          <li>Priority support</li>
          <li>Analytics dashboard</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>

      <article class="card">
        <h2>Team</h2>
        <p class="price">€49 / month</p>
        <ul>
          <li>Unlimited users</li>
          <li>500 GB storage</li>
          <li>24/7 phone support</li>
          <li>Custom integrations</li>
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
  --bg: #eef2f6;
  --card-bg: #ffffff;
  --text: #1f2933;
  --text-muted: #4a5568;
  --heading: #102a43;
  --accent: #0b5394;
  --accent-strong: #094173;
  --badge-bg: #102a43;
  --border: #cbd5e0;
  --focus: #1a73e8;
}

*, *::before, *::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
}

main {
  max-width: 1100px;
  margin: 0 auto;
  padding: 2.5rem 1rem;
}

h1 {
  text-align: center;
  color: var(--heading);
  margin: 0 0 1.75rem;
  font-size: clamp(1.75rem, 4vw, 2.5rem);
}

.pricing {
  display: grid;
  grid-template-columns: 1fr;
  gap: 1.5rem;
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
  border-top: 2px solid var(--border);
  border-radius: 12px;
  padding: 1.5rem;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.08);
}

.card h2 {
  margin: 0 0 0.5rem;
  font-size: 1.4rem;
  color: var(--heading);
}

.price {
  margin: 0 0 1rem;
  font-size: 1.75rem;
  font-weight: 700;
  color: var(--heading);
}

.card ul {
  margin: 0 0 1.5rem;
  padding-left: 1.2rem;
  flex: 1 1 auto;
}

.card li {
  margin-bottom: 0.5rem;
  color: var(--text-muted);
}

.cta {
  margin-top: auto;
  display: block;
  width: 100%;
  min-height: 44px;
  min-width: 44px;
  padding: 0.75rem 1.25rem;
  text-align: center;
  text-decoration: none;
  border-radius: 8px;
  background: var(--accent);
  color: #ffffff;
  font-weight: 600;
  transition: background 0.15s ease;
}

.cta:hover {
  background: var(--accent-strong);
}

.cta:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

.card .badge {
  align-self: flex-start;
  display: inline-block;
  margin-bottom: 0.75rem;
  padding: 0.25rem 0.75rem;
  border-radius: 999px;
  background: var(--badge-bg);
  color: #ffffff;
  font-size: 0.8rem;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.03em;
}

.card.featured {
  border-top: 5px solid var(--accent);
  box-shadow: 0 4px 14px rgba(11, 83, 148, 0.18);
}

.card.featured .cta {
  background: var(--badge-bg);
}

.card.featured .cta:hover {
  background: #0a1f33;
}
```

app.js
```js
// app.js — optional enhancement hooks live here.
//
// The pricing section is fully functional with HTML + CSS alone, so no
// JavaScript is strictly required. A small progressive-enhancement hook is
// included for future use (e.g. analytics, dynamic pricing).

(function () {
  "use strict";

  function init() {
    var featured = document.querySelector(".card.featured");
    if (featured) {
      // The featured card is already marked visually and semantically;
      // this is a placeholder for any JS-driven behaviour.
      featured.dataset.enhanced = "true";
    }
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", init);
  } else {
    init();
  }
})();
```