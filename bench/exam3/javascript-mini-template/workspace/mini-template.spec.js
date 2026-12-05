import { render } from './mini-template';

describe('values', () => {
  test('names, dots and spaces', () => {
    expect(render('Hi {{name}}!', { name: 'Ada' })).toBe('Hi Ada!');
    expect(render('{{ user.address.city }}', { user: { address: { city: 'Rome' } } })).toBe('Rome');
    expect(render('{{a}}{{b}}{{c}}{{d}}{{e}}', { a: 0, b: false, c: null, e: '' })).toBe('0false');
    expect(render('{{user.nope.x}}|{{nope}}', { user: {} })).toBe('|');
    expect(render('{{n}} {{list}}', { n: 3.5, list: [1, 2] })).toBe('3.5 1,2');
    expect(render('no tags', {})).toBe('no tags');
  });

  test('escaping', () => {
    const data = { s: `<a href="x">Tom & 'Jerry'</a>` };
    expect(render('{{s}}', data)).toBe('&lt;a href=&quot;x&quot;&gt;Tom &amp; &#39;Jerry&#39;&lt;/a&gt;');
    expect(render('{{{s}}}', data)).toBe(data.s);
    expect(render('{{{ s }}}', { s: '&' })).toBe('&');
  });

  test('comments', () => {
    expect(render('a{{! ignore {{this}} }}b', { this: 'x' })).toBe('a }}b');
    expect(render('a{{!}}b', {})).toBe('ab');
  });
});

describe('sections', () => {
  test('lists', () => {
    const data = { items: [{ name: 'a' }, { name: 'b' }] };
    expect(render('{{#items}}[{{name}}]{{/items}}', data)).toBe('[a][b]');
    expect(render('{{#nums}}{{.}},{{/nums}}', { nums: [1, 2, 3] })).toBe('1,2,3,');
    expect(render('{{# items }}x{{/ items }}', { items: [] })).toBe('');
  });

  test('false values render nothing', () => {
    for (const v of [undefined, null, false, 0, '', []]) {
      expect(render('<{{#v}}yes{{/v}}>', { v })).toBe('<>');
      expect(render('<{{^v}}no{{/v}}>', { v })).toBe('<no>');
    }
    expect(render('<{{#missing}}yes{{/missing}}{{^missing}}no{{/missing}}>', {})).toBe('<no>');
  });

  test('other values render once with the value as context', () => {
    expect(render('{{#user}}{{name}} is {{age}}{{/user}}', { user: { name: 'Bo', age: 7 } })).toBe('Bo is 7');
    expect(render('{{#flag}}on{{/flag}}{{^flag}}off{{/flag}}', { flag: true })).toBe('on');
    expect(render('{{#n}}[{{.}}]{{/n}}', { n: 5 })).toBe('[5]');
    expect(render('{{#s}}<{{.}}>{{/s}}', { s: 'x&y' })).toBe('<x&amp;y>');
  });

  test('names are looked up outwards', () => {
    const data = { sep: '-', rows: [{ cells: ['a', 'b'] }, { cells: ['c'], sep: '+' }] };
    expect(render('{{#rows}}{{#cells}}{{.}}{{sep}}{{/cells}}|{{/rows}}', data)).toBe('a-b-|c+|');
    expect(render('{{#a}}{{#b}}{{c.d}}{{/b}}{{/a}}', { a: { c: { d: 'found' } }, b: true })).toBe('found');
    expect(render('{{#a}}{{x}}{{/a}}', { a: { x: null }, x: 'outer' })).toBe('');
  });

  test('a dotted name stops at its first part', () => {
    expect(render('{{#a}}{{b.c}}{{/a}}', { a: { b: {} }, b: { c: 'outer' } })).toBe('');
  });

  test('nested sections with the same name', () => {
    const data = { t: [{ t: [{ v: 1 }, { v: 2 }] }, { t: [] }] };
    expect(render('{{#t}}({{#t}}{{v}}{{/t}}){{/t}}', data)).toBe('(12)()');
  });
});

describe('errors', () => {
  test('sections that do not match', () => {
    expect(() => render('{{#a}}x', {})).toThrow('unclosed section: a');
    expect(() => render('{{#a}}{{#b}}{{/b}}', {})).toThrow('unclosed section: a');
    expect(() => render('{{#a}}{{^b}}', {})).toThrow('unclosed section: b');
    expect(() => render('{{#a}}{{/b}}{{/a}}', {})).toThrow('unexpected close: b');
    expect(() => render('x{{/a}}', {})).toThrow('unexpected close: a');
  });

  test('tags that do not end', () => {
    expect(() => render('a {{b', {})).toThrow('unclosed tag');
    expect(() => render('a {{{b}}', {})).toThrow('unclosed tag');
  });
});
