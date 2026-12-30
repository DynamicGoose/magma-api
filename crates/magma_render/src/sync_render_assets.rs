use std::marker::PhantomData;

use magma_app::{Module, magma_ecs::resource::ResMut};
use magma_asset::{Assets, RenderAsset};

use crate::{RenderState, RenderSync};

/// Generic Module for Synchronizing a specific [`RenderAsset`] collection to the render world.
pub struct SyncRenderAssetsModule<A: RenderAsset + 'static>(PhantomData<A>);

impl<A: RenderAsset + 'static> Default for SyncRenderAssetsModule<A> {
    fn default() -> Self {
        Self(PhantomData)
    }
}

impl<A: RenderAsset + Clone> Module for SyncRenderAssetsModule<A> {
    fn init(self, app: &mut magma_app::App) {
        app.add_system(RenderSync, sync_render_asset::<A>).unwrap();
    }
}

fn sync_render_asset<A: RenderAsset + Clone + 'static>(
    mut assets: ResMut<Assets<A>>,
    mut render_state: ResMut<RenderState>,
) {
    // get handles to resources to be synchronized to the render world
    let to_sync = assets
        .iter()
        .filter_map(|(h, a)| match a.usage() {
            magma_asset::RenderAssetUsage::MainWorld => None,
            magma_asset::RenderAssetUsage::RenderWorld => Some(h),
            magma_asset::RenderAssetUsage::Both => Some(h),
        })
        .collect::<Vec<_>>();

    // get handles to resources to be purged from the main world.
    let to_purge = assets
        .iter()
        .filter_map(|(h, a)| match a.usage() {
            magma_asset::RenderAssetUsage::MainWorld => None,
            magma_asset::RenderAssetUsage::RenderWorld => Some(h),
            magma_asset::RenderAssetUsage::Both => None,
        })
        .collect::<Vec<_>>();

    // get all assets to be synced
    let mut render_assets = Assets::new();
    for handle in to_sync {
        let asset = assets.get(&handle).unwrap().clone();
        render_assets.insert(&handle, asset);
    }

    // purge main world assets
    for handle in to_purge {
        assets.remove(handle);
    }

    // insert render assets into render world.
    render_state
        .render_world
        .resource_store
        .insert(render_assets);
}
