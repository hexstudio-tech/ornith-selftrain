I'll build the pricing section meeting all requirements. Let me provide the complete content for all three files.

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
        <p class="price">&euro;9<small> / month</small></p>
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
        <p class="price">&euro;19<small> / month</small></p>
        <ul>
          <li>Unlimited projects</li>
          <li>100 GB storage</li>
          <li>Priority support</li>
          <li>Advanced analytics</li>
        </ul>
        <a class="cta" href="#signup-pro">Choose Pro</a>
      </article>

      <article class="card">
        <h2>Team</h2>
        <p class="price">&euro;49<small> / month</small></p>
        <ul>
          <li>Everything in Pro</li>
          <li>Team collaboration</li>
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

app.js
```js
// Progressive enhancement for the pricing "Choose" links.
// The anchors point to placeholder fragments (#signup-basic, etc.) that do
// not exist yet. If a target is missing, prevent the default hash jump
// (which would otherwise change the URL without scrolling anywhere) and
// log the selection instead. If the target later exists, navigation works
// normally.
(function () {
  "use strict";

  function handleCtaClick(event) {
    var link = event.target.closest ? event.target.closest("a.cta") : null;
    if (!link) {
      return;
    }

    var href = link.getAttribute("href");
    if (href && href.charAt(0) === "#" && !document.getElementById(href.slice(1))) {
      event.preventDefault();
      if (window.console) {
        console.log("Plan selected:", link.textContent.trim());
      }
    }
  }

  document.addEventListener("click", handleCtaClick, false);
})();
```