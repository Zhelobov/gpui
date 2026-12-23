use gpui::{
    Bounds, ContentMask, DevicePixels, Hsla, PlatformHeadlessRenderer, Quad, ScaledPixels as P,
    Scene, linear_color_stop, linear_gradient, point, size,
};
use gpui_renderer_wgpu::WgpuHeadlessRenderer as Renderer;
use std::time::Instant;

fn main() {
    let mode = std::env::args().nth(1).unwrap();
    let mut scene = Scene::default();
    let sz = size(DevicePixels(384), DevicePixels(256));
    let rect = |x, y, w, h| Bounds::new(point(P(x), P(y)), size(P(w), P(h)));
    let content_mask = ContentMask {
        bounds: rect(0., 0., 384., 256.),
    };
    let mut background = Quad {
        bounds: content_mask.bounds,
        content_mask,
        background: gpui::white().into(),
        ..Default::default()
    };
    if mode != "blend" {
        scene.insert_primitive(background.clone());
        if mode != "solid" {
            background.bounds = rect(10.5, 8.5, 362., 42.);
            background.background = linear_gradient(
                45.,
                linear_color_stop(gpui::blue(), 0.),
                linear_color_stop(gpui::red(), 1.),
            );
            scene.insert_primitive(background);
        }
    }
    for i in 0..8 {
        let color = Hsla {
            h: i as f32 / 8.,
            s: 0.73,
            l: 0.4,
            a: 0.48,
        };
        scene.insert_primitive(Quad {
            bounds: rect(14.5, 42.5 + i as f32 * 24., 352., 28.),
            content_mask,
            background: color.into(),
            ..Default::default()
        });
    }
    scene.finish();
    let start = Instant::now();
    let mut a = Renderer::new().unwrap();
    let image = a.render_scene_to_image(&scene, sz).unwrap();
    let first = start.elapsed();
    let n = a.bench_pipelines();
    let start = Instant::now();
    let mut b = Renderer::new().unwrap();
    if mode != "same" {
        b.bench_alpha(true);
    }
    let overlay = b.render_scene_to_image(&scene, sz).unwrap();
    let second = start.elapsed();
    let m = b.bench_pipelines();
    assert_eq!(a.bench_pipelines(), m);
    assert_eq!(
        b.render_scene_to_image(&scene, sz).unwrap().pixels(),
        overlay.pixels()
    );
    if mode == "same" {
        assert_eq!(image.pixels(), overlay.pixels());
    }
    assert_eq!(
        a.render_scene_to_image(&scene, sz).unwrap().pixels(),
        image.pixels()
    );
    b.bench_alpha(false);
    assert_eq!(
        b.render_scene_to_image(&scene, sz).unwrap().pixels(),
        image.pixels()
    );
    assert_eq!(b.bench_pipelines(), m);
    if let Some(dir) = std::env::var_os("PIXELS") {
        let path = std::path::Path::new(&dir);
        std::fs::write(path.join(format!("{mode}-opaque.bgra")), image.into_bytes()).unwrap();
        std::fs::write(
            path.join(format!("{mode}-second.bgra")),
            overlay.into_bytes(),
        )
        .unwrap();
    }
    println!(
        "alpha {} {} {} {} {}",
        mode,
        first.as_nanos(),
        second.as_nanos(),
        n,
        m
    );
}
