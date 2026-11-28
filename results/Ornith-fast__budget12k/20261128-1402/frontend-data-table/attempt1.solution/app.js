(function () {
  "use strict";

  var ROWS_PER_PAGE = 10;
  var people = window.PEOPLE || [];

  var state = {
    filter: "",
    sortKey: null, // "name" | "age" | "city" | null
    sortDir: "ascending", // "ascending" | "descending"
    page: 1
  };

  var table = document.getElementById("people");
  var tbody = table.querySelector("tbody");
  var filterInput = document.getElementById("filter");
  var pageInfo = document.getElementById("page-info");
  var prevBtn = document.getElementById("prev");
  var nextBtn = document.getElementById("next");
  var headerButtons = Array.prototype.slice.call(
    table.querySelectorAll("thead th button")
  );

  var columns = {
    name: {
      value: function (row) { return row.name; },
      compare: function (a, b) { return String(a).localeCompare(String(b)); }
    },
    age: {
      value: function (row) { return row.age; },
      compare: function (a, b) { return a - b; }
    },
    city: {
      value: function (row) { return row.city; },
      compare: function (a, b) { return String(a).localeCompare(String(b)); }
    }
  };

  function matchesFilter(row) {
    if (!state.filter) return true;
    var q = state.filter.toLowerCase();
    var name = (row.name || "").toLowerCase();
    var city = (row.city || "").toLowerCase();
    return name.indexOf(q) !== -1 || city.indexOf(q) !== -1;
  }

  function getFilteredSorted() {
    var filtered = people.filter(matchesFilter);

    if (!state.sortKey) return filtered;

    var col = columns[state.sortKey];
    var dir = state.sortDir === "descending" ? -1 : 1;

    // Stable sort: tie-break by original (filtered) order.
    var indexed = filtered.map(function (row, i) {
      return { row: row, index: i };
    });
    indexed.sort(function (a, b) {
      var c = col.compare(col.value(a.row), col.value(b.row));
      return c !== 0 ? c * dir : a.index - b.index;
    });
    return indexed.map(function (item) { return item.row; });
  }

  function applySortAria() {
    headerButtons.forEach(function (btn) {
      var key = btn.getAttribute("data-sort");
      btn.parentElement.setAttribute(
        "aria-sort",
        key === state.sortKey ? state.sortDir : "none"
      );
    });
  }

  function render() {
    var data = getFilteredSorted();
    var totalPages = Math.max(1, Math.ceil(data.length / ROWS_PER_PAGE));

    if (state.page > totalPages) state.page = totalPages;
    if (state.page < 1) state.page = 1;

    var start = (state.page - 1) * ROWS_PER_PAGE;
    var pageItems = data.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = "";

    if (pageItems.length === 0) {
      var tr = document.createElement("tr");
      var td = document.createElement("td");
      td.setAttribute("colspan", "3");
      td.textContent = "No results";
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      pageItems.forEach(function (row) {
        var tr = document.createElement("tr");

        var tdName = document.createElement("td");
        tdName.textContent = row.name;
        tr.appendChild(tdName);

        var tdAge = document.createElement("td");
        tdAge.textContent = String(row.age);
        tr.appendChild(tdAge);

        var tdCity = document.createElement("td");
        tdCity.textContent = row.city;
        tr.appendChild(tdCity);

        tbody.appendChild(tr);
      });
    }

    pageInfo.textContent = "Page " + state.page + " of " + totalPages;

    prevBtn.disabled = state.page <= 1;
    nextBtn.disabled = state.page >= totalPages;

    applySortAria();
  }

  headerButtons.forEach(function (btn) {
    btn.addEventListener("click", function () {
      var key = btn.getAttribute("data-sort");
      if (state.sortKey === key) {
        state.sortDir = state.sortDir === "ascending" ? "descending" : "ascending";
      } else {
        state.sortKey = key;
        state.sortDir = "ascending";
      }
      state.page = 1;
      render();
    });
  });

  filterInput.addEventListener("input", function () {
    state.filter = filterInput.value;
    state.page = 1;
    render();
  });

  prevBtn.addEventListener("click", function () {
    if (state.page > 1) {
      state.page -= 1;
      render();
    }
  });

  nextBtn.addEventListener("click", function () {
    var totalPages = Math.max(1, Math.ceil(getFilteredSorted().length / ROWS_PER_PAGE));
    if (state.page < totalPages) {
      state.page += 1;
      render();
    }
  });

  render();
})();
