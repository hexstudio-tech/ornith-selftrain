(function () {
  'use strict';

  var PEOPLE = window.PEOPLE || [];
  var ROWS_PER_PAGE = 10;

  // Sort state: null means "original data order"
  var sortKey = null; // 'name' | 'age' | 'city' | null
  var sortDesc = false;
  var currentPage = 1;
  var filterText = '';

  // DOM references
  var table = document.getElementById('people');
  var tbody = table.querySelector('tbody');
  var filterInput = document.getElementById('filter');
  var prevBtn = document.getElementById('prev');
  var nextBtn = document.getElementById('next');
  var pageInfo = document.getElementById('page-info');
  var headerButtons = Array.from(table.querySelectorAll('thead button'));

  // Attach a stable original index so equal values keep their data order.
  var indexedData = PEOPLE.map(function (item, index) {
    return Object.assign({}, item, { __index: index });
  });

  function getFilteredData() {
    if (!filterText) {
      return indexedData.slice();
    }
    var q = filterText.toLowerCase();
    return indexedData.filter(function (d) {
      return d.name.toLowerCase().includes(q) || d.city.toLowerCase().includes(q);
    });
  }

  function getSortedData(data) {
    if (!sortKey) {
      return data.slice();
    }
    var sorted = data.slice();
    sorted.sort(function (a, b) {
      var cmp;
      if (sortKey === 'age') {
        cmp = a.age - b.age;
      } else {
        cmp = a[sortKey].localeCompare(b[sortKey]);
      }
      if (cmp === 0) {
        cmp = a.__index - b.__index; // keep original order for ties (stable)
      }
      return sortDesc ? -cmp : cmp;
    });
    return sorted;
  }

  function totalSorted() {
    return getSortedData(getFilteredData());
  }

  function updateSortIndicators() {
    headerButtons.forEach(function (btn) {
      var key = btn.getAttribute('data-sort');
      btn.parentElement.setAttribute('aria-sort', key === sortKey
        ? (sortDesc ? 'descending' : 'ascending')
        : 'none');
    });
  }

  function render() {
    var data = getSortedData(getFilteredData());
    var totalPages = data.length === 0 ? 1 : Math.ceil(data.length / ROWS_PER_PAGE);

    if (currentPage > totalPages) currentPage = totalPages;
    if (currentPage < 1) currentPage = 1;

    var start = (currentPage - 1) * ROWS_PER_PAGE;
    var pageData = data.slice(start, start + ROWS_PER_PAGE);

    tbody.innerHTML = '';

    if (pageData.length === 0) {
      var tr = document.createElement('tr');
      var td = document.createElement('td');
      td.setAttribute('colspan', '3');
      td.className = 'empty-cell';
      td.textContent = 'No results';
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      pageData.forEach(function (d) {
        var row = document.createElement('tr');

        var tdName = document.createElement('td');
        tdName.textContent = d.name;
        row.appendChild(tdName);

        var tdAge = document.createElement('td');
        tdAge.textContent = String(d.age);
        row.appendChild(tdAge);

        var tdCity = document.createElement('td');
        tdCity.textContent = d.city;
        row.appendChild(tdCity);

        tbody.appendChild(row);
      });
    }

    pageInfo.textContent = 'Page ' + currentPage + ' of ' + totalPages;
    prevBtn.disabled = currentPage <= 1;
    nextBtn.disabled = currentPage >= totalPages;

    updateSortIndicators();
  }

  function toggleSort(key) {
    if (sortKey === key) {
      sortDesc = !sortDesc;
    } else {
      sortKey = key;
      sortDesc = false;
    }
    currentPage = 1;
    render();
  }

  headerButtons.forEach(function (btn) {
    btn.addEventListener('click', function () {
      toggleSort(btn.getAttribute('data-sort'));
    });
  });

  filterInput.addEventListener('input', function () {
    filterText = filterInput.value;
    currentPage = 1;
    render();
  });

  prevBtn.addEventListener('click', function () {
    if (currentPage > 1) {
      currentPage -= 1;
      render();
    }
  });

  nextBtn.addEventListener('click', function () {
    var data = getSortedData(getFilteredData());
    var totalPages = data.length === 0 ? 1 : Math.ceil(data.length / ROWS_PER_PAGE);
    if (currentPage < totalPages) {
      currentPage += 1;
      render();
    }
  });

  render();
})();
