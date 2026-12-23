use gpui::{
    AtlasKey, AtlasTile, Bounds, ContentMask, CornerCurve, Corners, DevicePixels, Hsla, ImageId,
    MonochromeSprite, PlatformHeadlessRenderer, PolychromeSprite, Quad, RenderImageParams,
    RenderSvgParams, ScaledPixels as P, Scene, TransformationMatrix, point, size,
};
#[cfg(target_os = "macos")]
use gpui_renderer_metal::MetalHeadlessRenderer as Renderer;
#[cfg(target_os = "linux")]
use gpui_renderer_wgpu::WgpuHeadlessRenderer as Renderer;
use std::{borrow::Cow, time::Instant};

fn rectangle(x: f32, y: f32, w: f32, h: f32) -> Bounds<P> {
    Bounds::new(point(P(x), P(y)), size(P(w), P(h)))
}
fn fill(bounds: Bounds<P>, mask: ContentMask<P>, h: f32, a: f32, r: f32) -> Quad {
    Quad {
        bounds,
        content_mask: mask,
        background: Hsla {
            h,
            s: 0.72,
            l: 0.4,
            a,
        }
        .into(),
        corner_radii: Corners::all(P(r)),
        ..Default::default()
    }
}
fn tiles(r: &Renderer) -> [AtlasTile; 2] {
    let atlas = r.sprite_atlas();
    let d = size(DevicePixels(16), DevicePixels(16));
    let letter: Vec<u8> = (0..256)
        .map(|p| {
            if p % 16 < 3 || p / 16 < 2 || p / 16 == 7 || p / 16 > 13 {
                255
            } else {
                0
            }
        })
        .collect();
    let image: Vec<u8> = (0..256).flat_map(|p| [p as u8, 134, 77, 220]).collect();
    let g = atlas
        .get_or_insert_with(
            AtlasKey::Svg(RenderSvgParams {
                path: "test/letter-E".into(),
                size: d,
            }),
            &mut || Ok(Some((d, Cow::Borrowed(&letter)))),
        )
        .unwrap()
        .unwrap();
    let i = atlas
        .get_or_insert_with(
            AtlasKey::Image(RenderImageParams {
                image_id: ImageId(128),
                frame_index: 0,
            }),
            &mut || Ok(Some((d, Cow::Borrowed(&image)))),
        )
        .unwrap()
        .unwrap();
    [g, i]
}
fn draw(s: &mut Scene, tiles: [AtlasTile; 2], n: usize, style: &str) {
    s.clear();
    let mask = ContentMask {
        bounds: rectangle(0., 0., 1920., 1080.),
    };
    s.set_viewport(mask.bounds);
    s.set_composite_recording(true);
    s.set_composite_path(gpui::CompositePath::Optimized);
    s.insert_primitive(fill(mask.bounds, mask, 0.63, 1., 0.));
    for i in 0..50 {
        let x = 4.25 + (i % 10) as f32 * 192.;
        let y = 4.5 + (i / 10) as f32 * 216.;
        let delta = if style == "stable" || (style == "mixed" && i % 2 == 1) {
            0.
        } else {
            (n % 8) as f32 * 2.
        };
        let rect = rectangle(x, y, 180.25 - delta, 200.5 - delta);
        s.push_layer();
        s.set_open_layer_clip(ContentMask { bounds: rect });
        s.set_open_layer_opacity(0.82);
        s.insert_primitive(fill(rect, mask, 0.15, 0.82, 8.));
        s.push_layer();
        let clip = rectangle(x + 12., y + 12., 150.5 - delta, 164.5 - delta);
        s.set_open_layer_clip(ContentMask { bounds: clip });
        s.set_open_layer_opacity(0.74);
        s.insert_primitive(fill(rect, mask, 0.46, 0.6, 4.));
        s.insert_primitive(PolychromeSprite {
            order: 0,
            corner_curve: CornerCurve::default(),
            pad: 0,
            tile: tiles[1],
            grayscale: false.into(),
            opacity: 0.68,
            bounds: rectangle(x + 5., y + 15., 56., 56.),
            content_mask: mask,
            corner_radii: Corners::default(),
        });
        for j in 0..10 {
            s.insert_primitive(MonochromeSprite {
                order: 0,
                animation: Default::default(),
                tile: tiles[0],
                bounds: rectangle(x + 16. + j as f32 * 14., y + 55., 14., 14.),
                content_mask: mask,
                color: gpui::white(),
                transformation: TransformationMatrix::unit(),
            });
        }
        s.pop_layer();
        s.pop_layer();
    }
    s.finish();
    assert_eq!(
        s.composite_groups().iter().filter(|g| !g.hidden).count(),
        100
    );
}
fn main() {
    let mode = std::env::args().nth(1).unwrap();
    let mut renderer = Renderer::new().unwrap();
    let tiles = tiles(&renderer);
    let sz = size(DevicePixels(1920), DevicePixels(1080));
    let mut s = Scene::default();
    let count = if mode == "pixels" {
        8
    } else {
        mode.parse::<usize>().unwrap() + 4
    };
    for style in ["resize", "mixed", "stable"] {
        for n in 0..count {
            let frame = || {
                let before = Instant::now();
                draw(&mut s, tiles, n, style);
                if mode == "pixels" {
                    let bytes = renderer.render_scene_to_image(&s, sz).unwrap().into_bytes();
                    assert_eq!(bytes.len(), 1920 * 1080 * 4);
                    assert!(bytes.chunks_exact(4).any(|p| p != &bytes[..4]));
                    std::fs::write(format!("{style}-{n}.bgra"), bytes).unwrap();
                    renderer.pool_sample();
                    return;
                }
                renderer.render_scene(&s, sz).unwrap();
                let stats = renderer.take_gpu_stats().unwrap_or_else(|e| {
                    assert!(e.is::<gpui::GpuStatsUnsupported>());
                    Default::default()
                });
                let [peak, live, created, cost, targets] = renderer.pool_sample();
                let elapsed = before.elapsed();
                assert_eq!(targets, 100);
                if n >= 4 {
                    let expected = match style {
                        "stable" => 0,
                        "mixed" => 50,
                        _ => 100,
                    };
                    assert_eq!(created, expected);
                    println!(
                        "group {} {} {} {} {} {} {} {} {}",
                        style,
                        n,
                        peak,
                        live,
                        created,
                        cost,
                        elapsed.as_nanos(),
                        stats
                            .frame_times
                            .first()
                            .copied()
                            .unwrap_or_default()
                            .as_nanos(),
                        s.batches().count()
                    );
                }
            };
            #[cfg(target_os = "macos")]
            objc2::rc::autoreleasepool(|_| {
                let mut f = frame;
                f()
            });
            #[cfg(target_os = "linux")]
            {
                let mut f = frame;
                f()
            }
        }
    }
}
