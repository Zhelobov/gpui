from pathlib import Path
import sys
kind=sys.argv[1]
metal=kind=='metal'
p=Path(f'crates/gpui_renderer_{kind}/src/{kind}_renderer/group_targets.rs')
q=p.parent.parent / f'{kind}_renderer.rs'
s=p.read_text()
assert s.count('GroupTarget { id, texture }')==1
s=s.replace('GroupTarget { id, texture }','observed(GroupTarget { id, texture })')
s=s.replace('        if !self.hold_retirement {','        let start=std::time::Instant::now();\n        if !self.hold_retirement {',1)
i=s.index('        Ok(())',s.index('pub(super) fn prepare('))
s=s[:i]+'        COST.set(start.elapsed().as_nanos() as u64);\n'+s[i:]
s+="""
thread_local!{
    static IN_USE: std::cell::Cell<u64>=const {std::cell::Cell::new(0)};
    static HIGH: std::cell::Cell<u64>=const {std::cell::Cell::new(0)};
    static CREATED: std::cell::Cell<u64>=const {std::cell::Cell::new(0)};
    static COUNT: std::cell::Cell<u64>=const {std::cell::Cell::new(0)};
    static COST: std::cell::Cell<u64>=const {std::cell::Cell::new(0)};
}
fn observed(t:GroupTarget)->GroupTarget {
    CREATED.set(CREATED.get()+1);
    COUNT.set(COUNT.get()+1);
    IN_USE.set(IN_USE.get()+t.bytes());
    HIGH.set(HIGH.get().max(IN_USE.get()));
    t
}
impl Drop for GroupTarget {
    fn drop(&mut self){
        IN_USE.set(IN_USE.get()-self.bytes());
        COUNT.set(COUNT.get()-1);
    }
}
pub(super) fn sample()->[u64;5]{
    let live=IN_USE.get();
    [HIGH.replace(live),live,CREATED.replace(0),COST.get(),COUNT.get()]
}
impl GroupTarget {
    fn bytes(&self)->u64{
        let raw=self.texture.width() as u64 * self.texture.height() as u64 * 4;
        BYTES
    }
}
""".replace('BYTES','use objc2_metal::MTLResource; raw.max(self.texture.allocatedSize() as u64)' if metal else 'raw')
p.write_text(s)
impl="""
#[cfg(feature="bench-support")]
impl RENDERER {
    pub fn pool_sample(&mut self)->[u64;5]{
        WAIT
        group_targets::sample()
    }
}
""".replace('RENDERER',('Metal' if metal else 'Wgpu')+'HeadlessRenderer').replace('WAIT','self.renderer.group_targets.reclaim(true);' if metal else 'self.core.group_targets.reclaim(&self.core.resources.device,true).unwrap();')
q.write_text(q.read_text()+impl)
