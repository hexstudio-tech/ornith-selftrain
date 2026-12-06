use route_map::{Route, RouteError as E, RouteMap};

fn town() -> RouteMap {
    let mut m = RouteMap::new();
    for (a, b, d) in [("home", "park", 400), ("park", "school", 300), ("home", "shop", 200), ("shop", "school", 600), ("school", "lake", 1000)] {
        m.add_road(a, b, d).unwrap();
    }
    m
}

fn route(places: &[&str], metres: u64) -> Route {
    Route { places: places.iter().map(|s| s.to_string()).collect(), metres }
}

#[test]
fn building() {
    let mut m = town();
    assert_eq!(m.add_road("a", "a", 5), Err(E::SelfLoop));
    assert_eq!(m.add_road("a", "b", 0), Err(E::ZeroLength));
    assert_eq!(m.places(), vec!["home", "lake", "park", "school", "shop"]);
    assert_eq!(m.neighbours("school"), vec![("lake", 1000), ("park", 300), ("shop", 600)]);
    m.add_road("school", "park", 50).unwrap();
    assert_eq!(m.neighbours("park"), vec![("home", 400), ("school", 50)]);
    assert!(m.remove_road("lake", "school"));
    assert!(!m.remove_road("lake", "school"));
    assert_eq!(m.neighbours("lake"), vec![]);
    assert!(m.places().contains(&"lake"));
    assert_eq!(m.neighbours("nowhere"), vec![]);
}

#[test]
fn shortest_paths() {
    let m = town();
    assert_eq!(m.shortest("home", "school"), Ok(route(&["home", "park", "school"], 700)));
    assert_eq!(m.shortest("shop", "lake"), Ok(route(&["shop", "school", "lake"], 1600)));
    assert_eq!(m.shortest("park", "park"), Ok(route(&["park"], 0)));
    assert_eq!(m.shortest("x", "y"), Err(E::UnknownPlace("x".into())));
    assert_eq!(m.shortest("home", "y"), Err(E::UnknownPlace("y".into())));
}

#[test]
fn ties_pick_the_smallest_name_list() {
    let mut m = RouteMap::new();
    m.add_road("a", "c", 1).unwrap();
    m.add_road("c", "d", 1).unwrap();
    m.add_road("a", "b", 1).unwrap();
    m.add_road("b", "d", 1).unwrap();
    assert_eq!(m.shortest("a", "d"), Ok(route(&["a", "b", "d"], 2)));
    assert_eq!(m.shortest("d", "a"), Ok(route(&["d", "b", "a"], 2)));
}

#[test]
fn unreachable_and_long_roads() {
    let mut m = town();
    m.add_road("island", "boat", u32::MAX).unwrap();
    m.add_road("boat", "ship", u32::MAX).unwrap();
    assert_eq!(m.shortest("home", "island"), Err(E::Unreachable));
    assert_eq!(m.shortest("island", "ship").unwrap().metres, 2 * u32::MAX as u64);
}

#[test]
fn within_distance() {
    let m = town();
    assert_eq!(m.within("home", 700), vec![("home", 0), ("shop", 200), ("park", 400), ("school", 700)]);
    assert_eq!(m.within("lake", 0), vec![("lake", 0)]);
    assert_eq!(m.within("nowhere", 10), vec![]);
}

#[test]
fn components() {
    let mut m = town();
    m.add_road("x", "y", 5).unwrap();
    m.add_road("b", "a", 5).unwrap();
    m.remove_road("school", "lake");
    assert_eq!(
        m.components(),
        vec![vec!["a", "b"], vec!["home", "park", "school", "shop"], vec!["lake"], vec!["x", "y"]]
    );
    assert_eq!(RouteMap::new().components(), Vec::<Vec<&str>>::new());
}

#[test]
fn errors_print() {
    assert_eq!(E::UnknownPlace("mars".into()).to_string(), "unknown place mars");
    assert_eq!(E::ZeroLength.to_string(), "a road must be longer than 0 m");
    let e: Box<dyn std::error::Error> = Box::new(E::Unreachable);
    assert_eq!(e.to_string(), "no route");
    assert_eq!(E::SelfLoop.to_string(), "a place cannot have a road to itself");
}
