// Appended to crates/acms-app/src/app.rs of ACMS mk3 v0.4.2 (then removed again) by
// tools/rust-harness/run.sh. Runs the app headless, renders its meshes the way egui-wgpu
// does on a gamma framebuffer, and dumps what each stage produced.

#[cfg(test)]
mod shot {
    use super::*;
    use egui::epaint::{ClippedPrimitive, ImageData, Primitive, TextureId};
    use egui::{Pos2, RawInput};
    use std::collections::HashMap;

    struct Tex {
        w: usize,
        h: usize,
        px: Vec<[f32; 4]>,
        linear: bool,
    }

    fn apply(textures: &mut HashMap<TextureId, Tex>, delta: &egui::TexturesDelta) {
        for (id, deltas) in &delta.set {
          for d in deltas.iter() {
            let (w, h, src): (usize, usize, Vec<[f32; 4]>) = match &d.image {
                ImageData::Color(img) => (
                    img.size[0],
                    img.size[1],
                    img.pixels.iter().map(|c| {
                        let a = c.to_array();
                        [a[0] as f32 / 255.0, a[1] as f32 / 255.0, a[2] as f32 / 255.0, a[3] as f32 / 255.0]
                    }).collect(),
                ),
            };
            let linear = d.options.magnification == egui::TextureFilter::Linear;
            match d.pos {
                None => {
                    textures.insert(*id, Tex { w, h, px: src, linear });
                }
                Some([x0, y0]) => {
                    let t = textures.get_mut(id).unwrap();
                    for y in 0..h {
                        for x in 0..w {
                            t.px[(y0 + y) * t.w + x0 + x] = src[y * w + x];
                        }
                    }
                }
            }
          }
        }
    }

    fn sample(t: &Tex, u: f32, v: f32) -> [f32; 4] {
        if !t.linear {
            let x = ((u * t.w as f32).floor() as i64).clamp(0, t.w as i64 - 1) as usize;
            let y = ((v * t.h as f32).floor() as i64).clamp(0, t.h as i64 - 1) as usize;
            return t.px[y * t.w + x];
        }
        let px = u * t.w as f32 - 0.5;
        let py = v * t.h as f32 - 0.5;
        let fx = px - px.floor();
        let fy = py - py.floor();
        let x0 = px.floor() as i64;
        let y0 = py.floor() as i64;
        let get = |x: i64, y: i64| {
            let x = x.clamp(0, t.w as i64 - 1) as usize;
            let y = y.clamp(0, t.h as i64 - 1) as usize;
            t.px[y * t.w + x]
        };
        let (a, b, c, d) = (get(x0, y0), get(x0 + 1, y0), get(x0, y0 + 1), get(x0 + 1, y0 + 1));
        let mut out = [0.0; 4];
        for i in 0..4 {
            let top = a[i] + (b[i] - a[i]) * fx;
            let bottom = c[i] + (d[i] - c[i]) * fx;
            out[i] = top + (bottom - top) * fy;
        }
        out
    }

    fn noise(x: f32, y: f32) -> f32 {
        let f = 0.06711056 * x + 0.00583715 * y;
        let g = 52.9829189 * (f - f.floor());
        g - g.floor()
    }

