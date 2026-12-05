The `dot_dsl` exercise asks you to create an internal DSL for building graph data structures. The idiomatic Rust solution uses a `Graph`/`Node` type hierarchy plus declarative macros (`graph!`, `node!`, `edge!`, `attr!`) that construct the structs in a compact, builder-like way.

Key design points:
- `Node` is an enum with three variants: `Plain`, `Attr`, and `Edge`.
- `Graph` holds a `Vec<Node>`.
- `node!` / `edge!` build `Node` values; `attr!` attaches an attribute. Because `attr!` is invoked with method-call syntax (`node!("a").attr!(...)`), the receiver is passed as the macro's first argument, so the macro needs two arms (with/without receiver).

src/lib.rs
```rust
pub mod graph {
    pub enum Node {
        Plain(String),
        Attr(String, (String, String)),
        Edge((String, String)),
    }

    pub struct Graph {
        pub nodes: Vec<Node>,
    }

    impl Graph {
        pub fn new() -> Self {
            Graph { nodes: vec![] }
        }
    }

    impl Default for Graph {
        fn default() -> Self {
            Self::new()
        }
    }
}

/// Build a `Graph` from a list of `Node` values.
#[macro_export]
macro_rules! graph {
    ($($node:expr),* $(,)?) => {
        {
            let mut nodes: Vec<$crate::graph::Node> = Vec::new();
            $(
                nodes.push($node);
            )*
            $crate::graph::Graph { nodes }
        }
    };
}

/// Build a plain `Node` from a name.
#[macro_export]
macro_rules! node {
    ($name:expr) => {
        $crate::graph::Node::Plain($name.to_owned())
    };
}

/// Build an `Edge` node from a source and destination name.
#[macro_export]
macro_rules! edge {
    ($from:expr, $to:expr) => {
        $crate::graph::Node::Edge((
            $from.to_owned(),
            $to.to_owned(),
        ))
    };
}

/// Attach an attribute to a `Node` (via method-call syntax) or build a
/// graph-level attribute on its own.
#[macro_export]
macro_rules! attr {
    // Used as `node!(...).attr!(name, value)` / `edge!(...).attr!(name, value)`.
    // When invoked with method-call syntax, the receiver is passed as the
    // first argument.
    ($self:expr, $name:expr, $value:expr) => {
        match $self {
            $crate::graph::Node::Plain(name) => {
                $crate::graph::Node::Attr(name, ($name.to_owned(), $value.to_owned()))
            }
            $crate::graph::Node::Edge((_, to)) => {
                $crate::graph::Node::Attr(to, ($name.to_owned(), $value.to_owned()))
            }
            other => other,
        }
    };
    // Used on its own as `attr!(name, value)`.
    ($name:expr, $value:expr) => {
        $crate::graph::Node::Attr(
            "".to_owned(),
            ($name.to_owned(), $value.to_owned()),
        )
    };
}
```