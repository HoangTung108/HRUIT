use std::{
    any::{Any, TypeId},
    collections::HashMap,
    path::{Component, Path, PathBuf},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ResourceId(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceKind {
    Binary,
    Mesh,
    Texture,
    Material,
    Scene,
    Fbx,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceEntry {
    pub id: ResourceId,
    pub path: PathBuf,
    pub kind: ResourceKind,
    pub bytes: Vec<u8>,
}
#[derive(Clone, Copy, Debug)]
pub struct ResourceRegistryConfig {
    pub max_resource_bytes: usize,
}
impl Default for ResourceRegistryConfig {
    fn default() -> Self {
        Self {
            max_resource_bytes: 128 * 1024 * 1024,
        }
    }
}
#[derive(Debug)]
pub enum ResourceError {
    InvalidPath,
    TooLarge { size: usize, max: usize },
    Io(std::io::Error),
}
impl From<std::io::Error> for ResourceError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}
pub struct ResourceRegistry {
    config: ResourceRegistryConfig,
    next_id: u64,
    entries: HashMap<ResourceId, ResourceEntry>,
}
impl ResourceRegistry {
    pub fn new(config: ResourceRegistryConfig) -> Self {
        Self {
            config,
            next_id: 1,
            entries: HashMap::new(),
        }
    }
    pub fn insert(
        &mut self,
        path: impl AsRef<Path>,
        kind: ResourceKind,
        bytes: Vec<u8>,
    ) -> Result<ResourceId, ResourceError> {
        let path = path.as_ref();
        if path.is_absolute()
            || path
                .components()
                .any(|part| matches!(part, Component::ParentDir | Component::Prefix(_)))
        {
            return Err(ResourceError::InvalidPath);
        }
        if bytes.len() > self.config.max_resource_bytes {
            return Err(ResourceError::TooLarge {
                size: bytes.len(),
                max: self.config.max_resource_bytes,
            });
        }
        let id = ResourceId(self.next_id);
        self.next_id = self.next_id.saturating_add(1);
        self.entries.insert(
            id,
            ResourceEntry {
                id,
                path: path.to_owned(),
                kind,
                bytes,
            },
        );
        Ok(id)
    }
    pub fn load_file(
        &mut self,
        root: impl AsRef<Path>,
        relative: impl AsRef<Path>,
        kind: ResourceKind,
    ) -> Result<ResourceId, ResourceError> {
        let relative = relative.as_ref();
        if relative.is_absolute()
            || relative
                .components()
                .any(|part| matches!(part, Component::ParentDir | Component::Prefix(_)))
        {
            return Err(ResourceError::InvalidPath);
        }
        let bytes = std::fs::read(root.as_ref().join(relative))?;
        self.insert(relative, kind, bytes)
    }
    pub fn get(&self, id: ResourceId) -> Option<&ResourceEntry> {
        self.entries.get(&id)
    }
    pub fn contains(&self, id: ResourceId) -> bool { self.entries.contains_key(&id) }
    pub fn find_path(&self, path: impl AsRef<Path>) -> Option<&ResourceEntry> { self.entries.values().find(|entry| entry.path == path.as_ref()) }
    pub fn find_kind(&self, kind: ResourceKind) -> impl Iterator<Item = &ResourceEntry> { self.entries.values().filter(move |entry| entry.kind == kind) }
    pub fn remove(&mut self, id: ResourceId) -> Option<ResourceEntry> { self.entries.remove(&id) }
    pub fn clear(&mut self) { self.entries.clear(); }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
}
impl Default for ResourceRegistry {
    fn default() -> Self {
        Self::new(ResourceRegistryConfig::default())
    }
}
#[derive(Default)]
pub struct Resources {
    values: HashMap<TypeId, Box<dyn Any + Send + Sync>>,
}
impl Resources {
    pub fn insert<T: Any + Send + Sync>(&mut self, value: T) {
        self.values.insert(TypeId::of::<T>(), Box::new(value));
    }
    pub fn get<T: Any + Send + Sync>(&self) -> Option<&T> {
        self.values
            .get(&TypeId::of::<T>())
            .and_then(|value| value.downcast_ref())
    }
    pub fn get_mut<T: Any + Send + Sync>(&mut self) -> Option<&mut T> {
        self.values
            .get_mut(&TypeId::of::<T>())
            .and_then(|value| value.downcast_mut())
    }
    pub fn remove<T: Any + Send + Sync>(&mut self) -> Option<T> {
        self.values
            .remove(&TypeId::of::<T>())
            .and_then(|value| value.downcast().ok())
            .map(|value| *value)
    }
}
