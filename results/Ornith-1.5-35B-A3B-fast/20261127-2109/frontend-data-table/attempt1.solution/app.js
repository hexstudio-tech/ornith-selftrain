(function () {
  "use strict";

  var ROWS_PER_PAGE = 10;

  // Keep a stable original-order index for each person (for stable sorting).
  var people = (window.PEOPLE || []).map(function (p, i) {
    return { data: p, originalIndex: i };
  });

  var state = {
    filter: "",
    sortKey: null,          // "name" | "age" | "city" | null
    sortDir: "ascending",   // "ascending" | "descending"
    page: 1
  };

  var tbody = document.querySelector("#people tbody");
  var filterInput = document.getElementById("filter");
  var pageInfo = document.getElementById("page-info");
  var prevBtn = document.getElementById("prev");
  var nextBtn = document.getElementById("next");
  var headers = document.querySelectorAll("#people thead th");

  function compare(a, b) {
    var va = a.data[state.sortKey];
    var vb = b.data[state.sortKey];
    if (state.sortKey === "age") {
      return va - vb;
    }
    return String(va).localeCompare(String(vb));
  }

  function getFiltered() {
    var q = state.filter.trim().toLowerCase();
    if (!q) {
      return people.slice();
    }
    return people.filter(function (p) {
      return p.data.name.toLowerCase().indexOf(q) !== -1 ||
             p.data.city.toLowerCase().indexOf(q) !== -1;
    });
  }

  function getSorted(list) {
    if (!state.sortKey) {
      return list;
    }
    var sorted = list.slice();
    sorted.sort(function (a, b) {
      var c = compare(a, b);
      if (c !== 0) {
        return state.sortDir === "ascending" ? c : -c;
      }
      // Preserve original data order for equal values (stable sort).
      return a.originalIndex - b.originalIndex;
    });
    return sorted;
  }

  function applySortAttribute() {
    headers.forEach(function (th) {
      var key = th.getAttribute("data-sort");
      if (key === state.sortKey) {
        th.setAttribute("aria-sort", state.sortDir);
      } else {
        th.removeAttribute("aria-sort");
      }
    });
  }

  function render() {
    var filtered = getFiltered();
    var sorted = getSorted(filtered);

    var totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));
    if (state.page > totalPages) state.page = totalPages;
    if (state.page < 1) state.page = 1;

    var start = (state.page - 1) * ROWS_PER_PAGE;
    var pageItems = sorted.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = "";

    if (pageItems.length === 0) {
      var tr = document.createElement("tr");
      tr.className = "no-results";
      var td = document.createElement("td");
      td.setAttribute("colspan", "3");
      td.textContent = "No results";
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      pageItems.forEach(function (item) {
        var row = document.createElement("tr");

        var tdName = document.createElement("td");
        tdName.textContent = item.data.name;
        row.appendChild(tdName);

        var tdAge = document.createElement("td");
        tdAge.textContent = String(item.data.age);
        row.appendChild(tdAge);

        var tdCity = document.createElement("td");
        tdCity.textContent = item.data.city;
        row.appendChild(tdCity);

        tbody.appendChild(row);
      });
    }

    pageInfo.textContent = "Page " + state.page + " of " + totalPages;

    prevBtn.disabled = state.page <= 1;
    nextBtn.disabled = state.page >= totalPages;

    applySortAttribute();
  }

  function goToPage(n) {
    state.page = n;
    render();
  }

  headers.forEach(function (th) {
    var btn = th.querySelector("button");
    var key = th.getAttribute("data-sort");
    btn.addEventListener("click", function () {
      if (state.sortKey === key) {
        state.sortDir = state.sortDir === "ascending" ? "descending" : "ascending";
      } else {
        state.sortKey = key;
        state.sortDir = "ascending";
      }
      state.page = 1; // sorting keeps the filter but returns to page 1
      render();
    });
  });

  prevBtn.addEventListener("click", function () {
    if (state.page > 1) goToPage(state.page - 1);
  });

  nextBtn.addEventListener("click", function () {
    var filtered = getFiltered();
    var sorted = getSorted(filtered);
    var totalPages = Math.max(1, Math.ceil(sorted.length / ROWS_PER_PAGE));
    if (state.page < totalPages) goToPage(state.page + 1);
  });

  filterInput.addEventListener("input", function () {
    state.filter = filterInput.value;
    state.page = 1; // filtering returns to page 1
    render();
  });

  render();
})();
