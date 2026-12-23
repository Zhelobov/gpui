use gpui::{Bounds, ContentMask, DevicePixels, Quad, ScaledPixels as P, Scene, point, size};
use gpui_renderer_metal::MetalRenderer;
use std::rc::Rc;
fn draw(
    r: &mut MetalRenderer,
    w: u32,
    h: u32,
    reader: bool,
    pixels: bool,
) -> (usize, u64, u64, u64) {
    let mut scene = Scene::default();
    let bounds = Bounds::new(point(P(0.), P(0.)), size(P(w as f32), P(h as f32)));
    let mask = ContentMask { bounds };
    scene.insert_primitive(Quad {
        bounds,
        content_mask: mask,
        background: gpui::red().into(),
        ..Default::default()
    });
    if reader {
        let inversion = gpui::test_effects::inversion([64., 64., 448., 160.], [w, h]);
        scene.insert_primitive(gpui::PaintCustom::backdrop_effect(Rc::new(inversion), mask));
    }
    scene.finish();
    let extent = size(DevicePixels(w as i32), DevicePixels(h as i32));
    let out = r.exercise_effect_frame(&scene, extent);
    if pixels {
        let image = r.read_headless_image().unwrap();
        assert_eq!(image.as_bytes().len(), w as usize * h as usize * 4);
        for (i, p) in image.as_bytes().chunks_exact(4).enumerate() {
            let x = i as u32 % w;
            let y = i as u32 / w;
            let expected = if reader && (64..512).contains(&x) && (64..224).contains(&y) {
                [255, 255, 0, 255]
            } else {
                [0, 0, 255, 255]
            };
            assert_eq!(p, expected, "wrong color at {x},{y}");
        }
    }
    out
}
fn main() {
    let mode = std::env::args().nth(1).unwrap();
    let n: usize = std::env::args().nth(2).unwrap().parse().unwrap();
    let pixels = n == 8 || std::env::var_os("ALL_PIXELS").is_some();
    objc2::rc::autoreleasepool(|_| {
        let mut r = MetalRenderer::new_headless(Default::default()).unwrap();
        let mut frames = Vec::new();
        for i in 0..n + 4 {
            let active = match mode.as_str() {
                "plain" => false,
                "close" => i < n + 3,
                "gone" => i < n + 2,
                "toggle" => i % 2 == 0,
                "third" => i % 3 == 0,
                "fourth" => i % 4 == 0,
                "cycle" | "resize" | "alternate" | "steady" => true,
                _ => unreachable!(),
            };
            let w = if mode == "resize" {
                1920 + i as u32 * 8
            } else if mode == "cycle" {
                1920 + (i % 3) as u32 * 8
            } else if mode == "alternate" {
                1920 + (i % 2) as u32 * 8
            } else {
                1920
            };
            let sample = draw(&mut r, w, 1080, active, pixels);
            if i >= 4 {
                frames.push(sample);
            }
        }
        let last = frames.last().unwrap();
        let max_memory = frames.iter().map(|x| x.2).max().unwrap();
        let mut timings = frames.iter().map(|x| x.3).collect::<Vec<_>>();
        timings.sort();
        println!(
            "effect {mode} {n} {} {} {} {} {} {} {}",
            r.new_copy_count(),
            last.0,
            last.1,
            last.2,
            max_memory,
            timings[n / 2],
            timings[(n * 95).div_ceil(100) - 1]
        );
    });
}
