use gpui::{Bounds, ContentMask, DevicePixels, Quad, ScaledPixels, Scene, point, size};
use gpui_renderer_metal::MetalRenderer;
use std::time::Instant;

fn main() {
    let count = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let mut scene = Scene::default();
    let bounds = Bounds {
        origin: point(ScaledPixels(0.), ScaledPixels(0.)),
        size: size(ScaledPixels(64.), ScaledPixels(64.)),
    };
    scene.insert_primitive(Quad {
        bounds,
        content_mask: ContentMask { bounds },
        background: gpui::red().into(),
        ..Default::default()
    });
    scene.finish();
    let frame = size(DevicePixels(64), DevicePixels(64));
    let mut anchor = None;
    for i in 0..=count {
        objc2::rc::autoreleasepool(|_| {
            let start = Instant::now();
            let mut renderer = MetalRenderer::new_headless(Default::default()).unwrap();
            let init = start.elapsed();
            let image = renderer.render_scene_to_image(&scene, frame).unwrap();
            let all = start.elapsed();
            let bytes = image.into_bytes();
            assert_eq!(bytes.len(), 64 * 64 * 4);
            assert!(bytes.chunks_exact(4).all(|p| p == [0, 0, 255, 255]));
            println!("sample {} {} {}", i, init.as_nanos(), all.as_nanos());
            if i == 0 {
                anchor = Some(renderer);
            }
        });
    }
    drop(anchor);
}
