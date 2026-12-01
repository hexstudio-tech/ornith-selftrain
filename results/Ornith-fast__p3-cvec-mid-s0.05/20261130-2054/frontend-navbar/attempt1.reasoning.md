Let me build the complete files.

index.html - header with site-name link, nav aria-label="Main", toggle button, ul with 4 links, main with h1.

style.css - responsive, accessible, good contrast.

app.js - toggle logic, Escape handling, focus management.

Let me think about the structure.

HTML:
```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Acme — Accessible Header</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <header class="site-header">
    <div class="site-header__inner">
      <a class="site-header__brand" href="#home">Acme</a>

      <button
        id="menu-toggle"
        class="site-header__toggle"
        aria-controls="primary-nav"
        aria-expanded="false"
      >Menu</button>

      <nav aria-label="Main">
        <ul id="primary-nav" class="primary-nav">
          <li><a href="#home">Home</a></li>
          <li><a href="#about">About</a></li>
          <li><a href="#pricing">Pricing</a></li>
          <li><a href="#contact">Contact</a></li>
        </ul>
      </nav>
    </div>
  </header>

  <main>
    <h1>Welcome to Acme</h1>
    <p>Responsive, accessible site header.</p>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

CSS:

Contrast: dark text on light background. Let me use a header background of #1a1a2e (dark navy) with white text. White on #1a1a2e: contrast ratio. #1a1a2e = rgb(26,26,46). White = (255,255,255). Luminance of white ~ 1.0. Dark: compute.

Actually let me just pick good colors.

Header bg: #1f2937 (dark slate). Text white. Contrast is high.

Body: white bg, dark text #111827.

Let me write CSS.

```css
*, *::before, *::after { box-sizing: border-box; }

:root {
  --header-bg: #1f2937;
  --header-fg: #f9fafb;
  --accent: #60a5fa;
  --body-bg: #ffffff;
  --text: #111827;
}

body {
  margin: 0;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  color: var(--text);
  background: var(--body-bg);
  line-height: 1.5;
}

.site-header {
  background: var(--header-bg);
  color: var(--header-fg);
  position: sticky;
  top: 0;
  z-index: 100;
}

.site-header__inner {
  max-width: 1100px;
  margin: 0 auto;
  padding: 0.75rem 1rem;
  display: flex;
  align-items: center;
  gap: 1rem;
}

.site-header__brand {
  font-size: 1.35rem;
  font-weight: 700;
  color: var(--header-fg);
  text-decoration: none;
  white-space: nowrap;
}
.site-header__brand:hover { color: var(--accent); }

