    #[test]
    fn trace_inactive_tiles() {
        use std::fmt::Write as _;
        let mut file = String::new();
        let mut seed = 0x375186be_u32;
        let mut next = || {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 10) as usize
        };
        let records = super::FrameRecords::default();
        for pages in [1, 4, 16, 64] {
            let mut atlas=FixedTextureBytesAtlas::new(2048);
            let mut cache=super::WindowImageAtlasCache::new(256*512);
            let mut images:Vec<_>=(0..128).map(|_|make_test_render_image(1,8,8)).collect();
            let mut keys:Vec<_>=images.iter().enumerate().map(|(i,image)|atlas.record(&mut cache,image,(i%pages) as u32)).collect();
            let mut marked:Vec<_>=(0..24).collect();
            for frame in 0..4096 {
                if frame%32==0 {
                    cache.max_inactive_bytes=256*512;
                    for i in 0..images.len() {
                        keys[i]=atlas.record(&mut cache,&images[i],(i%pages) as u32);
                    }
                }
                let previous:Vec<_>=marked.iter().map(|&i|keys[i]).collect();
                let i=next()%images.len();
                match next()%18 {
                    0=>cache.max_inactive_bytes=256*(next()%256),
                    1=>atlas.texture_bytes=[0,512,1024,2048,8192][next()%5],
                    2=>cache.request_drop(&images[i],&atlas,&previous,&records),
                    3=>{cache.remove_tile(keys[i]);atlas.remove(&AtlasKey::from(crate::RenderImageParams{image_id:images[i].id,frame_index:0}));}
                    4=>{let old=std::mem::replace(&mut images[i],make_test_render_image(1,8,8));drop(Arc::try_unwrap(old).unwrap());}
                    5=>{images[i]=make_test_render_image(1,8,8);cache.reap_dropped_images(&atlas,&previous,&records);}
                    6=>{let p=next()%marked.len();marked[p]=i;}
                    7=>marked.reverse(),
                    8=>{marked=(0..1+next()%48).map(|_|next()%images.len()).collect();}
                    9=>{keys[i]=atlas.record(&mut cache,&images[i],(next()%pages) as u32);}
                    _=>{}
                }
                if next()%3!=0 {
                    for &index in &marked {
                        keys[index]=atlas.record(&mut cache,&images[index],(index%pages) as u32);
                    }
                }
                let mut visible:Vec<_>=marked.iter().map(|&i|keys[i]).collect();
                if next()%2==0{visible.extend_from_within(..);}
                cache.finish_frame(&atlas,&visible);
                let mut resident=cache.resident_tiles.values().map(|t|(t.params.image_id.0,t.texture_id.index,t.last_used_frame,t.drop_requested)).collect::<Vec<_>>();
                resident.sort_unstable();
                writeln!(file,"{frame} {} {} {:?}",atlas.keys.borrow().len(),cache.owners.entries.len(),resident).unwrap();
            }
        }
        std::fs::write(std::env::var("TRACE_FILE").unwrap(),file).unwrap();
    }
