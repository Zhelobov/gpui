#[cfg(feature = "bench-support")]
impl WgpuHeadlessRenderer {
    pub fn bench_alpha(&mut self,pre:bool){
        let mode=if pre {wgpu::CompositeAlphaMode::PreMultiplied} else {wgpu::CompositeAlphaMode::Opaque};
        self.core.rebuild_pipelines(self.core.target_format,mode);
    }
    pub fn bench_pipelines(&self)->usize{
        self.core.resources.pipelines.shared.0.lock().len()
    }
}
