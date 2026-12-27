use std::collections::HashMap;

use magma_app::{
    World,
    magma_ecs::rayon::iter::{IntoParallelRefIterator, ParallelIterator},
};

use crate::RenderState;

pub use render_context::RenderContext;
pub use resource::{RenderResource, RenderResources};

pub mod default_graph;
pub mod resource;

mod render_context;

pub struct RenderGraph {
    nodes: HashMap<String, GraphNode>,
    edges: Vec<GraphEdge>,
    stages: Vec<Vec<fn(RenderContext, &World)>>,
}

impl RenderGraph {
    pub fn new() -> Self {
        Self {
            nodes: HashMap::new(),
            edges: vec![],
            stages: vec![],
        }
    }

    /// Add a [`GraphNode`] to the RenderGraph.
    pub fn add_node(&mut self, node: GraphNode) {
        self.nodes.insert(node.label(), node);
        self.build();
    }

    /// Add an edge from one node to another in the graph.
    /// The edge is only added, if both Nodes exist, otherwise it is ignored.
    pub fn add_edge(&mut self, from: &str, to: &str) {
        if self.nodes.contains_key(from) && self.nodes.contains_key(to) {
            self.edges.push(GraphEdge {
                from: from.to_owned(),
                to: to.to_owned(),
            });
            self.build();
        }
    }

    fn build(&mut self) {
        let mut stages = vec![];
        let mut staged: Vec<String> = vec![];

        self.nodes
            .keys()
            .filter(|n| !self.edges.iter().any(|e| &&e.to == n))
            .for_each(|n| staged.push(n.clone()));
        stages.push(
            staged
                .iter()
                .map(|n| self.nodes.get(n).unwrap().exec)
                .collect::<Vec<fn(RenderContext, &World)>>(),
        );

        while staged.len() < self.nodes.len() {
            let mut stage = HashMap::new();
            for node in self.nodes.values() {
                let edges = self
                    .edges
                    .iter()
                    .filter(|e| e.to == node.label())
                    .collect::<Vec<_>>();
                if edges.iter().all(|e| staged.contains(&&e.from)) {
                    stage.insert(node.label(), node.exec);
                }
            }
            staged.extend(stage.keys().cloned());
            stages.push(stage.into_values().collect());
        }

        self.stages = stages;
    }

    /// Run the RenderGraph on a [`RenderState`].
    /// This will only submit to the queue. Call [`present`](crate::render_state::RenderState::present) to present to all windows.
    pub fn render(&self, render_state: &RenderState) {
        let device = render_state.get_device();
        let queue = render_state.get_queue();

        self.stages.iter().for_each(|s| {
            s.par_iter().for_each(|f| {
                let mut encoder =
                    device.create_command_encoder(&wgpu::wgt::CommandEncoderDescriptor {
                        label: Some("Magma Command Encoder"),
                    });
                f(
                    RenderContext {
                        device: device,
                        encoder: &mut encoder,
                    },
                    &render_state.render_world,
                );
                queue.submit(std::iter::once(encoder.finish()));
            })
        });
    }
}

pub struct GraphNode {
    label: String,
    exec: fn(RenderContext, &World),
}

impl GraphNode {
    pub fn new(label: &str, exec: fn(RenderContext, &World)) -> Self {
        Self {
            label: label.to_owned(),
            exec,
        }
    }

    pub fn label(&self) -> String {
        self.label.to_owned()
    }
}

struct GraphEdge {
    from: String,
    to: String,
}
