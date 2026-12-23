use gpui_renderer_metal::MetalRenderer;
fn layered_scene(width: u32, height: u32, layers: usize, overlap: bool, mips: u32) -> gpui::Scene {
    use gpui::{
        Bounds, ContentMask, EffectBinding, EffectFormat, EffectStep, EffectTarget, EffectTexture,
        ScaledPixels as P, point, size, test_effects,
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
fn main() {
    let style = std::env::args().nth(1).unwrap();
    let n: usize = std::env::args().nth(2).unwrap().parse().unwrap();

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

    let extent = gpui::size(gpui::DevicePixels(w as i32), gpui::DevicePixels(h as i32));
    let expected = if live || layers % 2 == 1 {
        [255, 255, 0, 255]
    } else {
        [0, 0, 255, 255]
    };
    objc2::rc::autoreleasepool(|_| {
        let mut r = MetalRenderer::new_headless(Default::default()).unwrap();
        let mut frames = Vec::new();
        for i in 0..n + 4 {
            let sample = r.exercise_effect_frame(&scene, extent);
            if n == 8 || i == n + 3 || std::env::var_os("ALL_PIXELS").is_some() {
                let image = r.read_headless_image().unwrap();
                assert_eq!(image.as_bytes().len(), w as usize * h as usize * 4);
                assert!(
                    image.as_bytes().chunks_exact(4).all(|p| p == expected),
                    "pixel mismatch {i} {:?}",
                    image.pixels()[0]
                );
            }
            if i >= 4 {
                frames.push(sample);
            }
        }
        let last = frames.last().unwrap();
        let max_memory = frames.iter().map(|x| x.2).max().unwrap();
        let mut timings = frames.iter().map(|x| x.3).collect::<Vec<_>>();
        timings.sort();
        println!(
            "effect {style} {n} {} {} {} {} {} {}",
            last.0,
            last.1,
            last.2,
            max_memory,
            timings[n / 2],
            timings[(n * 95).div_ceil(100) - 1]
        );
    });
}
