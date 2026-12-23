use gpui::{Bounds, ContentMask, CustomPass, DevicePixels, ScaledPixels as P, Scene, point, size};
use gpui_renderer_metal::MetalRenderer;
use std::time::Instant;

fn gradient(renderer: &mut MetalRenderer, scene: &mut Scene, k: usize) {
    let bounds = Bounds::new(point(P(0.), P(0.)), size(P(256.), P(160.)));
    let red = (k % 7) as f32 / 6.;
    let uniforms = [
        4., 1., 256., 160., 0., 0., 1., 0., 0., 0., 0., 0., 2., 0., 0., red, 1., 0., 1., 1., 0.,
        0., 1., 1.,
    ];
    renderer
        .paint_inputs(
            scene,
            CustomPass {
                bounds,
                content_mask: ContentMask { bounds },
                vertex: "loom_gradient_vertex",
                fragment: "loom_gradient_fragment",
                source: include_str!("../gradient.metal"),
                uniforms: &uniforms,
                vertices: &[],
                vertex_count: 6,
            },
            [None, None],
        )
        .unwrap();
}
fn main() {
    let n: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let out = std::env::args().nth(2).unwrap();
    objc2::rc::autoreleasepool(|_| {
        let mut renderers = (0..n)
            .map(|_| MetalRenderer::new_headless(Default::default()).unwrap())
            .collect::<Vec<_>>();
        let mut times = Vec::new();
        let mut warm = Vec::new();
        let mut pixels = Vec::new();
        let mut ids = std::collections::BTreeSet::new();
        let mut libraries = std::collections::BTreeSet::new();
        let mut scene = Scene::default();
        for (i, r) in renderers.iter_mut().enumerate() {
            scene.clear();
            let start = Instant::now();
            gradient(r, &mut scene, i);
            times.push(start.elapsed().as_nanos());
            let (lib, pipeline) = r.programs_for_test();
            ids.insert(pipeline);
            libraries.insert(lib);
            scene.finish();
            let image = r
                .render_scene_to_image(&scene, size(DevicePixels(256), DevicePixels(160)))
                .unwrap();
            assert!(image.pixels()[0][1] > 250);
            assert!(image.pixels()[255][0] > 250);
            assert_eq!(image.pixels()[0][3], 255);
            pixels.extend_from_slice(image.as_bytes());
        }
        let r = &mut renderers[n - 1];
        for i in 0..68 {
            scene.clear();
            let start = Instant::now();
            for k in 0..128 {
                gradient(r, &mut scene, k);
            }
            let elapsed = start.elapsed().as_nanos();
            if i >= 4 {
                warm.push(elapsed);
            }
            std::hint::black_box(&scene);
        }
        warm.sort();
        std::fs::write(out, pixels).unwrap();
        println!(
            "program {n} {} {} {} {} {} {} {}",
            libraries.len(),
            ids.len(),
            times[0],
            times[1..].iter().sum::<u128>(),
            times.iter().sum::<u128>(),
            warm[32],
            warm[60]
        );
    });
}
