use super::{GraphicsError, Result};
use std::{
    collections::HashMap,
    path::{Component, Path, PathBuf},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AssetId(pub u64);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetBytes {
    pub id: AssetId,
    pub path: PathBuf,
    pub bytes: Vec<u8>,
}
#[derive(Clone, Copy, Debug)]
pub struct AssetStoreConfig {
    pub max_asset_bytes: usize,
}
impl Default for AssetStoreConfig {
    fn default() -> Self {
        Self {
            max_asset_bytes: 64 * 1024 * 1024,
        }
    }
}
pub struct AssetStore {
    config: AssetStoreConfig,
    assets: HashMap<AssetId, AssetBytes>,
}
impl AssetStore {
    pub fn new(config: AssetStoreConfig) -> Self {
        Self {
            config,
            assets: HashMap::new(),
        }
    }
    pub fn insert(&mut self, id: AssetId, path: impl AsRef<Path>, bytes: Vec<u8>) -> Result<()> {
        let path = path.as_ref();
        if path.is_absolute()
            || path
                .components()
                .any(|c| matches!(c, Component::ParentDir | Component::Prefix(_)))
        {
            return Err(GraphicsError::InvalidAssetPath);
        }
        if bytes.len() > self.config.max_asset_bytes {
            return Err(GraphicsError::AssetTooLarge {
                size: bytes.len(),
                max: self.config.max_asset_bytes,
            });
        }
        self.assets.insert(
            id,
            AssetBytes {
                id,
                path: path.to_owned(),
                bytes,
            },
        );
        Ok(())
    }
    pub fn get(&self, id: AssetId) -> Option<&AssetBytes> {
        self.assets.get(&id)
    }
    pub fn len(&self) -> usize {
        self.assets.len()
    }
    pub fn is_empty(&self) -> bool {
        self.assets.is_empty()
    }
}
impl Default for AssetStore {
    fn default() -> Self {
        Self::new(AssetStoreConfig::default())
    }
}
