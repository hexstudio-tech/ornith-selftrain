(function () {
  'use strict';

  const PEOPLE = window.PEOPLE || [];
  const ROWS_PER_PAGE = 10;

  const state = {
    filter: '',
    page: 1,
    sortColumn: null,       // 'name' | 'age' | 'city' | null
    sortDir: 'ascending'    // 'ascending' | 'descending'
  };

  const columns = ['name', 'age', 'city'];

  const els = {
    filter: document.getElementById('filter'),
    tbody: document.getElementById('tbody'),
    prev: document.getElementById('prev'),
    next: document.getElementById('next'),
    pageInfo: document.getElementById('page-info'),
    headers: Array.from(document.querySelectorAll('#people thead th'))
  };

  function getFilteredData() {
    const term = state.filter.trim().toLowerCase();
    const rows = PEOPLE.map((p, i) => ({ ...p, _origIndex: i }));
    if (!term) return rows;
    return rows.filter(p =>
      p.name.toLowerCase().includes(term) || p.city.toLowerCase().includes(term)
    );
  }

  function sortedRows(rows) {
    if (!state.sortColumn) return rows;
    const dir = state.sortDir === 'descending' ? -1 : 1;
    const col = state.sortColumn;
    return rows.slice().sort((a, b) => {
      let cmp;
      if (col === 'age') {
        cmp = a.age - b.age;
      } else {
        cmp = String(a[col]).localeCompare(b[col]);
      }
      if (cmp !== 0) return cmp * dir;
      return a._origIndex - b._origIndex; // stable tie-breaker
    });
  }

  function computeTotalPages(rows) {
    return Math.max(1, Math.ceil(rows.length / ROWS_PER_PAGE));
  }

  function updateSortIndicators() {
    els.headers.forEach(th => {
      const col = th.dataset.column;
      th.setAttribute('aria-sort', col === state.sortColumn ? state.sortDir : 'none');
    });
  }

  function render() {
    const sorted = sortedRows(getFilteredData());
    const totalPages = computeTotalPages(sorted);

    if (state.page > totalPages) state.page = totalPages;
    if (state.page < 1) state.page = 1;

    const start = (state.page - 1) * ROWS_PER_PAGE;
    const pageRows = sorted.slice(start, start + ROWS_PER_PAGE);

    els.tbody.innerHTML = '';

    if (pageRows.length === 0) {
      const tr = document.createElement('tr');
      tr.classList.add('no-results');
      const td = document.createElement('td');
      td.setAttribute('colspan', '3');
      td.textContent = 'No results';
      tr.appendChild(td);
      els.tbody.appendChild(tr);
    } else {
      for (const row of pageRows) {
        const tr = document.createElement('tr');
        for (const key of columns) {
          const td = document.createElement('td');
          td.textContent = row[key];
          tr.appendChild(td);
        }
        els.tbody.appendChild(tr);
      }
    }

    els.pageInfo.textContent = `Page ${state.page} of ${totalPages}`;
    els.prev.disabled = state.page <= 1;
    els.next.disabled = state.page >= totalPages;

    updateSortIndicators();
  }

  els.headers.forEach(th => {
    const col = th.dataset.column;
    th.addEventListener('click', () => {
      if (state.sortColumn === col) {
        state.sortDir = state.sortDir === 'ascending' ? 'descending' : 'ascending';
      } else {
        state.sortColumn = col;
        state.sortDir = 'ascending';
      }
      state.page = 1;
      render();
    });
  });

  els.filter.addEventListener('input', (e) => {
    state.filter = e.target.value;
    state.page = 1;
    render();
  });

  els.prev.addEventListener('click', () => {
    if (state.page > 1) {
      state.page -= 1;
      render();
    }
  });

  els.next.addEventListener('click', () => {
    const totalPages = computeTotalPages(sortedRows(getFilteredData()));
    if (state.page < totalPages) {
      state.page += 1;
      render();
    }
  });

  render();
})();
