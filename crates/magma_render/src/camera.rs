use magma_app::magma_ecs::{
    Component, component::ComponentsRef, resource::ResMut, world::UnsafeWorldMut,
};
use magma_common::{
    glam::{Mat4, UVec2, Vec3, camera},
    transform::Transform,
};
use magma_windowing::WindowRef;

use crate::{
    RenderState,
    sync_component::SyncComponent,
    sync_entities::{MainEntity, RenderEntity},
};

#[derive(Clone, Copy, PartialEq, Debug, Component)]
pub struct Camera {
    pub vertical_fov: f32,
    pub aspect_ratio: f32,
    pub near: f32,
    pub far: f32,
    pub view_dimensions: Option<ViewDimensions>,
    pub window_target: WindowRef,
    pub order: isize,
}

impl Camera {
    pub fn view_projection_matrix(&self, eye: Vec3, dir: Vec3, up: Vec3) -> Mat4 {
        let view = camera::rh::view::look_to_mat4(eye, dir, up);
        let proj = camera::rh::proj::directx::perspective(
            self.vertical_fov,
            self.aspect_ratio,
            self.near,
            self.far,
        );

        view * proj
    }
}

#[derive(Component, Clone, PartialEq, Debug)]
pub struct ExtractedCamera {
    pub view_projection: Mat4,
    pub view_dimensions: Option<ViewDimensions>,
    pub texture_view: Option<wgpu::TextureView>,
    pub order: isize,
}

impl SyncComponent for Camera {
    type Out = ExtractedCamera;
    type ExtraData = Transform;

    fn extract(&self, _: usize, transform: &Self::ExtraData) -> Self::Out {
        ExtractedCamera {
            view_projection: self.view_projection_matrix(
                transform.pos,
                transform.forward(),
                transform.up(),
            ),
            view_dimensions: self.view_dimensions,
            texture_view: None,
            order: self.order,
        }
    }
}

// TODO: add Schedules (Prepare, RenderGraph) to render app. Set camera texture_views in prepare
pub fn sync_cameras(
    cameras: ComponentsRef<Camera>,
    transforms: ComponentsRef<Transform>,
    render_entities: ComponentsRef<RenderEntity>,
    mut render_state: ResMut<RenderState>,
) {
    // SAFETY: Not borrowing the same data
    let main_entities = unsafe { UnsafeWorldMut::new(&mut render_state.render_world).get_ref() }
        .component_store
        .get_components_ref::<MainEntity>()
        .unwrap();
    let render_components = render_state
        .render_world
        .component_store
        .get_components_mut::<ExtractedCamera>()
        .unwrap();

    // sync removed components
    for (index, main_entity) in main_entities {
        if cameras.get(main_entity.id()).is_none() {
            render_components.remove(index);
        }
    }

    // sync components
    for (index, c) in cameras.iter() {
        match render_entities.get(index) {
            Some(render_entity) => {
                if let Some(transform) = transforms.get(index) {
                    render_components.insert(render_entity.id(), c.extract(index, transform));
                }
            }
            None => (),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct ViewDimensions {
    /// Physical position in pixels on a render target
    pub position: UVec2,
    /// Phzsical size in pixels of the view
    pub size: UVec2,
}

impl ViewDimensions {
    pub const fn clamp(&mut self, size: UVec2) {
        if self.size.x + self.position.x > size.x {
            if self.position.x < size.x {
                self.size.x = size.x - self.position.x;
            } else if size.x > 0 {
                self.position.x = size.x - 1;
                self.size.x = 1;
            } else {
                self.position.x = 0;
                self.size.x = 0;
            }
        }
        if self.size.y + self.position.y > size.y {
            if self.position.y < size.y {
                self.size.y = size.y - self.position.y;
            } else if size.y > 0 {
                self.position.y = size.y - 1;
                self.size.y = 1;
            } else {
                self.position.y = 0;
                self.size.y = 0;
            }
        }
    }
}
