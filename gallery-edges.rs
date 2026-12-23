        let mut gallery = WgpuHeadlessRenderer::new()?;
        let seed = insert(&gallery, 500, device_size(64, 64))?;
        for i in 0..256 {
            let item = insert(&gallery, i + 501, device_size(640, 90))?;
            assert_ne!(item.texture_id, seed.texture_id);
        }
        let mut visible = vec![(500, seed)];
        for i in 0..100 {
            let t = insert(&gallery, 900 + i, device_size(64,64))?;
            assert_eq!(t.texture_id, seed.texture_id);
            visible.push((900+i,t));
        }
        check(&mut gallery, &visible)?;
        for i in 0..256 {
            gallery.core.atlas.remove(&key(i+501));
        }
        for item in visible[1..].iter_mut().step_by(2) {
            gallery.core.atlas.remove(&key(item.0));
            item.0 += 200;
            item.1 = insert(&gallery,item.0,device_size(64,64))?;
            assert_eq!(item.1.texture_id,seed.texture_id);
        }
        check(&mut gallery, &visible)?;
        for i in 0..50 {
            let id=1400+i;
            visible.push((id,insert(&gallery,id,device_size(64,64))?));
        }
        assert_ne!(visible.last().unwrap().1.texture_id,seed.texture_id);
        check(&mut gallery, &visible)?;
        gallery.core.atlas.handle_device_lost(&gallery.context);
        for (id,t) in &mut visible {
            *t=insert(&gallery,*id,t.bounds.size)?;
        }
        check(&mut gallery,&visible)?;
        drop(gallery);
