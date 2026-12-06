All three files are provided below.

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
      <button role="tab" id="tab-notifications" aria-controls="panel-notifications" aria-selected="false" aria-disabled="true" tabindex="-1">Notifications</button>
      <button role="tab" id="tab-advanced" aria-controls="panel-advanced" aria-selected="false" tabindex="-1">Advanced</button>
    </div>

    <section role="tabpanel" id="panel-general" aria-labelledby="tab-general" tabindex="0">
      <h2>General</h2>
      <p>Manage your basic account settings, including your display name, language, and preferred theme.</p>
    </section>

    <section role="tabpanel" id="panel-privacy" aria-labelledby="tab-privacy" tabindex="0" hidden>
      <h2>Privacy</h2>
      <p>Control who can see your activity and how your information is used and shared.</p>
    </section>

    <section role="tabpanel" id="panel-notifications" aria-labelledby="tab-notifications" tabindex="0" hidden>
      <h2>Notifications</h2>
      <p>This section is currently unavailable.</p>
    </section>

    <section role="tabpanel" id="panel-advanced" aria-labelledby="tab-advanced" tabindex="0" hidden>
      <h2>Advanced</h2>
      <p>Configure advanced options such as developer mode, data export, and API access.</p>
    </section>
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

body {
  margin: 0;
  padding: 2rem 1rem;
  background: #eef2f7;
  color: #0f172a;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  line-height: 1.5;
}

main {
  max-width: 46rem;
  margin: 0 auto;
  background: #ffffff;
  padding: 1.5rem 2rem 2rem;
  border-radius: 12px;
  box-shadow: 0 1px 3px rgba(15, 23, 42, 0.12), 0 8px 24px rgba(15, 23, 42, 0.06);
}

h1 {
  margin: 0 0 1.5rem;
  font-size: 1.75rem;
  color: #0f172a;
}

[role="tablist"] {
  display: flex;
  flex-wrap: wrap;
  gap: 0.25rem;
  border-bottom: 2px solid #cbd5e1;
}

[role="tab"] {
  appearance: none;
  border: 1px solid #cbd5e1;
  border-bottom: 3px solid #ffffff;
  background: #f1f5f9;
  color: #334155;
  font: inherit;
  font-size: 1rem;
  font-weight: 500;
  padding: 0.65rem 1.25rem;
  border-radius: 8px 8px 0 0;
  cursor: pointer;
  transition: background-color 0.15s ease, color 0.15s ease, border-color 0.15s ease;
}

[role="tab"]:hover {
  background: #e2e8f0;
}

[role="tab"][aria-selected="true"] {
  background: #ffffff;
  color: #1e40af;
  font-weight: 700;
  border-color: #cbd5e1;
  border-bottom: 3px solid #ffffff;
}

[role="tab"][aria-disabled="true"] {
  color: #94a3b8;
  background: #f8fafc;
  cursor: default;
  box-shadow: inset 0 -2px 0 #cbd5e1;
}

[role="tab"][aria-disabled="true"]:hover {
  background: #f8fafc;
}

[role="tab"]:focus-visible {
  outline: 3px solid #1d4ed8;
  outline-offset: 2px;
}

[role="tabpanel"] {
  margin-top: 1.5rem;
  padding: 1rem 0.25rem;
}

[role="tabpanel"] h2 {
  margin: 0 0 0.75rem;
  font-size: 1.35rem;
  color: #0f172a;
}

[role="tabpanel"] p {
  margin: 0;
  color: #334155;
  max-width: 42rem;
}
```

app.js
```javascript
(function () {
  "use strict";

  var tabs = Array.prototype.slice.call(
    document.querySelectorAll('[role="tab"]')
  );

  var enabledTabs = tabs.filter(function (tab) {
    return tab.getAttribute("aria-disabled") !== "true";
  });

  function tabName(tab) {
    return tab.id.replace(/^tab-/, "");
  }

  function isTabEnabled(tab) {
    return tab.getAttribute("aria-disabled") !== "true";
  }

  function selectTab(tab, updateHash) {
    if (updateHash === undefined) updateHash = true;
    if (!isTabEnabled(tab)) return;
    if (tab.getAttribute("aria-selected") === "true") return;

    tabs.forEach(function (t) {
      var selected = t === tab;
      t.setAttribute("aria-selected", selected ? "true" : "false");
      t.setAttribute("tabindex", selected ? "0" : "-1");
    });

    tabs.forEach(function (t) {
      var panel = document.getElementById(t.getAttribute("aria-controls"));
      if (!panel) return;
      if (t === tab) {
        panel.removeAttribute("hidden");
      } else {
        panel.setAttribute("hidden", "");
      }
    });

    if (updateHash) {
      var hash = "#" + tabName(tab);
      if (location.hash !== hash) {
        history.replaceState({}, "", hash);
      }
    }
  }

  function moveFocus(direction) {
    var current = document.activeElement;
    if (tabs.indexOf(current) === -1) return;

    var index = enabledTabs.indexOf(current);
    if (index === -1) index = 0;
    index = (index + direction + enabledTabs.length) % enabledTabs.length;

    var next = enabledTabs[index];
    next.focus();
    selectTab(next);
  }

  tabs.forEach(function (tab) {
    tab.addEventListener("click", function () {
      if (!isTabEnabled(tab)) return;
      selectTab(tab);
    });

    tab.addEventListener("keydown", function (event) {
      switch (event.key) {
        case "ArrowRight":
          event.preventDefault();
          moveFocus(1);
          break;
        case "ArrowLeft":
          event.preventDefault();
          moveFocus(-1);
          break;
        case "Home":
          event.preventDefault();
          enabledTabs[0].focus();
          selectTab(enabledTabs[0]);
          break;
        case "End":
          event.preventDefault();
          var last = enabledTabs[enabledTabs.length - 1];
          last.focus();
          selectTab(last);
          break;
      }
    });
  });

  window.addEventListener("hashchange", function () {
    var name = location.hash.replace(/^#/, "");
    var tab = tabs.filter(function (t) {
      return tabName(t) === name;
    })[0];
    if (tab && isTabEnabled(tab)) {
      selectTab(tab, false);
    }
  });

  function init() {
    var name = location.hash.replace(/^#/, "");
    var tab = tabs.filter(function (t) {
      return tabName(t) === name;
    })[0];
    if (tab && isTabEnabled(tab)) {
      selectTab(tab, false);
    } else {
      selectTab(tabs[0], false);
    }
  }

  init();
})();
```