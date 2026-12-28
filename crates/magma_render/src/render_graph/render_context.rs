use std::collections::HashMap;

use crate::render_graph::resource::RenderGraphResource;

#[derive(PartialEq, Eq, Debug)]
pub struct RenderContext<'a> {
    pub device: &'a wgpu::Device,
    pub encoder: &'a mut wgpu::CommandEncoder,
    pub out_view: &'a wgpu::TextureView,
    resources: HashMap<String, &'a RenderGraphResource>,
}

impl<'a> RenderContext<'a> {
    pub fn new(
        device: &'a wgpu::Device,
        encoder: &'a mut wgpu::CommandEncoder,
        out_view: &'a wgpu::TextureView,
        resources: HashMap<String, &'a RenderGraphResource>,
    ) -> Self {
        Self {
            device,
            encoder,
            out_view,
            resources,
        }
    }

    pub fn get_texture(&self, label: &str) -> Option<&wgpu::Texture> {
        if let Some(resource) = self.resources.get(label) {
            match resource.data() {
                super::resource::RenderGraphResourceData::Texture(texture) => Some(texture),
                _ => None,
            }
        } else {
            None
        }
    }

    pub fn get_buffer(&self, label: &str) -> Option<&wgpu::Buffer> {
        if let Some(resource) = self.resources.get(label) {
            match resource.data() {
                super::resource::RenderGraphResourceData::Buffer(buffer) => Some(buffer),
                _ => None,
            }
        } else {
            None
        }
    }

    pub fn get_bind_group(&self, label: &str) -> Option<&wgpu::BindGroup> {
        if let Some(resource) = self.resources.get(label) {
            match resource.data() {
                super::resource::RenderGraphResourceData::BindGroup(bind_group) => Some(bind_group),
                _ => None,
            }
        } else {
            None
        }
    }

    pub fn get_render_pipeline(&self, label: &str) -> Option<&wgpu::RenderPipeline> {
        if let Some(resource) = self.resources.get(label) {
            match resource.data() {
                super::resource::RenderGraphResourceData::RenderPipeline(pipeline) => {
                    Some(pipeline)
                }
                _ => None,
            }
        } else {
            None
        }
    }

    pub fn get_compute_pipeline(&self, label: &str) -> Option<&wgpu::ComputePipeline> {
        if let Some(resource) = self.resources.get(label) {
            match resource.data() {
                super::resource::RenderGraphResourceData::ComputPipeline(pipeline) => {
                    Some(pipeline)
                }
                _ => None,
            }
        } else {
            None
        }
    }
}
