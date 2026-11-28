(function () {
  "use strict";

  var PEOPLE = window.PEOPLE || [];
  var ROWS_PER_PAGE = 10;

  var table = document.getElementById("people");
  var tbody = table.querySelector("tbody");
  var filterInput = document.getElementById("filter");
  var pageInfo = document.getElementById("page-info");
  var prevButton = document.getElementById("prev");
  var nextButton = document.getElementById("next");

  var state = {
    page: 1,
    sortKey: null,
    sortDir: "ascending",
    filter: ""
  };

  function getVisibleData() {
    var needle = state.filter.toLowerCase();

    var indexed = PEOPLE.map(function (item, index) {
      return { name: item.name, age: item.age, city: item.city, _index: index };
    });

    var data = indexed;
    if (needle) {
      data = data.filter(function (item) {
        return item.name.toLowerCase().includes(needle) ||
               item.city.toLowerCase().includes(needle);
      });
    }

    if (state.sortKey) {
      var dir = state.sortDir === "descending" ? -1 : 1;
      data = data.sort(function (a, b) {
        var cmp;
        if (state.sortKey === "age") {
          cmp = a.age - b.age;
        } else {
          cmp = a[state.sortKey].localeCompare(b[state.sortKey]);
        }
        return cmp !== 0 ? cmp * dir : a._index - b._index;
      });
    }

    return data;
  }

  function updateAriaSort() {
    var ths = table.querySelectorAll("thead th");
    ths.forEach(function (th) {
      var key = th.querySelector("button").getAttribute("data-sort");
      th.setAttribute("aria-sort", key === state.sortKey ? state.sortDir : "none");
    });
  }

  function render() {
    var data = getVisibleData();
    var totalPages = Math.max(1, Math.ceil(data.length / ROWS_PER_PAGE));

    if (state.page > totalPages) state.page = totalPages;
    if (state.page < 1) state.page = 1;

    var start = (state.page - 1) * ROWS_PER_PAGE;
    var pageData = data.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = "";

    if (pageData.length === 0) {
      var tr = document.createElement("tr");
      var td = document.createElement("td");
      td.className = "no-results";
      td.colSpan = 3;
      td.textContent = "No results";
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      pageData.forEach(function (item) {
        var row = document.createElement("tr");
        ["name", "age", "city"].forEach(function (key) {
          var cell = document.createElement("td");
          cell.textContent = key === "age" ? String(item.age) : item[key];
          row.appendChild(cell);
        });
        tbody.appendChild(row);
      });
    }

    pageInfo.textContent = "Page " + state.page + " of " + totalPages;
    prevButton.disabled = state.page <= 1;
    nextButton.disabled = state.page >= totalPages;

    updateAriaSort();
  }

  function sortBy(key) {
    if (state.sortKey === key) {
      state.sortDir = state.sortDir === "ascending" ? "descending" : "ascending";
    } else {
      state.sortKey = key;
      state.sortDir = "ascending";
    }
    state.page = 1;
    render();
  }

  function goToPage(n) {
    var data = getVisibleData();
    var totalPages = Math.max(1, Math.ceil(data.length / ROWS_PER_PAGE));
    if (n >= 1 && n <= totalPages) {
      state.page = n;
      render();
    }
  }

  function init() {
    table.querySelectorAll("thead button").forEach(function (btn) {
      btn.addEventListener("click", function () {
        sortBy(btn.getAttribute("data-sort"));
      });
    });

    filterInput.addEventListener("input", function () {
      state.filter = filterInput.value;
      state.page = 1;
      render();
    });

    prevButton.addEventListener("click", function () { goToPage(state.page - 1); });
    nextButton.addEventListener("click", function () { goToPage(state.page + 1); });

    render();
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", init);
  } else {
    init();
  }
})();
