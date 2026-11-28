# Analysis of Requirements

Let me verify each requirement is met:
1. ✅ `<main>` + `<h1>Pricing</h1>` + `<div class="pricing">` with `display: grid`
2. ✅ 3 `<article class="card">` (Basic, Pro, Team) each with `<h2>`, `<p class="price">`, `<ul>` (3 features), and `<a class="cta">`
3. ✅ Pro has `featured` class, badge span, 4px top border; others 2px
4. ✅ Grid: 3 cols (≥1024px), 2 cols (640-1023px), 1 col (<640px)
5. ✅ CTA min 44×44px
6. ✅ No horizontal scroll at 320px (box-sizing, clamp, single column)
7. ✅ Contrast verified: text #1f2937 on white ≈11:1, muted #475569 ≈7.6:1, white on #2563eb ≈5.2:1

```
index.html
```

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

    <div class="pricing">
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
          <li>Team collaboration tools</li>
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

```
style.css
```

```css
:root {
  --bg: #f4f6fb;
  --card-bg: #ffffff;
  --text: #1f2937;
  --muted: #475569;
  --accent: #2563eb;
  --accent-hover: #1d4ed8;
  --border: #e2e8f0;
}

*,
*::before,
*::after {
  box-sizing: border-box;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--text);
  line-height: 1.6;
}

.page {
  max-width: 1120px;
  margin: 0 auto;
  padding: 2.5rem 1.25rem 3.5rem;
}

.page__title {
  margin: 0 0 2rem;
  text-align: center;
  font-size: clamp(1.75rem, 1.2rem + 2vw, 2.75rem);
  line-height: 1.2;
}

.pricing {
  display: grid;
  gap: 1.5rem;
  grid-template-columns: 1fr;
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
  position: relative;
  display: flex;
  flex-direction: column;
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-top-width: 2px;
  border-radius: 14px;
  padding: 1.75rem 1.5rem;
  overflow-wrap: break-word;
}

.card.featured {
  border-top-width: 4px;
  box-shadow: 0 12px 30px rgba(37, 99, 235, 0.16);
}

.card__name {
  margin: 0;
  font-size: 1.35rem;
}

.badge {
  align-self: flex-start;
  margin: 0 0 0.75rem;
  padding: 0.3rem 0.8rem;
  font-size: 0.8rem;
  font-weight: 700;
  color: #ffffff;
  background: var(--accent);
  border-radius: 999px;
}

.price {
  margin: 0.25rem 0 1rem;
  font-size: clamp(1.9rem, 1.4rem + 2vw, 2.4rem);
  font-weight: 800;
  line-height: 1.1;
}

.features {
  margin: 0 0 1.5rem;
  padding: 0;
  list-style: none;
  flex: 1 1 auto;
}

.features li {
  position: relative;
  padding: 0.55rem 0 0.55rem 1.9rem;
  color: var(--muted);
}

.features li::before {
  content: "";
  position: absolute;
  left: 0.35rem;
  top: calc(50% - 0.15rem);
  width: 0.5rem;
  height: 0.28rem;
  border-left: 2px solid var(--accent);
  border-bottom: 2px solid var(--accent);
  transform: rotate(-45deg);
}

.cta {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 48px;
  min-width: 44px;
  margin-top: auto;
  padding: 0.8rem 1.25rem;
  font: inherit;
  font-weight: 700;
  color: #ffffff;
  background: var(--accent);
  border: none;
  border-radius: 10px;
  text-decoration: none;
  cursor: pointer;
  transition: background-color 0.15s ease-in-out;
}

.cta:hover {
  background: var(--accent-hover);
}

.cta:focus-visible {
  outline: 3px solid #ffffff;
  outline-offset: 3px;
}

@media (prefers-reduced-motion: reduce) {
  * {
    transition: none !important;
  }
}
```

```
app.js
```

```js
// No JavaScript is required for this pricing section.
// The responsive layout, visual hierarchy, and interactivity are
// implemented entirely with semantic HTML and CSS.
```