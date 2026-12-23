use magma_app::magma_ecs::Component;
use magma_common::glam::{Mat4, Vec3, camera};

use crate::sync_component::SyncComponent;

#[derive(Clone, Copy, PartialEq, PartialOrd, Debug, Default, Component)]
pub struct Camera {
    vertical_fov: f32,
    aspect_ratio: f32,
    near: f32,
    far: f32,
}

impl Camera {
    pub fn new(vertical_fov: f32, aspect_ratio: f32, near: f32, far: f32) -> Self {
        Self {
            vertical_fov,
            aspect_ratio,
            near,
            far,
        }
    }

    pub fn build_camera_view(&self, eye: Vec3, dir: Vec3, up: Vec3) -> CameraView {
        let view = camera::rh::view::look_to_mat4(eye, dir, up);
        let proj = camera::rh::proj::directx::perspective(
            self.vertical_fov,
            self.aspect_ratio,
            self.near,
            self.far,
        );

        return CameraView {
            view_proj: view * proj,
        };
    }
}

impl SyncComponent for Camera {
    type Out = Camera;
    type ExtraData = ();

    fn extract(&self, _: usize, _: &Self::ExtraData) -> Self::Out {
        *self
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Component)]
pub struct CameraView {
    view_proj: Mat4,
}
