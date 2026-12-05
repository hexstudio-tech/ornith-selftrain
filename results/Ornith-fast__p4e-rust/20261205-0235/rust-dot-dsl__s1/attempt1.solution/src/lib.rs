pub mod graph {
    #[derive(Debug, PartialEq, Clone)]
    pub struct Graph {
        pub attributes: Vec<Attribute>,
        pub nodes: Vec<Node>,
        pub edges: Vec<Edge>,
    }

    impl Graph {
        pub fn new() -> Self {
            Self {
                attributes: Vec::new(),
                nodes: Vec::new(),
                edges: Vec::new(),
            }
        }

        pub fn with_attribute(mut self, attribute: Attribute) -> Self {
            self.attributes.push(attribute);
            self
        }

        pub fn with_node(mut self, node: &Node) -> Self {
            self.nodes.push(node.clone());
            self
        }

        pub fn with_edge(mut self, edge: &Edge) -> Self {
            self.edges.push(edge.clone());
            self
        }
    }

    #[derive(Debug, PartialEq, Clone)]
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

    #[derive(Debug, PartialEq, Clone)]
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

    #[derive(Debug, PartialEq, Clone)]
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

    #[derive(Debug, PartialEq, Clone)]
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
