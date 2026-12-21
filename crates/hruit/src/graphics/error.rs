use std::fmt;

pub type Result<T> = std::result::Result<T, GraphicsError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphicsError {
    InvalidInput(&'static str),
    MeshTooLarge { vertices: usize, indices: usize },
    IndexOutOfBounds { index: u32, vertex_count: usize },
    AssetTooLarge { size: usize, max: usize },
    InvalidAssetPath,
}

impl fmt::Display for GraphicsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(msg) => write!(f, "invalid graphics input: {msg}"),
            Self::MeshTooLarge { vertices, indices } => write!(
                f,
                "mesh is too large ({vertices} vertices, {indices} indices)"
            ),
            Self::IndexOutOfBounds {
                index,
                vertex_count,
            } => write!(f, "index {index} exceeds {vertex_count} vertices"),
            Self::AssetTooLarge { size, max } => {
                write!(f, "asset is {size} bytes, maximum is {max}")
            }
            Self::InvalidAssetPath => {
                write!(f, "asset path must be relative and cannot escape its root")
            }
        }
    }
}

impl std::error::Error for GraphicsError {}
