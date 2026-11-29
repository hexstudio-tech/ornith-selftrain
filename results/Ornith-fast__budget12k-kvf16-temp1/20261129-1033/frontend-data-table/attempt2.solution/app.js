(function () {
  "use strict";

  var PEOPLE = window.PEOPLE || [];
  var ROWS_PER_PAGE = 10;

  var tbody = document.querySelector("#people tbody");
  var filterInput = document.getElementById("filter");
  var pageInfo = document.getElementById("page-info");
  var prevBtn = document.getElementById("prev");
  var nextBtn = document.getElementById("next");
  var sortButtons = document.querySelectorAll("#people thead button");

  var state = {
    key: null,        // "name" | "age" | "city" | null (no sort yet)
    direction: "ascending",
    page: 1,
    total: 1
  };

  // Filter to rows whose name OR city contains the query (case-insensitive).
  // Attach a stable-order tag (_order) reflecting the original PEOPLE order.
  function buildFiltered() {
    var query = (filterInput.value || "").trim().toLowerCase();
    var base = query
      ? PEOPLE.filter(function (p) {
          return p.name.toLowerCase().includes(query) || p.city.toLowerCase().includes(query);
        })
      : PEOPLE.slice();

    return base.map(function (p, i) {
      return { name: p.name, age: p.age, city: p.city, _order: i };
    });
  }

  // Stable sort: equal keys keep original data order.
  function sortData(data) {
    if (!state.key) {
      return data;
    }
    var dir = state.direction === "descending" ? -1 : 1;
    return data.slice().sort(function (a, b) {
      var result;
      if (state.key === "age") {
        result = a.age - b.age;
      } else {
        result = a[state.key].localeCompare(b[state.key]);
      }
      if (result !== 0) {
        return result * dir;
      }
      return a._order - b._order;
    });
  }

  function totalPagesFor(count) {
    if (count <= 0) {
      return 1;
    }
    return Math.ceil(count / ROWS_PER_PAGE);
  }

  function updateSortAria() {
    sortButtons.forEach(function (btn) {
      var th = btn.parentNode;
      if (btn.getAttribute("data-sort") === state.key) {
        th.setAttribute("aria-sort", state.direction);
      } else {
        th.setAttribute("aria-sort", "none");
      }
    });
  }

  function render() {
    var data = sortData(buildFiltered());
    state.total = totalPagesFor(data.length);

    if (state.page > state.total) {
      state.page = state.total;
    }
    if (state.page < 1) {
      state.page = 1;
    }

    pageInfo.textContent = "Page " + state.page + " of " + state.total;
    prevBtn.disabled = state.page <= 1;
    nextBtn.disabled = state.page >= state.total;

    updateSortAria();

    tbody.innerHTML = "";

    if (data.length === 0) {
      var tr = document.createElement("tr");
      var td = document.createElement("td");
      td.setAttribute("colspan", "3");
      td.textContent = "No results";
      tr.appendChild(td);
      tbody.appendChild(tr);
      return;
    }

    var start = (state.page - 1) * ROWS_PER_PAGE;
    var end = Math.min(start + ROWS_PER_PAGE, data.length);

    for (var i = start; i < end; i++) {
      var person = data[i];

      var row = document.createElement("tr");

      var nameCell = document.createElement("td");
      nameCell.textContent = person.name;
      row.appendChild(nameCell);

      var ageCell = document.createElement("td");
      ageCell.textContent = String(person.age);
      row.appendChild(ageCell);

      var cityCell = document.createElement("td");
      cityCell.textContent = person.city;
      row.appendChild(cityCell);

      tbody.appendChild(row);
    }
  }

  sortButtons.forEach(function (btn) {
    btn.addEventListener("click", function () {
      var key = btn.getAttribute("data-sort");
      if (state.key === key) {
        state.direction = state.direction === "ascending" ? "descending" : "ascending";
      } else {
        state.key = key;
        state.direction = "ascending";
      }
      state.page = 1;
      render();
    });
  });

  prevBtn.addEventListener("click", function () {
    if (state.page > 1) {
      state.page--;
      render();
    }
  });

  nextBtn.addEventListener("click", function () {
    if (state.page < state.total) {
      state.page++;
      render();
    }
  });

  filterInput.addEventListener("input", function () {
    state.page = 1;
    render();
  });

  render();
})();
