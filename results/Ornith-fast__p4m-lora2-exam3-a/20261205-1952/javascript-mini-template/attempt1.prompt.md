# Task

# Mini template

Implement `render(template, data)` in `mini-template.js`, a small template language.

## Tags

- `{{name}}` writes a value, HTML-escaped: `&` `<` `>` `"` `'` become `&amp;` `&lt;` `&gt;` `&quot;` `&#39;`.
- `{{{name}}}` writes it without escaping.
- `{{#name}}...{{/name}}` is a section, `{{^name}}...{{/name}}` an inverted section, `{{! text }}` a comment (writes
  nothing).
- Spaces inside the braces around the name are allowed: `{{ name }}`, `{{# list }}`.
- Text outside tags is copied as it is; there is no special handling of lines or spaces around tags.

## Names and values

A name is `.` (the current value) or one or more parts separated by dots (`user.address.city`). To find `a.b.c`, look
for `a` in the current context; if it is not there (the context is not an object, or does not have the property), look
in the enclosing contexts, outwards, up to `data`. Then follow `b` and `c` from the value found; if any step is missing,
the value is missing.

Writing a value: a missing value, `null` and `undefined` write nothing; anything else is written with `String(value)`.

## Sections

A section's value decides what happens:

- missing, `null`, `undefined`, `false`, `0`, `''` or an empty array: nothing;
- a non-empty array: the content is rendered once per element, with that element as the current context;
- any other value: the content is rendered once, with that value as the current context.

An inverted section is rendered once (with the same context) exactly when a section would render nothing.

## Errors

`render` throws an `Error` whose message is `unclosed section: NAME` if a section is never closed (the innermost one if
several), `unexpected close: NAME` if a closing tag does not match the innermost open section, or `unclosed tag` if a
`{{` has no matching `}}` (or `}}}` for a triple tag).


# Editable files

mini-template.js
```
export const render = (template, data) => {
  throw new Error('Remove this line and implement the function');
};
```


Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.