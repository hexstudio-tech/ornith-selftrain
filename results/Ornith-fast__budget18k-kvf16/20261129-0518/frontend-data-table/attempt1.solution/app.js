(function () {
  "use strict";

  var ROWS_PER_PAGE = 10;

  var state = {
    filter: "",
    sortColumn: null,            // 'name' | 'age' | 'city' | null
    sortDirection: "ascending",  // 'ascending' | 'descending'
    currentPage: 1
  };

  var table = document.getElementById("people");
  var tbody = table.querySelector("tbody");
  var filterInput = document.getElementById("filter");
  var pageInfo = document.getElementById("page-info");
  var prevButton = document.getElementById("prev");
  var nextButton = document.getElementById("next");
  var headerButtons = Array.from(table.querySelectorAll("thead th button"));

  // Returns [{ person, index }] where index is the original PEOPLE order.
  function getFiltered() {
    var q = state.filter.toLowerCase();
    if (q === "") {
      return PEOPLE.map(function (person, index) {
        return { person: person, index: index };
      });
    }
    return PEOPLE.filter(function (person) {
      return person.name.toLowerCase().includes(q) ||
             person.city.toLowerCase().includes(q);
    }).map(function (person, index) {
      return { person: person, index: index };
    });
  }

  function compareValues(a, b, column) {
    if (column === "age") {
      return a - b;
    }
    return a.localeCompare(b);
  }

  // Stable sort: ties are broken by original data order (ascending index).
  function getSorted(filtered) {
    if (!state.sortColumn) {
      return filtered.slice();
    }
    var column = state.sortColumn;
    var direction = state.sortDirection === "ascending" ? 1 : -1;
    return filtered.slice().sort(function (x, y) {
      var cmp = compareValues(x.person[column], y.person[column], column);
      if (cmp !== 0) {
        return cmp * direction;
      }
      return x.index - y.index;
    });
  }

  function getTotalPages(count) {
    if (count === 0) {
      return 1;
    }
    return Math.ceil(count / ROWS_PER_PAGE);
  }

  function render() {
    var filtered = getSorted(getFiltered());
    var totalPages = getTotalPages(filtered.length);

    if (state.currentPage < 1) state.currentPage = 1;
    if (state.currentPage > totalPages) state.currentPage = totalPages;

    headerButtons.forEach(function (btn) {
      var col = btn.dataset.column;
      btn.setAttribute("aria-sort", col === state.sortColumn
        ? state.sortDirection
        : "none");
    });

    tbody.innerHTML = "";

    if (filtered.length === 0) {
      var tr = document.createElement("tr");
      var td = document.createElement("td");
      td.colSpan = 3;
      td.className = "no-results";
      td.textContent = "No results";
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      var start = (state.currentPage - 1) * ROWS_PER_PAGE;
      var pageItems = filtered.slice(start, start + ROWS_PER_PAGE);
      pageItems.forEach(function (item) {
        var row = document.createElement("tr");

        var nameCell = document.createElement("td");
        nameCell.textContent = item.person.name;
        row.appendChild(nameCell);

        var ageCell = document.createElement("td");
        ageCell.textContent = String(item.person.age);
        row.appendChild(ageCell);

        var cityCell = document.createElement("td");
        cityCell.textContent = item.person.city;
        row.appendChild(cityCell);

        tbody.appendChild(row);
      });
    }

    pageInfo.textContent = "Page " + state.currentPage + " of " + totalPages;
    prevButton.disabled = state.currentPage <= 1;
    nextButton.disabled = state.currentPage >= totalPages;
  }

  function onHeaderClick(event) {
    var column = event.currentTarget.dataset.column;
    if (state.sortColumn === column) {
      state.sortDirection = state.sortDirection === "ascending"
        ? "descending" : "ascending";
    } else {
      state.sortColumn = column;
      state.sortDirection = "ascending";
    }
    state.currentPage = 1;
    render();
  }

  function onPrevClick() {
    if (state.currentPage > 1) {
      state.currentPage -= 1;
      render();
    }
  }

  function onNextClick() {
    var totalPages = getTotalPages(getSorted(getFiltered()).length);
    if (state.currentPage < totalPages) {
      state.currentPage += 1;
      render();
    }
  }

  function onFilterInput() {
    state.filter = filterInput.value;
    state.currentPage = 1;
    render();
  }

  headerButtons.forEach(function (btn) {
    btn.addEventListener("click", onHeaderClick);
  });
  prevButton.addEventListener("click", onPrevClick);
  nextButton.addEventListener("click", onNextClick);
  filterInput.addEventListener("input", onFilterInput);

  render();
})();
