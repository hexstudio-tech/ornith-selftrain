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
      <button role="tab" id="tab-general" aria-controls="panel-general"
              aria-selected="true" tabindex="0">General</button>
      <button role="tab" id="tab-privacy" aria-controls="panel-privacy"
              aria-selected="false" tabindex="-1">Privacy</button>
      <button role="tab" id="tab-notifications" aria-controls="panel-notifications"
              aria-selected="false" tabindex="-1" aria-disabled="true">Notifications</button>
      <button role="tab" id="tab-advanced" aria-controls="panel-advanced"
              aria-selected="false" tabindex="-1">Advanced</button>
    </div>

    <section role="tabpanel" id="panel-general" aria-labelledby="tab-general" tabindex="0">
      <h2>General</h2>
      <p>Configure your general preferences, including language, timezone and display options.</p>
    </section>

    <section role="tabpanel" id="panel-privacy" aria-labelledby="tab-privacy" tabindex="0" hidden>
      <h2>Privacy</h2>
      <p>Manage who can see your activity and how your data is used.</p>
    </section>

    <section role="tabpanel" id="panel-notifications" aria-labelledby="tab-notifications" tabindex="0" hidden>
      <h2>Notifications</h2>
      <p>Choose which updates you want to be notified about.</p>
    </section>

    <section role="tabpanel" id="panel-advanced" aria-labelledby="tab-advanced" tabindex="0" hidden>
      <h2>Advanced</h2>
      <p>Adjust advanced options for experienced users.</p>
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
  --text: #1a1a1a;
  --tab-bg: #ededed;
  --tab-bg-hover: #e2e2e2;
  --tab-text: #404040;
  --tab-border: #c9c9c9;
  --selected-bg: #ffffff;
  --selected-text: #111111;
  --accent: #0b5cad;
  --disabled-bg: #e8e8e8;
  --disabled-text: #595959;
  --focus: #0050d8;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  padding: 2rem;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
}

main {
  max-width: 48rem;
  margin: 0 auto;
}

h1 {
  margin-top: 0;
  font-size: 1.75rem;
}

[role="tablist"] {
  display: flex;
  flex-wrap: wrap;
  gap: 0.25rem;
  border-bottom: 2px solid var(--tab-border);
  margin-bottom: 1.5rem;
}

[role="tab"] {
  appearance: none;
  border: 2px solid transparent;
  border-bottom: none;
  background: var(--tab-bg);
  color: var(--tab-text);
  font: inherit;
  font-size: 1rem;
  padding: 0.6rem 1.25rem;
  cursor: pointer;
  border-radius: 0.5rem 0.5rem 0 0;
  margin-bottom: -2px;
}

[role="tab"]:hover {
  background: var(--tab-bg-hover);
}

[role="tab"][aria-selected="true"] {
  background: var(--selected-bg);
  color: var(--selected-text);
  font-weight: 600;
  border-color: var(--tab-border);
  border-bottom-color: var(--selected-bg);
}

[role="tab"][aria-disabled="true"] {
  background: var(--disabled-bg);
  color: var(--disabled-text);
  cursor: not-allowed;
  font-weight: normal;
}

[role="tab"]:focus {
  outline: 3px solid var(--focus);
  outline-offset: -3px;
}

[role="tabpanel"] {
  padding: 1rem 0.25rem;
}

[role="tabpanel"] h2 {
  margin-top: 0;
  font-size: 1.25rem;
}

[role="tabpanel"]:focus {
  outline: 3px solid var(--focus);
  outline-offset: 0.5rem;
}
```

app.js
```js
(function () {
  "use strict";

  var tabs = Array.prototype.slice.call(
    document.querySelectorAll('[role="tab"]')
  );

  function isEnabled(tab) {
    return tab.getAttribute("aria-disabled") !== "true";
  }

  function enabledTabs() {
    return tabs.filter(isEnabled);
  }

  function selectTab(tab) {
    if (!isEnabled(tab)) {
      return;
    }

    tabs.forEach(function (t) {
      var selected = t === tab;
      t.setAttribute("aria-selected", selected ? "true" : "false");
      t.setAttribute("tabindex", selected ? "0" : "-1");
    });

    tabs.forEach(function (t) {
      var panel = document.getElementById(t.getAttribute("aria-controls"));
      if (!panel) {
        return;
      }
      if (t === tab) {
        panel.removeAttribute("hidden");
      } else {
        panel.setAttribute("hidden", "");
      }
    });

    updateHash(tab);
  }

  function updateHash(tab) {
    var name = tab.id.replace(/^tab-/, "");
    var newUrl = location.pathname + "#" + name;
    if (location.pathname + location.hash !== newUrl) {
      history.replaceState(null, "", newUrl);
    }
  }

  function focusTab(tab) {
    tab.focus();
  }

  tabs.forEach(function (tab) {
    tab.addEventListener("click", function () {
      selectTab(tab);
      focusTab(tab);
    });
  });

  tabs.forEach(function (tab) {
    tab.addEventListener("keydown", function (event) {
      var all = tabs;
      var current = all.indexOf(tab);
      var target = null;

      function nextEnabled(from, forward) {
        var step = forward ? 1 : -1;
        var i = from + step;
        while (i !== from) {
          if (i < 0) {
            i = all.length - 1;
          } else if (i >= all.length) {
            i = 0;
          }
          if (isEnabled(all[i])) {
            return all[i];
          }
          i += step;
        }
        return null;
      }

      switch (event.key) {
        case "ArrowRight":
          target = nextEnabled(current, true);
          break;
        case "ArrowLeft":
          target = nextEnabled(current, false);
          break;
        case "Home":
          target = enabledTabs()[0];
          break;
        case "End":
          target = enabledTabs()[enabledTabs().length - 1];
          break;
        default:
          break;
      }

      if (target) {
        event.preventDefault();
        selectTab(target);
        focusTab(target);
      }
    });
  });

  function init() {
    var hash = (location.hash || "").replace(/^#/, "");
    if (hash) {
      var match = tabs.filter(function (t) {
        return t.id.replace(/^tab-/, "") === hash;
      })[0];
      if (match && isEnabled(match)) {
        selectTab(match);
      }
    }
  }

  init();
})();
```