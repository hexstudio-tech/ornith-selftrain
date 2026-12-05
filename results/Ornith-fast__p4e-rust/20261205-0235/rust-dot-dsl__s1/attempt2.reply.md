Looking at the test errors, I need to:
1. Create `graph_items::edge::Edge` and `graph_items::node::Node` submodules
2. Rename `Graph`'s field from `attributes` to `attrs`
3. Add `with_nodes` (takes `&[Node]`), `with_edges` (takes `&[Edge]`), and `with_attrs` (takes `&[(&str, &str)]`) methods

Let me write the complete implementation:

src/lib.rs
```rust
pub mod graph {
    use self::graph_items::{edge::Edge, node::Node};

    #[derive(Debug, PartialEq)]
    pub struct Graph {
        pub attrs: Vec<Attribute>,
        pub nodes: Vec<Node>,
        pub edges: Vec<Edge>,
    }

    impl Graph {
        pub fn new() -> Self {
            Self {
                attrs: Vec::new(),
                nodes: Vec::new(),
                edges: Vec::new(),
            }
        }

        pub fn with_attrs(mut self, attrs: &[(&str, &str)]) -> Self {
            self.attrs = attrs
                .iter()
                .map(|(k, v)| Attribute::new(k, v))
                .collect();
            self
        }

        pub fn with_nodes(mut self, nodes: &[Node]) -> Self {
            self.nodes = nodes.iter().cloned().collect();
            self
        }

        pub fn with_edges(mut self, edges: &[Edge]) -> Self {
            self.edges = edges.iter().cloned().collect();
            self
        }
    }

    pub mod graph_items {
        use super::Attribute;

        pub mod edge {
            use super::super::Attribute;

            #[derive(Debug, PartialEq)]
            pub struct Edge {
                pub left: String,
                pub right: String,
                pub attributes: Vec<Attribute>,
            }

            impl Edge {
                pub fn new(left: &str, right: &str) -> Self {
                    Self {
                        left: left.to_string(),
                        right: right.to_string(),
                        attributes: Vec::new(),
                    }
                }

                pub fn with_attribute(mut self, attribute: Attribute) -> Self {
                    self.attributes.push(attribute);
                    self
                }
            }
        }

        pub mod node {
            use super::super::Attribute;

            #[derive(Debug, PartialEq)]
            pub struct Node {
                pub key: String,
                pub attributes: Vec<Attribute>,
            }

            impl Node {
                pub fn new(key: &str) -> Self {
                    Self {
                        key: key.to_string(),
                        attributes: Vec::new(),
                    }
                }

                pub fn with_attribute(mut self, attribute: Attribute) -> Self {
                    self.attributes.push(attribute);
                    self
                }
            }
        }
    }

    #[derive(Debug, PartialEq)]
    pub struct Attribute {
        pub key: String,
        pub value: String,
    }

    impl Attribute {
        pub fn new(key: &str, value: &str) -> Self {
            Self {
                key: key.to_string(),
                value: value.to_string(),
            }
        }
    }

    #[derive(Debug, PartialEq)]
    pub struct KeyVal {
        pub key: String,
        pub value: String,
    }

    impl KeyVal {
        pub fn new(key: &str, value: &str) -> Self {
            Self {
                key: key.to_string(),
                value: value.to_string(),
            }
        }
    }
}
```

Key changes from my previous version:

- **Module structure**: `Edge` now lives at `graph::graph_items::edge::Edge` and `Node` at `graph::graph_items::node::Node`, matching the test imports. `Attribute`, `Graph`, and `KeyVal` remain directly in `graph`.
- **`Graph` field renamed** to `attrs` (tests use `graph.attrs`).
- **`with_attrs(&[(&str, &str)])`**: converts each tuple into an `Attribute`.
- **`with_nodes(&[Node])`** and **`with_edges(&[Edge])`**: take slices and clone each element into the graph (so callers can reuse the original nodes/edges).
- Added `with_attribute` builder methods on both `Node` and `Edge` so the graph-building DSL syntax works.