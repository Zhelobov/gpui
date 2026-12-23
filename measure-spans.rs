#[cfg(all(feature = "bench-support", not(target_family = "wasm")))]
impl WgpuHeadlessRenderer {
    pub fn exercise_spans(frames: usize) {
        use gpui::{
            AtlasKey, Bounds, ContentMask, Corners, DevicePixels, ImageId, PlatformAtlas,
            PolychromeSprite, RenderImageParams, ScaledPixels, Scene, point, size,
        };
        use std::{borrow::Cow, path::PathBuf};
        let mut renderer = Self::new().unwrap();
        let atlas = renderer.core.atlas.clone();
        let size_of_frame = size(DevicePixels(1000), DevicePixels(600));
        let root = PathBuf::from(std::env::var("OUT").unwrap());
        std::fs::create_dir_all(&root).unwrap();
        let partial = std::env::var_os("PARTIAL").is_some();
        let key = |i| {
            AtlasKey::Image(RenderImageParams {
                image_id: ImageId(i),
                frame_index: 0,
            })
        };
        let add = |i: usize, phase: usize| {
            let tile_size = size(DevicePixels(513), DevicePixels(6));
            let pixels = (0..513 * 6)
                .flat_map(|p| {
                    [
                        (i * 19 + phase * 47) as u8,
                        (p % 513) as u8,
                        (p / 513 * 35 + i * 2 + phase * 15) as u8,
                        255,
                    ]
                })
                .collect::<Vec<_>>();
            atlas
                .get_or_insert_with(key(i), &mut || {
                    Ok(Some((tile_size, Cow::Borrowed(pixels.as_slice()))))
                })
                .unwrap()
                .unwrap()
        };
        let mut tiles: Vec<_> = (0..100).map(|i| add(i, 0)).collect();
        let rect = |x: usize, y: usize, w: usize, h: usize| {
            Bounds::new(
                point(ScaledPixels(x as f32), ScaledPixels(y as f32)),
                size(ScaledPixels(w as f32), ScaledPixels(h as f32)),
            )
        };
        let mut scene = Scene::default();
        let mut reuse = 0;
        for frame in 0..frames {
            let cell = (frame * 37) % 100;
            let x = (cell % 10) * 100;
            let y = (cell / 10) * 60;
            if frame > 0 {
                atlas.remove(&key(cell));
                let next = add(cell, frame);
                reuse += usize::from(next.texture_id == tiles[cell].texture_id);
                tiles[cell] = next;
            }
            scene.clear();
            for (i, &tile) in tiles.iter().enumerate() {
                let bounds = rect(i % 10 * 100 + 2, i / 10 * 60 + 2, 96, 56);
                let content_mask = ContentMask {
                    bounds: rect(i % 10 * 100 + 4, i / 10 * 60 + 4, 92, 52),
                };
                scene.insert_primitive(PolychromeSprite {
                    order: 0,
                    corner_curve: Default::default(),
                    pad: 0,
                    tile,
                    grayscale: false.into(),
                    opacity: 0.87,
                    bounds,
                    content_mask,
                    corner_radii: Corners::all(ScaledPixels(9.)),
                });
            }
            scene.finish();
            let damage = (partial && frame > 0).then(|| {
                Bounds::new(
                    point(DevicePixels(x as i32), DevicePixels(y as i32)),
                    size(DevicePixels(100), DevicePixels(60)),
                )
            });
            renderer
                .render_scene_damaged(&scene, size_of_frame, damage)
                .unwrap();
            let bytes = renderer.read_image().unwrap().into_bytes();
            assert_eq!(bytes.len(), 1000 * 600 * 4);
            assert!(bytes.chunks_exact(4).any(|p| p != &bytes[..4]));
            std::fs::write(root.join(format!("{frame}.bgra")), bytes).unwrap();
        }
        println!("rendered {frames} frames, recycled {reuse} texture IDs");
        assert!(reuse > 0);
    }
}
