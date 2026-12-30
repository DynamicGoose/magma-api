use magma_asset::{Asset, RenderAsset, RenderAssetUsage};
use magma_common::glam::Vec3A;
pub use vertex::{PbrVertex, Vertex};

mod vertex;

#[derive(Clone, PartialEq, Debug)]
pub struct Mesh<V: Vertex> {
    pub primitive_topology: wgpu::PrimitiveTopology,
    pub usage: RenderAssetUsage,
    pub vertices: Vec<V>,
    pub indices: Vec<u16>,
    pub bounds: Aabb3,
}

impl<V: Vertex> Mesh<V> {
    pub fn new(
        topology: wgpu::PrimitiveTopology,
        usage: RenderAssetUsage,
        vertices: Vec<V>,
        indices: Vec<u16>,
    ) -> Self {
        Self {
            primitive_topology: topology,
            bounds: Aabb3::enclose(&vertices),
            usage,
            vertices,
            indices,
        }
    }

    /// Recompute the bounding box ([`Aabb3`]) of this [`Mesh<V>`].
    pub fn recompute_bounds(&mut self) {
        self.bounds = Aabb3::enclose(&self.vertices)
    }
}

impl<V: Vertex> Asset for Mesh<V> {}
impl<V: Vertex> RenderAsset for Mesh<V> {
    fn usage(&self) -> RenderAssetUsage {
        self.usage
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Aabb3 {
    pub min: Vec3A,
    pub max: Vec3A,
}

impl Aabb3 {
    pub fn new(min: impl Into<Vec3A>, max: impl Into<Vec3A>) -> Self {
        Self {
            min: min.into(),
            max: max.into(),
        }
    }

    pub fn enclose<'a, T: Vertex + 'a>(iter: impl IntoIterator<Item = &'a T>) -> Self {
        let mut iter = iter.into_iter().map(|v| v.pos());
        let mut min = match iter.next() {
            Some(v) => v,
            None => {
                return Self {
                    min: Vec3A::default(),
                    max: Vec3A::default(),
                };
            }
        };

        let mut max = min;

        for vert in iter {
            min = min.min(vert);
            max = max.max(vert);
        }

        Self { min, max }
    }
}
