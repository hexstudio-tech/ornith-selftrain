import { get, set, remove } from './json-path';

const freeze = (x) => {
  if (x !== null && typeof x === 'object') Object.values(Object.freeze(x)).forEach(freeze);
  return x;
};
const data = () => freeze({ users: [{ name: 'Ada', tags: ['x', 'y'] }, { name: 'Bob' }], meta: { n: 0, none: null } });

describe('get', () => {
  test('names, indexes and the empty path', () => {
    const d = data();
    expect(get(d, 'users[0].name')).toBe('Ada');
    expect(get(d, 'users[0].tags[1]')).toBe('y');
    expect(get(d, 'meta.none')).toBe(null);
    expect(get(d, '')).toBe(d);
    expect(get([[1, 2]], '[0][1]')).toBe(2);
  });

  test('quoted names', () => {
    const d = { 'a.b': { ']"\\': 1 }, '': 2, 0: 'zero' };
    expect(get(d, '["a.b"]["]\\"\\\\"]')).toBe(1);
    expect(get(d, '[""]')).toBe(2);
    expect(get(d, '["0"]')).toBe('zero');
    expect(get({ a: { 'b c': 3 } }, 'a["b c"]')).toBe(3);
  });

  test('nothing there', () => {
    const d = data();
    for (const p of ['nope', 'users[7]', 'users[0].nope.more', 'meta.none.x', 'meta.n.x', 'users.length', 'meta[0]', 'toString']) {
      expect(get(d, p)).toBeUndefined();
    }
    expect(get('text', '[0]')).toBeUndefined();
    expect(get({ 0: 'a' }, '[0]')).toBeUndefined();
  });
});

test('invalid paths', () => {
  const bad = ['.a', 'a.', 'a..b', 'a[', 'a[]', 'a[-1]', 'a[x]', 'a]', '[0]a', 'a["b', 'a["b\\n"]', "a['b']", 'a.[0]', '.'];
  for (const p of bad) {
    expect(() => get({}, p)).toThrow(new Error(`invalid path: ${p}`));
    expect(() => set(null, p, 1)).toThrow(new Error(`invalid path: ${p}`));
    expect(() => remove(null, p)).toThrow(new Error(`invalid path: ${p}`));
  }
});

describe('set', () => {
  test('changes one value and shares the rest', () => {
    const d = data();
    const r = set(d, 'users[0].name', 'Eva');
    expect(r).toEqual({ users: [{ name: 'Eva', tags: ['x', 'y'] }, { name: 'Bob' }], meta: { n: 0, none: null } });
    expect(d).toEqual(data());
    expect(r.meta).toBe(d.meta);
    expect(r.users[1]).toBe(d.users[1]);
    expect(r.users[0].tags).toBe(d.users[0].tags);
  });

  test('creates what is missing', () => {
    expect(set({}, 'a.b[1].c', 1)).toEqual({ a: { b: [null, { c: 1 }] } });
    expect(set(undefined, '[0]', 1)).toEqual([1]);
    expect(set(freeze([1]), '[3]', 4)).toEqual([1, null, null, 4]);
    expect(set({}, 'toString.x', 1)).toEqual({ toString: { x: 1 } });
  });

  test('the empty path replaces everything', () => {
    expect(set(data(), '', 5)).toBe(5);
  });

  test('wrong kind', () => {
    const d = data();
    for (const p of ['users.name', 'meta[0]', 'meta.none.x', 'meta.n[0]', 'users[0].name.first']) {
      expect(() => set(d, p, 1)).toThrow(new Error(`type mismatch: ${p}`));
    }
    expect(() => set(null, 'a', 1)).toThrow(new Error('type mismatch: a'));
  });

  test('the same value gives the same data', () => {
    const d = data();
    expect(set(d, 'users[0].name', 'Ada')).toBe(d);
    expect(set(d, 'meta', d.meta)).toBe(d);
    const z = set(d, 'meta.n', -0);
    expect(z).not.toBe(d);
    expect(Object.is(z.meta.n, -0)).toBe(true);
  });

  test('undefined can be added as a property', () => {
    expect(Object.keys(set({}, 'a', undefined))).toEqual(['a']);
  });
});

describe('remove', () => {
  test('properties and elements', () => {
    const d = data();
    const r = remove(d, 'users[0].tags[0]');
    expect(r.users[0]).toEqual({ name: 'Ada', tags: ['y'] });
    expect(r.users[1]).toBe(d.users[1]);
    expect(r.meta).toBe(d.meta);
    expect(remove(d, 'users[0]').users).toEqual([{ name: 'Bob' }]);
    expect(Object.keys(remove(d, 'meta.none').meta)).toEqual(['n']);
    expect(d).toEqual(data());
  });

  test('nothing there gives the same data', () => {
    const d = data();
    for (const p of ['nope', 'users[2]', 'users.length', 'meta.none.x', 'nope.a[0]', 'meta.toString']) expect(remove(d, p)).toBe(d);
  });

  test('the empty path', () => {
    expect(remove(data(), '')).toBeUndefined();
  });
});
