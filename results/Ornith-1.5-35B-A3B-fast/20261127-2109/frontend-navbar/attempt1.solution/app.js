(function () {
  "use strict";

  var toggle = document.getElementById("menu-toggle");
  var nav = document.getElementById("primary-nav");

  function isOpen() {
    return toggle.getAttribute("aria-expanded") === "true";
  }

  function openMenu() {
    toggle.setAttribute("aria-expanded", "true");
    if (nav) {
      nav.classList.add("is-open");
    }
  }

  function closeMenu() {
    toggle.setAttribute("aria-expanded", "false");
    if (nav) {
      nav.classList.remove("is-open");
    }
  }

  // Toggle open/closed on click.
  if (toggle) {
    toggle.addEventListener("click", function () {
      if (isOpen()) {
        closeMenu();
      } else {
        openMenu();
      }
    });
  }

  // Escape closes the menu and returns focus to the toggle.
  document.addEventListener("keydown", function (event) {
    if (event.key === "Escape" || event.key === "Esc") {
      if (isOpen()) {
        closeMenu();
        if (toggle) {
          toggle.focus();
        }
      }
    }
  });
})();
