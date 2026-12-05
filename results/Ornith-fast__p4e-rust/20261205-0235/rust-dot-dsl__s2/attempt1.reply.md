path/src/lib.rs
```rust
//! A Domain Specific Language (DSL) for building graph data structures,
//! similar in spirit to the Graphviz `dot` language.
//!
//! This is an *internal* DSL: it is expressed using the host language's
//! own syntax (Rust) and is consumed by the program that builds it, rather
//! than being parsed from an external text file.

/// The graph module.
pub mod graph {
    use std::fmt;

    /// A graph made up of a collection of [`Node`]s and [`Edge`]s.
    #[derive(Debug, PartialEq, Default)]
    pub struct Graph {
        pub nodes: Vec<Node>,
        pub edges: Vec<Edge>,
    }

    impl Graph {
        /// Construct a new, empty `Graph`.
        pub fn new() -> Self {
            Self::default()
        }

        /// Add a single [`Node`] to the graph, returning the updated graph.
        pub fn with_node(mut self, node: Node) -> Self {
            self.nodes.push(node);
            self
        }

        /// Add a single [`Edge`] to the graph, returning the updated graph.
        pub fn with_edge(mut self, edge: Edge) -> Self {
            self.edges.push(edge);
            self
        }

        /// Accept either a [`Node`] or an [`Edge`], dispatching to the
        /// appropriate `with_*` method. This is the core of the builder
        /// pattern that lets us write compact, fluent configuration code.
        pub fn with<T: IntoGraphItem>(mut self, item: T) -> Self {
            match item.into_item() {
                GraphItem::Node(node) => {
                    self.nodes.push(node);
                    self
                }
                GraphItem::Edge(edge) => {
                    self.edges.push(edge);
                    self
                }
            }
        }
    }

    /// A node in the graph, identified by a name and an optional set of
    /// [`NodeAttribute`]s.
    #[derive(Debug, PartialEq)]
    pub struct Node(pub String, pub Vec<NodeAttribute>);

    impl Node {
        /// Construct a new `Node` with the given `name` and no attributes.
        pub fn new(name: &str) -> Self {
            Node(name.to_owned(), Vec::new())
        }
    }

    /// A single `key = value` attribute attached to a [`Node`].
    #[derive(Debug, PartialEq)]
    pub struct NodeAttribute(pub String, pub String);

    impl NodeAttribute {
        /// Construct a new attribute with the given `key` and `value`.
        pub fn new(key: &str, value: &str) -> Self {
            NodeAttribute(key.to_owned(), value.to_owned())
        }
    }

    /// An edge connecting two nodes, identified by a `start` and `end`
    /// node name and an optional set of [`EdgeAttribute`]s.
    #[derive(Debug, PartialEq)]
    pub struct Edge(pub String, pub String, pub Vec<EdgeAttribute>);

    impl Edge {
        /// Construct a new `Edge` connecting `start` and `end` with no
        /// attributes.
        pub fn new(start: &str, end: &str) -> Self {
            Edge(start.to_owned(), end.to_owned(), Vec::new())
        }
    }

    /// A single `key = value` attribute attached to an [`Edge`].
    #[derive(Debug, PartialEq)]
    pub struct EdgeAttribute(pub String, pub String);

    impl EdgeAttribute {
        /// Construct a new attribute with the given `key` and `value`.
        pub fn new(key: &str, value: &str) -> Self {
            EdgeAttribute(key.to_owned(), value.to_owned())
        }
    }

    /// The kind of item that can be added to a [`Graph`].
    #[derive(Debug, PartialEq)]
    pub enum GraphItem {
        /// A [`Node`] to be added to the graph.
        Node(Node),
        /// An [`Edge`] to be added to the graph.
        Edge(Edge),
    }

    /// Types that can be converted into something that can be added to a
    /// [`Graph`]. Both [`Node`] and [`Edge`] implement this, which allows
    /// [`Graph::with`] to accept either one uniformly.
    pub trait IntoGraphItem {
        /// Convert `self` into a [`GraphItem`].
        fn into_item(self) -> GraphItem;
    }

    impl IntoGraphItem for Node {
        fn into_item(self) -> GraphItem {
            GraphItem::Node(self)
        }
    }

    impl IntoGraphItem for Edge {
        fn into_item(self) -> GraphItem {
            GraphItem::Edge(self)
        }
    }

    impl fmt::Display for Node {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "{}", self.0)
        }
    }
}
```