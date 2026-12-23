#[cfg(feature = "bench-support")]
impl MetalRenderer {
    pub fn programs_for_test(&self) -> (usize, usize) {
        let cache = &self.custom;
        let library = cache.libraries.values().next().unwrap();
        let pipeline = cache.pipelines.values().next().unwrap();
        (
            Retained::as_ptr(library) as *const () as usize,
            Retained::as_ptr(pipeline) as *const () as usize,
        )
    }
}
