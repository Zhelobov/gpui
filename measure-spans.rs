#[cfg(all(feature = "bench-support", not(target_family = "wasm")))]
impl WgpuHeadlessRenderer {
    pub fn exercise_spans(samples: usize) {
        use gpui::{
            AtlasKey, Bounds, ContentMask, Corners, DevicePixels, ImageId, MonochromeSprite,
            PlatformAtlas, PolychromeSprite, RenderImageParams, RenderSvgParams, ScaledPixels,
            Scene, TransformationMatrix, point, size,
        };
        use std::{borrow::Cow, hint::black_box, time::Instant};
        let mut renderer = Self::new().unwrap();
        let core = &mut renderer.core;
        let atlas = core.atlas.clone();
        let tile_size = size(DevicePixels(8), DevicePixels(14));
        let glyph = atlas
            .get_or_insert_with(
                AtlasKey::Svg(RenderSvgParams {
                    path: "test/letter".into(),
                    size: tile_size,
                }),
                &mut || Ok(Some((tile_size, Cow::Owned(vec![176; 8 * 14])))),
            )
            .unwrap()
            .unwrap();
        let image_size = size(DevicePixels(513), DevicePixels(2));
        let tiles: Vec<_> = (0..100)
            .map(|id| {
                atlas
                    .get_or_insert_with(
                        AtlasKey::Image(RenderImageParams {
                            image_id: ImageId(id),
                            frame_index: 0,
                        }),
                        &mut || Ok(Some((image_size, Cow::Owned(vec![193; 513 * 2 * 4])))),
                    )
                    .unwrap()
                    .unwrap()
            })
            .collect();
        atlas.before_frame();
        core.resources.queue.submit([]);
        core.resources
            .device
            .poll(wgpu::PollType::wait_indefinitely())
            .unwrap();
        let rect = |x: usize, y: usize, w: usize, h: usize| {
            Bounds::new(
                point(ScaledPixels(x as f32), ScaledPixels(y as f32)),
                size(ScaledPixels(w as f32), ScaledPixels(h as f32)),
            )
        };
        let mask = ContentMask {
            bounds: rect(0, 0, 1800, 1024),
        };
        let mut grid = Scene::default();
        for (i, tile) in tiles.into_iter().enumerate() {
            grid.insert_primitive(PolychromeSprite {
                order: 0,
                corner_curve: Default::default(),
                pad: 0,
                tile,
                grayscale: false.into(),
                opacity: 1.,
                bounds: rect(i % 10 * 180 + 4, i / 10 * 100 + 2, 170, 96),
                content_mask: mask,
                corner_radii: Corners::default(),
            });
        }
        grid.finish();
        let mut text = Scene::default();
        for row in 0..64 {
            text.push_layer();
            for col in 0..80 {
                text.insert_primitive(MonochromeSprite {
                    order: 0,
                    animation: gpui::SpriteAnimationId::NONE,
                    bounds: rect(col * 10 + 1, row * 16 + 1, 8, 14),
                    content_mask: mask,
                    color: gpui::rgb(0x244218).into(),
                    transformation: TransformationMatrix::unit(),
                    tile: glyph,
                });
            }
            text.pop_layer();
        }
        text.finish();
        for (name, scene) in [("text", &text), ("grid", &grid)] {
            let first = if name == "text" {
                (0, 0, 801, 16)
            } else {
                (0, 0, 180, 100)
            };
            let last = if name == "text" {
                (0, 1008, 801, 16)
            } else {
                (1620, 900, 180, 100)
            };
            for style in ["full", "none", "one", "alternate", "warm", "cold"] {
                let mut scratch = [InstanceScratch::default(), InstanceScratch::default()];
                for i in 0..2 {
                    let rect = if style == "none" {
                        (1810, 0, 10, 10)
                    } else if style == "alternate" && i == 1 {
                        last
                    } else {
                        first
                    };
                    if style != "full" {
                        scratch[i].prepare(scene, &[DamageRect::from_scissor(rect)])
                    }
                }
                let loops = if style == "cold" { 12 } else { 320 };
                core.resources.atlas_texture_bind_groups.clear();
                if style == "warm" {
                    assert!(!core.instance_scratch.active);
                    core.prepare_texture_bind_groups(scene);
                }
                let mut times = vec![];
                for n in 0..samples + 3 {
                    let start = Instant::now();
                    for i in 0..loops {
                        if style == "cold" {
                            core.resources.atlas_texture_bind_groups.clear();
                        }
                        std::mem::swap(&mut core.instance_scratch, &mut scratch[i % 2]);
                        core.prepare_texture_bind_groups(black_box(scene));
                        std::mem::swap(&mut core.instance_scratch, &mut scratch[i % 2]);
                        black_box(&core.resources.atlas_texture_bind_groups);
                    }
                    let us = start.elapsed().as_secs_f64() * 1e6 / loops as f64;
                    if n >= 3 {
                        times.push(us)
                    }
                }
                times.sort_by(f64::total_cmp);
                let count = core.resources.atlas_texture_bind_groups.len();
                let visible = if style == "full" {
                    scene.len()
                } else {
                    let s = scratch[0].slices(scene);
                    s.monochrome_sprites.len() + s.polychrome_sprites.len()
                };
                println!(
                    "BIND {name} {style} {samples} {visible} {count} {:.5} {:.5}",
                    times[samples / 2],
                    times[(samples * 95).div_ceil(100) - 1]
                );
            }
        }
    }
}
