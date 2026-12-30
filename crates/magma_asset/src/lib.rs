use std::marker::PhantomData;

use magma_app::magma_ecs::sparse_set::SparseSet;
pub use render_asset::{RenderAsset, RenderAssetUsage};

mod render_asset;

pub trait Asset: Send + Sync {}

#[derive(Clone, PartialEq, PartialOrd, Hash, Debug)]
pub struct Assets<A: Asset> {
    storage: SparseSet<A>,
}

impl<A: Asset> Default for Assets<A> {
    fn default() -> Self {
        Self {
            storage: SparseSet::new(),
        }
    }
}

impl<A: Asset> Assets<A> {
    pub const fn new() -> Self {
        Self {
            storage: SparseSet::new(),
        }
    }

    /// Add an Asset to the collection. Returns a [`Handle`] to the added Asset.
    pub fn add(&mut self, asset: A) -> Handle<A> {
        let id = self.storage.len();
        self.storage.insert(id, asset);
        Handle::new(id)
    }

    /// Insert an Asset at the given `id`. Anything implementing `Into<AssetId>` can be used.
    /// This includes [`Handle`], [`AssetId`] and [`usize`].
    pub fn insert(&mut self, id: impl Into<AssetId>, asset: A) -> Option<A> {
        self.storage.insert(id.into().0, asset)
    }

    /// Get a reference to the Asset at the given `id`, if it exists. Anything implementing `Into<AssetId>` can be used.
    /// This includes [`Handle`], [`AssetId`] and [`usize`].
    pub fn get(&self, id: impl Into<AssetId>) -> Option<&A> {
        self.storage.get(id.into().0)
    }

    /// Get a mutable reference to the Asset at the given `id`, if it exists. Anything implementing `Into<AssetId>` can be used.
    /// This includes [`Handle`], [`AssetId`] and [`usize`].
    pub fn get_mut(&mut self, id: impl Into<AssetId>) -> Option<&mut A> {
        self.storage.get_mut(id.into().0)
    }

    /// Remove the Asset at the given `id` from the collection, retrieving it if it exists.
    /// Anything implementing `Into<AssetId>` can be used.
    /// This includes [`Handle`], [`AssetId`] and [`usize`].
    pub fn remove(&mut self, id: impl Into<AssetId>) -> Option<A> {
        self.storage.remove(id.into().0)
    }

    pub fn iter(&self) -> impl Iterator<Item = (Handle<A>, &A)> {
        self.storage.iter().map(|(i, a)| (Handle::new(i), a))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct AssetId(usize);

impl Into<AssetId> for usize {
    fn into(self) -> AssetId {
        AssetId(self)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Handle<A: Asset> {
    id: usize,
    phantom_data: PhantomData<A>,
}

impl<A: Asset> Handle<A> {
    fn new(id: usize) -> Self {
        Self {
            id,
            phantom_data: PhantomData,
        }
    }
}

impl<A: Asset> Into<AssetId> for Handle<A> {
    fn into(self) -> AssetId {
        AssetId(self.id)
    }
}

impl<A: Asset> Into<AssetId> for &Handle<A> {
    fn into(self) -> AssetId {
        AssetId(self.id)
    }
}
