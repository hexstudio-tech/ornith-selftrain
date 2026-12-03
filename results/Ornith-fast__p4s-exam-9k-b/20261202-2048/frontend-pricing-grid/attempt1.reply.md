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

    <p class="sr-only" id="plan-status" role="status" aria-live="polite"></p>

    <div class="pricing">
      <article class="card">
        <h2>Basic</h2>
        <p class="price">€9 / month</p>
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
        <p class="price">€19 / month</p>
        <ul>
          <li>Unlimited projects</li>
          <li>100 GB storage</li>
          <li>Priority support</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>

      <article class="card">
        <h2>Team</h2>
        <p class="price">€49 / month</p>
        <ul>
          <li>Everything in Pro</li>
          <li>Admin dashboard</li>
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
  --bg: #0f172a;
  --card-bg: #ffffff;
  --heading: #0b1220;
  --text: #1e293b;
  --muted: #475569;
  --accent: #2563eb;
  --accent-dark: #1d4ed8;
  --featured-bg: #1e293b;
  --featured-text: #f1f5f9;
  --featured-muted: #cbd5e1;
  --badge-bg: #f59e0b;
  --badge-text: #1e293b;
  --focus: #fbbf24;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
  -webkit-text-size-adjust: 100%;
}

.sr-only {
  position: absolute;
  width: 1px;
  height: 1px;
  padding: 0;
  margin: -1px;
  overflow: hidden;
  clip: rect(0, 0, 0, 0);
  white-space: nowrap;
  border: 0;
}

main {
  max-width: 1080px;
  margin: 0 auto;
  padding: 3rem 1rem;
}

h1 {
  text-align: center;
  font-size: clamp(1.75rem, 4vw, 2.5rem);
  color: #ffffff;
  margin: 0 0 2rem;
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
  background: var(--card-bg);
  color: var(--text);
  border-radius: 12px;
  padding: 1.5rem;
  border-top: 1px solid transparent;
  display: flex;
  flex-direction: column;
  min-width: 0;
  overflow-wrap: break-word;
}

.card h2 {
  margin: 0 0 0.25rem;
  font-size: 1.25rem;
  color: var(--heading);
}

.price {
  font-size: 2rem;
  font-weight: 700;
  margin: 0 0 1rem;
  color: var(--heading);
}

.card ul {
  list-style: none;
  padding: 0;
  margin: 0 0 1.5rem;
  flex: 1 1 auto;
}

.card li {
  padding: 0.4rem 0 0.4rem 1.75rem;
  position: relative;
  color: var(--muted);
}

.card li::before {
  content: "";
  position: absolute;
  left: 0.25rem;
  top: 0.6rem;
  width: 0.5rem;
  height: 0.5rem;
  border-radius: 50%;
  background: var(--accent);
}

.cta {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 44px;
  min-width: 44px;
  padding: 0.75rem 1.25rem;
  margin-top: auto;
  text-decoration: none;
  text-align: center;
  font-weight: 600;
  color: #ffffff;
  background: var(--accent);
  border-radius: 8px;
  transition: background-color 0.15s ease-in-out;
}

.cta:hover {
  background: var(--accent-dark);
}

.cta:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

/* Featured card */
.card.featured {
  background: var(--featured-bg);
  color: var(--featured-text);
  border-top: 4px solid var(--badge-bg);
  position: relative;
}

.card.featured h2,
.card.featured .price {
  color: #ffffff;
}

.card.featured li {
  color: var(--featured-muted);
}

.card.featured li::before {
  background: var(--badge-bg);
}

.card.featured .cta {
  background: var(--badge-bg);
  color: var(--badge-text);
}

.card.featured .cta:hover {
  background: #d97706;
}

.card.featured .cta:focus-visible {
  outline-color: #ffffff;
}

.badge {
  position: absolute;
  top: -14px;
  left: 50%;
  transform: translateX(-50%);
  background: var(--badge-bg);
  color: var(--badge-text);
  font-size: 0.8rem;
  font-weight: 700;
  padding: 0.25rem 0.8rem;
  border-radius: 999px;
  white-space: nowrap;
}
```

app.js
```js
// Lightweight enhancement (no frameworks): announce the chosen plan
// to assistive technology via the polite live region.
document.addEventListener("DOMContentLoaded", function () {
  var status = document.getElementById("plan-status");
  var links = document.querySelectorAll(".pricing .cta");

  links.forEach(function (link) {
    link.addEventListener("click", function (event) {
      event.preventDefault();
      if (status) {
        status.textContent = "You chose " + link.textContent.trim() + ".";
      }
    });
  });
});
```