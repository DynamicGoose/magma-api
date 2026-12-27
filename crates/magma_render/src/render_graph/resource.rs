use std::collections::HashMap;

pub struct RenderResources<R: RenderResource + Send + Sync> {
    resources: HashMap<String, R>,
}

impl<R: RenderResource + Send + Sync> RenderResources<R> {
    pub fn new() -> Self {
        Self {
            resources: HashMap::new(),
        }
    }

    pub fn insert(&mut self, resource: R) -> Option<R> {
        self.resources.insert(resource.label(), resource)
    }

    pub fn remove(&mut self, label: &str) -> Option<R> {
        self.resources.remove(label)
    }

    pub fn get(&self, label: &str) -> Option<&R> {
        self.resources.get(label)
    }

    pub fn get_mut(&mut self, label: &str) -> Option<&mut R> {
        self.resources.get_mut(label)
    }
}

pub trait RenderResource {
    fn label(&self) -> String;
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Texture {
    label: String,
    value: wgpu::Texture,
}

impl Texture {
    pub fn from_wgpu(label: &str, value: wgpu::Texture) -> Self {
        Self {
            label: label.to_owned(),
            value,
        }
    }

    pub fn create_view(&self, desc: &wgpu::TextureViewDescriptor) -> wgpu::TextureView {
        self.value.create_view(desc)
    }
}

impl RenderResource for Texture {
    fn label(&self) -> String {
        self.label.to_owned()
    }
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct CachedRenderPipeline {
    label: String,
    value: wgpu::RenderPipeline,
}

impl CachedRenderPipeline {
    pub fn from_wgpu(label: &str, value: wgpu::RenderPipeline) -> Self {
        Self {
            label: label.to_owned(),
            value,
        }
    }

    pub fn get_bind_group_layout(&self, index: u32) -> wgpu::BindGroupLayout {
        self.value.get_bind_group_layout(index)
    }
}

impl RenderResource for CachedRenderPipeline {
    fn label(&self) -> String {
        self.label.to_owned()
    }
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct CachedComputePipeline {
    label: String,
    value: wgpu::ComputePipeline,
}

impl CachedComputePipeline {
    pub fn from_wgpu(label: &str, value: wgpu::ComputePipeline) -> Self {
        Self {
            label: label.to_owned(),
            value,
        }
    }

    pub fn get_bind_group_layout(&self, index: u32) -> wgpu::BindGroupLayout {
        self.value.get_bind_group_layout(index)
    }
}

impl RenderResource for CachedComputePipeline {
    fn label(&self) -> String {
        self.label.to_owned()
    }
}
