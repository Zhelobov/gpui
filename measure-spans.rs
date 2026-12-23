#[cfg(all(feature = "bench-support", not(target_family = "wasm")))]
impl WgpuHeadlessRenderer {
    pub fn exercise_spans(frames: usize) {
        use gpui::{
            AtlasKey, Bounds, ContentMask, DevicePixels as D, MonochromeSprite, PlatformAtlas,
            RenderSvgParams, ScaledPixels as P, Scene, point, size,
        };
        use std::{mem::size_of, time::Instant};
        let check = std::env::var_os("ALL_PIXELS").is_some();
        let style = std::env::args().nth(3).unwrap();
        let mut renderer = Self::new().unwrap();
        let extent = size(D(960), D(1024));
        let info = renderer.context.adapter.get_info();
        println!("adapter {} {:?}", info.name, info.device_type);
        let dim = size(D(4), D(6));
        let mask = ContentMask {
            bounds: Bounds::new(point(P(0.), P(0.)), size(P(960.), P(1024.))),
        };
        let tile = renderer
            .core
            .atlas
            .get_or_insert_with(
                AtlasKey::Svg(RenderSvgParams {
                    path: "mark".into(),
                    size: dim,
                }),
                &mut || Ok(Some((dim, vec![255u8; 24].into()))),
            )
            .unwrap()
            .unwrap();
        let mut scene = Scene::default();
        for row in 0..128 {
            for column in 0..160 {
                scene.monochrome_sprites.push(MonochromeSprite {
                    order: row,
                    animation: Default::default(),
                    tile,
                    content_mask: mask,
                    color: gpui::green(),
                    bounds: Bounds::new(
                        point(P((column * 6 + 1) as f32), P((row * 8 + 1) as f32)),
                        size(P(4.), P(6.)),
                    ),
                    transformation: gpui::TransformationMatrix::unit(),
                });
            }
        }
        let rect = |w, h| Some(Bounds::new(point(D(0), D(0)), size(D(w), D(h))));
        let wide = rect(480, 1024);
        let capacity = |renderer: &Self| {
            let x = &renderer.core.instance_scratch.monochrome_sprites;
            x.items.capacity() * size_of::<MonochromeSprite>()
                + x.blocks.capacity() * size_of::<InstanceBlock>()
        };
        renderer.render_scene_damaged(&scene, extent, None).unwrap();
        let green = renderer.read_image().unwrap();
        scene.monochrome_sprites[0].color = gpui::red();
        renderer.render_scene_damaged(&scene, extent, None).unwrap();
        let red = renderer.read_image().unwrap();
        assert!(red != green);
        let mut samples = Vec::new();
        let mut initial = 0;
        let mut prior = 0;
        for i in 0..frames + 4 {
            let region = if i < 4 {
                wide
            } else {
                match style.as_str() {
                    "full" => None,
                    "line" => rect(960, 8),
                    "small" => rect(48, 64),
                    "wide" => wide,
                    "burst" if (i - 4) % 32 == 31 => wide,
                    "burst" => rect(960, 8),
                    _ => unreachable!(),
                }
            };
            scene.monochrome_sprites[0].color = if i % 2 == 0 {
                gpui::red()
            } else {
                gpui::green()
            };
            let start = Instant::now();
            renderer
                .render_scene_damaged(&scene, extent, region)
                .unwrap();
            renderer
                .core
                .resources
                .device
                .poll(wgpu::PollType::wait_indefinitely())
                .unwrap();
            let elapsed = start.elapsed().as_nanos();
            if i >= 4 {
                samples.push(elapsed);
            }
            if i == 3 {
                initial = capacity(&renderer);
                assert!(initial > 1024 * 1024);
            }
            if i == 66 {
                prior = capacity(&renderer);
            }
            if (i >= 4 && check) || i == frames + 3 {
                let actual = renderer.read_image().unwrap();
                let reference = if i % 2 == 0 { &red } else { &green };
                assert!(&actual == reference, "frame {i}");
            }
        }
        samples.sort_unstable();
        println!(
            "retained {style} {frames} {initial} {prior} {} {} {} {}",
            capacity(&renderer),
            renderer.core.instance_data_capacity,
            samples[frames / 2],
            samples[(frames * 95).div_ceil(100) - 1]
        );
    }
}
