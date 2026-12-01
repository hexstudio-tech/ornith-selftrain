(function () {
  "use strict";

  var ROWS_PER_PAGE = 10;

  var data = window.PEOPLE || [];

  var state = {
    filter: "",
    sortKey: null,   // "name" | "age" | "city" | null
    sortDir: 1,      // 1 ascending, -1 descending
    page: 1
  };

  var table = document.getElementById("people");
  var tbody = table.querySelector("tbody");
  var thead = table.querySelector("thead");
  var filterInput = document.getElementById("filter");
  var pageInfo = document.getElementById("page-info");
  var prevBtn = document.getElementById("prev");
  var nextBtn = document.getElementById("next");

  function matchesFilter(person) {
    var q = state.filter.trim().toLowerCase();
    if (!q) return true;
    var name = (person.name || "").toLowerCase();
    var city = (person.city || "").toLowerCase();
    return name.indexOf(q) !== -1 || city.indexOf(q) !== -1;
  }

  function compare(a, b) {
    var result;
    if (state.sortKey === "age") {
      result = a.age - b.age;
    } else {
      result = a[state.sortKey].localeCompare(b[state.sortKey]);
    }
    return result * state.sortDir;
  }

  function currentRows() {
    var filtered = data.filter(matchesFilter); // preserves original order
    if (state.sortKey) {
      // Array.prototype.sort is stable, so equal values keep original order.
      filtered.sort(compare);
    }
    return filtered;
  }

  function render() {
    var rows = currentRows();
    var total = rows.length;
    var totalPages = Math.max(1, Math.ceil(total / ROWS_PER_PAGE));

    if (state.page > totalPages) state.page = totalPages;
    if (state.page < 1) state.page = 1;

    var start = (state.page - 1) * ROWS_PER_PAGE;
    var pageRows = rows.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = "";

    if (pageRows.length === 0) {
      var tr = document.createElement("tr");
      var td = document.createElement("td");
      td.setAttribute("colspan", "3");
      td.textContent = "No results";
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      pageRows.forEach(function (person) {
        var row = document.createElement("tr");

        var tdName = document.createElement("td");
        tdName.textContent = person.name;

        var tdAge = document.createElement("td");
        tdAge.textContent = String(person.age);

        var tdCity = document.createElement("td");
        tdCity.textContent = person.city;

        row.appendChild(tdName);
        row.appendChild(tdAge);
        row.appendChild(tdCity);
        tbody.appendChild(row);
      });
    }

    pageInfo.textContent = "Page " + state.page + " of " + totalPages;

    prevBtn.disabled = state.page <= 1;
    nextBtn.disabled = state.page >= totalPages;

    var headers = thead.querySelectorAll("th");
    headers.forEach(function (th) {
      var btn = th.querySelector("button");
      var key = btn.getAttribute("data-sort");
      if (state.sortKey === key) {
        th.setAttribute("aria-sort", state.sortDir === 1 ? "ascending" : "descending");
      } else {
        th.removeAttribute("aria-sort");
      }
    });
  }

  thead.querySelectorAll("button").forEach(function (btn) {
    btn.addEventListener("click", function () {
      var key = btn.getAttribute("data-sort");
      if (state.sortKey === key) {
        state.sortDir = state.sortDir === 1 ? -1 : 1;
      } else {
        state.sortKey = key;
        state.sortDir = 1;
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
      state.page--;
      render();
    }
  });

  nextBtn.addEventListener("click", function () {
    var totalPages = Math.max(1, Math.ceil(currentRows().length / ROWS_PER_PAGE));
    if (state.page < totalPages) {
      state.page++;
      render();
    }
  });

  render();
})();
