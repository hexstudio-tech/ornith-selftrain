The tests failed:
```
  
E         Omitting 1 identical items, use -vv to show
E         Differing items:
E         {'server': {'host': 'example.org', 'Port': '8080'}} != {'server': {'host': 'example.org', 'port': '8080'}}
E         Use -v to get more diff

ini_config_test.py:15: AssertionError
________________ test_indented_lines_that_are_not_continuations ________________

    def test_indented_lines_that_are_not_continuations():
        assert parse("[s]\n\n  key = v\n") == {"s": {"key": "v"}}
>       assert parse("  [s]\n  a = 1\n    b\n") == {"s": {"a": "1\nb"}}
               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

ini_config_test.py:32: 
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 

text = '  [s]\n  a = 1\n    b\n'

    def parse(text):
        lines = text.split('\n')
    
        sections = {}
        section_order = []
        key_lines = {}
        key_order = {}
    
        current_section = None
        last_was_key = False
        current_key = None
    
        def ensure_section(name):
            if name not in sections:
                sections[name] = {}
                section_order.append(name)
                key_order[name] = []
    
        for i, raw_line in enumerate(lines):
            line_no = i + 1
            line = raw_line
    
            if last_was_key and (line.startswith(' ') or line.startswith('\t')):
                sections[current_section][current_key] += '\n' + line.strip()
                last_was_key = True
                continue
    
            last_was_key = False
    
            if line == '':
                continue
    
            stripped = line.lstrip()
            if stripped[:1] in (';', '#'):
                continue
    
            if line.startswith('['):
                if not line.endswith(']'):
                    raise ConfigError(line_no, 'unclosed section header')
                name = line[1:-1].strip()
                if name in sections:
                    raise ConfigError(line_no, f'duplicate section: {name}')
                ensure_section(name)
                current_section = name
                current_key = None
                continue
    
            if '=' in line:
                key, value = line.split('=', 1)
                key = key.strip()
                value = value.strip()
                sec = current_section if current_section is not None else 'DEFAULT'
                ensure_section(sec)
                if key in sections[sec]:
                    raise ConfigError(line_no, f'duplicate key: {key}')
                sections[sec][key] = value
                key_lines[(sec, key)] = line_no
                key_order[sec].append(key)
                current_key = key
                last_was_key = True
                continue
    
>           raise ConfigError(line_no, "missing '='")
E           ini_config.ConfigError: line 1: missing '='

ini_config.py:73: ConfigError
_____________________________ test_reading_errors ______________________________

    def test_reading_errors():
        fails("[s\na=1", 1, "unclosed section header")
        fails("[s]\njust text\n", 2, "missing '='")
        fails("[s]\n[t]\n[s]\n", 3, "duplicate section: s")
>       fails("[s]\nKey = 1\nkey = 2\n", 3, "duplicate key: key")

ini_config_test.py:41: 
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 

text = '[s]\nKey = 1\nkey = 2\n', line = 3, reason = 'duplicate key: key'

    def fails(text, line, reason):
>       with pytest.raises(ConfigError) as e:
             ^^^^^^^^^^^^^^^^^^^^^^^^^^
E       Failed: DID NOT RAISE ConfigError

ini_config_test.py:7: Failed
=========================== short test summary info ============================
FAILED ini_config_test.py::test_sections_and_keys - AssertionError: assert {'...
FAILED ini_config_test.py::test_indented_lines_that_are_not_continuations - i...
FAILED ini_config_test.py::test_reading_errors - Failed: DID NOT RAISE Config...
3 failed, 7 passed in 0.02s

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.