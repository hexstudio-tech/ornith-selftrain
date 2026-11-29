I'll implement all the requirements. Let me build the complete files.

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
    <div class="pricing" role="region" aria-label="Pricing plans">
      <article class="card">
        <h2 class="card__name">Basic</h2>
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
        <h2 class="card__name">Pro</h2>
        <p class="price">€19 / month</p>
        <ul class="features">
          <li>5 user accounts</li>
          <li>50 GB storage</li>
          <li>Priority email &amp; chat support</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>

      <article class="card">
        <h2 class="card__name">Team</h2>
        <p class="price">€49 / month</p>
        <ul class="features">
          <li>Unlimited users</li>
          <li>500 GB storage</li>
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
  --bg: #f4f6f8;
  --card-bg: #ffffff;
  --card-bg-featured: #f5f7ff;
  --text: #1f2937;
  --muted: #374151;
  --heading: #111827;
  --border: #d1d5db;
  --primary: #1e40af;
  --primary-hover: #1e3a8a;
  --badge-bg: #15803d;
  --focus: #facc15;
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
  padding: 2rem 1rem;
}

.page {
  max-width: 1100px;
  margin: 0 auto;
}

.page__title {
  text-align: center;
  font-size: clamp(1.6rem, 4vw, 2.25rem);
  margin: 0 0 1.5rem;
  color: var(--heading);
}

.pricing {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 1.5rem;
  align-items: stretch;
}

.card {
  position: relative;
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-top: 2px solid var(--border);
  border-radius: 12px;
  padding: 1.5rem;
  display: flex;
  flex-direction: column;
  min-width: 0;
}

.card.featured {
  border-top: 4px solid var(--primary);
  background: var(--card-bg-featured);
}

.badge {
  position: absolute;
  top: -14px;
  left: 50%;
  transform: translateX(-50%);
  background: var(--badge-bg);
  color: #ffffff;
  font-size: 0.75rem;
  font-weight: 700;
  padding: 0.25rem 0.75rem;
  border-radius: 999px;
  white-space: nowrap;
}

.card__name {
  margin: 0.5rem 0 0.25rem;
  font-size: 1.4rem;
  color: var(--heading);
}

.price {
  margin: 0 0 1rem;
  font-size: 1.75rem;
  font-weight: 700;
  color: var(--heading);
}

.features {
  list-style: none;
  margin: 0 0 1.5rem;
  padding: 0;
  flex: 1;
}

.features li {
  padding: 0.4rem 0;
  color: var(--muted);
  border-bottom: 1px solid var(--border);
}

.features li:last-child {
  border-bottom: 0;
}

.cta {
  display: inline-block;
  min-height: 44px;
  min-width: 44px;
  text-align: center;
  text-decoration: none;
  font-weight: 600;
  color: #ffffff;
  background: var(--primary);
  border: 0;
  border-radius: 8px;
  padding: 0.75rem 1rem;
  margin-top: auto;
}

.cta:hover {
  background: var(--primary-hover);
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
  * {
    animation-duration: 0.01ms !important;
  }
}
```

app.js
```js
// Progressive enhancement: announce the active pricing region to
// assistive technologies when it gains focus.
document.addEventListener('DOMContentLoaded', function () {
  var region = document.querySelector('.pricing');
  if (!region) {
    return;
  }

  region.setAttribute('aria-live', 'polite');

  region.addEventListener('focusin', function () {
    region.setAttribute('aria-label', 'Pricing plans. Basic 9 euro per month. Pro 19 euro per month, most popular. Team 49 euro per month.');
  });
});
```

### Notes on how each requirement is met

1. **`<main>` + `<h1>` + grid container** — `<main class="page">` wraps `<h1 class="page__title">Pricing</h1>` and `<div class="pricing">` with `display: grid`.
2. **Three cards in order** — Basic, Pro, Team, each with `<h2>`, `<p class="price">`, a `<ul>` of 3 features, and a `<a class="cta">` with the required `href`/text.
3. **Pro featured** — Pro's `<article>` has `class="card featured"`, a visible `.badge` ("Most popular"), `border-top: 4px` (≥3px) while the others use `border-top: 2px` (<3px).
4. **Responsive grid** — `repeat(3, 1fr)` at ≥1024px; `repeat(2, 1fr)` at 640–1023px (auto-flow row places Basic/Pro first, Team below); single column below 640px where cards are `width: 100%` (≥90%). Grid `stretch` guarantees equal height/width within tolerance.
5. **CTA size** — `min-height: 44px; min-width: 44px;`.
6. **No horizontal scroll at 320px** — `box-sizing: border-box`, `max-width` on `.page`, single-column layout, and `min-width: 0` prevent overflow.
7. **Accessibility** — high-contrast colors (white on `#1e40af` ≈ 8.7:1, white on `#15803d` ≈ 5:1, dark headings on light backgrounds all exceed 4.5:1), visible `:focus-visible` outline, semantic landmarks/lists, `lang="en"`, and a live-region announcement.