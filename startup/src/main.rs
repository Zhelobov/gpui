use gpui::{
    AtlasKey, Bounds, ContentMask, DevicePixels as D, PlatformAtlas, ScaledPixels as P, Scene,
    point, size,
};
use gpui_renderer_metal::MetalRenderer;
fn main() {
    let n = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let mut r = MetalRenderer::new_headless(Default::default()).unwrap();
    let dim = size(D(8), D(14));
    let tile = r
        .sprite_atlas()
        .get_or_insert_with(
            AtlasKey::Svg(gpui::RenderSvgParams {
                path: "mark".into(),
                size: dim,
            }),
            &mut || Ok(Some((dim, std::borrow::Cow::Owned(vec![255u8; 112])))),
        )
        .unwrap()
        .unwrap();
    let d = |x, y, w, h| Some(Bounds::new(point(D(x), D(y)), size(D(w), D(h))));
    for (case, rect, count) in [
        ("single", d(0, 512, 800, 16), 80),
        ("block", d(0, 256, 800, 512), 2560),
        ("column", d(200, 0, 320, 1024), 2048),
        ("outside", d(802, 0, 8, 1024), 0),
        ("whole", d(0, 0, 800, 1024), 5120),
        ("full", None, 5120),
        ("interleaved", d(0, 0, 400, 1024), 2560),
    ] {
        let mut scene = Scene::default();
        let mask = ContentMask {
            bounds: Bounds::new(point(P(0.), P(0.)), size(P(800.), P(1024.))),
        };
        for i in 0..5120 {
            let row = i / 80;
            let col = i % 80;
            let col = if case == "interleaved" {
                col / 2 + 40 * (col % 2)
            } else {
                col
            };
            let bounds = Bounds::new(
                point(P((col * 10 + 1) as f32), P((row * 16 + 1) as f32)),
                size(P(8.), P(14.)),
            );
            scene.monochrome_sprites.push(gpui::MonochromeSprite {
                order: row as u32,
                animation: Default::default(),
                tile,
                bounds,
                content_mask: mask,
                color: gpui::green(),
                transformation: gpui::TransformationMatrix::unit(),
            });
        }
        r.exercise_uploads(&scene, rect, count, case, n);
        if n == 2 {
            let first = r.partial_pixels(&scene, None);
            let mut changed = 0;
            for s in &mut scene.monochrome_sprites {
                let x = s.bounds.origin.x.0 as i32;
                let y = s.bounds.origin.y.0 as i32;
                if rect.is_none_or(|b| {
                    x >= b.origin.x.0
                        && x < b.origin.x.0 + b.size.width.0
                        && y >= b.origin.y.0
                        && y < b.origin.y.0 + b.size.height.0
                }) {
                    s.color = gpui::red();
                    changed += 1;
                }
            }
            assert_eq!(changed, count);
            let partial = r.partial_pixels(&scene, rect);
            let full = r.partial_pixels(&scene, None);
            assert!(partial == full, "frame {case}");
            assert_eq!(first != partial, changed > 0);
            println!("pixels {case} {count}");
        }
    }
}
