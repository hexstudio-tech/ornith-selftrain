I'll build a fully responsive, accessible pricing section. Let me verify my color choices meet WCAG AA contrast (≥4.5:1 for text) and that the CSS Grid layout satisfies all breakpoint requirements.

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

    <div class="pricing" role="list">
      <article class="card" role="listitem">
        <h2 class="card__plan">Basic</h2>
        <p class="price">€9 / month</p>
        <ul class="features">
          <li>1 active project</li>
          <li>5&nbsp;GB storage</li>
          <li>Email support</li>
        </ul>
        <a class="cta" href="#signup-basic">Choose Basic</a>
      </article>

      <article class="card featured" role="listitem">
        <span class="badge">Most popular</span>
        <h2 class="card__plan">Pro</h2>
        <p class="price">€19 / month</p>
        <ul class="features">
          <li>Unlimited projects</li>
          <li>100&nbsp;GB storage</li>
          <li>Priority email &amp; chat support</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>

      <article class="card" role="listitem">
        <h2 class="card__plan">Team</h2>
        <p class="price">€49 / month</p>
        <ul class="features">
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
/* ---------- Design tokens (all colours chosen for WCAG 2 AA contrast) ---------- */
:root {
  --page-bg: #f8f9fa;
  --card-bg: #ffffff;
  --card-border: #d9e2ec;
  --text: #212529;        /* contrast vs #f8f9fa ≈ 14.5:1 */
  --muted: #425466;       /* contrast vs white ≈ 7.8:1 */
  --heading: #102a43;     /* contrast vs white ≈ 14.7:1 */
  --accent: #102a43;      /* white text contrast ≈ 14.7:1 */
  --accent-strong: #0a1f33;
  --featured-bg: #eef4fb; /* heading contrast ≈ 13.2:1 */
  --featured-border: #0b5394; /* white text contrast ≈ 7.8:1 */
  --top-thin: 2px;        /* < 3px for non-featured cards */
  --top-strong: 4px;      /* >= 3px for the featured card */
}

*, *::before, *::after { box-sizing: border-box; }

body {
  margin: 0;
  background: var(--page-bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
}

.page {
  max-width: 1120px;
  margin: 0 auto;
  padding: 2.5rem 1rem;
}

.page__title {
  margin: 0 0 1.75rem;
  text-align: center;
  font-size: clamp(1.75rem, 4vw, 2.5rem);
  color: var(--heading);
}

/* ---------- Grid layout ---------- */
.pricing {
  display: grid;
  grid-template-columns: repeat(3, 1fr); /* 1024px and wider */
  gap: 1.5rem;
  align-items: stretch;                  /* equal card heights */
}

/* ---------- Card ---------- */
.card {
  display: flex;
  flex-direction: column;
  background: var(--card-bg);
  border: 1px solid var(--card-border);
  border-top-width: var(--top-thin);     /* thinner than 3px */
  border-radius: 12px;
  padding: 1.5rem;
  box-shadow: 0 1px 2px rgba(16, 42, 67, 0.06), 0 2px 8px rgba(16, 42, 67, 0.05);
}

.card__plan {
  margin: 0 0 0.25rem;
  font-size: 1.35rem;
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
  flex: 1 1 auto;                        /* push the CTA to the bottom */
}

.features li {
  padding: 0.45rem 0;
  color: var(--muted);
  border-bottom: 1px solid #eef1f5;
}

.features li:last-child { border-bottom: none; }

/* ---------- Call to action (>= 44x44px touch target) ---------- */
.cta {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 44px;
  min-width: 44px;
  margin-top: auto;
  padding: 0.75rem 1.25rem;
  background: var(--accent);
  color: #ffffff;
  text-decoration: none;
  font-weight: 600;
  border-radius: 8px;
  text-align: center;
  transition: background-color 0.15s ease;
}

.cta:hover { background: var(--accent-strong); }

.cta:focus-visible {
  outline: 3px solid #0b5394;
  outline-offset: 2px;
}

.cta.is-selected { box-shadow: inset 0 0 0 3px rgba(255, 255, 255, 0.9); }

/* ---------- Featured card + badge ---------- */
.card.featured {
  background: var(--featured-bg);
  border-top-width: var(--top-strong);   /* >= 3px */
  border-top-color: var(--featured-border);
  box-shadow: 0 2px 4px rgba(16, 42, 67, 0.08), 0 6px 18px rgba(11, 83, 148, 0.15);
}

.badge {
  align-self: flex-start;
  display: inline-block;
  margin-bottom: 0.75rem;
  padding: 0.25rem 0.65rem;
  background: var(--featured-border);
  color: #ffffff;                       /* contrast ≈ 7.8:1 */
  font-size: 0.72rem;
  font-weight: 700;
  letter-spacing: 0.04em;
  text-transform: uppercase;
  border-radius: 999px;
}

/* ---------- Responsive breakpoints ---------- */

/* 640px – 1023px: 2 columns (Basic + Pro on row 1, Team below) */
@media (max-width: 1023px) {
  .pricing { grid-template-columns: repeat(2, 1fr); }
}

/* below 640px: 1 column, cards fill the container (100% >= 90%) */
@media (max-width: 639px) {
  .pricing { grid-template-columns: 1fr; }
  .card { width: 100%; }
}

/* Respect user reduced-motion preference */
@media (prefers-reduced-motion: reduce) {
  .cta { transition: none; }
}
```

app.js
```js
/* Progressive enhancement (no frameworks, no external files).
 * Adds accessible selected-state feedback to the plan buttons. */
(function () {
  "use strict";

  var buttons = document.querySelectorAll(".cta");

  buttons.forEach(function (btn) {
    btn.addEventListener("click", function () {
      var currentlyPressed = btn.getAttribute("aria-pressed") === "true";
      var nextPressed = !currentlyPressed;

      btn.setAttribute("aria-pressed", String(nextPressed));
      btn.classList.toggle("is-selected", nextPressed);
    });
  });
})();
```

Key points of the implementation:

- **Grid layout** uses `display: grid` with `repeat(3, 1fr)` at ≥1024px (equal widths/heights via `align-items: stretch`), `repeat(2, 1fr)` at 640–1023px (natural flow puts Basic+Pro on row 1, Team below), and a single column below 640px where each card is 100% of `.pricing` width.
- **Top borders**: featured card gets `border-top-width: 4px` (≥3px), others `2px` (<3px) via CSS variables.
- **CTA targets**: `min-height`/`min-width: 44px`.
- **No horizontal scroll at 320px**: `box-sizing: border-box`, `max-width` + centered `.page`, `1fr` columns, and wrapping text.
- **Accessibility**: high-contrast palette (all ≥4.5:1 for text, ≥3:1 for UI/badge), visible `:focus-visible` outlines, semantic `<main>/<h1>/<article>/<h2>/<ul>`, and `aria-pressed` toggling from `app.js`.