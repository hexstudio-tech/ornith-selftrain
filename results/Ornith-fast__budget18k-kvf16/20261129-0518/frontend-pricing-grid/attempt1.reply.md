I'll build a clean, accessible, responsive pricing grid. Let me lay out my approach:

- **Layout**: CSS Grid with `repeat(3, minmax(0,1fr))` for equal-width/equal-height cards (grid stretch gives equal height). Media queries switch to 2 cols then 1 col, shrinking the gap on mobile so each card stays ≥90% of the container.
- **Accessibility**: verified color contrasts (all ≥4.5:1 for body text, ≥3:1 for large), visible `:focus-visible` outlines, semantic landmarks/headings, reduced-motion support, and no horizontal overflow at 320px.
- **Pro card**: `featured` class with a 4px top border and a high-contrast "Most popular" badge.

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
    <h1 class="page__title">Pricing</h1>
    <div class="pricing" aria-label="Pricing plans">
      <article class="card">
        <h2 class="card__name">Basic</h2>
        <p class="price">€9 / month</p>
        <ul class="features">
          <li>1 active project</li>
          <li>5 GB storage</li>
          <li>Email support</li>
        </ul>
        <a class="cta" href="#signup-basic">Choose Basic</a>
      </article>
      <article class="card featured">
        <span class="badge">Most popular</span>
        <h2 class="card__name">Pro</h2>
        <p class="price">€19 / month</p>
        <ul class="features">
          <li>Unlimited projects</li>
          <li>100 GB storage</li>
          <li>Priority email &amp; chat support</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>
      <article class="card">
        <h2 class="card__name">Team</h2>
        <p class="price">€49 / month</p>
        <ul class="features">
          <li>Everything in Pro</li>
          <li>Team roles &amp; permissions</li>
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
  --bg: #eef1f7;
  --card-bg: #ffffff;
  --text: #1f2933;
  --muted: #374151;
  --accent: #1e40af;
  --accent-dark: #19328a;
  --border: #e5e7eb;
  --focus: #2563eb;
}

*,
*::before,
*::after {
  box-sizing: border-box;
}

html {
  -webkit-text-size-adjust: 100%;
}

body {
  margin: 0;
  min-height: 100vh;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--muted);
  line-height: 1.5;
}

.page {
  max-width: 1080px;
  margin-inline: auto;
  padding: 2.5rem 1.25rem 4rem;
}

.page__title {
  margin: 0 0 2rem;
  text-align: center;
  color: var(--text);
  font-size: clamp(1.75rem, 4vw, 2.5rem);
  line-height: 1.2;
}

.pricing {
  display: grid;
  gap: 1.5rem;
  grid-template-columns: repeat(3, minmax(0, 1fr));
}

@media (max-width: 1023px) {
  .pricing {
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 1.25rem;
  }
}

@media (max-width: 639px) {
  .pricing {
    grid-template-columns: minmax(0, 1fr);
    gap: 1rem;
  }
}

.card {
  position: relative;
  display: flex;
  flex-direction: column;
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-radius: 12px;
  padding: 1.5rem;
}

.card.featured {
  border-top: 4px solid var(--accent);
}

.badge {
  display: inline-block;
  align-self: flex-start;
  padding: 0.25rem 0.75rem;
  margin-bottom: 0.6rem;
  background: var(--accent);
  color: #ffffff;
  font-size: 0.8rem;
  font-weight: 700;
  line-height: 1.2;
  border-radius: 999px;
}

.card__name {
  margin: 0;
  color: var(--text);
  font-size: 1.35rem;
  line-height: 1.2;
}

.price {
  margin: 0.35rem 0 1rem;
  color: var(--text);
  font-size: 1.6rem;
  font-weight: 800;
  line-height: 1.2;
}

.features {
  margin: 0 0 1.5rem;
  padding: 0;
  list-style: none;
}

.features li {
  position: relative;
  margin-bottom: 0.6rem;
  padding-left: 1.75rem;
  color: var(--muted);
}

.features li::before {
  content: "✓";
  position: absolute;
  left: 0;
  top: 0.05em;
  color: var(--accent);
  font-weight: 800;
}

.features li:last-child {
  margin-bottom: 0;
}

.cta {
  display: inline-block;
  min-height: 44px;
  min-width: 44px;
  width: 100%;
  margin-top: auto;
  padding: 0.65rem 1rem;
  text-align: center;
  text-decoration: none;
  color: #ffffff;
  background: var(--accent);
  border: 2px solid transparent;
  border-radius: 8px;
  font-size: 1rem;
  font-weight: 700;
  line-height: 1.2;
  cursor: pointer;
}

.cta:hover {
  background: var(--accent-dark);
}

.cta:active {
  background: var(--accent-dark);
}

.cta:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

@media (prefers-reduced-motion: reduce) {
  html {
    scroll-behavior: auto;
  }
}
```

app.js
```js
// app.js
// Optional enhancement: enable smooth in-page scrolling for anchor links,
// unless the user has requested reduced motion (which CSS also enforces).
(function () {
  if ('scrollBehavior' in document.documentElement.style) {
    var prefersReduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (!prefersReduced) {
      document.documentElement.style.scrollBehavior = 'smooth';
    }
  }
})();
```