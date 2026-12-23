#[cfg(feature = "bench-support")]
impl Scene {
    pub fn bench_record_groups(groups: Vec<Vec<Primitive>>, nested: bool) -> impl Fn(&mut Scene) {
        let mut recorded: PaintOperations = PaintOperations::default();
        let mut direct = Scene::default();
        if nested {
            direct.push_layer();
        }
        for primitives in groups {
            let mut layer = recorded.push_layer();
            direct.push_layer();
            for p in primitives {
                let b = p.clipped_bounds();
                assert!(!b.is_empty());
                layer.record_primitive(&p, b);
                direct.insert_primitive(p.clone());
                recorded.push_primitive(p);
            }
            recorded.pop_layer(Some(layer));
            direct.pop_layer();
        }
        if nested {
            direct.pop_layer();
        }
        direct.finish();
        let replay = move |scene: &mut Scene| {
            scene.clear();
            if nested {
                scene.push_layer();
            }
            scene.replay_operations(&recorded, &mut |_, _| unreachable!());
            if nested {
                scene.pop_layer();
            }
            scene.finish();
        };
        let mut scene = Scene::default();
        for _ in 0..2 {
            replay(&mut scene);
            assert_eq!(scene.quads, direct.quads);
            assert_eq!(scene.monochrome_sprites, direct.monochrome_sprites);
            assert_eq!(scene.subpixel_sprites, direct.subpixel_sprites);
            assert_eq!(scene.polychrome_sprites, direct.polychrome_sprites);
            assert_eq!(scene.culled_layers(), direct.culled_layers());
        }
        replay
    }
}
