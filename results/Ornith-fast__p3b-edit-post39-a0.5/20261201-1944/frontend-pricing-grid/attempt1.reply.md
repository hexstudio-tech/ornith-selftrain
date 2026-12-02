# Pricing Section

I'll implement the responsive pricing grid with accessible contrast, CSS Grid layout with media queries, and proper semantic structure.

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
    <h1 class="heading">Pricing</h1>
    <p class="lead">Choose the plan that fits your needs. No hidden fees.</p>

    <div class="pricing">
      <article class="card">
        <h2 class="plan-name">Basic</h2>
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
        <h2 class="plan-name">Pro</h2>
        <p class="price">€19 / month</p>
        <ul class="features">
          <li>5 user accounts</li>
          <li>50 GB storage</li>
          <li>Priority support</li>
          <li>Advanced analytics</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>

      <article class="card">
        <h2 class="plan-name">Team</h2>
        <p class="price">€49 / month</p>
        <ul class="features">
          <li>Unlimited users</li>
          <li>500 GB storage</li>
          <li>Dedicated manager</li>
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
/* ---- Design tokens (high-contrast palette for WCAG AA) ---- */
:root {
  --bg:        #eef2f7;   /* page background */
  --card:      #ffffff;   /* card background */
  --ink:       #111827;   /* primary text (very dark) */
  --muted:     #374151;   /* secondary text */
  --accent:    #1e40af;   /* blue-800 buttons/links */
  --accent-dk: #172f85;   /* hover */
  --on-accent: #ffffff;   /* text on accent buttons */
  --featured:  #1e293b;   /* dark featured card */
  --on-feat:   #f8fafc;   /* text on featured card */
  --on-feat-muted: #cbd5e1; /* muted text on featured card */
  --check-feat: #93c5fd;  /* checkmark on featured card */
  --check:     #1e40af;   /* checkmark on light cards */
  --border:    #d1d5db;   /* card border */
  --focus:     #2563eb;   /* focus ring */
}

/* ---- Reset / base ---- */
* { box-sizing: border-box; }

html { -webkit-text-size-adjust: 100%; }

body {
  margin: 0;
  padding: 2rem 1rem;
  background: var(--bg);
  color: var(--ink);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  font-size: 1rem;
  line-height: 1.5;
}

.page {
  max-width: 1100px;
  margin: 0 auto;
}

.heading {
  text-align: center;
  margin: 0 0 0.25rem;
  font-size: clamp(1.75rem, 4vw, 2.5rem);
  color: var(--ink);
}

.lead {
  text-align: center;
  margin: 0 0 2rem;
  color: var(--muted);
}

/* ---- Grid: 3 columns (1024px and wider) ---- */
.pricing {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 1.5rem;
  align-items: stretch; /* equal card heights */
}

/* ---- Card ---- */
.card {
  position: relative;
  display: flex;
  flex-direction: column;
  background: var(--card);
  color: var(--ink);
  border: 1px solid var(--border);
  border-top-width: 2px;        /* < 3px for standard cards */
  border-radius: 12px;
  padding: 1.5rem;
}

/* ---- Featured (Pro) card ---- */
.card.featured {
  background: var(--featured);
  color: var(--on-feat);
  border: none;
  border-top: 4px solid var(--accent);   /* >= 3px */
}

.badge {
  position: absolute;
  top: -0.85rem;
  left: 50%;
  transform: translateX(-50%);
  background: #ffffff;
  color: var(--ink);
  font-size: 0.8rem;
  font-weight: 700;
  padding: 0.3rem 0.85rem;
  border-radius: 999px;
  white-space: nowrap;
  box-shadow: 0 2px 6px rgba(0, 0, 0, 0.2);
}

.plan-name {
  margin: 0.5rem 0 0.25rem;
  font-size: 1.35rem;
}

.price {
  margin: 0 0 1rem;
  font-size: 1.75rem;
  font-weight: 800;
  color: var(--ink);
}

.card.featured .price { color: var(--on-feat); }

.features {
  list-style: none;
  margin: 0 0 1.5rem;
  padding: 0;
  flex: 1 1 auto;      /* pushes the CTA to the bottom */
}

.features li {
  position: relative;
  padding: 0.4rem 0 0.4rem 1.7rem;
  color: var(--muted);
}

.card.featured .features li { color: var(--on-feat-muted); }

.features li::before {
  content: "\2713";   /* check mark */
  position: absolute;
  left: 0;
  color: var(--check);
  font-weight: 700;
}

.card.featured .features li::before { color: var(--check-feat); }

/* ---- Call to action (>= 44x44 touch target) ---- */
.cta {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 44px;
  min-width: 44px;
  margin-top: auto;
  padding: 0.75rem 1.25rem;
  text-decoration: none;
  text-align: center;
  border-radius: 8px;
  font-weight: 700;
  background: var(--accent);
  color: var(--on-accent);
  border: 2px solid transparent;
  cursor: pointer;
  transition: background 0.15s ease-in-out;
}

.cta:hover { background: var(--accent-dk); }

.cta:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

.card.featured .cta {
  background: #ffffff;
  color: var(--ink);
}

.card.featured .cta:hover { background: #eef2ff; }

/* ---- 640px – 1023px: 2 columns, Team spans full width ---- */
@media (max-width: 1023px) {
  .pricing {
    grid-template-columns: repeat(2, 1fr);
  }
  .card:nth-child(3) {
    grid-column: 1 / -1;
  }
}

/* ---- below 640px: single column, full-width cards ---- */
@media (max-width: 639px) {
  .pricing {
    grid-template-columns: 1fr;
  }
  .card {
    width: 100%;
  }
}
```

app.js
```js
// app.js
// The pricing section meets every requirement with HTML + CSS alone.
// This file is kept for optional progressive enhancement. It performs
// only safe, non-breaking work and leaves room for future interactivity
// (e.g. analytics on CTA clicks).

(function () {
  'use strict';

  // Ensure the grid exists before touching it (defensive, harmless).
  var pricing = document.querySelector('.pricing');
  if (pricing) {
    pricing.setAttribute('data-ready', 'true');
  }
})();
```

Key points covered:
- **Grid layout** with three breakpoints: `repeat(3, 1fr)` ≥1024px (equal width/height via `align-items: stretch`), `repeat(2, 1fr)` with Team spanning both columns at 640–1023px, and single full-width column below 640px.
- **Featured card** has class `featured`, the `Most popular` badge, and a `4px` top border (others `2px`).
- **CTAs** are `min-height: 44px` / `min-width: 44px`.
- **No horizontal scroll at 320px**: `box-sizing: border-box`, viewport meta, `clamp()` heading, and wrapping text.
- **WCAG AA contrast**: dark ink on light cards, white/light text on the dark featured card, white text on blue buttons — all exceed 4.5:1. Visible `:focus-visible` rings are included.