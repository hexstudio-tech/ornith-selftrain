The tests failed:
```
ion header")
                name = stripped[1:-1].strip()
                get_section(name)
                prev_continuable = False
                continue
    
            if "=" in line:
                key, value = line.split("=", 1)
                key = key.strip().lower()
                value = value.strip()
>               cur = sections[current]
                      ^^^^^^^^^^^^^^^^^
E               KeyError: None

ini_config.py:58: KeyError
_____________________________ test_reading_errors ______________________________

    def test_reading_errors():
        fails("[s\na=1", 1, "unclosed section header")
        fails("[s]\njust text\n", 2, "missing '='")
>       fails("[s]\n[t]\n[s]\n", 3, "duplicate section: s")

ini_config_test.py:40: 
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 

text = '[s]\n[t]\n[s]\n', line = 3, reason = 'duplicate section: s'

    def fails(text, line, reason):
>       with pytest.raises(ConfigError) as e:
             ^^^^^^^^^^^^^^^^^^^^^^^^^^
E       Failed: DID NOT RAISE ConfigError

ini_config_test.py:7: Failed
_______________ test_default_values_are_found_from_every_section _______________

    def test_default_values_are_found_from_every_section():
        text = "home = /home/u\n[a]\ncache = ${home}/.cache\n[b]\nhome = /other\npath = ${home}\n"
>       assert parse(text) == {"DEFAULT": {"home": "/home/u"}, "a": {"cache": "/home/u/.cache"}, "b": {"home": "/other", "path": "/other"}}
               ^^^^^^^^^^^

ini_config_test.py:58: 
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 

text = 'home = /home/u\n[a]\ncache = ${home}/.cache\n[b]\nhome = /other\npath = ${home}\n'

    def parse(text):
        lines = text.split("\n")
    
        sections = {}          # name -> {key: value}
        section_order = []     # section names in first-seen order
        key_order = []         # (section, key) in file order
        key_line = {}          # (section, key) -> line number
        current = None
        prev_continuable = False
    
        def get_section(name):
            nonlocal current
            if name not in sections:
                sections[name] = {}
                section_order.append(name)
            current = name
            return sections[name]
    
        for idx, raw in enumerate(lines):
            lineno = idx + 1
            line = raw.rstrip("\r")
    
            # Continuation: starts with space/tab and previous line was key/continuation
            if prev_continuable and line and (line[0] == " " or line[0] == "\t"):
                cur = sections[current]
                last_key = key_order[-1][1]
                cur[last_key] += "\n" + line.strip()
                prev_continuable = True
                continue
    
            stripped = line.strip()
    
            if stripped == "":
                prev_continuable = False
                continue
            if stripped[0] in (";", "#"):
                prev_continuable = False
                continue
            if stripped[0] == "[":
                if stripped[-1] != "]":
                    raise ConfigError(lineno, "unclosed section header")
                name = stripped[1:-1].strip()
                get_section(name)
                prev_continuable = False
                continue
    
            if "=" in line:
                key, value = line.split("=", 1)
                key = key.strip().lower()
                value = value.strip()
>               cur = sections[current]
                      ^^^^^^^^^^^^^^^^^
E               KeyError: None

ini_config.py:58: KeyError
=========================== short test summary info ============================
FAILED ini_config_test.py::test_default_section_and_empty_sections - KeyError...
FAILED ini_config_test.py::test_reading_errors - Failed: DID NOT RAISE Config...
FAILED ini_config_test.py::test_default_values_are_found_from_every_section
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