(function () {
  'use strict';

  const ROWS_PER_PAGE = 10;

  const filterInput = document.getElementById('filter');
  const tbody = document.querySelector('#people tbody');
  const ths = Array.from(document.querySelectorAll('#people thead th'));
  const prevBtn = document.getElementById('prev');
  const nextBtn = document.getElementById('next');
  const pageInfo = document.getElementById('page-info');

  const state = {
    sortKey: null, // null => original order
    sortDir: 'asc',
    filter: '',
    page: 1
  };

  function getFiltered() {
    const q = state.filter.trim().toLowerCase();
    return window.PEOPLE.map((row, i) => ({ row, i })).filter(({ row }) =>
      row.name.toLowerCase().includes(q) || row.city.toLowerCase().includes(q)
    );
  }

  function getSorted() {
    const items = getFiltered();
    if (state.sortKey === null) {
      return items;
    }
    return items.sort((a, b) => {
      let res;
      if (state.sortKey === 'age') {
        res = a.row.age - b.row.age;
      } else {
        res = a.row[state.sortKey].localeCompare(b.row[state.sortKey]);
      }
      if (res !== 0) {
        return state.sortDir === 'asc' ? res : -res;
      }
      return a.i - b.i; // stable: keep original order for ties
    });
  }

  function render() {
    const sorted = getSorted();
    const total = sorted.length;
    const totalPages = total > 0 ? Math.ceil(total / ROWS_PER_PAGE) : 1;

    if (state.page > totalPages) state.page = totalPages;
    if (state.page < 1) state.page = 1;

    const start = (state.page - 1) * ROWS_PER_PAGE;
    const pageRows = sorted.slice(start, start + ROWS_PER_PAGE);

    // Body
    tbody.innerHTML = '';
    if (pageRows.length === 0) {
      const tr = document.createElement('tr');
      const td = document.createElement('td');
      td.className = 'no-results';
      td.colSpan = 3;
      td.textContent = 'No results';
      tr.appendChild(td);
      tbody.appendChild(tr);
    } else {
      for (const { row } of pageRows) {
        const tr = document.createElement('tr');
        const name = document.createElement('td');
        name.textContent = row.name;
        const age = document.createElement('td');
        age.textContent = String(row.age);
        const city = document.createElement('td');
        city.textContent = row.city;
        tr.append(name, age, city);
        tbody.appendChild(tr);
      }
    }

    // Page info
    pageInfo.textContent = `Page ${state.page} of ${totalPages}`;

    // Pagination buttons
    prevBtn.disabled = state.page <= 1;
    nextBtn.disabled = state.page >= totalPages;

    // Sort headers
    ths.forEach((th) => {
      const key = th.querySelector('button').dataset.sort;
      if (key === state.sortKey) {
        th.setAttribute('aria-sort', state.sortDir === 'asc' ? 'ascending' : 'descending');
      } else {
        th.setAttribute('aria-sort', 'none');
      }
    });
  }

  function onSort(key) {
    if (state.sortKey === key) {
      state.sortDir = state.sortDir === 'asc' ? 'desc' : 'asc';
    } else {
      state.sortKey = key;
      state.sortDir = 'asc';
    }
    state.page = 1;
    render();
  }

  ths.forEach((th) => {
    const btn = th.querySelector('button');
    btn.addEventListener('click', () => onSort(btn.dataset.sort));
  });

  filterInput.addEventListener('input', () => {
    state.filter = filterInput.value;
    state.page = 1;
    render();
  });

  prevBtn.addEventListener('click', () => {
    if (state.page > 1) {
      state.page -= 1;
      render();
    }
  });

  nextBtn.addEventListener('click', () => {
    const totalPages = getSorted().length > 0
      ? Math.ceil(getSorted().length / ROWS_PER_PAGE)
      : 1;
    if (state.page < totalPages) {
      state.page += 1;
      render();
    }
  });

  render();
})();
