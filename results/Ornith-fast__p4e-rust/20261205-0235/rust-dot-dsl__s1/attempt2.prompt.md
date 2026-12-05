The tests failed:
```
: cannot find `graph_items` in `graph`
 --> tests/dot_dsl.rs:3:21
  |
3 | use dot_dsl::graph::graph_items::edge::Edge;
  |                     ^^^^^^^^^^^ could not find `graph_items` in `graph`

error[E0433]: cannot find `graph_items` in `graph`
 --> tests/dot_dsl.rs:4:21
  |
4 | use dot_dsl::graph::graph_items::node::Node;
  |                     ^^^^^^^^^^^ could not find `graph_items` in `graph`

error[E0609]: no field `attrs` on type `Graph`
  --> tests/dot_dsl.rs:15:19
   |
15 |     assert!(graph.attrs.is_empty());
   |                   ^^^^^ unknown field
   |
   = note: available fields are: `attributes`, `nodes`, `edges`

error[E0599]: no method named `with_nodes` found for struct `Graph` in the current scope
  --> tests/dot_dsl.rs:23:30
   |
23 |     let graph = Graph::new().with_nodes(&nodes);
   |                              ^^^^^^^^^^
   |
help: there is a method `with_node` with a similar name
   |
23 -     let graph = Graph::new().with_nodes(&nodes);
23 +     let graph = Graph::new().with_node(&nodes);
   |

error[E0599]: no method named `with_nodes` found for struct `Graph` in the current scope
  --> tests/dot_dsl.rs:37:30
   |
37 |     let graph = Graph::new().with_nodes(&nodes);
   |                              ^^^^^^^^^^
   |
help: there is a method `with_node` with a similar name
   |
37 -     let graph = Graph::new().with_nodes(&nodes);
37 +     let graph = Graph::new().with_node(&nodes);
   |

error[E0599]: no method named `with_edges` found for struct `Graph` in the current scope
  --> tests/dot_dsl.rs:54:30
   |
54 |     let graph = Graph::new().with_edges(&edges);
   |                              ^^^^^^^^^^
   |
help: there is a method `with_edge` with a similar name
   |
54 -     let graph = Graph::new().with_edges(&edges);
54 +     let graph = Graph::new().with_edge(&edges);
   |

error[E0599]: no method named `with_edges` found for struct `Graph` in the current scope
  --> tests/dot_dsl.rs:68:30
   |
68 |     let graph = Graph::new().with_edges(&edges);
   |                              ^^^^^^^^^^
   |
help: there is a method `with_edge` with a similar name
   |
68 -     let graph = Graph::new().with_edges(&edges);
68 +     let graph = Graph::new().with_edge(&edges);
   |

error[E0599]: no method named `with_attrs` found for struct `Graph` in the current scope
  --> tests/dot_dsl.rs:83:30
   |
83 |     let graph = Graph::new().with_attrs(&[("foo", "1")]);
   |                              ^^^^^^^^^^
   |
help: there is a method `with_attribute` with a similar name
   |
83 -     let graph = Graph::new().with_attrs(&[("foo", "1")]);
83 +     let graph = Graph::new().with_attribute(&[("foo", "1")]);
   |

error[E0599]: no method named `with_nodes` found for struct `Graph` in the current scope
   --> tests/dot_dsl.rs:119:10
    |
118 |     let graph = Graph::new()
119 |         .with_nodes(&nodes)
    |          ^^^^^^^^^^
    |
help: there is a method `with_node` with a similar name
    |
119 -         .with_nodes(&nodes)
119 +         .with_node(&nodes)
    |

error[E0599]: no method named `with_nodes` found for struct `Graph` in the current scope
   --> tests/dot_dsl.rs:160:10
    |
159 |     let graph = Graph::new()
160 |         .with_nodes(&nodes)
    |          ^^^^^^^^^^
    |
help: there is a method `with_node` with a similar name
    |
160 -         .with_nodes(&nodes)
160 +         .with_node(&nodes)
    |

error[E0599]: no method named `with_nodes` found for struct `Graph` in the current scope
   --> tests/dot_dsl.rs:184:30
    |
184 |     let graph = Graph::new().with_nodes(
    |                              ^^^^^^^^^^
    |
help: there is a method `with_node` with a similar name
    |
184 -     let graph = Graph::new().with_nodes(
184 +     let graph = Graph::new().with_node(
    |

Some errors have detailed explanations: E0433, E0599, E0609.
For more information about an error, try `rustc --explain E0433`.
error: could not compile `dot_dsl` (test "dot_dsl") due to 11 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.