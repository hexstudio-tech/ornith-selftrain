use config_value::{PathError, Value};
use std::collections::BTreeMap;

fn sample() -> Value {
    let mut v = Value::Map(BTreeMap::new());
    v.set("name", "web").unwrap();
    v.set("servers", vec![Value::Null]).unwrap();
    v.set("servers.0", Value::Map(BTreeMap::new())).unwrap();
    v.set("servers.0.port", 8080).unwrap();
    v.set("servers.1.port", 8081).unwrap();
    v.set("debug", false).unwrap();
    v
}

#[test]
fn conversions() {
    assert_eq!(Value::from(true), Value::Bool(true));
    assert_eq!(Value::from(3i32), Value::Int(3));
    assert_eq!(Value::from(String::from("s")), Value::Str("s".into()));
    assert_eq!(Value::from(vec![1, 2]), Value::List(vec![Value::Int(1), Value::Int(2)]));
    assert_eq!(Value::from(None::<i64>), Value::Null);
    assert_eq!(Value::from(Some("x")), Value::Str("x".into()));
    assert_eq!(Value::from(vec![Some(1i64), None]), Value::List(vec![Value::Int(1), Value::Null]));
}

#[test]
fn paths() {
    let v = sample();
    assert_eq!(v.get("servers.1.port"), Some(&Value::Int(8081)));
    assert_eq!(v.get("servers.2"), None);
    assert_eq!(v.get("servers.x"), None);
    assert_eq!(v.get("name.first"), None);
    assert_eq!(v.get(""), Some(&v));
    let mut w = v.clone();
    *w.get_mut("servers.0.port").unwrap() = Value::Int(1);
    assert_eq!(w["servers"][0]["port"], Value::Int(1));
}

#[test]
fn set_errors() {
    let mut v = sample();
    assert_eq!(v.set("name.first", 1), Err(PathError::NotAContainer("name".into())));
    assert_eq!(v.set("servers.0.port.x", 1), Err(PathError::NotAContainer("servers.0.port".into())));
    assert_eq!(v.set("servers.5", 1), Err(PathError::BadIndex("servers.5".into())));
    assert_eq!(v.set("servers.x.y", 1), Err(PathError::BadIndex("servers.x".into())));
    assert_eq!(v, sample());
    assert_eq!(PathError::NotAContainer("servers.0".into()).to_string(), "not a container: servers.0");
    assert_eq!(PathError::BadIndex("list.x".into()).to_string(), "bad index: list.x");
    v.set("", 5).unwrap();
    assert_eq!(v, Value::Int(5));
}

#[test]
fn indexing_never_panics() {
    let v = sample();
    assert_eq!(v["name"], Value::Str("web".into()));
    assert_eq!(v["missing"]["deeper"][3], Value::Null);
    assert_eq!(v["servers"][7], Value::Null);
    assert_eq!(v["name"][0], Value::Null);
    assert_eq!(v[0], Value::Null);
}

#[test]
fn merge() {
    let mut a = sample();
    let mut b = Value::Map(BTreeMap::new());
    b.set("debug", true).unwrap();
    b.set("servers", vec![9]).unwrap();
    b.set("extra.level", 2).unwrap();
    let mut c = Value::Map(BTreeMap::new());
    c.set("extra.other", "x").unwrap();
    a.merge(b);
    a.merge(c);
    assert_eq!(a["debug"], Value::Bool(true));
    assert_eq!(a["servers"], Value::from(vec![9]));
    assert_eq!(a["extra"]["level"], Value::Int(2));
    assert_eq!(a["extra"]["other"], Value::from("x"));
    assert_eq!(a["name"], Value::from("web"));
}

#[test]
fn display_as_json() {
    assert_eq!(sample().to_string(), r#"{"debug":false,"name":"web","servers":[{"port":8080},{"port":8081}]}"#);
    let mut v = Value::Map(BTreeMap::new());
    v.set("a", vec![Value::Int(1), Value::Bool(true), Value::Null]).unwrap();
    v.set("b", "x\"y\\z\nw").unwrap();
    assert_eq!(v.to_string(), r#"{"a":[1,true,null],"b":"x\"y\\z\nw"}"#);
    assert_eq!(Value::List(vec![]).to_string(), "[]");
    assert_eq!(Value::Map(BTreeMap::new()).to_string(), "{}");
}
