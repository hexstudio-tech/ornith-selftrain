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
        <p class="price">€9<small>/ month</small></p>
        <ul>
          <li>1 user account</li>
          <li>10&nbsp;GB storage</li>
          <li>Email support</li>
          <li>Basic analytics</li>
        </ul>
        <a class="cta" href="#signup-basic">Choose Basic</a>
      </article>

      <article class="card featured">
        <span class="badge">Most popular</span>
        <h2>Pro</h2>
        <p class="price">€19<small>/ month</small></p>
        <ul>
          <li>Unlimited users</li>
          <li>100&nbsp;GB storage</li>
          <li>Priority support</li>
          <li>Advanced analytics</li>
          <li>API access</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>

      <article class="card">
        <h2>Team</h2>
        <p class="price">€49<small>/ month</small></p>
        <ul>
          <li>Unlimited users</li>
          <li>1&nbsp;TB storage</li>
          <li>24/7 dedicated support</li>
          <li>Advanced analytics</li>
          <li>API access</li>
          <li>SSO &amp; admin tools</li>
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
/* ---- Base ---- */
*, *::before, *::after {
  box-sizing: border-box;
}

:root {
  --bg:        #f5f7fa;
  --card-bg:   #ffffff;
  --text:      #1f2933;        /* headings / price */
  --muted:     #4b5563;        /* list text */
  --primary:   #2563eb;        /* links / buttons */
  --primary-h: #1d4ed8;
  --accent:    #7c3aed;        /* featured badge + top border */
  --border:    #d1d5db;
  --focus:     #0b3d91;
  --featured-top: 4px;         /* >= 3px */
  --plain-top:    1px;         /* < 3px */
}

html {
  -webkit-text-size-adjust: 100%;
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
  padding: 3rem 1.25rem;
}

h1 {
  text-align: center;
  font-size: clamp(1.75rem, 4vw, 2.5rem);
  margin: 0 0 0.5rem;
}

.pricing {
  display: grid;
  gap: 1.5rem;
  grid-template-columns: 1fr; /* default: 1 column (<640px) */
  margin-top: 2rem;
}

/* 2 columns (640px - 1023px) -> Basic + Pro on row 1, Team on row 2 */
@media (min-width: 640px) {
  .pricing {
    grid-template-columns: repeat(2, 1fr);
  }
}

/* 3 columns (1024px and wider) */
@media (min-width: 1024px) {
  .pricing {
    grid-template-columns: repeat(3, 1fr);
  }
}

/* ---- Card ---- */
.card {
  display: flex;
  flex-direction: column;
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-top-width: var(--plain-top); /* thinner than 3px */
  border-radius: 12px;
  padding: 1.75rem;

  /* keep grid cells from overflowing their column */
  min-width: 0;
  /* equal height is provided by grid stretch; this keeps content aligned */
}

.card.featured {
  border-top: var(--featured-top) solid var(--accent); /* >= 3px */
  box-shadow: 0 10px 30px rgba(15, 23, 42, 0.08);
}

.card h2 {
  margin: 0 0 0.25rem;
  font-size: 1.35rem;
}

/* ---- Badge ---- */
.badge {
  display: inline-block;
  align-self: center;
  width: max-content;
  background: var(--accent);
  color: #ffffff;
  font-size: 0.8rem;
  font-weight: 700;
  letter-spacing: 0.02em;
  padding: 0.3rem 0.8rem;
  border-radius: 999px;
  margin-bottom: 0.75rem;
}

/* ---- Price ---- */
.price {
  margin: 0 0 1.25rem;
  font-size: 2rem;
  font-weight: 800;
  color: var(--text);
  line-height: 1.1;
}

.price small {
  font-size: 0.95rem;
  font-weight: 600;
  color: var(--muted);
  margin-left: 0.25rem;
}

@media (max-width: 639px) {
  .price { font-size: 1.75rem; }
}

/* ---- Features ---- */
.card ul {
  list-style: none;
  margin: 0 0 1.75rem;
  padding: 0;
  flex: 1 0 auto; /* pushes the CTA to the bottom */
}

.card li {
  position: relative;
  padding: 0.4rem 0 0.4rem 1.7rem;
  color: var(--muted);
}

.card li::before {
  content: "✓";
  position: absolute;
  left: 0;
  top: 0.35rem;
  color: var(--primary);
  font-weight: 700;
}

/* ---- CTA ---- */
.cta {
  display: inline-block;
  width: 100%;
  min-height: 44px;
  min-width: 44px;
  margin-top: auto; /* sticks to the bottom of the card */
  padding: 0.65rem 1.25rem;
  text-align: center;
  text-decoration: none;
  border: 2px solid var(--primary);
  border-radius: 8px;
  background: var(--card-bg);
  color: var(--primary);
  font-weight: 700;
  font-size: 1rem;
  transition: background-color 0.15s ease, color 0.15s ease;
}

.cta:hover {
  background: #eaf1ff;
}

/* Featured card gets a filled primary button */
.card.featured .cta {
  background: var(--primary);
  color: #ffffff;
  border-color: var(--primary);
}

.card.featured .cta:hover {
  background: var(--primary-h);
  border-color: var(--primary-h);
}

.cta:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

/* Ensure the visible checkmark doesn't collide with text on very narrow cards */
@media (max-width: 359px) {
  .card li { font-size: 0.9rem; }
}
```

app.js
```js
// JavaScript is optional for this task: the pricing section works with HTML + CSS only.
//
// Small, harmless enhancement: reinforce the "most popular" context for
// assistive technology users by labelling the featured card. The visible badge
// already shows this to sighted users.
(function () {
  "use strict";

  var featured = document.querySelector(".card.featured");
  if (featured && !featured.hasAttribute("aria-label")) {
    featured.setAttribute("aria-label", "Pro plan, most popular");
  }
})();
```