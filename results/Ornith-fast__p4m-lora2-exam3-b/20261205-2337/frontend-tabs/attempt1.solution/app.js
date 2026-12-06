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
