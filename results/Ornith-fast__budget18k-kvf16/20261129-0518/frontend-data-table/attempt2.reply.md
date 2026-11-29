## Analysis

The failures point to one root cause: I placed `aria-sort` on the `<button>` elements. The `aria-sort` attribute is **not** allowed on the `button` role (it's only valid on roles like `columnheader`), which triggers the `aria-allowed-attr` accessibility violation.

The requirement also explicitly states: *"The sorted column's `<th>` has `aria-sort`"*. So `aria-sort` belongs on the `<th>`, not the `<button>`. That's why the aria-sort assertions failed too — the `<th>` had no `aria-sort` (it was on the button).

The fix: move `aria-sort` management to the `<th>` cells (keeping the click handlers on the buttons). Everything else (stable sort via original-index tiebreaker, filter→sort→paginate pipeline, disabled buttons) was already correct.

app.js
```javascript
(function () {
  "use strict";

  var ROWS_PER_PAGE = 10;

  var state = {
    filter: "",
    sortColumn: null,            // 'name' | 'age' | 'city' | null
    sortDirection: "ascending"   // 'ascending' | 'descending'
  };

  var table = document.getElementById("people");
  var tbody = table.querySelector("tbody");
  var filterInput = document.getElementById("filter");
  var pageInfo = document.getElementById("page-info");
  var prevButton = document.getElementById("prev");
  var nextButton = document.getElementById("next");
  var headerButtons = Array.from(table.querySelectorAll("thead th button"));
  var headerCells = Array.from(table.querySelectorAll("thead th"));

  // Returns [{ person, index }] where index preserves the original PEOPLE order.
  function getFiltered() {
    var q = state.filter.toLowerCase();
    var people = (q === "") ? PEOPLE.slice() :
      PEOPLE.filter(function (person) {
        return person.name.toLowerCase().includes(q) ||
               person.city.toLowerCase().includes(q);
      });
    return people.map(function (person, index) {
      return { person: person, index: index };
    });
  }

  function compareValues(a, b, column) {
    if (column === "age") {
      return a - b;
    }
    return a.localeCompare(b);
  }

  // Stable sort: ties are broken by the original data order (ascending index).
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

    // aria-sort lives on the <th> (columnheader role), not the <button>.
    headerCells.forEach(function (th) {
      var col = th.querySelector("button").dataset.column;
      th.setAttribute("aria-sort", col === state.sortColumn
        ? state.sortDirection : "none");
    });

    tbody.innerHTML = "";

    if (filtered.length === 0) {
      var row = document.createElement("tr");
      var cell = document.createElement("td");
      cell.colSpan = 3;
      cell.className = "no-results";
      cell.textContent = "No results";
      row.appendChild(cell);
      tbody.appendChild(row);
    } else {
      var start = (state.currentPage - 1) * ROWS_PER_PAGE;
      var pageItems = filtered.slice(start, start + ROWS_PER_PAGE);
      pageItems.forEach(function (item) {
        var tr = document.createElement("tr");

        var nameCell = document.createElement("td");
        nameCell.textContent = item.person.name;
        tr.appendChild(nameCell);

        var ageCell = document.createElement("td");
        ageCell.textContent = String(item.person.age);
        tr.appendChild(ageCell);

        var cityCell = document.createElement("td");
        cityCell.textContent = item.person.city;
        tr.appendChild(cityCell);

        tbody.appendChild(tr);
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
```