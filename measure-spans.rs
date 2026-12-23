#[cfg(all(feature = "bench-support", not(target_family = "wasm")))]
impl WgpuHeadlessRenderer {
    pub fn exercise_spans(frames: usize) {
        use gpui::{DevicePixels as D, size};
        use std::time::Instant;
        fn layered_scene(
            width: u32,
            height: u32,
            layers: usize,
            overlap: bool,
            mips: u32,
        ) -> gpui::Scene {
            use gpui::{
                Bounds, ContentMask, EffectBinding, EffectFormat, EffectStep, EffectTarget,
                EffectTexture, ScaledPixels as P, point, size, test_effects,
            };
            let size_px = [width, height];
            let area = [0., 0., width as f32, height as f32];
            let bounds = Bounds::new(point(P(0.), P(0.)), size(P(width as f32), P(height as f32)));
            let mask = ContentMask { bounds };
            let mut scene = gpui::Scene::default();
            scene.insert_primitive(gpui::Quad {
                bounds,
                content_mask: mask,
                background: gpui::red().into(),
                ..Default::default()
            });
            let mut effect = test_effects::inversion(area, size_px);
            let read = effect.steps.pop().unwrap();
            let write = test_effects::image_over(test_effects::green_image(), area, size_px)
                .steps
                .pop()
                .unwrap();
            let mut pending = Vec::new();
            for index in 0..layers {
                let mut step = read.clone();
                let EffectStep::Draw { target, area, .. } = &mut step else {
                    unreachable!()
                };
                *target = EffectTarget::Texture { index, mip: 0 };
                *area = None;
                effect.textures.push(EffectTexture {
                    size: size_px,
                    format: EffectFormat::Rgba8Unorm,
                    mip_levels: mips,
                });
                effect.steps.push(step);
                let mut step = write.clone();
                let EffectStep::Draw { bindings, .. } = &mut step else {
                    unreachable!()
                };
                bindings[1] = if index % 2 == 0 {
                    EffectBinding::Texture(index)
                } else {
                    EffectBinding::TextureMip(index, 0)
                };
                if overlap {
                    pending.push(step);
                } else {
                    effect.steps.push(step);
                }
            }
            effect.steps.extend(pending);
            scene.insert_primitive(gpui::PaintCustom::backdrop_effect(
                std::rc::Rc::new(effect),
                mask,
            ));
            scene.finish();
            scene
        }
        let style = std::env::args().nth(3).unwrap();
        let (w, h, layers, live, mips) = match style.as_str() {
            "panel" => (640, 480, 3, false, 1),
            "large" => (1280, 720, 3, false, 1),
            "layers" => (640, 480, 8, false, 1),
            "single" => (640, 480, 1, false, 1),
            "overlap" => (640, 480, 3, true, 1),
            "mips" => (640, 480, 3, false, 2),
            _ => unreachable!(),
        };
        let scene = layered_scene(w, h, layers, live, mips);
        let mut r = Self::new().unwrap();
        let extent = size(D(w as i32), D(h as i32));
        let info = r.context.adapter.get_info();
        println!("adapter {} {:?}", info.name, info.device_type);
        let mut timings = Vec::new();
        for n in 0..frames + 4 {
            let start = Instant::now();
            r.render_scene_damaged(&scene, extent, None).unwrap();
            r.core
                .resources
                .device
                .poll(wgpu::PollType::wait_indefinitely())
                .unwrap();
            let elapsed = start.elapsed().as_nanos();
            if n >= 4 {
                timings.push(elapsed);
            }
            if n == frames + 3 || std::env::var_os("ALL_PIXELS").is_some() {
                let image = r.read_image().unwrap();
                let expected = if live || layers % 2 == 1 {
                    [255, 255, 0, 255]
                } else {
                    [0, 0, 255, 255]
                };
                assert!(
                    image.pixels().iter().all(|p| *p == expected),
                    "pixel mismatch {n} {:?}",
                    image.pixels()[0]
                );
            }
        }
        let count = r.core.effects.pool.len();
        let bytes = r
            .core
            .effects
            .pool
            .iter()
            .map(|t| texture_bytes(t.description))
            .sum::<u64>();
        timings.sort_unstable();
        println!(
            "targets {style} {frames} {count} {bytes} {} {}",
            timings[frames / 2],
            timings[(frames * 95).div_ceil(100) - 1]
        );
    }
}
