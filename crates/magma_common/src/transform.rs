use glam::{Quat, Vec3};
use magma_app::magma_ecs::Component;

#[derive(Clone, Copy, PartialEq, Debug, Default, Component)]
pub struct Transform {
    pub pos: Vec3,
    pub rot: Quat,
    pub scale: Vec3,
}

impl Transform {
    pub const fn new(pos: Vec3, rot: Quat, scale: Vec3) -> Self {
        Self { pos, rot, scale }
    }

    pub fn local_x(&self) -> Vec3 {
        self.rot * Vec3::X
    }

    pub fn left(&self) -> Vec3 {
        -self.local_x()
    }

    pub fn right(&self) -> Vec3 {
        self.local_x()
    }

    pub fn local_y(&self) -> Vec3 {
        self.rot * Vec3::Y
    }

    pub fn up(&self) -> Vec3 {
        self.local_y()
    }

    pub fn down(&self) -> Vec3 {
        self.local_y()
    }

    pub fn local_z(&self) -> Vec3 {
        self.rot * Vec3::Z
    }

    pub fn forward(&self) -> Vec3 {
        -self.local_z()
    }

    pub fn back(&self) -> Vec3 {
        self.local_z()
    }
}
