// Progressive enhancement: announce the pricing region to assistive tech.
document.addEventListener("DOMContentLoaded", function () {
  const region = document.querySelector(".pricing");
  if (!region) {
    return;
  }

  region.addEventListener("click", function (event) {
    const link = event.target.closest?.("a.cta");
    if (link) {
      link.setAttribute("data-selected", "");
    }
  });
});
