import pytest

from ini_config import ConfigError, parse


def fails(text, line, reason):
    with pytest.raises(ConfigError) as e:
        parse(text)
    assert (e.value.line, e.value.reason) == (line, reason)
    assert str(e.value) == f"line {line}: {reason}"


def test_sections_and_keys():
    text = "[server]\nhost = example.org\nPort=8080\n\n[ Paths ]\nroot = /srv = old\n"
    assert parse(text) == {"server": {"host": "example.org", "port": "8080"}, "Paths": {"root": "/srv = old"}}


def test_default_section_and_empty_sections():
    assert parse("a = 1\n[s]\n") == {"DEFAULT": {"a": "1"}, "s": {}}
    assert parse("[s]\nx=\n") == {"s": {"x": ""}}
    assert parse("") == {}
    assert parse("; only a comment\n  # another\n") == {}


def test_continuation_lines():
    text = "[s]\nmotd = hello\n  big\n\tworld\nnext = 1\n"
    assert parse(text) == {"s": {"motd": "hello\nbig\nworld", "next": "1"}}


def test_indented_lines_that_are_not_continuations():
    assert parse("[s]\n\n  key = v\n") == {"s": {"key": "v"}}
    assert parse("  [s]\n  a = 1\n    b\n") == {"s": {"a": "1\nb"}}
    assert parse("[s]\na = 1\n  ; not a comment\n") == {"s": {"a": "1\n; not a comment"}}
    assert parse("[s]\na = 1\n; comment\n  b = 2\n") == {"s": {"a": "1", "b": "2"}}


def test_reading_errors():
    fails("[s\na=1", 1, "unclosed section header")
    fails("[s]\njust text\n", 2, "missing '='")
    fails("[s]\n[t]\n[s]\n", 3, "duplicate section: s")
    fails("[s]\nKey = 1\nkey = 2\n", 3, "duplicate key: key")
    fails("[s]\na=1\n[t]\nnope\n[s]\n", 4, "missing '='")


def test_references():
    text = "[paths]\nbase = /srv\nlogs = ${base}/logs\n[app]\nlog = ${paths:LOGS}/app.log\nprice = $$5 and $x and ${Base}?\n"
    with pytest.raises(ConfigError):
        parse(text)
    text = text.replace("${Base}", "${paths:base}")
    assert parse(text) == {
        "paths": {"base": "/srv", "logs": "/srv/logs"},
        "app": {"log": "/srv/logs/app.log", "price": "$5 and $x and /srv?"},
    }


def test_default_values_are_found_from_every_section():
    text = "home = /home/u\n[a]\ncache = ${home}/.cache\n[b]\nhome = /other\npath = ${home}\n"
    assert parse(text) == {"DEFAULT": {"home": "/home/u"}, "a": {"cache": "/home/u/.cache"}, "b": {"home": "/other", "path": "/other"}}


def test_references_are_expanded_once_and_nested():
    text = "[s]\nc = ${b}${b}\nb = ${a}-\na = x\n"
    assert parse(text) == {"s": {"c": "x-x-", "b": "x-", "a": "x"}}
    assert parse("[s]\na = $$$${b}\nb = 1\n") == {"s": {"a": "$${b}", "b": "1"}}


def test_expanding_errors():
    fails("[s]\na = 1\nb = ${nope}\n", 3, "unknown reference: ${nope}")
    fails("[s]\na = ${t:x}\n[t]\n", 2, "unknown reference: ${t:x}")
    fails("[s]\na = ${b}\nb = ${c}\nc = ${zz}\n", 4, "unknown reference: ${zz}")
    fails("[s]\na = ${a}\n", 2, "reference cycle")
    fails("[s]\nx = ${a}\na = ${b}\nb = ${a}\n", 3, "reference cycle")
    fails("[s]\na = ${b}\nb = ${c}\nc = ${a}\nd = ${q}\n", 2, "reference cycle")


def test_reading_errors_come_first():
    fails("[s]\na = ${nope}\nbad line\n", 3, "missing '='")
