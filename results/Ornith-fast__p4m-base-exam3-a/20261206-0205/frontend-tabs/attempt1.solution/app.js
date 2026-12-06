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
