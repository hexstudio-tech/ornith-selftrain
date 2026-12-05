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
