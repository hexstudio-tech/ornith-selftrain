(function () {
  'use strict';

  var data = window.PEOPLE || [];
  var ROWS_PER_PAGE = 10;

  var table = document.getElementById('people');
  var tbody = table.querySelector('tbody');
  var filterInput = document.getElementById('filter');
  var pageInfo = document.getElementById('page-info');
  var prevButton = document.getElementById('prev');
  var nextButton = document.getElementById('next');
  var headerButtons = Array.prototype.slice.call(
    table.querySelectorAll('thead th button')
  );

  var currentPage = 1;
  var sortColumn = null;
  var sortDirection = 'ascending'; // 'ascending' | 'descending'

  // Keep original data order attached so we can do a stable sort.
  function indexed() {
    return data.map(function (row, index) {
      return { row: row, index: index };
    });
  }

  function getFilteredData() {
    var query = filterInput.value.trim().toLowerCase();
    if (!query) {
      return indexed();
    }
    return indexed().filter(function (entry) {
      var row = entry.row;
      return (
        row.name.toLowerCase().includes(query) ||
        row.city.toLowerCase().includes(query)
      );
    });
  }

  function getSortedData(filtered) {
    if (!sortColumn) {
      return filtered;
    }
    var column = sortColumn;
    var direction = sortDirection === 'ascending' ? 1 : -1;
    return filtered.slice().sort(function (a, b) {
      var cmp;
      if (column === 'age') {
        cmp = a.row.age - b.row.age;
      } else {
        cmp = a.row[column].localeCompare(b.row[column]);
      }
      if (cmp !== 0) {
        return cmp * direction;
      }
      // Equal values: keep original data order (stable), regardless of direction.
      return a.index - b.index;
    });
  }

  function getVisibleData() {
    return getSortedData(getFilteredData());
  }

  function updateSortIndicators() {
    headerButtons.forEach(function (button) {
      var th = button.parentNode;
      if (button.getAttribute('data-column') === sortColumn) {
        th.setAttribute('aria-sort', sortDirection);
      } else {
        th.setAttribute('aria-sort', 'none');
      }
    });
  }

  function render() {
    var visible = getVisibleData();
    var totalPages = Math.max(1, Math.ceil(visible.length / ROWS_PER_PAGE));

    if (currentPage > totalPages) currentPage = totalPages;
    if (currentPage < 1) currentPage = 1;

    var start = (currentPage - 1) * ROWS_PER_PAGE;
    var pageRows = visible.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = '';

    if (pageRows.length === 0) {
      var emptyRow = document.createElement('tr');
      var emptyCell = document.createElement('td');
      emptyCell.colSpan = 3;
      emptyCell.textContent = 'No results';
      emptyRow.appendChild(emptyCell);
      tbody.appendChild(emptyRow);
    } else {
      pageRows.forEach(function (entry) {
        var row = entry.row;
        var tr = document.createElement('tr');

        var tdName = document.createElement('td');
        tdName.textContent = row.name;
        tr.appendChild(tdName);

        var tdAge = document.createElement('td');
        tdAge.textContent = String(row.age);
        tr.appendChild(tdAge);

        var tdCity = document.createElement('td');
        tdCity.textContent = row.city;
        tr.appendChild(tdCity);

        tbody.appendChild(tr);
      });
    }

    pageInfo.textContent = 'Page ' + currentPage + ' of ' + totalPages;

    prevButton.disabled = currentPage <= 1;
    nextButton.disabled = currentPage >= totalPages;

    updateSortIndicators();
  }

  headerButtons.forEach(function (button) {
    button.addEventListener('click', function () {
      var column = button.getAttribute('data-column');
      if (sortColumn === column) {
        sortDirection =
          sortDirection === 'ascending' ? 'descending' : 'ascending';
      } else {
        sortColumn = column;
        sortDirection = 'ascending';
      }
      currentPage = 1;
      render();
    });
  });

  prevButton.addEventListener('click', function () {
    if (currentPage > 1) {
      currentPage--;
      render();
    }
  });

  nextButton.addEventListener('click', function () {
    var totalPages = Math.max(
      1,
      Math.ceil(getVisibleData().length / ROWS_PER_PAGE)
    );
    if (currentPage < totalPages) {
      currentPage++;
      render();
    }
  });

  filterInput.addEventListener('input', function () {
    currentPage = 1;
    render();
  });

  render();
})();
