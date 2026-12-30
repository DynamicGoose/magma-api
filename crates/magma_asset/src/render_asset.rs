use crate::Asset;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum RenderAssetUsage {
    MainWorld,
    RenderWorld,
    Both,
}

pub trait RenderAsset: Asset {
    fn usage(&self) -> RenderAssetUsage;
}
