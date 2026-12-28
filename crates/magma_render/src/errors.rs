use std::{
    error::Error,
    fmt::{Debug, Display},
};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RenderGraphError {
    ResourceNotRegistered,
    NodeNotFound,
}

impl Error for RenderGraphError {}

impl Display for RenderGraphError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ResourceNotRegistered => write!(
                f,
                "A RenderGraphResource used by a rendergraph node has not been registered!"
            ),
            RenderGraphError::NodeNotFound => write!(f, "A node was not found in the RenderGraph!"),
        }
    }
}

impl Debug for RenderGraphError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ResourceNotRegistered => write!(
                f,
                "A RenderGraphResource used by a rendergraph node has not been registered!"
            ),
            RenderGraphError::NodeNotFound => write!(f, "A node was not found in the RenderGraph!"),
        }
    }
}
