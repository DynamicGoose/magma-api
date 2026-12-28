use std::collections::HashMap;

use magma_app::{
    World,
    magma_ecs::rayon::iter::{IntoParallelRefIterator, ParallelIterator},
};

use crate::{
    RenderState,
    errors::RenderGraphError,
    render_graph::resource::{
        RenderGraphResource, RenderGraphResourceData, RenderGraphResourceDescriptor,
    },
};

pub use render_context::RenderContext;
pub use resource::RenderGraphResources;

pub mod default_graph;
pub mod resource;

mod render_context;

pub struct RenderGraph {
    nodes: HashMap<String, GraphNode>,
    edges: Vec<GraphEdge>,
    stages: Vec<Vec<(fn(RenderContext, &World), Vec<String>)>>,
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
    pub fn add_node(&mut self, node: GraphNode) -> Result<(), RenderGraphError> {
        let resource_descriptors = self
            .nodes
            .values()
            .flat_map(|n| n.resource_descriptors.to_owned())
            .collect::<Vec<_>>();

        // check existence of all used resources
        for label in &node.resource_labels {
            if !(resource_descriptors
                .iter()
                .any(|desc| &desc.label() == label)
                || node
                    .resource_descriptors
                    .iter()
                    .any(|desc| &desc.label() == label))
            {
                return Err(RenderGraphError::ResourceNotRegistered);
            }
        }

        self.nodes.insert(node.label(), node);
        self.build();
        Ok(())
    }

    /// Add an edge from one node to another in the graph.
    /// The edge is only added, if both Nodes exist, otherwise it is ignored.
    pub fn add_edge(&mut self, from: &str, to: &str) -> Result<(), RenderGraphError> {
        if self.nodes.contains_key(from) && self.nodes.contains_key(to) {
            self.edges.push(GraphEdge {
                from: from.to_owned(),
                to: to.to_owned(),
            });
            self.build();
            Ok(())
        } else {
            Err(RenderGraphError::NodeNotFound)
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
                .map(|n| {
                    let node = self.nodes.get(n).unwrap();
                    (node.exec, node.resource_labels.to_owned())
                })
                .collect::<Vec<(fn(RenderContext, &World), Vec<String>)>>(),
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
                    stage.insert(node.label(), (node.exec, node.resource_labels.to_owned()));
                }
            }
            staged.extend(stage.keys().cloned());
            stages.push(stage.into_values().collect());
        }

        self.stages = stages;
    }

    pub fn init(&self, render_state: &mut RenderState) {
        let resource_descriptors = self
            .nodes
            .values()
            .flat_map(|n| n.resource_descriptors.to_owned())
            .collect::<Vec<_>>();
        for desc in resource_descriptors {
            let resource = match desc.desc() {
                resource::RenderGraphResourceDataDescriptor::Texture(texture_descriptor) => {
                    let texture = render_state.get_device().create_texture(texture_descriptor);
                    let data = RenderGraphResourceData::Texture(texture);
                    RenderGraphResource::new(&desc.label(), data)
                }
                resource::RenderGraphResourceDataDescriptor::Buffer(buffer_descriptor) => {
                    let buffer = render_state.get_device().create_buffer(buffer_descriptor);
                    let data = RenderGraphResourceData::Buffer(buffer);
                    RenderGraphResource::new(&desc.label(), data)
                }
                resource::RenderGraphResourceDataDescriptor::BindGroup(bind_group_descriptor) => {
                    let bind_group = render_state
                        .get_device()
                        .create_bind_group(bind_group_descriptor);
                    let data = RenderGraphResourceData::BindGroup(bind_group);
                    RenderGraphResource::new(&desc.label(), data)
                }
                resource::RenderGraphResourceDataDescriptor::RenderPipeline(pipeline_desc) => {
                    let render_pipeline = render_state
                        .get_device()
                        .create_render_pipeline(pipeline_desc);
                    let data = RenderGraphResourceData::RenderPipeline(render_pipeline);
                    RenderGraphResource::new(&desc.label(), data)
                }
                resource::RenderGraphResourceDataDescriptor::ComputePipeline(pipeline_desc) => {
                    let compute_pipeline = render_state
                        .get_device()
                        .create_compute_pipeline(pipeline_desc);
                    let data = RenderGraphResourceData::ComputPipeline(compute_pipeline);
                    RenderGraphResource::new(&desc.label(), data)
                }
            };

            render_state
                .render_world
                .resource_store
                .get_mut::<RenderGraphResources>()
                .unwrap()
                .insert(resource);
        }
    }

    /// Run the RenderGraph on a [`RenderState`].
    /// This will only submit to the queue. Call [`present`](crate::render_state::RenderState::present) to present to all windows.
    pub fn render(&self, render_state: &RenderState, out_view: &wgpu::TextureView) {
        let device = render_state.get_device();
        let queue = render_state.get_queue();
        let render_graph_resources = render_state
            .render_world
            .resource_store
            .get::<RenderGraphResources>()
            .unwrap();

        self.stages.iter().for_each(|s| {
            s.par_iter().for_each(|f| {
                let mut encoder =
                    device.create_command_encoder(&wgpu::wgt::CommandEncoderDescriptor {
                        label: Some("Magma Rendering Command Encoder"),
                    });

                // Get corresponding resources
                let mut resources = HashMap::new();
                for label in &f.1 {
                    let res = render_graph_resources.get(label).unwrap();
                    resources.insert(res.label(), res);
                }

                f.0(
                    RenderContext::new(device, &mut encoder, out_view, resources),
                    &render_state.render_world,
                );

                queue.submit(std::iter::once(encoder.finish()));
            })
        });
    }
}

pub struct GraphNode {
    label: String,
    resource_descriptors: Vec<RenderGraphResourceDescriptor>,
    resource_labels: Vec<String>,
    exec: fn(RenderContext, &World),
}

impl GraphNode {
    pub fn new(label: &str, exec: fn(RenderContext, &World)) -> Self {
        Self {
            label: label.to_owned(),
            resource_descriptors: vec![],
            resource_labels: vec![],
            exec,
        }
    }

    /// Add a new resource to be initialized for this node
    pub fn with_new_resource(mut self, resource_descriptor: RenderGraphResourceDescriptor) -> Self {
        self.resource_labels.push(resource_descriptor.label());
        self.resource_descriptors.push(resource_descriptor);
        self
    }

    /// Add an existing resource to this node
    pub fn with_resource(mut self, resource_label: &str) -> Self {
        self.resource_labels.push(resource_label.to_owned());
        self
    }

    pub fn label(&self) -> String {
        self.label.to_owned()
    }
}

struct GraphEdge {
    from: String,
    to: String,
}
