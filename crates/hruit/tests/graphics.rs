use hruit::graphics::*;

#[test]
fn rejects_invalid_mesh_indices() {
    let error = MeshBuilder::new()
        .vertex(1u8)
        .triangle(0, 1, 0)
        .build()
        .unwrap_err();
    assert!(matches!(error, GraphicsError::IndexOutOfBounds { .. }));
}

#[test]
fn asset_store_rejects_escape_paths_and_large_files() {
    let mut store = AssetStore::new(AssetStoreConfig { max_asset_bytes: 2 });
    assert_eq!(
        store.insert(AssetId(1), "../secret", vec![1]),
        Err(GraphicsError::InvalidAssetPath)
    );
    assert!(matches!(
        store.insert(AssetId(2), "ok.bin", vec![1, 2, 3]),
        Err(GraphicsError::AssetTooLarge { .. })
    ));
}

#[test]
fn queue_sorts_2d_layers_and_reports_stats() {
    let mut queue = RenderQueue::new();
    queue.sprite(None, Mat4::IDENTITY, Vec2::new(10.0, 10.0), Color::WHITE, 4);
    queue.mesh_2d(MaterialId(1), 3, 3, 1);
    let frame = queue.finish();
    assert!(matches!(
        frame.commands[0],
        DrawCommand::Mesh2d { layer: 1, .. }
    ));
    assert_eq!(frame.stats.draw_calls, 2);
    assert_eq!(frame.stats.triangles, 3);
}
