Looking at the errors, the tests expect a specific module structure (`graph::graph_items::edge::Edge`, `graph::graph_items::node::Node`), specific fields (`edges`, `attrs`, `nodes`), and builder methods (`with_nodes`, `with_edges`, `with_attrs`). Let me restructure accordingly.

src/lib.rs
```rust
pub mod graph {
    pub mod graph_items {
        pub mod node {
            #[derive(Debug, PartialEq)]
            pub struct Node {
                pub name: String,
                pub attrs: Vec<(String, String)>,
            }

            impl Node {
                pub fn new(name: &str) -> Self {
                    Node {
                        name: name.to_owned(),
                        attrs: Vec::new(),
                    }
                }

                pub fn with_attr(mut self, name: &str, value: &str) -> Self {
                    self.attrs.push((name.to_owned(), value.to_owned()));
                    self
                }
            }
        }

        pub mod edge {
            #[derive(Debug, PartialEq)]
            pub struct Edge {
                pub from: String,
                pub to: String,
                pub attrs: Vec<(String, String)>,
            }

            impl Edge {
                pub fn new(from: &str, to: &str) -> Self {
                    Edge {
                        from: from.to_owned(),
                        to: to.to_owned(),
                        attrs: Vec::new(),
                    }
                }

                pub fn with_attr(mut self, name: &str, value: &str) -> Self {
                    self.attrs.push((name.to_owned(), value.to_owned()));
                    self
                }
            }
        }
    }

    #[derive(Debug, PartialEq)]
    pub struct Graph {
        pub nodes: Vec<graph_items::node::Node>,
        pub edges: Vec<graph_items::edge::Edge>,
        pub attrs: Vec<(String, String)>,
    }

    impl Graph {
        pub fn new() -> Self {
            Graph {
                nodes: Vec::new(),
                edges: Vec::new(),
                attrs: Vec::new(),
            }
        }

        pub fn with_nodes(mut self, nodes: &[graph_items::node::Node]) -> Self {
            self.nodes.extend_from_slice(nodes);
            self
        }

        pub fn with_edges(mut self, edges: &[graph_items::edge::Edge]) -> Self {
            self.edges.extend_from_slice(edges);
            self
        }

        pub fn with_attrs(mut self, attrs: &[(&str, &str)]) -> Self {
            self.attrs = attrs
                .iter()
                .map(|(name, value)| (name.to_owned(), value.to_owned()))
                .collect();
            self
        }
    }

    impl Default for Graph {
        fn default() -> Self {
            Self::new()
        }
    }
}

/// Build a plain `Node` (optionally with attributes) from a name.
#[macro_export]
macro_rules! node {
    ($name:expr) => {
        $crate::graph::graph_items::node::Node::new($name)
    };

    ($name:expr, $( ( $name:expr, $value:expr ), )*) => {
        $crate::graph::graph_items::node::Node::new($name)
        $(
            .with_attr($name, $value)
        )*
    };
}

/// Build an `Edge` (optionally with attributes) from a source and destination name.
#[macro_export]
macro_rules! edge {
    ($from:expr, $to:expr) => {
        $crate::graph::graph_items::edge::Edge::new($from, $to)
    };

    ($from:expr, $to:expr, $( ( $name:expr, $value:expr ), )*) => {
        $crate::graph::graph_items::edge::Edge::new($from, $to)
        $(
            .with_attr($name, $value)
        )*
    };
}

/// Attach an attribute to a node/edge (method-call syntax) or produce a
/// graph-level attribute tuple (standalone syntax).
#[macro_export]
macro_rules! attr {
    ($self:expr, $name:expr, $value:expr) => {
        $self.with_attr($name, $value)
    };

    ($name:expr, $value:expr) => {
        ($name, $value)
    };
}

/// Build a `Graph` from a mix of nodes, edges, and attributes.
#[macro_export]
macro_rules! graph {
    ($($item:expr),* $(,)?) => {
        {
            let mut nodes: Vec<$crate::graph::graph_items::node::Node> = Vec::new();
            let mut edges: Vec<$crate::graph::graph_items::edge::Edge> = Vec::new();
            let mut attrs: Vec<(String, String)> = Vec::new();

            $(
                match $item {
                    $crate::graph::graph_items::node::Node { .. } => nodes.push($item),
                    $crate::graph::graph_items::edge::Edge { .. } => edges.push($item),
                    (a, b) => attrs.push((a.to_owned(), b.to_owned())),
                }
            )*

            $crate::graph::Graph { nodes, edges, attrs }
        }
    };
}
```