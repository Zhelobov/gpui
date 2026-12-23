use gpui::{
    AtlasKey, AtlasTile, Bounds, ContentMask, Corners, DevicePixels, Hsla, ImageId,
    MonochromeSprite, PlatformHeadlessRenderer, PolychromeSprite, Quad, RenderImageParams,
    RenderSvgParams, ScaledPixels as P, Scene, TransformationMatrix, point, size,
};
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

fn menu(renderer: &Renderer, simple: bool) -> Scene {
    let mut scene = Scene::default();
    let bounds = rectangle(0., 0., 256., 384.);
    let mask = ContentMask { bounds };
    scene.insert_primitive(fill(bounds, mask, 0.52, 1., 0.));
    scene.insert_primitive(fill(rectangle(12., 16., 232., 352.), mask, 0.3, 0.78, 15.));
    if !simple {
        let [glyph, image] = tiles(renderer);
        for row in 0..8 {
            let y = 24. + row as f32 * 42.;
            scene.insert_primitive(PolychromeSprite {
                order: 0,
                corner_curve: Default::default(),
                pad: 0,
                tile: image,
                grayscale: false.into(),
                opacity: 0.87,
                bounds: rectangle(20., y, 36., 36.),
                content_mask: mask,
                corner_radii: Corners::all(P(13.)),
            });
            for j in 0..10 {
                scene.insert_primitive(MonochromeSprite {
                    order: 0,
                    animation: Default::default(),
                    tile: glyph,
                    bounds: rectangle(64. + j as f32 * 16., y + 10., 16., 16.),
                    content_mask: mask,
                    color: gpui::white(),
                    transformation: TransformationMatrix::unit(),
                });
            }
        }
    }
    scene.finish();
    scene
}
fn main() {
    let mode = std::env::args().nth(1).unwrap();
    let n = std::env::args().nth(2).unwrap().parse::<usize>().unwrap();
    let sz = size(DevicePixels(256), DevicePixels(384));
    let mut live = Vec::new();
    let mut reference = None;
    for i in 0..=n {
        let start = Instant::now();
        let mut renderer = Renderer::new().unwrap();
        let scene = menu(&renderer, mode == "simple");
        let setup = start.elapsed();
        let image = renderer.render_scene_to_image(&scene, sz).unwrap();
        let first = start.elapsed();
        let verify = Instant::now();
        let again = renderer.render_scene_to_image(&scene, sz).unwrap();
        let second = verify.elapsed();
        assert_eq!(image.pixels(), again.pixels());
        if let Some(expected) = reference.as_ref() {
            assert_eq!(image.pixels(), expected);
        } else {
            assert!(
                image
                    .pixels()
                    .iter()
                    .any(|pixel| *pixel != image.pixels()[0])
            );
            reference = Some(image.pixels().to_vec());
        }
        println!(
            "sample {} {} {} {}",
            i,
            setup.as_nanos(),
            first.as_nanos(),
            second.as_nanos()
        );
        if (i == 0 && mode != "solo") || mode == "open" {
            live.push(renderer);
        }
    }
    for mut r in live {
        let s = menu(&r, mode == "simple");
        let img = r.render_scene_to_image(&s, sz).unwrap();
        assert_eq!(img.pixels(), reference.as_ref().unwrap());
    }
}
