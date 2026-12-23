    #[test]
    fn capture_frame_damage_changes() {
        use std::fmt::Write as _;
        let mut stream = String::new();
        let mut seed = 0x37a9c5d1_u32;
        let mut next = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 10) as usize
        };
        let pool: Vec<_> = (0..96).map(|pos| quad((pos%10) as f32 * 11. - 4.25, (pos/10) as f32 * 12. + 0.25)).collect();
        for buffers in 1..=4 {
            let mut state = FrameDamage::default();
            let mut items = pool[..24].to_vec();
            for frame in 0..4096 {
                let i = next() % items.len();
                let j = next() % items.len();
                let sampled = pool[next() % pool.len()];
                match next()%10 {
                    0|1 => {},
                    2|3|4 => items[i] = sampled,
                    5 if items.len()<64 => items.insert(i,sampled),
                    6 if items.len()>1 => { items.remove(i); }
                    7 => items.swap(i,j),
                    8 => items.rotate_left(i),
                    _ => { items[i] = sampled; items[j] = pool[next()%pool.len()]; }
                }
                if frame%251==0 { state.reset(); }
                let mut scene = Scene::default();
                for &q in &items { scene.insert_primitive(q); }
                scene.finish();
                let mut target=TARGET;
                target.width = 93 + ((frame/127) % 4) as u32;
                let writes=if frame%31==0 {AtlasChanges::Everything} else {AtlasChanges::default()};
                let changed=state.advance(&scene,&writes,target,buffers);
                writeln!(stream,"{buffers} {frame} {:?} {:?} {:?}",changed.bounds,changed.regions(),changed.separate_regions()).unwrap();
            }
        }
        let list = |mut code: usize| {
            std::array::from_fn::<Painted, 6, _>(|_| {
                let key = code % 3;
                code /= 3;
                Painted { key:key as u64, region:region(key as i32,0,key as i32+1,1) }
            })
        };
        let mut total=0;
        for i in 0..729 {
            let before=list(i);
            for j in 0..729 {
                let after=list(j);
                changed_primitives(&before,&after,|rect| stream.push(char::from(b'0'+rect.left as u8)));
                stream.push('|');
                total+=1;
            }
        }
        assert_eq!(total,531441);
        stream.push('\n');
        std::fs::write(std::env::var("DAMAGE_OUTPUT").unwrap(),stream).unwrap();
    }
