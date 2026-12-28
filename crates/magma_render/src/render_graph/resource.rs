use std::collections::HashMap;

pub struct RenderGraphResources {
    resources: HashMap<String, RenderGraphResource>,
}

impl RenderGraphResources {
    pub fn new() -> Self {
        Self {
            resources: HashMap::new(),
        }
    }

    pub fn insert(&mut self, resource: RenderGraphResource) -> Option<RenderGraphResource> {
        self.resources.insert(resource.label(), resource)
    }

    pub fn remove(&mut self, label: &str) -> Option<RenderGraphResource> {
        self.resources.remove(label)
    }

    pub fn get(&self, label: &str) -> Option<&RenderGraphResource> {
        self.resources.get(label)
    }

    pub fn get_mut(&mut self, label: &str) -> Option<&mut RenderGraphResource> {
        self.resources.get_mut(label)
    }
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct RenderGraphResource {
    label: String,
    data: RenderGraphResourceData,
}

impl RenderGraphResource {
    pub fn new(label: &str, data: RenderGraphResourceData) -> Self {
        Self {
            label: label.to_owned(),
            data,
        }
    }

    pub fn label(&self) -> String {
        self.label.to_owned()
    }

    pub fn data(&self) -> &RenderGraphResourceData {
        &self.data
    }

    pub fn data_mut(&mut self) -> &mut RenderGraphResourceData {
        &mut self.data
    }
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum RenderGraphResourceData {
    Texture(wgpu::Texture),
    Buffer(wgpu::Buffer),
    BindGroup(wgpu::BindGroup),
    RenderPipeline(wgpu::RenderPipeline),
    ComputPipeline(wgpu::ComputePipeline),
}

#[derive(Clone, Debug)]
pub struct RenderGraphResourceDescriptor {
    label: String,
    descriptor: RenderGraphResourceDataDescriptor,
}

impl RenderGraphResourceDescriptor {
    pub fn texture(label: &str, desc: wgpu::TextureDescriptor<'static>) -> Self {
        Self {
            label: label.to_owned(),
            descriptor: RenderGraphResourceDataDescriptor::Texture(desc),
        }
    }

    pub fn buffer(label: &str, desc: wgpu::BufferDescriptor<'static>) -> Self {
        Self {
            label: label.to_owned(),
            descriptor: RenderGraphResourceDataDescriptor::Buffer(desc),
        }
    }

    pub fn bind_group(label: &str, desc: wgpu::BindGroupDescriptor<'static>) -> Self {
        Self {
            label: label.to_owned(),
            descriptor: RenderGraphResourceDataDescriptor::BindGroup(desc),
        }
    }

    pub fn render_pipeline(label: &str, desc: wgpu::RenderPipelineDescriptor<'static>) -> Self {
        Self {
            label: label.to_owned(),
            descriptor: RenderGraphResourceDataDescriptor::RenderPipeline(desc),
        }
    }

    pub fn compute_pipeline(label: &str, desc: wgpu::ComputePipelineDescriptor<'static>) -> Self {
        Self {
            label: label.to_owned(),
            descriptor: RenderGraphResourceDataDescriptor::ComputePipeline(desc),
        }
    }

    pub fn label(&self) -> String {
        self.label.to_owned()
    }

    pub fn desc(&self) -> &RenderGraphResourceDataDescriptor {
        &self.descriptor
    }
}

#[derive(Clone, Debug)]
pub enum RenderGraphResourceDataDescriptor {
    Texture(wgpu::TextureDescriptor<'static>),
    Buffer(wgpu::BufferDescriptor<'static>),
    BindGroup(wgpu::BindGroupDescriptor<'static>),
    RenderPipeline(wgpu::RenderPipelineDescriptor<'static>),
    ComputePipeline(wgpu::ComputePipelineDescriptor<'static>),
}
