const PER_PAGE = 10;
const state = { key: null, dir: 1, page: 1, filter: '' };
const tbody = document.querySelector('#people tbody');
const ths = [...document.querySelectorAll('#people thead th')];

function view() {
  const q = state.filter.toLowerCase();
  const list = window.PEOPLE.filter((p) => p.name.toLowerCase().includes(q) || p.city.toLowerCase().includes(q));
  if (state.key) {
    const k = state.key;
    list.sort((a, b) => state.dir * (k === 'age' ? a.age - b.age : a[k].localeCompare(b[k]))); // Array.sort is stable
  }
  return list;
}

function render() {
  const list = view();
  const pages = Math.max(1, Math.ceil(list.length / PER_PAGE));
  const slice = list.slice((state.page - 1) * PER_PAGE, state.page * PER_PAGE);
  tbody.replaceChildren(...(slice.length ? slice.map((p) => {
    const tr = document.createElement('tr');
    for (const v of [p.name, p.age, p.city]) {
      const td = document.createElement('td');
      td.textContent = v;
      tr.append(td);
    }
    return tr;
  }) : [Object.assign(document.createElement('tr'), { innerHTML: '<td colspan="3">No results</td>' })]));
  document.getElementById('page-info').textContent = `Page ${state.page} of ${pages}`;
  document.getElementById('prev').disabled = state.page <= 1;
  document.getElementById('next').disabled = state.page >= pages;
  for (const th of ths) {
    if (th.dataset.key === state.key) th.setAttribute('aria-sort', state.dir === 1 ? 'ascending' : 'descending');
    else th.removeAttribute('aria-sort');
  }
}

for (const th of ths) {
  th.querySelector('button').addEventListener('click', () => {
    state.dir = state.key === th.dataset.key ? -state.dir : 1;
    state.key = th.dataset.key;
    state.page = 1;
    render();
  });
}
document.getElementById('filter').addEventListener('input', (e) => { state.filter = e.target.value; state.page = 1; render(); });
document.getElementById('prev').addEventListener('click', () => { state.page--; render(); });
document.getElementById('next').addEventListener('click', () => { state.page++; render(); });
render();
