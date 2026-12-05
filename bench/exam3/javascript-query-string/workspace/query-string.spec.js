import { parse, stringify } from './query-string';

describe('parse', () => {
  test('plain pairs', () => {
    expect(parse('a=1&b=two')).toEqual({ a: '1', b: 'two' });
    expect(parse('?a=1')).toEqual({ a: '1' });
    expect(parse('')).toEqual({});
    expect(parse('?')).toEqual({});
    expect(parse('&&a=1&')).toEqual({ a: '1' });
    expect(parse('flag&x=')).toEqual({ flag: '', x: '' });
    expect(parse('eq=a=b')).toEqual({ eq: 'a=b' });
  });

  test('decoding', () => {
    expect(parse('q=hello+world&n=%C3%A9t%C3%A9')).toEqual({ q: 'hello world', n: 'été' });
    expect(parse('a%20b=c%2Bd')).toEqual({ 'a b': 'c+d' });
    expect(parse('bad=%E0%A4%A&p=100%')).toEqual({ bad: '%E0%A4%A', p: '100%' });
    expect(parse('bad=50%+off')).toEqual({ bad: '50% off' });
  });

  test('nested objects and arrays', () => {
    expect(parse('a[b]=1&a[c]=2')).toEqual({ a: { b: '1', c: '2' } });
    expect(parse('a[b][c]=x')).toEqual({ a: { b: { c: 'x' } } });
    expect(parse('l[]=1&l[]=2')).toEqual({ l: ['1', '2'] });
    expect(parse('l[][x]=1&l[][x]=2')).toEqual({ l: [{ x: '1' }, { x: '2' }] });
    expect(parse('m[k][]=a&m[k][]=b')).toEqual({ m: { k: ['a', 'b'] } });
    expect(parse('l[][]=1')).toEqual({ l: [['1']] });
    expect(parse('a%5Bb%5D=1')).toEqual({ a: { b: '1' } });
  });

  test('keys that are not bracket keys stay plain', () => {
    expect(parse('a[b=1&c]=2&[d]=3&e[f]g=4')).toEqual({ 'a[b': '1', 'c]': '2', '[d]': '3', 'e[f]g': '4' });
    expect(parse('a[[b]]=1')).toEqual({ 'a[[b]]': '1' });
  });

  test('the later pair wins', () => {
    expect(parse('a=1&a=2')).toEqual({ a: '2' });
    expect(parse('a=1&a[b]=2')).toEqual({ a: { b: '2' } });
    expect(parse('a[b]=2&a=1')).toEqual({ a: '1' });
    expect(parse('a[]=1&a[x]=2')).toEqual({ a: { x: '2' } });
    expect(parse('a[x]=2&a[]=1')).toEqual({ a: ['1'] });
  });

  test('dangerous keys are ignored', () => {
    const r = parse('__proto__[x]=1&a[constructor]=2&b[prototype][c]=3&ok=1&constructor=4');
    expect(r).toEqual({ ok: '1' });
    expect({}.x).toBeUndefined();
    expect(Object.getPrototypeOf(r)).toBe(Object.prototype);
  });
});

describe('stringify', () => {
  test('plain values', () => {
    expect(stringify({ a: '1', b: 'two words', c: 3, d: true })).toBe('a=1&b=two+words&c=3&d=true');
    expect(stringify({})).toBe('');
    expect(stringify({ 'a&b': 'c=d', é: 'ü/?' })).toBe('a%26b=c%3Dd&%C3%A9=%C3%BC%2F%3F');
  });

  test('nested values', () => {
    expect(stringify({ a: { b: '1', c: { d: '2' } } })).toBe('a[b]=1&a[c][d]=2');
    expect(stringify({ l: ['1', '2'], o: [{ x: 'y' }] })).toBe('l[]=1&l[]=2&o[][x]=y');
    expect(stringify({ 'k k': { 'a b': 'c d' } })).toBe('k+k[a+b]=c+d');
  });

  test('nothing for null, undefined and empty containers', () => {
    expect(stringify({ a: null, b: undefined, c: [], d: {}, e: 'x', f: [null] })).toBe('e=x');
  });

  test('round trip', () => {
    const x = { q: 'a b&c=d+e', list: ['1', '', 'x y'], deep: { k: { v: ['%'] } }, 'we[ird': 'ok', empty: '' };
    expect(parse(stringify(x))).toEqual(x);
  });
});
