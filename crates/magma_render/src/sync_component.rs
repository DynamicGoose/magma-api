use std::marker::PhantomData;

use magma_app::{
    Module,
    magma_ecs::{Component, component::ComponentsRef, resource::ResMut},
};
use magma_common::transform::Transform;
use magma_windowing::MainWindow;

use crate::{RenderSync, render_state::RenderState};

/// A component, that can be synced to the render world.
pub trait SyncComponent: Component {
    type Out: Component;
    type ExtraData;

    fn extract(&self, data: &Self::ExtraData) -> Self::Out;
}

fn sync_component<C: SyncComponent<ExtraData = ()> + 'static>(
    components: ComponentsRef<C>,
    mut render_state: ResMut<RenderState>,
) {
    let render_components = render_state
        .render_world
        .component_store
        .get_components_mut::<C::Out>()
        .unwrap();

    // sync removed components
    for index in render_components.iter().map(|(i, _)| i).collect::<Vec<_>>() {
        if components.get(index).is_none() {
            render_components.remove(index);
        }
    }

    // sync components
    for (index, c) in components.iter() {
        render_components.insert(index, c.extract(&()));
    }
}

pub struct SyncComponentModule<C: SyncComponent + 'static>(PhantomData<C>);

impl<C: SyncComponent> Default for SyncComponentModule<C> {
    fn default() -> Self {
        Self(PhantomData)
    }
}

impl<C: SyncComponent<ExtraData = ()> + 'static> Module for SyncComponentModule<C> {
    fn init(self, app: &mut magma_app::App) {
        app.world.component_store.register_component::<C>();
        app.world
            .resource_store
            .get_mut::<RenderState>()
            .expect("RenderModule not registered!")
            .render_world
            .component_store
            .register_component::<C::Out>();
        app.add_system(RenderSync, sync_component::<C>).unwrap()
    }
}

impl SyncComponent for Transform {
    type Out = Transform;

    type ExtraData = ();

    fn extract(&self, _: &Self::ExtraData) -> Self::Out {
        *self
    }
}

impl SyncComponent for MainWindow {
    type Out = MainWindow;

    type ExtraData = ();

    fn extract(&self, _: &Self::ExtraData) -> Self::Out {
        *self
    }
}
