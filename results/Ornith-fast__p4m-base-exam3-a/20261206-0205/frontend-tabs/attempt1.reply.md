I'll implement an accessible tabs widget following the W3C ARIA tabs pattern with roving tabindex.

index.html
```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Settings</title>
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <main>
    <h1>Settings</h1>

    <div role="tablist" aria-label="Settings sections">
      <button role="tab" id="tab-general" aria-controls="panel-general" aria-selected="true" tabindex="0">General</button>
      <button role="tab" id="tab-privacy" aria-controls="panel-privacy" aria-selected="false" tabindex="-1">Privacy</button>
      <button role="tab" id="tab-notifications" aria-controls="panel-notifications" aria-selected="false" tabindex="-1" aria-disabled="true">Notifications</button>
      <button role="tab" id="tab-advanced" aria-controls="panel-advanced" aria-selected="false" tabindex="-1">Advanced</button>
    </div>

    <section role="tabpanel" id="panel-general" aria-labelledby="tab-general" tabindex="0">
      <h2>General</h2>
      <p>Configure your basic account settings, including your display name and preferred language.</p>
    </section>

    <section role="tabpanel" id="panel-privacy" aria-labelledby="tab-privacy" tabindex="0" hidden>
      <h2>Privacy</h2>
      <p>Manage who can see your activity and control the data you share with third parties.</p>
    </section>

    <section role="tabpanel" id="panel-notifications" aria-labelledby="tab-notifications" tabindex="0" hidden>
      <h2>Notifications</h2>
      <p>Choose how and when you want to be notified about updates and messages.</p>
    </section>

    <section role="tabpanel" id="panel-advanced" aria-labelledby="tab-advanced" tabindex="0" hidden>
      <h2>Advanced</h2>
      <p>Adjust advanced options such as experimental features and developer tools.</p>
    </section>
  </main>

  <script src="app.js"></script>
</body>
</html>
```

style.css
```css
:root {
  --bg: #ffffff;
  --text: #1b1b1b;
  --muted: #404040;
  --tab-bg: #e9e9e9;
  --tab-border: #b0b0b0;
  --accent: #0b5cad;
  --focus: #0b5cad;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0 auto;
  max-width: 48rem;
  padding: 2rem 1.5rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
}

h1 {
  margin: 0 0 1.25rem;
  font-size: 1.75rem;
}

[role="tablist"] {
  display: flex;
  flex-wrap: wrap;
  gap: 0.25rem;
  padding: 0;
  margin: 0 0 1.5rem;
  border-bottom: 2px solid var(--tab-border);
  list-style: none;
}

[role="tab"] {
  position: relative;
  appearance: none;
  background: var(--tab-bg);
  color: var(--text);
  border: 1px solid var(--tab-border);
  border-bottom: none;
  margin: -1px 0.25rem 0 0;
  padding: 0.6rem 1.25rem;
  font: inherit;
  font-size: 1rem;
  line-height: 1.2;
  cursor: pointer;
  border-radius: 6px 6px 0 0;
}

[role="tab"]:hover:not([aria-disabled="true"]) {
  background: #dedede;
}

[role="tab"][aria-selected="true"] {
  background: var(--bg);
  font-weight: 600;
  border-bottom-color: var(--accent);
  border-bottom-width: 3px;
}

[role="tab"][aria-disabled="true"] {
  color: var(--muted);
  cursor: default;
  opacity: 0.75;
}

[role="tab"]:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

[role="tabpanel"] {
  padding: 0.5rem 0.25rem;
}

[role="tabpanel"]:focus {
  outline: 3px solid var(--focus);
  outline-offset: 4px;
}

[role="tabpanel"][hidden] {
  display: none;
}

h2 {
  margin: 0 0 0.5rem;
  font-size: 1.25rem;
}

p {
  margin: 0;
}
```

app.js
```js
(function () {
  'use strict';

  function init() {
    var tablist = document.querySelector('[role="tablist"]');
    if (!tablist) return;

    var tabs = Array.prototype.slice.call(tablist.querySelectorAll('[role="tab"]'));
    var enabledTabs = tabs.filter(function (t) {
      return !t.hasAttribute('aria-disabled');
    });

    function nameOf(tab) {
      return tab.id.replace(/^tab-/, '');
    }

    function setHash(name) {
      var url = window.location.pathname + '#' + name;
      history.replaceState(null, '', url);
    }

    function selectTab(tab) {
      if (tab.hasAttribute('aria-disabled')) return;

      tabs.forEach(function (t) {
        var selected = (t === tab);
        t.setAttribute('aria-selected', selected ? 'true' : 'false');
        t.setAttribute('tabindex', selected ? '0' : '-1');
        var panel = document.getElementById(t.getAttribute('aria-controls'));
        if (panel) panel.hidden = !selected;
      });

      setHash(nameOf(tab));
    }

    // Click: enabled tabs select; disabled tabs change nothing.
    tabs.forEach(function (tab) {
      tab.addEventListener('click', function () {
        selectTab(tab);
      });
    });

    // Keyboard navigation (roving tabindex among enabled tabs).
    tablist.addEventListener('keydown', function (event) {
      var tab = event.target.closest ? event.target.closest('[role="tab"]') : null;
      if (!tab || tabs.indexOf(tab) === -1) return;

      var target = null;
      switch (event.key) {
        case 'ArrowRight': {
          var rightIdx = enabledTabs.indexOf(tab);
          target = enabledTabs[(rightIdx + 1) % enabledTabs.length];
          break;
        }
        case 'ArrowLeft': {
          var leftIdx = enabledTabs.indexOf(tab);
          target = enabledTabs[(leftIdx - 1 + enabledTabs.length) % enabledTabs.length];
          break;
        }
        case 'Home':
          target = enabledTabs[0];
          break;
        case 'End':
          target = enabledTabs[enabledTabs.length - 1];
          break;
        default:
          return;
      }

      if (target) {
        event.preventDefault();
        selectTab(target);
        target.focus();
      }
    });

    // On load: honour an enabled hash, otherwise default to General.
    var hash = (window.location.hash || '').replace(/^#/, '');
    var initial = tabs.find(function (t) {
      return nameOf(t) === hash && !t.hasAttribute('aria-disabled');
    });
    selectTab(initial || tabs[0]);
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
```