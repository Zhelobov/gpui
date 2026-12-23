use gpui::{
    AtlasKey, AtlasTile, Bounds, ContentMask, Corners, DevicePixels, Hsla, ImageId,
    MonochromeSprite, PlatformHeadlessRenderer, PolychromeSprite, Quad, RenderImageParams,
    RenderSvgParams, ScaledPixels as P, Scene, TransformationMatrix, point, size,
};
#[cfg(target_os = "macos")]
use gpui_renderer_metal::MetalHeadlessRenderer as Renderer;
#[cfg(target_os = "linux")]
use gpui_renderer_wgpu::WgpuHeadlessRenderer as Renderer;
use std::borrow::Cow;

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
fn main() {
    let mut renderer = Renderer::new().unwrap();
    let tiles = tiles(&renderer);
    let sz = size(DevicePixels(1920), DevicePixels(1080));
    let mut s = Scene::default();
    let mask = ContentMask {
        bounds: rectangle(0., 0., 1920., 1080.),
    };
    for style in ["mono", "emoji", "avatars", "nested"] {
        for n in 0..8 {
            s.clear();
            s.insert_primitive(fill(mask.bounds, mask, 0.63, 1., 0.));
            if style == "nested" {
                s.push_layer();
                s.insert_primitive(fill(
                    rectangle(15.125, 40., 1170., 940.),
                    mask,
                    0.19,
                    0.5,
                    20.,
                ));
            }
            let (rows, cols) = if style == "avatars" {
                (100, 22)
            } else {
                (32, 80)
            };
            for row in 0..rows {
                let x = if cols > 32 {
                    82.5
                } else {
                    (row % 2) as f32 * 540. + 48.5
                };
                let y = if cols > 32 {
                    row as f32 * 24.5 + 51.
                } else {
                    (row / 2) as f32 * 20.25 + 37.
                };
                let width = if cols > 32 { 1097.25 } else { 301.5 };
                let clip = ContentMask {
                    bounds: rectangle(
                        x + 15.875 + n as f32 * 2.125,
                        y + 0.625,
                        width - 29.25,
                        18.375,
                    ),
                };
                s.insert_primitive(fill(
                    rectangle(x - 15., y - 2., width + 28., 21.5),
                    mask,
                    0.79,
                    0.26,
                    6.25,
                ));
                s.push_layer();
                for i in 0..cols {
                    let bounds = rectangle(x + i as f32 * 13.75, y, 16.125, 16.5);
                    if (style == "emoji" && i % 10 == 0) || (style == "avatars" && i == 3) {
                        s.insert_primitive(PolychromeSprite {
                            order: 0,
                            corner_curve: Default::default(),
                            pad: 0,
                            tile: tiles[1],
                            grayscale: false.into(),
                            opacity: 0.87,
                            bounds,
                            content_mask: clip,
                            corner_radii: Corners::all(P(3.)),
                        });
                    } else {
                        let mut transformation = TransformationMatrix::unit();
                        if i % 7 == 0 {
                            transformation.translation = [1.25, 2.25];
                        }
                        s.insert_primitive(MonochromeSprite {
                            order: 0,
                            animation: Default::default(),
                            tile: tiles[0],
                            bounds,
                            content_mask: clip,
                            color: gpui::white(),
                            transformation,
                        });
                    }
                }
                s.pop_layer();
                if row % 3 == 0 {
                    s.insert_primitive(fill(
                        rectangle(x + 20.5, y + 8.625, width - 22., 6.),
                        mask,
                        0.41,
                        0.48,
                        1.,
                    ));
                }
            }
            if style == "nested" {
                s.pop_layer();
            }
            s.insert_primitive(fill(
                rectangle(122.25 + n as f32 * 36., 82.375, 323., 840.5),
                mask,
                0.15,
                0.24,
                18.,
            ));
            s.finish();
            let bytes = renderer.render_scene_to_image(&s, sz).unwrap().into_bytes();
            assert_eq!(bytes.len(), 1920 * 1080 * 4);
            assert!(bytes.chunks_exact(4).any(|p| p != &bytes[..4]));
            assert!(s.monochrome_sprites.len() > 1300);
            if style == "emoji" || style == "avatars" {
                assert!(!s.polychrome_sprites.is_empty());
            }
            assert!(s.culled_primitives() > 0);
            std::fs::write(format!("{style}-{n}.bgra"), bytes).unwrap();
            println!(
                "frame {style} {n} {} {} {} {}",
                s.culled_primitives(),
                s.batches().count(),
                s.monochrome_sprites.len(),
                s.polychrome_sprites.len()
            );
        }
    }
}
