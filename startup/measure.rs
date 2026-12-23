#[cfg(feature = "bench-support")]
impl MetalRenderer {
    pub fn exercise_effect_frame(
        &mut self,
        scene: &Scene,
        extent: gpui::Size<DevicePixels>,
    ) -> (usize, u64, u64, u64) {
        let start = std::time::Instant::now();
        objc2::rc::autoreleasepool(|_| {
            let command = self.render_scene(scene, extent).unwrap();
            command.waitUntilCompleted();
            assert!(command.status() == MTLCommandBufferStatus::Completed);
        });
        let elapsed = start.elapsed().as_nanos() as u64;
        let mut count = 0usize;
        let mut bytes = 0;
        for entry in &self.effects.pool {
            if matches!(entry.key, PoolKey::Intermediate(..)) {
                count += 1;
                bytes += entry.key.bytes();
            }
        }
        (
            count,
            bytes,
            self.device.currentAllocatedSize() as u64,
            elapsed,
        )
    }
}
