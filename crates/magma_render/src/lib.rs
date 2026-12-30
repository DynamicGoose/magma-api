use magma_app::{
    App, Module,
    magma_ecs::{rayon::join, systems::IntoSystem},
    schedule::{PostUpdate, PreUpdate, Schedule, ScheduleLabel, Startup, Update},
};
use magma_common::{
    glam::{Quat, Vec3},
    transform::Transform,
};
use magma_windowing::{MainWindow, Window, systems::delete_pending_windows};
use magma_winit::{
    WinitAppState, WinitModule,
    winit::{
        application::ApplicationHandler,
        event_loop::{ControlFlow, EventLoop},
    },
};

use crate::{
    camera::{Camera, CameraRenderData, delete_windowless_cameras, prepare_camera_data},
    mesh::PbrVertex,
    sync_component::SyncComponentModule,
    sync_render_assets::SyncRenderAssetsModule,
    sync_windows::{RenderWindow, SurfaceData, SyncWindowsModule},
};

pub use render_state::RenderState;

pub mod camera;
pub mod errors;
pub mod mesh;
pub mod render_graph;
pub mod render_state;
pub mod sync_component;
pub mod sync_render_assets;
pub mod sync_windows;

pub struct RenderModule;

impl Module for RenderModule {
    fn init(self, app: &mut App) {
        app.add_module(WinitModule);
        app.set_runner(rendering_runner);
        app.add_system(
            PostUpdate,
            delete_windowless_cameras.after(delete_pending_windows),
        )
        .unwrap();
        app.world.resource_store.insert(RenderState::default());
        app.register_schedule(RenderSync);
        app.register_schedule(RenderPrepare);
        app.add_system(RenderPrepare, prepare_camera_data).unwrap();
        app.add_module(SyncRenderAssetsModule::<mesh::Mesh<PbrVertex>>::default());
        app.add_module(SyncWindowsModule);
        app.add_module(SyncComponentModule::<Camera>::default());
        app.add_module(SyncComponentModule::<Transform>::default());
        app.add_module(SyncComponentModule::<MainWindow>::default());
    }
}

pub struct RenderAppState {
    app_state: WinitAppState,
    render_prepare_schedule: Schedule,
}

impl RenderAppState {
    pub fn new(app: App, prepare_schedule: Schedule) -> Self {
        Self {
            app_state: WinitAppState::new(app),
            render_prepare_schedule: prepare_schedule,
        }
    }
}

impl ApplicationHandler for RenderAppState {
    fn resumed(&mut self, event_loop: &magma_winit::winit::event_loop::ActiveEventLoop) {
        let render_state = self
            .app_state
            .app
            .world
            .resource_store
            .get_mut::<RenderState>()
            .unwrap();

        render_state
            .render_world
            .component_store
            .register_component::<RenderWindow>();
        render_state
            .render_world
            .component_store
            .register_component::<SurfaceData>();
        render_state
            .render_world
            .component_store
            .register_component::<CameraRenderData>();
        self.app_state.resumed(event_loop);
    }

    fn window_event(
        &mut self,
        event_loop: &magma_winit::winit::event_loop::ActiveEventLoop,
        window_id: magma_winit::winit::window::WindowId,
        event: magma_winit::winit::event::WindowEvent,
    ) {
        self.app_state.window_event(event_loop, window_id, event);
    }

    fn device_event(
        &mut self,
        event_loop: &magma_winit::winit::event_loop::ActiveEventLoop,
        device_id: magma_winit::winit::event::DeviceId,
        event: magma_winit::winit::event::DeviceEvent,
    ) {
        self.app_state.device_event(event_loop, device_id, event);
    }

    fn about_to_wait(&mut self, event_loop: &magma_winit::winit::event_loop::ActiveEventLoop) {
        self.app_state.winit_update(event_loop);
        self.app_state.app.run_schedule(RenderSync);
        let mut render_state = self
            .app_state
            .app
            .world
            .resource_store
            .remove::<RenderState>()
            .unwrap();
        join(
            || {
                self.app_state.app.run_schedule(PreUpdate);
                self.app_state.app.run_schedule(Update);
                self.app_state.app.run_schedule(PostUpdate);
                self.app_state.app.world.event_manager.clear();
            },
            || {
                self.render_prepare_schedule
                    .run(&mut render_state.render_world);
                render_state.render();
                render_state.present();
            },
        );

        self.app_state.app.world.resource_store.insert(render_state);
    }
}

fn rendering_runner(mut app: App) {
    let window_entity = app
        .world
        .component_store
        .create_entity((Window::new(), MainWindow))
        .unwrap();
    let window_component = app
        .world
        .component_store
        .get_components_ref::<Window>()
        .unwrap()
        .get(window_entity)
        .unwrap();

    app.world
        .component_store
        .create_entity((
            Camera {
                vertical_fov: 45.0,
                aspect_ratio: window_component.resolution.width() as f32
                    / window_component.resolution.height() as f32,
                near: 0.1,
                far: 100.0,
                view_dimensions: None,
                window_target: magma_windowing::WindowRef::Main,
                order: 0,
            },
            Transform::new(Vec3::default(), Quat::default(), Vec3::new(1.0, 1.0, 1.0)),
        ))
        .unwrap();

    let mut render_prepare_schedule = app
        .remove_schedule(RenderPrepare)
        .expect("RenderPrepare schedule is missing!");

    render_prepare_schedule
        .init(
            &mut app
                .world
                .resource_store
                .get_mut::<RenderState>()
                .unwrap()
                .render_world,
        )
        .unwrap();
    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = RenderAppState::new(app, render_prepare_schedule);
    app.app_state.app.run_schedule(Startup);
    event_loop.run_app(&mut app).unwrap();
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct RenderSync;

impl ScheduleLabel for RenderSync {}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct RenderPrepare;

impl ScheduleLabel for RenderPrepare {}