/* Toggle button - hidden on large screens */
.site-header__toggle {
  display: none;
  align-items: center;
  gap: 0.5rem;
  padding: 0.5rem 0.9rem;
  font-size: 1rem;
  font-weight: 600;
  color: var(--header-fg);
  background: #374151;
  border: 1px solid #4b5563;
  border-radius: 0.5rem;
  cursor: pointer;
}
.site-header__toggle:hover { background: #4b5563; }
.site-header__toggle:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

/* Nav - horizontal on large screens */
.primary-nav {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  gap: 0.5rem;
  margin-left: auto;
}
.primary-nav a {
  display: block;
  padding: 0.5rem 0.85rem;
  color: var(--header-fg);
  text-decoration: none;
  border-radius: 0.4rem;
}
.primary-nav a:hover { background: #374151; color: var(--accent); }
.primary-nav a:focus-visible {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

/* Hide links on small screens */
@media (max-width: 767px) {
  .site-header__toggle { display: inline-flex; }

  .primary-nav {
    flex-direction: column;
    width: 100%;
    margin-left: 0;
    padding-top: 0.75rem;
    display: none;
  }
  .primary-nav.is-open { display: flex; }
  .primary-nav a { padding: 0.7rem 0.85rem; }
}

main { max-width: 800px; margin: 0 auto; padding: 2rem 1rem; }
h1 { margin-top: 0; }
```

Wait, on small screens the nav is inside flex. The toggle is inline-flex, brand, then nav. When nav hidden via display:none, toggling adds class.

Note: I use a class `.is-open` toggled by JS, plus aria-expanded.

JS:

```js
(function () {
  const toggle = document.getElementById('menu-toggle');
  const nav = document.getElementById('primary-nav');
  const MEDIA_QUERY = window.matchMedia('(max-width: 767px)');

  function setOpen(open) {
    toggle.setAttribute('aria-expanded', open ? 'true' : 'false');
    nav.classList.toggle('is-open', open);
  }

  toggle.addEventListener('click', function () {
    const willOpen = toggle.getAttribute('aria-expanded') !== 'true';
    setOpen(willOpen);
  });

  document.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' && toggle.getAttribute('aria-expanded') === 'true') {
      setOpen(false);
      toggle.focus();
    }
  });

  // Reset to desktop state if resized to large viewport
  MEDIA_QUERY.addEventListener('change', function (e) {
    if (e.matches) {
      setOpen(false);
    }
  });
})();
```

That should work. Let me double check contrast.

Header bg #1f2937 → rgb(31,41,55). Relative luminance:
R=31/255=0.1216, G=41/255=0.1608, B=55/255=0.2157.
Linearize:
R: ((0.1216+0.055)/1.055)^2.4 = (0.1769/1.055=0.1677)^2.4. ln(0.1677)=-1.785, *2.4=-4.284, exp=0.01376.
G: ((0.1608+0.055)/1.055)^2.4 = (0.2158/1.055=0.2046)^2.4. ln(0.2046)=-1.586*2.4=-3.807, exp=0.0222.
B: ((0.2157+0.055)/1.055)^2.4 = (0.2707/1.055=0.2566)^2.4. ln(0.2566)=-1.360*2.4=-3.264, exp=0.0383.
L = 0.2126*0.01376 + 0.7152*0.0222 + 0.0722*0.0383
= 0.002925 + 0.015877 + 0.002765 = 0.02157.
White L=1.0. Contrast = (1.05)/(0.02157+0.05) = 1.05/0.07157 = 14.67. AAA. 

Body text #111827 on white: rgb(17,24,39).
R=17/255=0.0667, G=24/255=0.0941, B=39/255=0.1529.
R: ((0.0667+0.055)/1.055)^2.4=(0.1217/1.055=0.1153)^2.4. ln(0.1153)=-2.160*2.4=-5.184, exp=0.0056.
G: ((0.0941+0.055)/1.055)^2.4=(0.1491/1.055=0.1413)^2.4. ln(0.1413)=-1.957*2.4=-4.697, exp=0.00913.
B: ((0.1529+0.055)/1.055)^2.4=(0.2079/1.055=0.1971)^2.4. ln(0.1971)=-1.624*2.4=-3.898, exp=0.0203.
L=0.2126*0.0056+0.7152*0.00913+0.0722*0.0203
=0.001191+0.006530+0.001466=0.009187.
Contrast=(1.05)/(0.009187+0.05)=1.05/0.05919=17.7. 

Accent #60a5fa on #1f2937: light blue. Need to check contrast for hover states. #60a5fa rgb(96,165,250).
R=96/255=0.3765, G=165/255=0.6471, B=250/255=0.9804.
R: ((0.3765+0.055)/1.055)^2.4=(0.4315/1.055=0.4090)^2.4. ln(0.409)=-0.894*2.4=-2.146, exp=0.1170.
G: ((0.6471+0.055)/1.055)^2.4=(0.7021/1.055=0.6655)^2.4. ln(0.6655)=-0.4071*2.4=-0.977, exp=0.3764.
B: ((0.9804+0.055)/1.055)^2.4=(1.0354/1.055=0.9814)^2.4. ln(0.9814)=-0.01878*2.4=-0.04507, exp=0.9559.
L=0.2126*0.1170+0.7152*0.3764+0.0722*0.9559
=0.02487+0.26922+0.06901=0.3631.
Contrast with header bg (L=0.02157): (0.3631+0.05)/(0.02157+0.05)=0.4131/0.07157=5.77.

That's above 4.5 for normal text. Good for hover accent links. 

Now finalize.