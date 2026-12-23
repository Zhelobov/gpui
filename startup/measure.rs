#[cfg(feature = "bench-support")]
impl MetalRenderer {
    pub fn pending_bytes(&self) -> u64 {
        self.device.currentAllocatedSize() as u64
    }
}
