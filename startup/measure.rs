#[cfg(feature = "bench-support")]
impl MetalRenderer {
    pub fn exercise_uploads(
        &mut self,
        scene: &Scene,
        bounds: Option<Bounds<DevicePixels>>,
        count: usize,
        case: &str,
        samples: usize,
    ) {
        use std::{hint::black_box, time::Instant};
        let damage = bounds.map(DamageRect::from_device_bounds);
        let mut scratch = PartialInstanceScratch::default();
        let mut paths = PathScratch::default();
        let pool = Context::default();
        let mut durations = Vec::new();
        for n in 0..samples + 3 {
            let mut writer =
                InstanceBufferWriter::new(&self.device, &pool, self.is_unified_memory).unwrap();
            let start = Instant::now();
            let loops = 32;
            for _ in 0..loops {
                writer.offset = 0;
                let (bindings, prepared) = write_instances(
                    black_box(scene),
                    &mut writer,
                    &mut scratch,
                    &mut paths,
                    black_box(damage),
                )
                .unwrap();
                let mut total = 0;
                for line in 0..64 {
                    total += black_box(
                        prepared
                            .monochrome_sprites
                            .compact_range(line * 80..line * 80 + 80),
                    )
                    .len();
                }
                assert_eq!(total, count);
                black_box(bindings);
            }
            let us = start.elapsed().as_secs_f64() * 1e6 / loops as f64;
            pool.lock().release(writer.finish());
            if n >= 3 {
                durations.push(us);
            }
        }
        let offset_bytes = (scratch.monochrome_offsets.capacity()
            + scratch.polychrome_offsets.capacity()
            + scratch.shadow_offsets.capacity()
            + scratch.underline_offsets.capacity()
            + scratch.quad_offsets.capacity())
            * std::mem::size_of::<usize>();
        let extra_bytes = 0usize;
        durations.sort_by(f64::total_cmp);
        println!(
            "upload {} {} {} {} {:.5} {:.5}",
            case,
            count,
            samples,
            offset_bytes + extra_bytes,
            durations[samples / 2],
            durations[(samples * 95).div_ceil(100) - 1]
        );
    }
    pub fn partial_pixels(
        &mut self,
        scene: &Scene,
        damage: Option<Bounds<DevicePixels>>,
    ) -> Vec<u8> {
        let viewport = gpui::size(DevicePixels(800), DevicePixels(1024));
        self.render_scene_damaged(scene, viewport, damage)
            .unwrap()
            .waitUntilCompleted();
        self.read_headless_image().unwrap().into_bytes()
    }
}
