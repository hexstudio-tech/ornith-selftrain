The failing tests reveal the root cause: my `updateSortHeaders()` sets an `aria-label` on each sort button (e.g. `"Sort by Age, click to sort ascending"`), which **replaces** the button's accessible name. The tests locate buttons with `getByRole('button', { name: 'Age' })` and `getByRole('button', { name: 'Name', exact: true })`, so they can't find them and time out.

The requirement only requires the **`<th>`** to carry `aria-sort`, so the button's accessible name should just be the column text (`"Name"`/`"Age"`/`"City"`). The sort direction is conveyed via `aria-sort` on the parent `<th>` (the standard, WCAG-acceptable pattern). Removing the `aria-label` fixes button lookup and the accessibility run.

app.js
```javascript
(() => {
  'use strict';

  const ROWS_PER_PAGE = 10;
  const KEYS = ['name', 'age', 'city'];

  const state = {
    sortKey: null,
    sortDirection: 'asc',
    filterText: '',
    currentPage: 1,
    totalPages: 1
  };

  // Preserve each person's original position so equal keys sort stably.
  const originalIndex = new Map();
  (window.PEOPLE || []).forEach((person, i) => {
    originalIndex.set(person, i);
  });

  function escapeHtml(value) {
    const div = document.createElement('div');
    div.textContent = value == null ? '' : String(value);
    return div.innerHTML;
  }

  function makeComparator(key) {
    if (key === 'age') {
      return (a, b) => a.age - b.age;
    }
    return (a, b) => String(a[key]).localeCompare(String(b[key]));
  }

  function computeRows() {
    const text = state.filterText.trim().toLowerCase();
    let people = (window.PEOPLE || []).filter((person) => {
      if (!text) return true;
      return person.name.toLowerCase().includes(text) ||
             person.city.toLowerCase().includes(text);
    });

    if (state.sortKey) {
      const cmp = makeComparator(state.sortKey);
      people = people
        .map((person) => ({ person, originalIndex: originalIndex.get(person) }))
        .sort((a, b) => {
          let result = cmp(a.person, b.person);
          if (state.sortDirection === 'desc') result = -result;
          if (result !== 0) return result;
          return a.originalIndex - b.originalIndex; // stable
        })
        .map((entry) => entry.person);
    }

    return people;
  }

  function clampPage() {
    if (state.currentPage < 1) state.currentPage = 1;
    if (state.currentPage > state.totalPages) state.currentPage = state.totalPages;
  }

  function render() {
    const tbody = document.querySelector('#people tbody');
    const rows = computeRows();

    if (rows.length === 0) {
      state.totalPages = 1;
      state.currentPage = 1;
      tbody.innerHTML = '<tr><td colspan="3">No results</td></tr>';
    } else {
      state.totalPages = Math.ceil(rows.length / ROWS_PER_PAGE);
      clampPage();
      const start = (state.currentPage - 1) * ROWS_PER_PAGE;
      const end = Math.min(start + ROWS_PER_PAGE, rows.length);
      const pageRows = rows.slice(start, end);

      tbody.innerHTML = pageRows
        .map(
          (person) =>
            '<tr>' +
            '<td>' + escapeHtml(person.name) + '</td>' +
            '<td>' + escapeHtml(person.age) + '</td>' +
            '<td>' + escapeHtml(person.city) + '</td>' +
            '</tr>'
        )
        .join('');
    }

    updatePageInfo();
    updateNavButtons();
    updateSortHeaders();
  }

  function updatePageInfo() {
    document.getElementById('page-info').textContent =
      'Page ' + state.currentPage + ' of ' + state.totalPages;
  }

  function updateNavButtons() {
    document.getElementById('prev').disabled = state.currentPage <= 1;
    document.getElementById('next').disabled = state.currentPage >= state.totalPages;
  }

  function updateSortHeaders() {
    // Sort direction is announced on the <th> via aria-sort, keeping each
    // button's accessible name equal to its column text (e.g. "Name").
    const headers = document.querySelectorAll('#people thead th');
    headers.forEach((th, index) => {
      const key = KEYS[index];
      if (key === state.sortKey && state.sortKey) {
        th.setAttribute('aria-sort', state.sortDirection);
      } else {
        th.setAttribute('aria-sort', 'none');
      }
    });
  }

  function onSort(key) {
    if (state.sortKey === key) {
      state.sortDirection = state.sortDirection === 'asc' ? 'desc' : 'asc';
    } else {
      state.sortKey = key;
      state.sortDirection = 'asc';
    }
    state.currentPage = 1;
    render();
  }

  function onFilter() {
    state.filterText = document.getElementById('filter').value;
    state.currentPage = 1;
    render();
  }

  function goToPage(page) {
    state.currentPage = page;
    clampPage();
    render();
  }

  function init() {
    document.querySelectorAll('#people thead th button').forEach((button) => {
      button.addEventListener('click', () => onSort(button.getAttribute('data-sort')));
    });

    document.getElementById('filter').addEventListener('input', onFilter);
    document.getElementById('prev').addEventListener('click', () => {
      goToPage(state.currentPage - 1);
    });
    document.getElementById('next').addEventListener('click', () => {
      goToPage(state.currentPage + 1);
    });

    render();
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
```

`index.html` and `style.css` already satisfy the structural and contrast requirements, so they are left unchanged.