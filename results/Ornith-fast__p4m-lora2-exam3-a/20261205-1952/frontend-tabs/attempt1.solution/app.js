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
