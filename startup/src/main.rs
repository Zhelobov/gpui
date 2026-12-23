use gpui::{Bounds, ContentMask, DevicePixels, Quad, ScaledPixels as P, Scene, point, size};
use gpui_renderer_metal::MetalRenderer;
use std::time::Instant;

fn cards(count: usize, blue: bool) -> Scene {
    let mut scene = Scene::default();
    let bounds = Bounds::new(point(P(0.), P(0.)), size(P(64.), P(64.)));
    for i in 0..count {
        let color = if blue { gpui::blue() } else { gpui::red() };
        let rect = if count == 1 {
            bounds
        } else {
            let col = (i % 32) as f32;
            let row = ((i / 32) % 32) as f32;
            Bounds::new(point(P(col * 2.), P(row * 2.)), size(P(2.), P(2.)))
        };
        scene.insert_primitive(Quad {
            bounds: rect,
            content_mask: ContentMask { bounds },
            background: color.into(),
            ..Default::default()
        });
    }
    scene.finish();
    scene
}

fn path_scene(count: usize, blue: bool) -> Scene {
    let mut scene = Scene::default();
    for i in 0..count {
        let w = if count == 1 { 16. } else { 8. };
        let x = gpui::px((i % 8) as f32 * w);
        let y = gpui::px(((i / 8) % 8) as f32 * w);
        let bounds = Bounds::new(point(x, y), size(gpui::px(w), gpui::px(w)));
        let mut path = gpui::PathBuilder::fill();
        path.add_polygon(
            &[bounds.origin, bounds.top_right(), bounds.bottom_left()],
            true,
        );
        let color = if blue { gpui::blue() } else { gpui::red() };
        scene.insert_primitive(gpui::PaintedPath::new(
            path.build().unwrap(),
            1.,
            ContentMask { bounds },
            color.into(),
        ));
    }
    scene.finish();
    assert_eq!(scene.paths.len(), count);
    scene
}

fn main() {
    let mode = std::env::args().nth(1).unwrap();
    let count = std::env::args().nth(2).unwrap().parse::<usize>().unwrap();
    let n = std::env::args().nth(3).unwrap().parse::<usize>().unwrap();
    let mut r = MetalRenderer::new_headless(Default::default()).unwrap();
    let frame = size(DevicePixels(64), DevicePixels(64));
    let targets: Vec<_> = (0..count)
        .map(|_| r.new_scene_texture(frame).unwrap())
        .collect();
    let small = [cards(1, false), cards(1, true)];
    let big = [cards(1024, false), cards(1024, true)];
    let icon = [path_scene(1, false), path_scene(1, true)];
    let many = [path_scene(32, false), path_scene(32, true)];
    let main = cards(16, false);
    r.render_scene_to_image(&main, frame).unwrap();
    for index in 0..n + 3 {
        objc2::rc::autoreleasepool(|_| {
            let before = r.pending_bytes();
            let start = Instant::now();
            for (i, t) in targets.iter().enumerate() {
                let large = match mode.as_str() {
                    "tiny" | "vector" | "icon" => false,
                    "mixed" => i == 0,
                    "alternating" => i == index % count,
                    "all" => true,
                    _ => unreachable!(),
                };
                let tile = if large {
                    &big
                } else {
                    match mode.as_str() {
                        "icon" | "alternating" | "mixed" => &icon,
                        "vector" => &many,
                        _ => &small,
                    }
                };
                r.encode_offscreen(&tile[(index + i) % 2], t).unwrap();
            }
            let pending = r.pending_bytes();
            let encoded = start.elapsed().as_nanos();
            let image = r.render_scene_to_image(&main, frame).unwrap();
            let elapsed = start.elapsed().as_nanos();
            let (buffers, length, used) = r.retained_lengths();
            let after = r.pending_bytes();
            assert_eq!(image.as_bytes().len(), 64 * 64 * 4);
            if index >= 3 {
                println!(
                    "passes {mode} {count} {buffers} {length} {used} {before} {pending} {after} {encoded} {elapsed}"
                );
            }
        });
    }
    r.render_scene_to_image(&main, frame).unwrap();
    assert_eq!(r.retained_lengths(), (0, 0, 0));
}
