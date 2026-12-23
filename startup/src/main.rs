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
    s.insert_primitive(fill(mask.bounds, mask, 0.63, 1., 0.));
    s.push_layer();
    for i in 0..100 {
        let x = 98.25 + (i % 10) as f32 * 171.25;
        let y = 53.75 + (i / 10) as f32 * 96.625;
        let clip = ContentMask {
            bounds: rectangle(x + 1.5, y, 156.25, 85.5),
        };
        s.push_layer();
        s.insert_primitive(fill(rectangle(x, y, 162.25, 95.), clip, 0.1, 0.44, 11.));
        s.insert_primitive(fill(
            rectangle(x + 6., y + 5., 150., 70.),
            clip,
            0.82,
            0.5,
            14.,
        ));
        s.insert_primitive(PolychromeSprite {
            order: 0,
            corner_curve: Default::default(),
            pad: 0,
            tile: tiles[1],
            grayscale: false.into(),
            opacity: 0.87,
            bounds: rectangle(x - 6., y + 4., 52., 52.),
            content_mask: clip,
            corner_radii: Corners::all(P(13.)),
        });
        for j in 0..20 {
            let tx = x + 36. + (j % 10) as f32 * 12.;
            let ty = y + 22. + (j / 10) as f32 * 14.;
            s.insert_primitive(MonochromeSprite {
                order: 0,
                animation: Default::default(),
                tile: tiles[0],
                bounds: rectangle(tx, ty, 16., 16.),
                content_mask: clip,
                color: gpui::white(),
                transformation: TransformationMatrix::unit(),
            });
        }
        s.pop_layer();
    }
    s.pop_layer();
    let alpha = if style == "glass" { 0.9 } else { 1. };
    let radius = if style == "square" { 0. } else { 42.5 };
    let mut panel = fill(
        rectangle(140.25 + (n % 8) as f32 * 39.125, 120.75, 1350.5, 807.375),
        ContentMask {
            bounds: rectangle(85.125, 68., 1620.625, 870.),
        },
        0.34,
        alpha,
        radius,
    );
    if n % 2 == 1 {
        panel.corner_curve = CornerCurve::Continuous;
    }
    if n % 3 == 2 {
        panel.corner_radii.top_left = P(radius * 1.5);
    }
    if style == "portrait" {
        panel.bounds = rectangle(632.125, 10.625 + (n % 8) as f32 * 14.375, 633.25, 956.5);
    }
    if style != "plain" {
        panel.border_color = Hsla {
            h: 0.03,
            s: 0.61,
            l: 0.6,
            a: if n % 4 == 0 { 0. } else { 0.42 },
        };
        panel.border_widths = gpui::Edges::all(P(1.25));
        if n % 2 == 1 {
            panel.border_style = gpui::BorderStyle::Dashed;
        }
        if n % 4 >= 2 {
            panel.border_widths = gpui::Edges {
                left: P(18.5),
                right: P(4.5),
                top: P(3.125),
                bottom: P(36.125),
            };
        }
        if style == "wide" {
            if n % 2 == 0 {
                panel.border_widths.left = P(813.75);
            } else {
                panel.border_widths.bottom = P(570.875);
            }
        }
    }
    if matches!(
        style,
        "rounded" | "glass" | "square" | "right" | "top" | "bottom" | "single"
    ) {
        let vertical = matches!(style, "top" | "bottom");
        let trailing = matches!(style, "right" | "bottom");
        let count = if style == "single" {
            1
        } else if vertical {
            3
        } else {
            4
        };
        for i in 0..count {
            let at = if vertical {
                34.875 + i as f32 * 378.
            } else {
                84.875 + i as f32 * 476.
            };
            let extent = 184.5 + (n % 8) as f32 * 3.375;
            let origin = if trailing { at + extent - 1430.5 } else { at };
            let mut item = panel;
            item.corner_radii = Corners::all(P(if style == "square" { 0. } else { 148.25 }));
            if n % 3 == 2 && style != "square" {
                item.corner_radii.top_left = P(175.5);
            }
            item.bounds = if vertical {
                rectangle(186.125, origin, 1050.5, 1430.5)
            } else {
                rectangle(origin, 15.125, 1430.5, 1050.5)
            };
            item.content_mask.bounds = if vertical {
                rectangle(0., at, 1920., extent)
            } else {
                rectangle(at, 0., extent, 1080.)
            };
            s.insert_primitive(item);
        }
    } else {
        s.insert_primitive(panel);
    }
    s.finish();
}
fn main() {
    let mode = std::env::args().nth(1).unwrap();
    let mut renderer = Renderer::new().unwrap();
    let tiles = tiles(&renderer);
    let sz = size(DevicePixels(1920), DevicePixels(1080));
    let mut s = Scene::default();
    if mode == "pixels" {
        for style in [
            "rounded", "square", "portrait", "wide", "glass", "plain", "right", "top", "bottom",
            "single",
        ] {
            for n in 0..8 {
                draw(&mut s, tiles, n, style);
                let bytes = renderer.render_scene_to_image(&s, sz).unwrap().into_bytes();
                assert_eq!(bytes.len(), 1920 * 1080 * 4);
                assert!(bytes.chunks_exact(4).any(|p| p != &bytes[..4]));
                std::fs::write(format!("{style}-{n}.bgra"), bytes).unwrap();
                println!(
                    "frame {style} {n} {} {}",
                    s.culled_primitives(),
                    s.batches().count()
                );
            }
        }
        return;
    }
    let count = mode.parse::<usize>().unwrap();
    for style in ["rounded", "glass", "plain", "single"] {
        for n in 0..4 {
            draw(&mut s, tiles, n, style);
            renderer.render_scene(&s, sz).unwrap();
        }
        let _ = renderer.take_gpu_stats();
        for n in 0..count {
            let before = Instant::now();
            draw(&mut s, tiles, n, style);
            let scene = before.elapsed();
            renderer.render_scene(&s, sz).unwrap();
            let stats = renderer.take_gpu_stats().unwrap_or_else(|e| {
                assert!(e.is::<gpui::GpuStatsUnsupported>());
                Default::default()
            });
            let all = before.elapsed();
            println!(
                "data {} {} {} {} {} {} {} {}",
                style,
                scene.as_nanos(),
                all.as_nanos(),
                stats
                    .frame_times
                    .first()
                    .copied()
                    .unwrap_or_default()
                    .as_nanos(),
                stats
                    .fragment_shader_invocations
                    .first()
                    .copied()
                    .unwrap_or(0),
                s.culled_primitives(),
                s.batches().count(),
                s.quads.len() + s.monochrome_sprites.len() + s.polychrome_sprites.len()
            );
        }
    }
}
