The error is a simple bug: I forgot to pass the `line` argument when calling `expand_value` in `expand_key`. Let me fix that.

The line in `expand_key`:
```python
result = expand_value(raw, section, visiting)
```
should be:
```python
result = expand_value(raw, section, visiting, _lines[section][key])
```

Let me fix this in the final file.