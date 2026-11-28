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

  var sortKey = null;          // 'name' | 'age' | 'city' | null
  var sortDir = 'ascending';   // 'ascending' | 'descending'
  var currentPage = 1;

  // Stable sort: keep original data order for equal values.
  function stableSort(list, key, dir) {
    var indexed = list.map(function (item, i) {
      return { item: item, index: i };
    });
    indexed.sort(function (a, b) {
      var cmp;
      if (key === 'age') {
        cmp = a.item.age - b.item.age;
      } else {
        cmp = a.item[key].localeCompare(b.item[key]);
      }
      return dir === 'descending' ? -cmp : cmp;
    });
    return indexed.map(function (entry) { return entry.item; });
  }

  function getFiltered() {
    var q = filterInput.value.trim().toLowerCase();
    if (!q) {
      return data.slice();
    }
    return data.filter(function (person) {
      return person.name.toLowerCase().indexOf(q) !== -1 ||
             person.city.toLowerCase().indexOf(q) !== -1;
    });
  }

  function getVisible() {
    var filtered = getFiltered();
    return sortKey ? stableSort(filtered, sortKey, sortDir) : filtered;
  }

  function totalPagesFor(count) {
    return count === 0 ? 1 : Math.ceil(count / ROWS_PER_PAGE);
  }

  function render() {
    var visible = getVisible();
    var total = totalPagesFor(visible.length);

    if (currentPage > total) currentPage = total;
    if (currentPage < 1) currentPage = 1;

    var start = (currentPage - 1) * ROWS_PER_PAGE;
    var pageItems = visible.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = '';

    if (pageItems.length === 0) {
      var emptyRow = document.createElement('tr');
      var emptyCell = document.createElement('td');
      emptyCell.setAttribute('colspan', String(headerButtons.length));
      emptyCell.textContent = 'No results';
      emptyRow.appendChild(emptyCell);
      tbody.appendChild(emptyRow);
    } else {
      for (var i = 0; i < pageItems.length; i++) {
        var person = pageItems[i];
        var row = document.createElement('tr');

        var nameCell = document.createElement('td');
        nameCell.textContent = person.name;
        row.appendChild(nameCell);

        var ageCell = document.createElement('td');
        ageCell.textContent = String(person.age);
        row.appendChild(ageCell);

        var cityCell = document.createElement('td');
        cityCell.textContent = person.city;
        row.appendChild(cityCell);

        tbody.appendChild(row);
      }
    }

    pageInfo.textContent = 'Page ' + currentPage + ' of ' + total;
    prevButton.disabled = currentPage <= 1;
    nextButton.disabled = currentPage >= total;

    headerButtons.forEach(function (btn) {
      var th = btn.parentNode;
      var key = btn.getAttribute('data-sort');
      if (!sortKey) {
        th.removeAttribute('aria-sort');
      } else if (key === sortKey) {
        th.setAttribute('aria-sort', sortDir);
      } else {
        th.setAttribute('aria-sort', 'none');
      }
    });
  }

  headerButtons.forEach(function (btn) {
    btn.addEventListener('click', function () {
      var key = btn.getAttribute('data-sort');
      if (sortKey === key) {
        sortDir = sortDir === 'ascending' ? 'descending' : 'ascending';
      } else {
        sortKey = key;
        sortDir = 'ascending';
      }
      currentPage = 1;
      render();
    });
  });

  filterInput.addEventListener('input', function () {
    currentPage = 1;
    render();
  });

  prevButton.addEventListener('click', function () {
    if (currentPage > 1) {
      currentPage--;
      render();
    }
  });

  nextButton.addEventListener('click', function () {
    var total = totalPagesFor(getVisible().length);
    if (currentPage < total) {
      currentPage++;
      render();
    }
  });

  render();
})();
