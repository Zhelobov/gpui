use gpui::{
    AtlasKey, Bounds, ContentMask, DevicePixels, ImageId, PlatformHeadlessRenderer,
    PolychromeSprite, RenderImageParams, ScaledPixels as P, Scene, point, size,
};
use gpui_renderer_metal::MetalHeadlessRenderer;
use std::{borrow::Cow, collections::HashSet, time::Instant};

fn key(i: usize) -> AtlasKey {
    AtlasKey::Image(RenderImageParams {
        image_id: ImageId(i),
        frame_index: 0,
    })
}
fn main() {
    let n = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let mut renderer = MetalHeadlessRenderer::new().unwrap();
    let atlas = renderer.sprite_atlas();
    for (side, count) in [(40, 100usize), (48, 100), (64, 100), (64, 256), (96, 100)] {
        let d = size(DevicePixels(side), DevicePixels(side));
        let p = side as usize;
        let edge = if count == 256 { 16 } else { 10 };
        let size_px = DevicePixels((p * edge) as i32);
        let mut scene = Scene::default();
        for r in 0..=n {
            objc2::rc::autoreleasepool(|_| {
                let mut pages = HashSet::new();
                let mut expected = Vec::new();
                scene.clear();
                let start = Instant::now();
                for i in 0..count {
                    let x = i % edge * p;
                    let y = i / edge * p;
                    let bgra = [(r + 1) as u8, i as u8, 136, 255];
                    let data = bgra.repeat(p * p);
                    let tile = atlas
                        .get_or_insert_with(key(i), &mut || Ok(Some((d, Cow::Borrowed(&data)))))
                        .unwrap()
                        .unwrap();
                    pages.insert(tile.texture_id);
                    let bounds = Bounds::new(
                        point(P(x as f32), P(y as f32)),
                        size(P(p as f32), P(p as f32)),
                    );
                    scene.insert_primitive(PolychromeSprite {
                        order: 0,
                        corner_curve: Default::default(),
                        pad: 0,
                        tile,
                        grayscale: false.into(),
                        opacity: 1.,
                        bounds,
                        content_mask: ContentMask { bounds },
                        corner_radii: Default::default(),
                    });
                    expected.push(bgra);
                }
                scene.finish();
                let upload = start.elapsed();
                let image = renderer
                    .render_scene_to_image(&scene, size(size_px, size_px))
                    .unwrap();
                let frame = start.elapsed();
                assert_eq!(image.pixels().len(), p * p * count);
                for (j, pixel) in image.pixels().iter().enumerate() {
                    let cell = j / (p * p * edge) * edge + (j % (p * edge)) / p;
                    assert_eq!(*pixel, expected[cell]);
                }
                let bytes: usize = pages.iter().map(|id| atlas.texture_bytes(*id)).sum();
                println!(
                    "grid {side} {count} {r} {bytes} {} {} {} {}",
                    pages.len(),
                    scene.batches().count(),
                    upload.as_nanos(),
                    frame.as_nanos()
                );
                for i in 0..count {
                    atlas.remove(&key(i));
                }
                for id in pages {
                    assert_eq!(atlas.texture_bytes(id), 0);
                }
            });
        }
    }
}
