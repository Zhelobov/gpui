#[cfg(all(feature = "bench-support", not(target_family = "wasm")))]
impl WgpuHeadlessRenderer {
    pub fn exercise_spans(samples: usize) {
        use gpui::{
            AtlasTextureId, AtlasTextureKind, AtlasTile, Bounds, ContentMask, DevicePixels,
            MonochromeSprite, ScaledPixels, Scene, TileId, TransformationMatrix, point, size,
        };
        use std::{hint::black_box, mem::size_of, time::Instant};
        for rows in [32usize, 192] {
            let mut scene = Scene::default();
            let rect = |x: usize, y: usize, w: usize, h: usize| {
                Bounds::new(
                    point(ScaledPixels(x as f32), ScaledPixels(y as f32)),
                    size(ScaledPixels(w as f32), ScaledPixels(h as f32)),
                )
            };
            let mask = ContentMask {
                bounds: rect(0, 0, 800, rows * 16),
            };
            for row in 0..rows {
                for col in 0..80 {
                    scene.monochrome_sprites.push(MonochromeSprite {
                        order: row as u32,
                        animation: gpui::SpriteAnimationId::NONE,
                        tile: AtlasTile {
                            texture_id: AtlasTextureId {
                                index: 0,
                                kind: AtlasTextureKind::Monochrome,
                            },
                            tile_id: TileId(col as u32),
                            padding: 0,
                            bounds: Bounds::new(
                                point(DevicePixels(0), DevicePixels(0)),
                                size(DevicePixels(8), DevicePixels(14)),
                            ),
                        },
                        bounds: rect(col * 10 + 1, row * 16 + 1, 8, 14),
                        content_mask: mask,
                        color: gpui::rgb(0x244218).into(),
                        transformation: TransformationMatrix::unit(),
                    });
                }
            }
            let height = rows as u32 * 16;
            let r = |x, y, w, h| DamageRect::from_scissor((x, y, w, h));
            for (style, warp) in [("plain", 0), ("shift", 1), ("mixed", 2), ("rotated", 3)] {
                for (i, s) in scene.monochrome_sprites.iter_mut().enumerate() {
                    let dx = ((i % 7) as f32 - 3.) * 0.375;
                    let shift = point(ScaledPixels(dx), ScaledPixels(2.75));
                    s.transformation = match warp {
                        1 => TransformationMatrix::unit().translate(shift),
                        2 if i % 7 == 0 => TransformationMatrix::unit()
                            .translate(shift)
                            .scale(size(1.05, 0.95)),
                        3 => TransformationMatrix::unit()
                            .translate(shift)
                            .rotate(gpui::Radians(0.018)),
                        _ => TransformationMatrix::unit(),
                    };
                }
                for nregions in [1u32, 2, 4, 8] {
                    let regions = (0..nregions)
                        .map(|k| r(k * 48, k * height / nregions + 16, 360, 24))
                        .collect::<Vec<_>>();
                    let case = format!("{style}-{nregions}");
                    let expected_items = scene
                        .monochrome_sprites
                        .iter()
                        .filter(|s| {
                            regions.iter().any(|r| {
                                r.intersects_clipped(
                                    s.transformation.transform_bounds(s.bounds),
                                    &s.content_mask,
                                )
                            })
                        })
                        .collect::<Vec<_>>();
                    let expected = expected_items.len();
                    let mut scratch = InstanceScratch::default();
                    scratch.prepare(&scene, &regions);
                    let actual = scratch.slices(&scene).monochrome_sprites;
                    assert_eq!(actual.len(), expected);
                    assert!(
                        actual
                            .iter()
                            .zip(&expected_items)
                            .all(|(a, b)| a.bounds == b.bounds
                                && a.tile.tile_id == b.tile.tile_id
                                && a.transformation == b.transformation)
                    );
                    let mut times = Vec::new();
                    let count = if rows > 100 { 6 } else { 24 };
                    for n in 0..samples + 3 {
                        let start = Instant::now();
                        let mut len = 0;
                        for _ in 0..count {
                            scratch.prepare(black_box(&scene), black_box(regions.as_slice()));
                            let slices = scratch.slices(&scene);
                            let span = black_box(slices.monochrome_sprites);
                            len = 0;
                            for row in 0..rows {
                                let range = scratch
                                    .monochrome_sprites
                                    .compact_range(row * 80..row * 80 + 80);
                                len += black_box(&span[range]).len();
                            }
                            assert_eq!(span.len(), len);
                        }
                        let us = start.elapsed().as_secs_f64() * 1e6 / count as f64;
                        assert_eq!(len, expected);
                        if n >= 3 {
                            times.push(us)
                        }
                    }
                    times.sort_by(f64::total_cmp);
                    let storage = &scratch.monochrome_sprites;
                    let bytes = storage.items.capacity() * size_of::<MonochromeSprite>()
                        + storage.blocks.capacity() * size_of::<InstanceBlock>();
                    println!(
                        "SPAN {rows} {case} {samples} {expected} {bytes} {:.5} {:.5}",
                        times[samples / 2],
                        times[(samples * 95).div_ceil(100) - 1]
                    );
                }
            }
        }
    }
}
