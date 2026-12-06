# Config value

Implement `Value`, a tree of configuration values:
`Value::Null`, `Value::Bool(bool)`, `Value::Int(i64)`, `Value::Str(String)`, `Value::List(Vec<Value>)`,
`Value::Map(BTreeMap<String, Value>)`.

- `From` conversions: `bool`, `i64`, `i32`, `&str`, `String`, `Vec<T>` (for any `T: Into<Value>`), and
  `Option<T>` (`None` becomes `Null`).
- `.get(path) -> Option<&Value>` and `.get_mut(path) -> Option<&mut Value>`: `path` is dot-separated; a part that is a
  number indexes a list, any other part a map key: `"servers.0.port"`. The empty path is the value itself.
- `.set(path, value) -> Result<(), PathError>`, where `value` is anything that converts into a `Value`
  (`impl Into<Value>`: `v.set("port", 8080)`). It creates missing maps along the way (never lists); a number part on a
  list must be an existing index or exactly the list length, which appends a new element (an empty map if the path goes
  on). Errors: `PathError::NotAContainer(prefix)` when the
  path goes through a value that is neither map nor list (`prefix` is the path up to and including that value), and
  `PathError::BadIndex(prefix)` for a list index that is not a number or is out of range. The empty path replaces the whole
  value.
- `.merge(other)`: deep merge, `other` wins; maps are merged key by key, anything else (lists included) is replaced.
- `v["key"]` indexes a map and `v[2]` a list, returning `&Value::Null` when missing or of the wrong kind (never panics).
- `{}` prints compact JSON: `{"a":[1,true,null],"b":"x\"y"}` (keys in order; in strings escape `"` as `\"`, `\` as
  `\\` and the line break as `\n`).
- `PathError` prints as `not a container: servers.0` and `bad index: list.x`. A failed `set` changes nothing.
