const tabs = [...document.querySelectorAll('[role="tab"]')];
const enabled = () => tabs.filter((t) => t.getAttribute('aria-disabled') !== 'true');
const nameOf = (tab) => tab.id.replace('tab-', '');

function select(tab, focus) {
  for (const t of tabs) {
    const on = t === tab;
    t.setAttribute('aria-selected', String(on));
    t.tabIndex = on ? 0 : -1;
    document.getElementById(t.getAttribute('aria-controls')).hidden = !on;
  }
  if (focus) tab.focus();
}

function choose(tab) {
  select(tab, true);
  history.replaceState(null, '', `#${nameOf(tab)}`);
}

for (const tab of tabs) {
  tab.addEventListener('click', () => {
    if (tab.getAttribute('aria-disabled') !== 'true') choose(tab);
  });
  tab.addEventListener('keydown', (e) => {
    const list = enabled();
    const at = list.indexOf(document.querySelector('[role="tab"][aria-selected="true"]'));
    const moves = {
      ArrowRight: (at + 1) % list.length,
      ArrowLeft: (at - 1 + list.length) % list.length,
      Home: 0,
      End: list.length - 1,
    };
    if (!(e.key in moves)) return;
    e.preventDefault();
    choose(list[moves[e.key]]);
  });
}

const start = enabled().find((t) => `#${nameOf(t)}` === location.hash) || tabs[0];
select(start, false);
