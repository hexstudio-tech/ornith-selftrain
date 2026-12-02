The failure is because the `grid-column: 1 / -1` rule (which places Team on its own row at tablet width) still applies at 1280px. Media queries cascade, so the 1024px query sets 3 columns but doesn't override the third card's full-width span. I need to reset it to `auto` at desktop width.

style.css
```css
*,
*::before,
*::after {
  box-sizing: border-box;
}

:root {
  --accent: #1d4ed8;      /* blue-600: white text contrast ~6.7:1 */
  --accent-dark: #1e3a8a; /* blue-800: white text contrast ~10:1 */
  --text: #1f2937;        /* near-black: on white contrast ~13:1 */
  --text-muted: #4b5563;  /* on white contrast ~7.5:1 */
  --bg: #f9fafb;
  --card-bg: #ffffff;
  --card-featured-bg: #f4f7ff;
  --border: #d1d5db;
}

body {
  margin: 0;
  padding: 2rem 1rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  color: var(--text);
  background: var(--bg);
  line-height: 1.5;
  -webkit-text-size-adjust: 100%;
}

main {
  max-width: 1080px;
  margin: 0 auto;
}

h1 {
  text-align: center;
  font-size: clamp(1.75rem, 4vw, 2.5rem);
  margin: 0 0 1.5rem;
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
  /* Basic and Pro on the first row, Team below spanning the full width */
  .pricing > .card:nth-child(3) {
    grid-column: 1 / -1;
  }
}

@media (min-width: 1024px) {
  .pricing {
    grid-template-columns: repeat(3, 1fr);
  }
  /* Reset Team to a single column slot so all three sit on one row */
  .pricing > .card:nth-child(3) {
    grid-column: auto;
  }
}

.card {
  display: flex;
  flex-direction: column;
  background: var(--card-bg);
  border: 1px solid var(--border);
  border-top: 1px solid var(--border); /* thinner than 3px */
  border-radius: 12px;
  padding: 1.5rem;
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.05);
}

.card.featured {
  background: var(--card-featured-bg);
  border-top: 4px solid var(--accent); /* at least 3px wide */
  box-shadow: 0 6px 18px rgba(29, 78, 216, 0.15);
}

.badge {
  display: inline-block;
  align-self: flex-start;
  background: var(--accent);
  color: #ffffff;
  font-size: 0.8125rem;
  font-weight: 600;
  padding: 0.25rem 0.75rem;
  border-radius: 999px;
  margin-bottom: 0.75rem;
}

.card h2 {
  margin: 0 0 0.5rem;
  font-size: 1.375rem;
}

.price {
  margin: 0 0 1rem;
  font-size: 2rem;
  font-weight: 700;
}

.price small {
  display: inline;
  font-size: 0.9375rem;
  font-weight: 400;
  color: var(--text-muted);
}

.card ul {
  margin: 0 0 1.5rem;
  padding-left: 1.25rem;
  flex: 1 1 auto;
}

.card li {
  margin-bottom: 0.5rem;
}

.cta {
  display: block;
  width: 100%;
  min-height: 44px;
  min-width: 44px;
  margin-top: auto;
  text-align: center;
  text-decoration: none;
  font-weight: 600;
  font-size: 1rem;
  padding: 0.75rem 1.25rem;
  border-radius: 8px;
  background: var(--accent);
  color: #ffffff;
  transition: background-color 0.15s ease-in-out;
}

.card.featured .cta {
  background: var(--accent-dark);
}

.cta:hover {
  background: var(--accent-dark);
}

.card.featured .cta:hover {
  background: #172e6d;
}

.cta:focus-visible {
  outline: 3px solid var(--accent-dark);
  outline-offset: 2px;
}
```

The other files (index.html and app.js) already satisfy their tests, so they're left unchanged.