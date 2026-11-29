Here is the complete implementation.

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
          <li>1 project</li>
          <li>5&nbsp;GB storage</li>
          <li>Community support</li>
          <li>Up to 2 members</li>
        </ul>
        <a class="cta" href="#signup-basic">Choose Basic</a>
      </article>

      <article class="card featured">
        <span class="badge">Most popular</span>
        <h2>Pro</h2>
        <p class="price">€19 / month</p>
        <ul>
          <li>Unlimited projects</li>
          <li>100&nbsp;GB storage</li>
          <li>Priority email support</li>
          <li>Up to 20 members</li>
          <li>Analytics dashboard</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>

      <article class="card">
        <h2>Team</h2>
        <p class="price">€49 / month</p>
        <ul>
          <li>Everything in Pro</li>
          <li>Unlimited storage</li>
          <li>Dedicated account manager</li>
          <li>Unlimited members</li>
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
/* ---- Design tokens -------------------------------------------------- */
:root {
  --bg:            #ffffff;
  --text:          #111827; /* near-black, high contrast on white/very-light */
  --muted:         #374151; /* ~10:1 on white */
  --card-border:   #e5e7eb;
  --accent:        #4338ca; /* indigo: white text ~7.9:1 */
  --accent-dark:   #1e40af;
  --featured-bg:   #f5f3ff;
}

/* ---- Base ----------------------------------------------------------- */
* { box-sizing: border-box; }

html, body { margin: 0; padding: 0; }

body {
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  color: var(--text);
  background: var(--bg);
  line-height: 1.5;
}

main {
  max-width: 1080px;
  margin: 0 auto;
  padding: 3rem 1.25rem;
}

h1 {
  text-align: center;
  font-size: clamp(1.6rem, 1.2rem + 2vw, 2.25rem);
  margin: 0 0 2rem;
}

/* ---- Grid ----------------------------------------------------------- */
.pricing {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 1.5rem;
  align-items: stretch; /* equal height within a row */
}

/* ---- Card ----------------------------------------------------------- */
.card {
  position: relative;
  display: flex;
  flex-direction: column;
  background: var(--bg);
  border: 1px solid var(--card-border);
  border-top: 2px solid var(--card-border); /* thinner than 3px */
  border-radius: 12px;
  padding: 1.5rem;
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.05), 0 2px 4px rgba(0, 0, 0, 0.05);
}

.card h2 {
  margin: 0 0 0.25rem;
  font-size: 1.35rem;
}

.price {
  margin: 0 0 1rem;
  font-size: 2rem;
  font-weight: 700;
}

.card ul {
  list-style: none;
  margin: 0 0 1.5rem;
  padding: 0;
  flex: 1 1 auto; /* push the CTA to the bottom */
}

.card li {
  padding: 0.5rem 0;
  color: var(--muted);
  border-top: 1px solid var(--card-border);
}

.card li:first-child { border-top: none; }

/* ---- Call-to-action ------------------------------------------------- */
.cta {
  display: block;
  min-height: 44px;
  min-width: 44px;
  width: 100%;
  margin-top: auto;
  padding: 0.75rem 1.25rem;
  text-align: center;
  text-decoration: none;
  color: #ffffff;
  background: var(--text);
  border: 2px solid transparent; /* reserve space to avoid shift on focus */
  border-radius: 8px;
  font-weight: 600;
}

.cta:hover  { background: #000000; }
.cta:active { background: #27272a; }

.cta:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

/* ---- Featured card -------------------------------------------------- */
.card.featured {
  background: var(--featured-bg);
  border-top: 4px solid var(--accent); /* at least 3px */
  box-shadow: 0 4px 6px rgba(0, 0, 0, 0.08), 0 10px 18px rgba(67, 56, 202, 0.12);
}

.card .badge {
  position: absolute;
  top: 0;
  left: 50%;
  transform: translate(-50%, -50%);
  background: var(--accent);
  color: #ffffff;
  font-size: 0.8rem;
  font-weight: 700;
  padding: 0.3rem 0.85rem;
  border-radius: 999px;
  white-space: nowrap;
}

.card.featured .cta { background: var(--accent); }
.card.featured .cta:hover  { background: var(--accent-dark); }
.card.featured .cta:active { background: #3730a3; }

/* ---- Responsive: 640px - 1023px => 2 columns ------------------------ */
@media (max-width: 1023px) {
  .pricing { grid-template-columns: repeat(2, 1fr); }
}

/* ---- Responsive: < 640px => 1 column, cards nearly full width ------- */
@media (max-width: 639px) {
  .pricing { grid-template-columns: 1fr; }
  .card { width: 100%; }
}

/* ---- Respect reduced-motion preferences ----------------------------- */
@media (prefers-reduced-motion: reduce) {
  * { animation: none !important; transition: none !important; }
}
```

app.js
```js
/*
 * The pricing section is fully functional with plain HTML + CSS.
 * This file is intentionally minimal: it only wires up a tiny,
 * non-intrusive enhancement that keeps the section accessible and
 * does not change the markup or layout.
 */
(function () {
  "use strict";

  // Ensure the interactive CTA links are reachable and focusable even
  // if JavaScript is toggled on a page that started without them.
  function ensureCtaFocusability() {
    document.querySelectorAll(".cta").forEach(function (cta) {
      if (!cta.hasAttribute("tabindex")) {
        cta.setAttribute("tabindex", "0");
      }
    });
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", ensureCtaFocusability);
  } else {
    ensureCtaFocusability();
  }
})();
```

Notes on how the requirements are met:
- **Grid layout**: `.pricing` uses `display: grid`; `align-items: stretch` makes all cards in a row equal height, and `repeat(3, 1fr)` makes them equal width.
- **Breakpoints**: default = 3 columns (≥1024px); `max-width: 1023px` = 2 columns (Basic + Pro top, Team below, via natural flow); `max-width: 639px` = 1 column, cards at `width: 100%` (≥90% of `.pricing`).
- **Border**: featured card `border-top: 4px` (≥3px); others `2px` (<3px).
- **Badge**: visible pill with white-on-indigo contrast (~7.9:1) inside the featured card.
- **CTA sizing**: `min-height`/`min-width: 44px`; `width: 100%` keeps it ≥44px wide.
- **No horizontal scroll at 320px**: `box-sizing: border-box`, `max-width` main, and 1-column flow keep content inside the viewport.
- **Accessibility**: dark text on light backgrounds (all ≥ 4.5:1), visible keyboard focus outline, `<main>` landmark, single `<h1>`, and `prefers-reduced-motion` support.