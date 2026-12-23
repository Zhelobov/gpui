#[cfg(feature = "bench-support")]
impl MetalRenderer {
    pub fn pending_bytes(&self) -> u64 {
        self.device.currentAllocatedSize() as u64
    }
    pub fn retained_lengths(&self) -> (usize, usize, usize) {
        let Some(pool) = &self.offscreen_instance_pool else {
            return (0, 0, 0);
        };
        let pool = pool.lock();
        let total = pool
            .buffers
            .iter()
            .map(|b| b.metal_buffer.length())
            .sum::<usize>();
        let used = pool.buffers.iter().map(|b| b.used).sum::<usize>();
        (pool.buffers.len(), total, used)
    }
}
