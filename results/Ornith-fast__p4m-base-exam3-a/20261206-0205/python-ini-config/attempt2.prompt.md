The tests failed:
```
\n"
>       assert parse(text) == {"DEFAULT": {"home": "/home/u"}, "a": {"cache": "/home/u/.cache"}, "b": {"home": "/other", "path": "/other"}}
               ^^^^^^^^^^^

ini_config_test.py:58: 
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 
ini_config.py:137: in parse
    expand_key(section, key, set())
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 

section = 'DEFAULT', key = 'home', visiting = {('DEFAULT', 'home')}

    def expand_key(section, key, visiting):
        if (section, key) in expanded:
            return expanded[(section, key)]
        if (section, key) in visiting:
            raise ConfigError(_lines[section][key], 'reference cycle')
        raw = data[section][key]
        visiting.add((section, key))
>       result = expand_value(raw, section, visiting)
                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
E       TypeError: parse.<locals>.expand_value() missing 1 required positional argument: 'line'

ini_config.py:82: TypeError
_________________ test_references_are_expanded_once_and_nested _________________

    def test_references_are_expanded_once_and_nested():
        text = "[s]\nc = ${b}${b}\nb = ${a}-\na = x\n"
>       assert parse(text) == {"s": {"c": "x-x-", "b": "x-", "a": "x"}}
               ^^^^^^^^^^^

ini_config_test.py:63: 
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 
ini_config.py:137: in parse
    expand_key(section, key, set())
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 

section = 's', key = 'c', visiting = {('s', 'c')}

    def expand_key(section, key, visiting):
        if (section, key) in expanded:
            return expanded[(section, key)]
        if (section, key) in visiting:
            raise ConfigError(_lines[section][key], 'reference cycle')
        raw = data[section][key]
        visiting.add((section, key))
>       result = expand_value(raw, section, visiting)
                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
E       TypeError: parse.<locals>.expand_value() missing 1 required positional argument: 'line'

ini_config.py:82: TypeError
____________________________ test_expanding_errors _____________________________

    def test_expanding_errors():
>       fails("[s]\na = 1\nb = ${nope}\n", 3, "unknown reference: ${nope}")

ini_config_test.py:68: 
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 
ini_config_test.py:8: in fails
    parse(text)
ini_config.py:137: in parse
    expand_key(section, key, set())
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 

section = 's', key = 'a', visiting = {('s', 'a')}

    def expand_key(section, key, visiting):
        if (section, key) in expanded:
            return expanded[(section, key)]
        if (section, key) in visiting:
            raise ConfigError(_lines[section][key], 'reference cycle')
        raw = data[section][key]
        visiting.add((section, key))
>       result = expand_value(raw, section, visiting)
                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
E       TypeError: parse.<locals>.expand_value() missing 1 required positional argument: 'line'

ini_config.py:82: TypeError
=========================== short test summary info ============================
FAILED ini_config_test.py::test_sections_and_keys - TypeError: parse.<locals>...
FAILED ini_config_test.py::test_default_section_and_empty_sections - TypeErro...
FAILED ini_config_test.py::test_continuation_lines - TypeError: parse.<locals...
FAILED ini_config_test.py::test_indented_lines_that_are_not_continuations - T...
FAILED ini_config_test.py::test_references - TypeError: parse.<locals>.expand...
FAILED ini_config_test.py::test_default_values_are_found_from_every_section
FAILED ini_config_test.py::test_references_are_expanded_once_and_nested - Typ...
FAILED ini_config_test.py::test_expanding_errors - TypeError: parse.<locals>....
8 failed, 2 passed in 0.04s

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.