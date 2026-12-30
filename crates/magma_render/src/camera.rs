use magma_app::magma_ecs::{
    Component,
    component::{ComponentsMut, ComponentsRef},
};
use magma_common::{
    glam::{Mat4, UVec2, Vec3, camera},
    transform::Transform,
};
use magma_windowing::{MainWindow, Window, WindowRef};

use crate::{sync_component::SyncComponent, sync_windows::RenderWindow};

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

impl SyncComponent for Camera {
    type Out = Camera;
    type ExtraData = ();

    fn extract(&self, _: &Self::ExtraData) -> Self::Out {
        *self
    }
}

#[derive(Component, Clone, PartialEq, Debug)]
pub struct CameraRenderData {
    pub view_projection: Mat4,
    pub view_dimensions: ViewDimensions,
    pub texture_view: wgpu::TextureView,
    pub order: isize,
}

/// A system that prepares camera data for rendering
pub fn prepare_camera_data(
    cameras: ComponentsRef<Camera>,
    mut camera_data: ComponentsMut<CameraRenderData>,
    windows: ComponentsRef<RenderWindow>,
    transforms: ComponentsRef<Transform>,
    main_window: ComponentsRef<MainWindow>,
) {
    // remove stale data
    for index in camera_data.iter().map(|(i, _)| i).collect::<Vec<_>>() {
        if cameras.get(index).is_none() {
            camera_data.remove(index);
        }
    }

    if cameras.len() == 0 {
        return;
    }

    let main_window = match main_window.iter().last() {
        Some((i, _)) => windows.get(i).expect("Primary Window missing!"),
        None => windows.iter().nth(0).unwrap().1,
    };

    for (index, camera) in cameras.iter() {
        let view_projection = if let Some(transform) = transforms.get(index) {
            camera.view_projection_matrix(transform.pos, transform.forward(), transform.up())
        } else {
            // set view transform to 0
            camera.view_projection_matrix(Vec3::default(), Vec3::default(), Vec3::default())
        };

        let texture_view = match camera.window_target {
            WindowRef::Entity(id) => windows
                .get(id)
                .expect("Invalid WindowRef!")
                .texture_view
                .as_ref()
                .unwrap()
                .to_owned(),
            WindowRef::Main => main_window.texture_view.as_ref().unwrap().to_owned(),
        };

        let view_dimensions = match camera.view_dimensions {
            Some(dim) => dim,
            None => ViewDimensions {
                position: UVec2::new(0, 0),
                size: UVec2::new(
                    texture_view.texture().width(),
                    texture_view.texture().height(),
                ),
            },
        };

        camera_data.insert(
            index,
            CameraRenderData {
                view_projection,
                view_dimensions,
                texture_view,
                order: camera.order,
            },
        );
    }
}

/// System for deleting cameras without a window.
pub fn delete_windowless_cameras(
    mut cameras: ComponentsMut<Camera>,
    windows: ComponentsRef<Window>,
) {
    if windows.len() == 0 {
        for i in cameras.iter().map(|(i, _)| i).collect::<Vec<_>>() {
            cameras.remove(i);
        }
    } else {
        let windowless = cameras
            .iter()
            .filter_map(|(i, camera)| match camera.window_target {
                WindowRef::Entity(id) => {
                    if windows.get(id).is_none() {
                        Some(i)
                    } else {
                        None
                    }
                }
                WindowRef::Main => None,
            })
            .collect::<Vec<_>>();

        for index in windowless {
            cameras.remove(index);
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
