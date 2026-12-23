use criterion::measurement::Measurement;
use gpui::{
    AtlasKey, Bounds, ContentMask, Corners, DevicePixels, FontId, GlyphId, ImageId, MonochromeSprite,
    PaintedPath, PathBuilder, PlatformHeadlessRenderer, Point, PolychromeSprite, Quad, RenderGlyphParams,
    RenderImageParams, ScaledPixels, Scene, Shadow, TransformationMatrix, Underline, point, px, size,
};
use gpui_renderer_wgpu::WgpuHeadlessRenderer;
use std::{borrow::Cow, time::Instant};

fn rect(x:f32,y:f32,w:f32,h:f32)->Bounds<ScaledPixels>{
    Bounds::new(point(ScaledPixels(x), ScaledPixels(y)),size(ScaledPixels(w),ScaledPixels(h)))
}

fn main() -> anyhow::Result<()> {
    let count: usize = std::env::args().nth(1).unwrap().parse()?;
    let mut renderer = WgpuHeadlessRenderer::new()?;
    let measurement = gpui::BenchMeasurement::from_env()?;
    println!("adapter {:?} textures={}",renderer.adapter_info(),renderer.local_texture_path());
    let atlas = renderer.sprite_atlas();
    let mut tiles = Vec::new();
    let viewport = size(DevicePixels(640), DevicePixels(640));
    let color = |i: usize| [(2 * i + 1) as u8, 15, 73, 255];
    for i in 0..100 {
        let key = AtlasKey::Image(RenderImageParams { image_id: ImageId(i), frame_index: 0 });
        tiles.push(atlas.get_or_insert_with(key, &mut || {
            Ok(Some((size(DevicePixels(52), DevicePixels(52)),Cow::Owned(color(i).repeat(52 * 52)))))
        })?.unwrap());
    }
    let glyph_key = AtlasKey::Glyph(RenderGlyphParams {
        font_id: FontId(0), glyph_id: GlyphId(1), font_size: px(12.), subpixel_variant: Point::default(),
        scale_factor: 1.0, is_emoji:false, subpixel_rendering:false, dilation:0,
    });
    let glyph = atlas.get_or_insert_with(glyph_key, &mut || {
        Ok(Some((size(DevicePixels(8),DevicePixels(8)),Cow::Owned(vec![225;64]))))
    })?.unwrap();
    let mask=ContentMask {bounds:rect(0.,0.,640.,640.)};
    for (name, arrays, partial) in [("images",1,false),("labels",3,false),("cards",5,false),("paths",8,false),("damaged",8,true)] {
        let mut frames=Vec::new();
        let damage=partial.then(|| Bounds::new(point(DevicePixels(0),DevicePixels(0)),size(DevicePixels(128),DevicePixels(128))));
        let mut checksum=0usize;
        for n in 0..16usize {
            let mut scene=Scene::default();
            for i in 0..100usize {
                let x=(i % 10 * 64) as f32;
                let y=(i / 10 * 64) as f32;
                let j=if !partial || (i<20 && i%10<2) {(i+n)%100} else {i};
                if arrays>=5 {
                    scene.insert_primitive(Shadow {
                        blur_radius: ScaledPixels(2.),bounds:rect(x,y,64.,64.),shape_bounds:rect(x+3.,y+3.,58.,58.),
                        content_mask: mask, color:gpui::hsla(0.,0.,0.4,0.5),corner_radii:Default::default(),
                        shape_corner_radii:Default::default(),inset:Default::default(),order:0,corner_curve:Default::default(),pad:0,
                    });
                }
                if arrays>=3 {
                    scene.insert_primitive(Quad {
                        bounds:rect(x+3.,y+3.,58.,58.),content_mask:mask,background:gpui::rgb(0x263344).into(),..Default::default()
                    });
                }
                scene.insert_primitive(PolychromeSprite {
                    order:0,pad:0,tile:tiles[j],grayscale:false.into(),opacity:1.,bounds:rect(x+6.,y+6.,52.,52.),
                    content_mask:mask,corner_radii:Corners::default(),corner_curve:Default::default(),
                });
                if arrays>=3 {
                    scene.insert_primitive(MonochromeSprite {
                        order:0,animation:Default::default(),tile:glyph,bounds:rect(x+9.,y+10.,8.,8.),
                        content_mask:mask,color:gpui::white(),transformation:TransformationMatrix::unit(),
                    });
                }
                if arrays>=5 {
                    scene.insert_primitive(Underline {
                        order:0, wave_thickness:ScaledPixels(2.), thickness:ScaledPixels(2.), bounds:rect(x+9.,y+18.,18.,2.),
                        content_mask:mask, color:gpui::rgb(0xeaeae9).into(), wavy:Default::default(),
                    });
                }
                if arrays>=8 && i%5==0 {
                    let mut path=PathBuilder::fill();
                    path.move_to(point(px(x+42.),px(y+49.)));
                    path.line_to(point(px(x+49.),px(y+46.)));
                    path.line_to(point(px(x+44.),px(y+54.)));
                    path.close();
                    let all=ContentMask{bounds:Bounds::new(Point::default(),size(px(640.),px(640.)))};
                    scene.insert_primitive(PaintedPath::new(path.build()?,1.,all,gpui::rgb(0x44abfc).into()));
                }
            }
            scene.finish();
            let pixels = renderer.render_scene_to_image(&scene,viewport)?;
            for i in 0..100usize {
                let j=if !partial || (i<20 && i%10<2) {(i+n)%100} else {i};
                let pos=(i/10*64+32)*640+(i%10*64+32);
                assert_eq!(pixels.pixels()[pos],color(j));
            }
            if partial && n>0 {
                renderer.render_scene_to_image(&frames[n-1],viewport)?;
                renderer.render_scene_damaged(&scene,viewport,damage)?;
                let updated=renderer.last_pixels_for_comparison()?;
                assert_eq!(updated.pixels(),pixels.pixels());
            }
            for (ix,pixel) in pixels.pixels().iter().enumerate() {
                checksum=checksum.wrapping_add((ix+1)*u32::from_le_bytes(*pixel) as usize);
            }
            frames.push(scene);
        }
        let mut samples=Vec::with_capacity(count);
        let mut cycles=Vec::with_capacity(count);
        let mut gpu=Vec::new();
        for k in 0..count+96 {
            let frame=&frames[k%frames.len()];
            let start=Instant::now();
            measurement.start();
            renderer.render_scene_damaged(frame,viewport,damage)?;
            let cycle=measurement.end(());
            let ns=start.elapsed().as_nanos() as u64;
            if k>=96 {samples.push(ns); cycles.push(cycle as u64);}
            if k%3==2 {renderer.local_wait()?;}
        }
        renderer.local_wait()?;
        if !partial {
            for k in 0..count.min(384) {
                renderer.render_scene(&frames[k%frames.len()],viewport)?;
                if k%3==2 {renderer.local_wait()?;}
            }
            gpu=renderer.take_gpu_stats()?.frame_times.into_iter().map(|d| d.as_nanos() as u64).collect();
        }
        renderer.local_wait()?;
        for (metric,mut data) in [("cpu",cycles),("wall",samples),("gpu",gpu)] {
            if data.is_empty(){continue;}
            data.sort_unstable();
            let p=|i:usize|data[(i*data.len()).div_ceil(100)-1];
            println!("{name} {metric} {} {} {} {} {checksum}",data.len(),p(50),p(95),p(99));
        }
    }
    Ok(())
}