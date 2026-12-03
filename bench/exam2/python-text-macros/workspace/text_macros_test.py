import pytest

from text_macros import MacroError, expand


def fails(lines, line, reason):
    with pytest.raises(MacroError) as e:
        expand(lines)
    assert (e.value.line, e.value.reason) == (line, reason)
    assert str(e.value) == f"line {line}: {reason}"


def test_plain_text_is_unchanged():
    assert expand([]) == []
    assert expand(["a", "", "  b ", "# comment", "#defined x", "#define"]) == ["a", "", "  b ", "# comment", "#defined x", "#define"]


def test_simple_macros():
    assert expand(["#define host example.org", "#define port 80", "{host}:{port}/{host}"]) == ["example.org:80/example.org"]


def test_names_are_case_insensitive():
    assert expand(["#define Host a", "{HOST}{host}", "#define HOST b", "{Host}", "#undef hOST"]) == ["aa", "b"]


def test_spaces_and_empty_text():
    assert expand(["#define a  x  y ", "#define b", "#define c ", "[{a}][{b}][{c}]"]) == ["[ x  y ][][]"]


def test_doubled_braces():
    assert expand(["{{a}}", "{{{{", "}}}}"]) == ["{a}", "{{", "}}"]
    assert expand(["#define a 1", "{{{a}}}"]) == ["{1}"]


def test_inserted_text_is_not_expanded_again():
    assert expand(["#define b no", "#define a {{b}}", "{a}"]) == ["{b}"]


def test_text_is_expanded_when_defined():
    assert expand(["#define x 1", "#define y <{x}>", "#define x 2", "{x}{y}", "#undef x", "{y}"]) == ["2<1>", "<1>"]


def test_definition_can_use_its_previous_value():
    assert expand(["#define p /bin", "#define P {p}:/opt", "#define p {P}:/usr", "{p}"]) == ["/bin:/opt:/usr"]


def test_unknown_macros():
    fails(["ok", "{Port}"], 2, "unknown macro: Port")
    fails(["#define a {a}"], 1, "unknown macro: a")
    fails(["#define a 1", "#undef A", "{a}"], 3, "unknown macro: a")
    fails(["#undef Nope"], 1, "unknown macro: Nope")


def test_empty_macro_can_be_undefined():
    assert expand(["#define a", "#undef a", "x"]) == ["x"]


def test_invalid_names():
    fails(["{}"], 1, "invalid name: ")
    fails(["{a b}"], 1, "invalid name: a b")
    fails(["{1a}"], 1, "invalid name: 1a")
    fails(["#define é 1"], 1, "invalid name: é")
    fails(["#define  a 1"], 1, "invalid name: ")
    fails(["#define a 1", "#undef a "], 2, "invalid name: a ")
    fails(["#define a-b {nope}"], 1, "invalid name: a-b")


def test_braces_that_do_not_match():
    fails(["{a"], 1, "unclosed brace")
    fails(["#define a 1", "{a}}"], 2, "unexpected closing brace")
    fails(["x } y"], 1, "unexpected closing brace")
    fails(["{a{b}"], 1, "invalid name: a{b")


def test_first_problem_from_the_left():
    fails(["} {nope}"], 1, "unexpected closing brace")
    fails(["{nope} }"], 1, "unknown macro: nope")
