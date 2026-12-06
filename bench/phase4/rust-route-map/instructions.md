# Route map

Implement `RouteMap`, a set of places joined by roads with a length in metres (`u32`). Roads go both ways.

- `.add_road(a, b, metres) -> Result<(), RouteError>` adds the places if they are new. `RouteError::SelfLoop` if `a == b`,
  `RouteError::ZeroLength` if `metres` is 0. Adding a road that already exists replaces its length (in both directions).
- `.remove_road(a, b) -> bool` (true if it existed). Places stay even without roads.
- `.places()` returns all place names sorted; `.neighbours(a)` the places joined to `a`, sorted by name, with lengths
  (`Vec<(&str, u32)>`; empty for an unknown place).
- `.shortest(from, to) -> Result<Route, RouteError>`: the shortest path by total length (Dijkstra). `Route { places,
  metres }` where `places` starts with `from` and ends with `to`. If several paths have the same length, the one whose
  list of place names is smallest in lexicographic order. `RouteError::UnknownPlace(name)` for a place that does not exist
  (`from` checked first), `RouteError::Unreachable` if there is no path. From a place to itself: `[from]`, 0 metres.
- `.within(from, metres) -> Vec<(&str, u32)>`: every place whose shortest distance from `from` is at most `metres`
  (`from` included, at 0), sorted by distance then name. Empty for an unknown place.
- `.components() -> Vec<Vec<&str>>`: groups of places connected to each other, each sorted, groups sorted by their first
  name.
- `RouteError` prints as `a place cannot have a road to itself`, `a road must be longer than 0 m`, `unknown place X`,
  `no route` and is a standard error.
