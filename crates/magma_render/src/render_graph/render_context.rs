pub struct RenderContext<'a> {
    pub device: &'a wgpu::Device,
    pub encoder: &'a mut wgpu::CommandEncoder,
}

pub trait RenderResources {
    // fn reads() -> Vec<&str>;
    // fn writes() -> Vec<&str>;
    // fn reads_writes() -> Vec<&str>;
}

pub enum RenderResourceType {}
