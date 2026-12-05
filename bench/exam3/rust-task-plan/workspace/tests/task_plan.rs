use task_plan::{batches, plan, PlanError as E};

fn ok(v: Result<Vec<String>, E>) -> Vec<String> {
    v.unwrap()
}

#[test]
fn a_chain() {
    assert_eq!(ok(plan(&["c", "b", "a"], &[("c", "b"), ("b", "a")])), ["a", "b", "c"]);
    assert_eq!(batches(&["c", "b", "a"], &[("c", "b"), ("b", "a")]).unwrap(), [["a"], ["b"], ["c"]]);
}

#[test]
fn smallest_name_first_among_the_ready_ones() {
    let tasks = ["deploy", "build", "test", "lint", "docs"];
    let needs = [("deploy", "test"), ("test", "build"), ("deploy", "lint"), ("docs", "build")];
    assert_eq!(ok(plan(&tasks, &needs)), ["build", "docs", "lint", "test", "deploy"]);
    let b = batches(&tasks, &needs).unwrap();
    assert_eq!(b, vec![vec!["build", "lint"], vec!["docs", "test"], vec!["deploy"]]);
}

#[test]
fn ready_late_but_smaller_name() {
    // "a" becomes ready only after "z", and then it goes before "y"
    assert_eq!(ok(plan(&["z", "y", "a"], &[("a", "z")])), ["y", "z", "a"]);
    assert_eq!(batches(&["z", "y", "a"], &[("a", "z")]).unwrap(), [vec!["y", "z"], vec!["a"]]);
}

#[test]
fn byte_order_and_duplicates() {
    assert_eq!(ok(plan(&["b", "B", "a", "b"], &[])), ["B", "a", "b"]);
    assert_eq!(ok(plan(&["x", "y"], &[("x", "y"), ("x", "y")])), ["y", "x"]);
    assert_eq!(batches(&["x", "y"], &[("x", "y"), ("x", "y")]).unwrap(), [["y"], ["x"]]);
}

#[test]
fn a_diamond_waits_for_both_sides() {
    let needs = [("top", "left"), ("top", "right"), ("left", "base"), ("right", "base")];
    let tasks = ["top", "left", "right", "base"];
    assert_eq!(ok(plan(&tasks, &needs)), ["base", "left", "right", "top"]);
    assert_eq!(batches(&tasks, &needs).unwrap(), vec![vec!["base"], vec!["left", "right"], vec!["top"]]);
}

#[test]
fn nothing_to_do() {
    assert_eq!(ok(plan(&[], &[])), Vec::<String>::new());
    assert_eq!(batches(&[], &[]).unwrap(), Vec::<Vec<String>>::new());
}

#[test]
fn unknown_tasks_in_order() {
    let tasks = ["a", "b"];
    assert_eq!(plan(&tasks, &[("a", "x")]), Err(E::UnknownTask("x".into())));
    assert_eq!(plan(&tasks, &[("y", "x")]), Err(E::UnknownTask("y".into())));
    assert_eq!(batches(&tasks, &[("a", "b"), ("b", "q"), ("w", "a")]), Err(E::UnknownTask("q".into())));
    assert_eq!(plan(&tasks, &[("a", "a"), ("b", "zz")]), Err(E::UnknownTask("zz".into())));
}

#[test]
fn cycles_and_what_depends_on_them() {
    assert_eq!(plan(&["a"], &[("a", "a")]), Err(E::Cycle(vec!["a".into()])));
    let tasks = ["web", "api", "db", "cache", "docs"];
    let needs = [("api", "db"), ("db", "cache"), ("cache", "api"), ("web", "api"), ("docs", "web")];
    let all = E::Cycle(["api", "cache", "db", "docs", "web"].map(String::from).to_vec());
    assert_eq!(plan(&tasks, &needs), Err(all.clone()));
    assert_eq!(batches(&tasks, &needs), Err(all));
    let side = [("x", "y"), ("y", "x"), ("z", "w")];
    assert_eq!(plan(&["x", "y", "z", "w"], &side), Err(E::Cycle(vec!["x".into(), "y".into()])));
}

#[test]
fn errors_print_and_are_standard() {
    fn standard<T: std::error::Error>(_: &T) {}
    let e = E::Cycle(vec!["a".into(), "b".into(), "c".into()]);
    standard(&e);
    assert_eq!(e.to_string(), "cycle among: a, b, c");
    assert_eq!(E::UnknownTask("deploy".into()).to_string(), "unknown task: deploy");
}
