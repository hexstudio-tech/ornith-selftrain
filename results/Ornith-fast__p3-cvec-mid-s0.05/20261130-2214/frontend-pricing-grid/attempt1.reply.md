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
    <p class="subtitle">Choose the plan that fits your needs. No hidden fees.</p>

    <div class="pricing">
      <article class="card" id="signup-basic">
        <h2>Basic</h2>
        <p class="price"><span>€9</span> <small>/ month</small></p>
        <ul>
          <li>
            <svg class="check" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path fill="currentColor" d="M9 16.17 4.83 12l-1.42 1.41L9 19 21 7l-1.41-1.41z"/></svg>
            <span>1 project</span>
          </li>
          <li>
            <svg class="check" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path fill="currentColor" d="M9 16.17 4.83 12l-1.42 1.41L9 19 21 7l-1.41-1.41z"/></svg>
            <span>5 GB storage</span>
          </li>
          <li>
            <svg class="check" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path fill="currentColor" d="M9 16.17 4.83 12l-1.42 1.41L9 19 21 7l-1.41-1.41z"/></svg>
            <span>Email support</span>
          </li>
        </ul>
        <a class="cta" href="#signup-basic">Choose Basic</a>
      </article>

      <article class="card featured" id="signup-pro">
        <span class="badge">Most popular</span>
        <h2>Pro</h2>
        <p class="price"><span>€29</span> <small>/ month</small></p>
        <ul>
          <li>
            <svg class="check" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path fill="currentColor" d="M9 16.17 4.83 12l-1.42 1.41L9 19 21 7l-1.41-1.41z"/></svg>
            <span>Unlimited projects</span>
          </li>
          <li>
            <svg class="check" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path fill="currentColor" d="M9 16.17 4.83 12l-1.42 1.41L9 19 21 7l-1.41-1.41z"/></svg>
            <span>100 GB storage</span>
          </li>
          <li>
            <svg class="check" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path fill="currentColor" d="M9 16.17 4.83 12l-1.42 1.41L9 19 21 7l-1.41-1.41z"/></svg>
            <span>Priority support</span>
          </li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>

      <article class="card" id="signup-team">
        <h2>Team</h2>
        <p class="price"><span>€79</span> <small>/ month</small></p>
        <ul>
          <li>
            <svg class="check" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path fill="currentColor" d="M9 16.17 4.83 12l-1.42 1.41L9 19 21 7l-1.41-1.41z"/></svg>
            <span>Unlimited projects</span>
          </li>
          <li>
            <svg class="check" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path fill="currentColor" d="M9 16.17 4.83 12l-1.42 1.41L9 19 21 7l-1.41-1.41z"/></svg>
            <span>1 TB storage</span>
          </li>
          <li>
            <svg class="check" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path fill="currentColor" d="M9 16.17 4.83 12l-1.42 1.41L9 19 21 7l-1.41-1.41z"/></svg>
            <span>Dedicated manager</span>
          </li>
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
  --bg: #f7fafc;
  --card-bg: #ffffff;
  --navy: #1a365d;
  --text: #1a202c;
  --muted: #2d3748;
  --border: #cbd5e0;
  --light-rule: #edf2f7;
  --accent: #f6ad55;
}

* {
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
  -webkit-text-size-adjust: 100%;
}

.page {
  max-width: 1100px;
  margin: 0 auto;
  padding: 3rem 1.25rem;
}

h1 {
  text-align: center;
  font-size: clamp(2rem, 5vw, 2.75rem);
  margin: 0 0 0.5rem;
  color: var(--navy);
}

.subtitle {
  text-align: center;
  max-width: 600px;
  margin: 0 auto 2.5rem;
  color: var(--muted);
  font-size: 1.1rem;
}

.pricing {
  display: grid;
  gap: 1.5rem;
  grid-template-columns: 1fr;
}

.card {
  position: relative;
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-top: 2px solid var(--navy);
  border-radius: 12px;
  padding: 2rem 1.75rem;
  display: flex;
  flex-direction: column;
  min-height: 0;
}

.card h2 {
  margin: 0 0 0.5rem;
  font-size: 1.5rem;
}

.price {
  font-size: 2.25rem;
  font-weight: 800;
  margin: 0 0 1.25rem;
  color: var(--text);
}

.price small {
  font-size: 1rem;
  font-weight: 500;
  color: var(--muted);
}

.card ul {
  list-style: none;
  margin: 0 0 1.75rem;
  padding: 0;
  flex: 1 1 auto;
}

.card li {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  padding: 0.5rem 0;
  color: var(--muted);
  border-bottom: 1px solid var(--light-rule);
}

.card li:last-child {
  border-bottom: 0;
}

.check {
  flex: 0 0 auto;
  width: 1.1rem;
  height: 1.1rem;
  color: var(--navy);
}

.cta {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 44px;
  min-width: 44px;
  padding: 0.9rem 1.5rem;
  margin-top: auto;
  border-radius: 8px;
  text-decoration: none;
  font-weight: 700;
  font-size: 1.05rem;
  background: var(--navy);
  color: #ffffff;
  border: 2px solid transparent;
  transition: transform 0.12s ease, box-shadow 0.12s ease;
}

.cta:hover {
  transform: translateY(-2px);
  box-shadow: 0 8px 20px rgba(26, 54, 93, 0.25);
}

.cta:active {
  transform: translateY(0);
}

.cta:focus-visible {
  outline: 3px solid #3182ce;
  outline-offset: 2px;
}

/* Featured card */
.card.featured {
  border-top: 4px solid var(--accent);
  background: var(--navy);
  color: #ffffff;
}

.card.featured h2 {
  color: #ffffff;
}

.card.featured .price {
  color: #ffffff;
}

.card.featured .price small {
  color: #cbd5e0;
}

.card.featured ul li {
  color: #e2e8f0;
  border-bottom-color: rgba(255, 255, 255, 0.15);
}

.card.featured .check {
  color: var(--accent);
}

.card.featured .cta {
  background: #ffffff;
  color: var(--navy);
}

.card.featured .cta:focus-visible {
  outline-color: var(--accent);
}

/* Badge */
.badge {
  position: absolute;
  top: -0.9rem;
  left: 50%;
  transform: translateX(-50%);
  background: var(--accent);
  color: var(--text);
  font-weight: 700;
  font-size: 0.85rem;
  padding: 0.35rem 1rem;
  border-radius: 999px;
  white-space: nowrap;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.15);
}

/* 2 columns: 640px - 1023px */
@media (min-width: 640px) {
  .pricing {
    grid-template-columns: repeat(2, 1fr);
  }
}

/* 3 columns: 1024px and wider */
@media (min-width: 1024px) {
  .pricing {
    grid-template-columns: repeat(3, 1fr);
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
// Progressive enhancement: smooth-scroll to the selected plan and focus it.
(function () {
  'use strict';

  var reduceMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  document.addEventListener('click', function (event) {
    var link = event.target.closest && event.target.closest('a[href^="#"]');
    if (!link) return;

    var id = link.getAttribute('href').slice(1);
    var target = id ? document.getElementById(id) : null;

    if (target) {
      event.preventDefault();
      target.scrollIntoView({
        behavior: reduceMotion ? 'auto' : 'smooth',
        block: 'center'
      });
      target.focus({ preventScroll: true });
    }
  });
})();
```