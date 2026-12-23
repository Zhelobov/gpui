#[cfg(feature = "bench-support")]
impl WgpuAtlas {
    pub fn open_strips_for_bench(&self) -> (usize, usize, usize) {
        let state = self.state.borrow();
        let strips = &state.backend.shelf_strips;
        (
            strips.slots.iter().filter(|s| s.active.is_some()).count(),
            strips
                .slots
                .iter()
                .rposition(|s| s.reserved_len != 0)
                .map_or(0, |i| i + 1),
            state.backend.pending_upload_padding_bytes,
        )
    }
}
