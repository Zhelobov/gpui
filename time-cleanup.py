from pathlib import Path
src=Path('crates/gpui/src/window/image_atlas.rs')
s=src.read_text()
a=s.index('    pub(super) fn finish_frame(')
b=s.index('        self.frame_counter = self.frame_counter.wrapping_add(1);',a)
s=s[:b]+'''        let start=std::time::Instant::now();
        self.tested_finish_frame(sprite_atlas,rendered_painted);
        let ns=start.elapsed().as_nanos();
        if self.resident_tiles.len()>0 {
            println!("clean {} {} {} {}",self.frame_counter,rendered_painted.len(),self.resident_tiles.len(),ns);
        }
    }

    fn tested_finish_frame(&mut self, sprite_atlas:&dyn PlatformAtlas, rendered_painted:&[ImageTileKey]) {
'''+s[b:]
src.write_text(s)
