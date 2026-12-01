The bug is in `render()`: when no sort is active (`sortKey` is null), I skip the filter entirely and just show `data.slice()`. That's why filtering with `zzzz` still returned 25 rows (10 on page 1). The filter must always be applied.

app.js
```js
(function () {
  'use strict';

  const ROWS_PER_PAGE = 10;

  const table = document.getElementById('people');
  const tbody = table.querySelector('tbody');
  const filterInput = document.getElementById('filter');
  const pageInfo = document.getElementById('page-info');
  const prevBtn = document.getElementById('prev');
  const nextBtn = document.getElementById('next');
  const headerButtons = Array.from(table.querySelectorAll('thead th button'));
  const headerCells = Array.from(table.querySelectorAll('thead th'));

  // Preserve original order for stable sorting.
  const data = window.PEOPLE.map(function (person, index) {
    return Object.assign({}, person, { __index: index });
  });

  let sortKey = null;     // 'name' | 'age' | 'city' | null
  let sortDir = 'asc';    // 'asc' | 'desc'
  let currentPage = 1;
  let filtered = data.slice();

  function sortData() {
    if (!sortKey) {
      filtered = data.slice();
      return;
    }
    const key = sortKey;
    filtered = data
      .map(function (person, index) {
        return Object.assign({}, person, { __index: index });
      })
      .sort(function (a, b) {
        let cmp;
        if (key === 'age') {
          cmp = a.age - b.age;
        } else {
          cmp = a[key].localeCompare(b[key]);
        }
        if (cmp !== 0) {
          return sortDir === 'asc' ? cmp : -cmp;
        }
        // Equal values: keep original data order (stable sort).
        return a.__index - b.__index;
      });
  }

  function updateSortIndicators() {
    headerCells.forEach(function (th, i) {
      const key = headerButtons[i].getAttribute('data-sort');
      if (key === sortKey) {
        th.setAttribute('aria-sort', sortDir === 'asc' ? 'ascending' : 'descending');
      } else {
        th.setAttribute('aria-sort', 'none');
      }
    });
  }

  function render() {
    sortData();

    const q = filterInput.value.trim().toLowerCase();
    filtered = filtered.filter(function (p) {
      return (
        p.name.toLowerCase().includes(q) ||
        p.city.toLowerCase().includes(q)
      );
    });

    const totalPages = Math.max(1, Math.ceil(filtered.length / ROWS_PER_PAGE));
    if (currentPage > totalPages) currentPage = totalPages;
    if (currentPage < 1) currentPage = 1;

    const start = (currentPage - 1) * ROWS_PER_PAGE;
    const pageRows = filtered.slice(start, start + ROWS_PER_PAGE);

    tbody.textContent = '';

    if (pageRows.length === 0) {
      const tr = document.createElement('tr');
      const td = document.createElement('td');
      td.colspan = 3;
      td.textContent = 'No results';
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      pageRows.forEach(function (person) {
        const tr = document.createElement('tr');

        const tdName = document.createElement('td');
        tdName.textContent = person.name;

        const tdAge = document.createElement('td');
        tdAge.textContent = String(person.age);

        const tdCity = document.createElement('td');
        tdCity.textContent = person.city;

        tr.appendChild(tdName);
        tr.appendChild(tdAge);
        tr.appendChild(tdCity);
        tbody.appendChild(tr);
      });
    }

    pageInfo.textContent = 'Page ' + currentPage + ' of ' + totalPages;
    prevBtn.disabled = currentPage <= 1;
    nextBtn.disabled = currentPage >= totalPages;
  }

  headerButtons.forEach(function (btn) {
    btn.addEventListener('click', function () {
      const key = btn.getAttribute('data-sort');
      if (sortKey === key) {
        sortDir = sortDir === 'asc' ? 'desc' : 'asc';
      } else {
        sortKey = key;
        sortDir = 'asc';
      }
      currentPage = 1;
      updateSortIndicators();
      render();
    });
  });

  filterInput.addEventListener('input', function () {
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
    const totalPages = Math.max(1, Math.ceil(filtered.length / ROWS_PER_PAGE));
    if (currentPage < totalPages) {
      currentPage += 1;
      render();
    }
  });

  updateSortIndicators();
  render();
})();
```

index.html and style.css are unchanged (they already passed their tests).