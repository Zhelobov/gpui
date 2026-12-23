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
            for (case, regions, expected) in [
                ("single", vec![r(0, height / 2, 800, 16)], 80),
                ("block", vec![r(0, height / 4, 800, height / 2)], rows * 40),
                ("outside", vec![r(810, 0, 10, height)], 0),
                (
                    "two",
                    vec![r(0, 48, 800, 16), r(0, height - 64, 800, 16)],
                    160,
                ),
                ("column", vec![r(200, 0, 320, height)], rows * 32),
                ("whole", vec![r(0, 0, 800, height)], rows * 80),
                ("stripe", vec![r(0, 0, 400, height)], rows * 40),
            ] {
                if case == "stripe" {
                    for line in scene.monochrome_sprites.chunks_exact_mut(80) {
                        let before = line.to_vec();
                        for i in 0..40 {
                            line[2 * i] = before[i];
                            line[2 * i + 1] = before[40 + i];
                        }
                    }
                }
                let mut scratch = InstanceScratch::default();
                let mut times = Vec::new();
                let count = if rows > 100 { 20 } else { 80 };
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
