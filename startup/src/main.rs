use gpui::{
    AtlasKey, Bounds, ContentMask, DevicePixels, PlatformAtlas, Quad, ScaledPixels as P, Scene,
    point, size,
};
use gpui_renderer_metal::MetalRenderer;
use std::time::Instant;

fn cards(r: &MetalRenderer, mode: &str) -> Scene {
    let mut scene = Scene::default();
    let rect = |x, y, w, h| Bounds::new(point(P(x), P(y)), size(P(w), P(h)));
    let bounds = rect(0., 0., 512., 512.);
    let mask = ContentMask { bounds };
    if mode != "empty" {
        scene.insert_primitive(Quad {
            bounds,
            content_mask: mask,
            background: gpui::red().into(),
            ..Default::default()
        });
    }
    if mode == "mixed" {
        let dim = size(DevicePixels(8), DevicePixels(8));
        let tile = |key, channels: usize| {
            r.sprite_atlas()
                .get_or_insert_with(key, &mut || {
                    Ok(Some((
                        dim,
                        std::borrow::Cow::Owned(vec![255u8; 64 * channels]),
                    )))
                })
                .unwrap()
                .unwrap()
        };
        let mono = tile(
            AtlasKey::Svg(gpui::RenderSvgParams {
                path: "mark".into(),
                size: dim,
            }),
            1,
        );
        let poly = tile(
            AtlasKey::Image(gpui::RenderImageParams {
                image_id: gpui::ImageId(22),
                frame_index: 0,
            }),
            4,
        );
        for i in 0..16 {
            let y = 4. + i as f32 * 32.;
            scene.insert_primitive(gpui::Shadow {
                order: 0,
                blur_radius: P(3.),
                bounds: rect(0., y - 3., 31., 30.),
                shape_bounds: rect(4., y, 24., 24.),
                content_mask: mask,
                color: gpui::black(),
                corner_radii: Default::default(),
                shape_corner_radii: Default::default(),
                inset: Default::default(),
                corner_curve: Default::default(),
                pad: 0,
            });
            scene.insert_primitive(gpui::PolychromeSprite {
                order: 0,
                corner_curve: Default::default(),
                pad: 0,
                tile: poly,
                grayscale: Default::default(),
                opacity: 1.,
                bounds: rect(4., y, 24., 24.),
                content_mask: mask,
                corner_radii: Default::default(),
            });
            for j in 0..44 {
                scene.insert_primitive(gpui::MonochromeSprite {
                    order: 0,
                    animation: Default::default(),
                    tile: mono,
                    bounds: rect(40. + 10. * j as f32, y, 8., 14.),
                    content_mask: mask,
                    color: gpui::green(),
                    transformation: gpui::TransformationMatrix::unit(),
                });
            }
            scene.insert_primitive(gpui::Underline {
                order: 0,
                wave_thickness: P(2.),
                bounds: rect(40., y + 17., 120., 2.),
                content_mask: mask,
                color: gpui::blue(),
                thickness: P(2.),
                wavy: Default::default(),
            });
        }
    }
    scene.finish();
    scene
}

fn main() {
    let mode = std::env::args().nth(1).unwrap();
    let path = std::env::args().nth(2).unwrap();
    let frame = size(DevicePixels(512), DevicePixels(512));
    objc2::rc::autoreleasepool(|_| {
        let start = Instant::now();
        let mut r = MetalRenderer::new_headless(Default::default()).unwrap();
        let init = start.elapsed().as_nanos();
        let scene = cards(&r, if mode == "switch" { "panel" } else { &mode });
        let first = r.render_scene_to_image(&scene, frame).unwrap();
        let total = start.elapsed().as_nanos();
        let bytes = r.pending_bytes();
        let change = Instant::now();
        let next = if mode == "switch" {
            cards(&r, "mixed")
        } else {
            scene
        };
        let second = r.render_scene_to_image(&next, frame).unwrap();
        let followed = change.elapsed().as_nanos();
        let repeated = Instant::now();
        let again = r.render_scene_to_image(&next, frame).unwrap();
        let warm = repeated.elapsed().as_nanos();
        assert_eq!(again.as_bytes(), second.as_bytes());
        if mode == "switch" {
            assert_ne!(first.as_bytes(), second.as_bytes())
        } else {
            assert_eq!(first.as_bytes(), second.as_bytes())
        };
        if mode == "panel" {
            assert!(
                first
                    .as_bytes()
                    .chunks_exact(4)
                    .all(|p| p == [0, 0, 255, 255])
            )
        }
        if mode == "mixed" {
            assert!(
                first
                    .as_bytes()
                    .chunks_exact(4)
                    .any(|p| p[1] > p[2] && p[1] > p[0])
            )
        }
        std::fs::write(&path, first.as_bytes()).unwrap();
        std::fs::write(format!("{path}.next"), second.as_bytes()).unwrap();
        println!("build {init} {total} {bytes} {followed} {warm}");
    });
}