    fn rasterize(prims: &[ClippedPrimitive], textures: &HashMap<TextureId, Tex>, w: usize, h: usize, clear: [f32; 4], fixed: bool) -> Vec<[f32; 4]> {
        let mut fb = vec![clear; w * h];
        for p in prims {
            let Primitive::Mesh(mesh) = &p.primitive else { continue };
            let Some(tex) = textures.get(&mesh.texture_id) else { continue };
            let c = p.clip_rect;
            let x0 = (c.min.x.round() as i64).clamp(0, w as i64);
            let y0 = (c.min.y.round() as i64).clamp(0, h as i64);
            let x1 = (c.max.x.round() as i64).clamp(x0, w as i64);
            let y1 = (c.max.y.round() as i64).clamp(y0, h as i64);
            for tri in mesh.indices.chunks_exact(3) {
                let v = [mesh.vertices[tri[0] as usize], mesh.vertices[tri[1] as usize], mesh.vertices[tri[2] as usize]];
                let (ax, ay, bx, by, cx, cy) = (v[0].pos.x, v[0].pos.y, v[1].pos.x, v[1].pos.y, v[2].pos.x, v[2].pos.y);
                let area = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
                if area == 0.0 { continue; }
                let minx = (ax.min(bx).min(cx).floor() as i64).max(x0);
                let maxx = (ax.max(bx).max(cx).ceil() as i64).min(x1);
                let miny = (ay.min(by).min(cy).floor() as i64).max(y0);
                let maxy = (ay.max(by).max(cy).ceil() as i64).min(y1);
                for py in miny..maxy {
                    for px in minx..maxx {
                        let sx = px as f32 + 0.5;
                        let sy = py as f32 + 0.5;
                        let mut w0 = (cx - bx) * (sy - by) - (cy - by) * (sx - bx);
                        let mut w1 = (ax - cx) * (sy - cy) - (ay - cy) * (sx - cx);
                        let mut w2 = (bx - ax) * (sy - ay) - (by - ay) * (sx - ax);
                        if area < 0.0 { w0 = -w0; w1 = -w1; w2 = -w2; }
                        // Top-left fill rule, as the rasterizers of Vulkan drivers use it.
                        let sg = if area < 0.0 { -1.0 } else { 1.0 };
                        let inside = |w: f32, gx: f32, gy: f32| w > 0.0 || (w == 0.0 && (gx * sg > 0.0 || (gx == 0.0 && gy * sg > 0.0)));
                        if !inside(w0, -(cy - by), cx - bx) || !inside(w1, -(ay - cy), ax - cx) || !inside(w2, -(by - ay), bx - ax) { continue; }
                        let s = w0 + w1 + w2;
                        let (l0, l1, l2) = (w0 / s, w1 / s, w2 / s);
                        let col = |i: usize| {
                            let f = |vv: &egui::epaint::Vertex| vv.color.to_array()[i] as f32 / 255.0;
                            l0 * f(&v[0]) + l1 * f(&v[1]) + l2 * f(&v[2])
                        };
                        let u = l0 * v[0].uv.x + l1 * v[1].uv.x + l2 * v[2].uv.x;
                        let vv = l0 * v[0].uv.y + l1 * v[1].uv.y + l2 * v[2].uv.y;
                        let t = sample(tex, u, vv);
                        let mut src = [col(0) * t[0], col(1) * t[1], col(2) * t[2], col(3) * t[3]];
                        let n = (noise(sx, sy) - 0.5) * 0.95 / 255.0;
                        for i in 0..3 { src[i] += n; }
                        let d = &mut fb[py as usize * w + px as usize];
                        if fixed {
                            // llvmpipe blends unorm8 targets in 8-bit fixed point
                            let q = |x: f32| (x.clamp(0.0, 1.0) * 255.0 + 0.5).floor() as u32;
                            let mul = |a: u32, b: u32| { let t = a * b + 128; (t + (t >> 8)) >> 8 };
                            let sa = q(src[3]);
                            let mut o = [0.0f32; 4];
                            for i in 0..4 {
                                let s8 = q(src[i]);
                                let d8 = q(d[i]);
                                let v = if i < 3 { s8 + mul(d8, 255 - sa) } else { mul(s8, 255 - d8) + d8 };
                                o[i] = v.min(255) as f32 / 255.0;
                            }
                            *d = o;
                            continue;
                        }
                        for i in 0..3 { d[i] = (src[i] + d[i] * (1.0 - src[3])).clamp(0.0, 1.0); }
                        d[3] = (src[3] * (1.0 - d[3]) + d[3]).clamp(0.0, 1.0);
                        for i in 0..4 { d[i] = (d[i] * 255.0).round() / 255.0; }
                    }
                }
            }
        }
        fb
    }

    #[test]
    fn dump_shot() {
        let out = std::path::Path::new("/tmp/rust-shot");
        std::fs::create_dir_all(out).unwrap();
        let ctx = egui::Context::default();
        let mut app = AcmsApp::new(&ctx, Paths::default()).unwrap();
        let mut textures = HashMap::new();
        let input = |i: usize| RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(1280.0, 800.0))),
            time: Some(i as f64 / 60.0),
            ..Default::default()
        };
        let passes: usize = std::env::var("SHOT_PASSES").ok().and_then(|v| v.parse().ok()).unwrap_or(120);
        let mut last = None;
        for i in 0..passes {
            let output = ctx.run_ui(input(i), |ui| app.frame(ui));
            apply(&mut textures, &output.textures_delta);
            last = Some(output);
        }
        let output = last.unwrap();
        std::fs::write(out.join("shapes.txt"), format!("{:#?}", output.shapes)).unwrap();
        let prims = ctx.tessellate(output.shapes.clone(), output.pixels_per_point);
        for (fixed, name) in [(false, "soft.png"), (true, "soft8.png")] {
            let fb = rasterize(&prims, &textures, 1280, 800, [0.0, 0.0, 0.0, 1.0], fixed);
            let mut bytes = Vec::new();
            for p in &fb { for i in 0..4 { bytes.push((p[i] * 255.0).round() as u8); } }
            let img = acms_core::image::Image::from_rgba_bytes(1280, 800, &bytes).unwrap();
            let mut png = Vec::new();
            acms_io::png::encode_png(&img, &mut png).unwrap();
            std::fs::write(out.join(name), png).unwrap();
        }
    }
}
