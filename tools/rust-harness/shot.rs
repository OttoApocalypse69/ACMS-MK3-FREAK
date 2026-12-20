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
        repeat: bool,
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
            let repeat = d.options.wrap_mode == egui::TextureWrapMode::Repeat;
            match d.pos {
                None => {
                    textures.insert(*id, Tex { w, h, px: src, linear, repeat });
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
        // The sampler's address mode: clamp to the edge, or wrap around (Repeat).
        let wrap = |i: i64, n: usize| -> usize {
            if t.repeat { i.rem_euclid(n as i64) as usize } else { i.clamp(0, n as i64 - 1) as usize }
        };
        if !t.linear {
            let x = wrap((u * t.w as f32).floor() as i64, t.w);
            let y = wrap((v * t.h as f32).floor() as i64, t.h);
            return t.px[y * t.w + x];
        }
        let px = u * t.w as f32 - 0.5;
        let py = v * t.h as f32 - 0.5;
        let fx = px - px.floor();
        let fy = py - py.floor();
        let x0 = px.floor() as i64;
        let y0 = py.floor() as i64;
        let get = |x: i64, y: i64| {
            t.px[wrap(y, t.h) * t.w + wrap(x, t.w)]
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

    // Positions and clip rects are in points: scaled by ppp to physical pixels, as the
    // renderer's vertex shader and scissor do.
    fn rasterize(prims: &[ClippedPrimitive], textures: &HashMap<TextureId, Tex>, w: usize, h: usize, ppp: f32, clear: [f32; 4], fixed: bool) -> Vec<[f32; 4]> {
        let mut fb = vec![clear; w * h];
        for p in prims {
            let Primitive::Mesh(mesh) = &p.primitive else { continue };
            let Some(tex) = textures.get(&mesh.texture_id) else { continue };
            let c = p.clip_rect;
            let x0 = ((c.min.x * ppp).round() as i64).clamp(0, w as i64);
            let y0 = ((c.min.y * ppp).round() as i64).clamp(0, h as i64);
            let x1 = ((c.max.x * ppp).round() as i64).clamp(x0, w as i64);
            let y1 = ((c.max.y * ppp).round() as i64).clamp(y0, h as i64);
            for tri in mesh.indices.chunks_exact(3) {
                let v = [mesh.vertices[tri[0] as usize], mesh.vertices[tri[1] as usize], mesh.vertices[tri[2] as usize]];
                let (ax, ay, bx, by, cx, cy) = (v[0].pos.x * ppp, v[0].pos.y * ppp, v[1].pos.x * ppp, v[1].pos.y * ppp, v[2].pos.x * ppp, v[2].pos.y * ppp);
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

    // Line format read by the FREAK paint tests (tests/samples/screens/README.md).
    fn f(x: f32) -> String { format!("{}", x as f64) }
    fn col(c: egui::Color32) -> String { let a = c.to_array(); format!("{:02x}{:02x}{:02x}{:02x}", a[0], a[1], a[2], a[3]) }
    fn tex(t: TextureId) -> String { match t { TextureId::Managed(n) => format!("m{n}"), TextureId::User(n) => format!("u{n}") } }
    fn kind(k: egui::StrokeKind) -> u8 { match k { egui::StrokeKind::Inside => 0, egui::StrokeKind::Middle => 1, egui::StrokeKind::Outside => 2 } }
    fn rect_s(r: egui::Rect) -> String { format!("{} {} {} {}", f(r.min.x), f(r.min.y), f(r.max.x), f(r.max.y)) }
    fn mesh_s(m: &egui::epaint::Mesh) -> String {
        let mut o = format!("{} {}", tex(m.texture_id), m.vertices.len());
        for v in &m.vertices { o += &format!(" {} {} {} {} {}", f(v.pos.x), f(v.pos.y), f(v.uv.x), f(v.uv.y), col(v.color)); }
        o += &format!(" {}", m.indices.len());
        for i in &m.indices { o += &format!(" {i}"); }
        o
    }
    fn dump_shapes(shapes: &[egui::epaint::ClippedShape]) -> String {
        use egui::epaint::Shape;
        let mut o = String::new();
        fn one(o: &mut String, shape: &Shape) {
            match shape {
                Shape::Noop => {}
                Shape::Vec(v) => for s in v { one(o, s) },
                Shape::Rect(r) => {
                    let c = r.corner_radius;
                    let (bt, uv) = match &r.brush { Some(b) => (tex(b.fill_texture_id), rect_s(b.uv)), None => ("-".to_string(), "0 0 0 0".to_string()) };
                    let rp = match r.round_to_pixels { None => -1, Some(false) => 0, Some(true) => 1 };
                    *o += &format!("rect {} {} {} {} {} {} {} {} {} {} {} {} {} {}\n", rect_s(r.rect), c.nw, c.ne, c.sw, c.se, col(r.fill), f(r.stroke.width), col(r.stroke.color), kind(r.stroke_kind), rp, f(r.blur_width), bt, uv, f(r.angle));
                }
                Shape::LineSegment { points, stroke } => {
                    *o += &format!("seg {} {} {} {} {} {}\n", f(points[0].x), f(points[0].y), f(points[1].x), f(points[1].y), f(stroke.width), col(stroke.color));
                }
                Shape::Circle(c) => {
                    *o += &format!("circle {} {} {} {} {} {}\n", f(c.center.x), f(c.center.y), f(c.radius), col(c.fill), f(c.stroke.width), col(c.stroke.color));
                }
                Shape::Path(p) => {
                    let sc = match &p.stroke.color { egui::epaint::ColorMode::Solid(c) => col(*c), _ => panic!("uv path colour") };
                    *o += &format!("path {} {} {} {} {} {}", p.closed as u8, col(p.fill), f(p.stroke.width), sc, kind(p.stroke.kind), p.points.len());
                    for q in &p.points { *o += &format!(" {} {}", f(q.x), f(q.y)); }
                    *o += "\n";
                }
                Shape::Mesh(m) => { *o += &format!("mesh {}\n", mesh_s(m)); }
                Shape::Text(t) => {
                    let g = &t.galley;
                    let ov = match t.override_text_color { Some(c) => col(c), None => "-".to_string() };
                    *o += &format!("text {} {} {} {} {} {} {} {} {}\n", f(t.pos.x), f(t.pos.y), ov, col(t.fallback_color), f(t.opacity_factor), f(t.angle), f(t.underline.width), col(t.underline.color), g.rows.len());
                    for r in &g.rows {
                        *o += &format!("row {} {} {} {} {} {}\n", f(r.pos.x), f(r.pos.y), rect_s(r.row.visuals.mesh_bounds), r.row.visuals.glyph_vertex_range.start, r.row.visuals.glyph_vertex_range.end, mesh_s(&r.row.visuals.mesh));
                    }
                }
                other => panic!("shape not dumped: {other:?}"),
            }
        }
        for c in shapes {
            o += &format!("clip {}\n", rect_s(c.clip_rect));
            one(&mut o, &c.shape);
        }
        o
    }

    // Every galley in the frame: its job and what the layout made of it (galleys.lines).
    fn dump_galleys(shapes: &[egui::epaint::ClippedShape]) -> String {
        use egui::epaint::Shape;
        fn hex(s: &str) -> String { if s.is_empty() { "-".to_string() } else { s.bytes().map(|b| format!("{b:02x}")).collect() } }
        fn stroke(s: egui::Stroke) -> String { format!("{} {}", f(s.width), col(s.color)) }
        fn align(a: egui::Align) -> u8 { match a { egui::Align::Min => 0, egui::Align::Center => 1, egui::Align::Max => 2 } }
        fn one(o: &mut String, shape: &Shape) {
            match shape {
                Shape::Vec(v) => for s in v { one(o, s) },
                Shape::Text(t) => {
                    let g = &t.galley;
                    let j = &g.job;
                    let rows = if j.wrap.max_rows == usize::MAX { -1 } else { j.wrap.max_rows as i64 };
                    let over = j.wrap.overflow_character.map_or(-1, |c| c as i64);
                    *o += &format!("job {} {} {} {} {} {} {} {} {} {} {} {}\n", hex(&j.text), f(j.wrap.max_width), rows, j.wrap.break_anywhere as u8, over,
                        f(j.first_row_min_height), j.break_on_newline as u8, align(j.halign), j.justify as u8, j.round_output_to_gui as u8, j.keep_trailing_whitespace as u8, j.sections.len());
                    for s in &j.sections {
                        let fm = &s.format;
                        let fam = match &fm.font_id.family { egui::FontFamily::Proportional => 0, egui::FontFamily::Monospace => 1, other => panic!("family {other:?}") };
                        *o += &format!("sec {} {} {} {} {} {} {} {} {} {} {} {} {} {}\n", f(s.leading_space), s.byte_range.start.0, s.byte_range.end.0, f(fm.font_id.size), fam, col(fm.color),
                            f(fm.extra_letter_spacing), fm.line_height.map_or(-1.0, |h| h as f64), col(fm.background), f(fm.expand_bg), fm.italics as u8, stroke(fm.underline), stroke(fm.strikethrough), align(fm.valign));
                    }
                    *o += &format!("galley {} {} {} {} {} {} {}\n", f(g.pixels_per_point), rect_s(g.rect), rect_s(g.mesh_bounds), g.elided as u8, f(g.intrinsic_size().x), f(g.intrinsic_size().y), g.rows.len());
                    for r in &g.rows {
                        *o += &format!("grow {} {} {} {} {} {} {} {}\n", f(r.pos.x), f(r.pos.y), f(r.row.size.x), f(r.row.size.y), r.ends_with_newline as u8, r.row.glyphs.len(), r.row.visuals.glyph_index_start, r.row.visuals.mesh.vertices.len());
                        for gl in &r.row.glyphs {
                            let u = gl.uv_rect;
                            *o += &format!("glyph {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}\n", gl.chr as u32, f(gl.pos.x), f(gl.pos.y), f(gl.advance_width), f(gl.line_height),
                                f(gl.font_face_height), f(gl.font_face_ascent), f(gl.font_height), f(gl.font_ascent), f(u.offset.x), f(u.offset.y), f(u.size.x), f(u.size.y), u.min[0], u.min[1], u.max[0], u.max[1], gl.first_vertex);
                        }
                    }
                }
                _ => {}
            }
        }
        let mut o = String::new();
        for c in shapes { one(&mut o, &c.shape); }
        o
    }

    #[test]
    fn dump_shot() {
        // SHOT_SCENE picks what the app shows: "start" (default) or "doc" (a new 64 x 64
        // sprite). SHOT_OUT is the output folder.
        let out_dir = std::env::var("SHOT_OUT").unwrap_or_else(|_| "/tmp/rust-shot".to_owned());
        let out = std::path::Path::new(&out_dir);
        std::fs::create_dir_all(out).unwrap();
        let ctx = egui::Context::default();
        let mut app = AcmsApp::new(&ctx, Paths::default()).unwrap();
        let scene = std::env::var("SHOT_SCENE").unwrap_or_else(|_| "start".to_owned());
        if scene == "doc" {
            let params = Params::new().with("width", 64_u32).with("height", 64_u32);
            commands::run(&app.registry, &mut app.state, "file.new", &params);
        }
        // commands.txt: the registry in order (id, name, runs without params, hidden).
        let listed: Vec<String> = app
            .registry
            .iter()
            .map(|c| format!("{}\t{}\t{}\t{}", c.id(), c.name(), c.runs_without_params(), c.is_hidden()))
            .collect();
        std::fs::write(out.join("commands.txt"), listed.join("\n") + "\n").unwrap();
        let mut textures = HashMap::new();
        // SHOT_EVENTS: input for given passes, ";"-separated "<pass> <event> <args>":
        //   move x y | press b | release b (b: 0 primary, 1 secondary, 2 middle; at the
        //   last pointer position) | gone | wheel line|point|page dx dy | key <Key name> 0|1
        //   | text <chars> | mods <alt ctrl shift command bits>
        //   | run <command id> (run without params before the pass, like a menu click)
        let script = std::env::var("SHOT_EVENTS").unwrap_or_default();
        let mut pointer = Pos2::ZERO;
        let mut mods = egui::Modifiers::default();
        let mut events_at: Vec<Vec<egui::Event>> = Vec::new();
        let mut commands_at: Vec<Vec<String>> = Vec::new();
        for item in script.split(';').map(str::trim).filter(|s| !s.is_empty()) {
            let w: Vec<&str> = item.split_whitespace().collect();
            let pass: usize = w[0].parse().unwrap();
            let num = |k: usize| -> f32 { w[k].parse().unwrap() };
            let button = |k: usize| match w[k] { "0" => egui::PointerButton::Primary, "1" => egui::PointerButton::Secondary, _ => egui::PointerButton::Middle };
            if w[1] == "run" {
                if commands_at.len() <= pass { commands_at.resize_with(pass + 1, Vec::new); }
                commands_at[pass].push(w[2].to_owned());
                continue;
            }
            let ev = match w[1] {
                "move" => { pointer = egui::pos2(num(2), num(3)); egui::Event::PointerMoved(pointer) }
                "press" | "release" => egui::Event::PointerButton { pos: pointer, button: button(2), pressed: w[1] == "press", modifiers: mods },
                "gone" => egui::Event::PointerGone,
                "wheel" => egui::Event::MouseWheel {
                    unit: match w[2] { "line" => egui::MouseWheelUnit::Line, "page" => egui::MouseWheelUnit::Page, _ => egui::MouseWheelUnit::Point },
                    delta: egui::vec2(num(3), num(4)),
                    phase: egui::TouchPhase::Move,
                    modifiers: mods,
                },
                "key" => egui::Event::Key { key: egui::Key::from_name(w[2]).unwrap(), physical_key: None, pressed: w[3] == "1", repeat: false, modifiers: mods },
                "text" => egui::Event::Text(w[2..].join(" ")),
                "mods" => {
                    let b: u32 = w[2].parse().unwrap();
                    mods = egui::Modifiers { alt: b & 1 != 0, ctrl: b & 2 != 0, shift: b & 4 != 0, mac_cmd: false, command: b & 8 != 0 };
                    egui::Event::ModifiersChanged(mods)
                }
                other => panic!("SHOT_EVENTS: unknown event {other}"),
            };
            if events_at.len() <= pass { events_at.resize_with(pass + 1, Vec::new); }
            events_at[pass].push(ev);
        }
        let input = |i: usize| RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(1280.0, 800.0))),
            time: Some(i as f64 / 60.0),
            events: events_at.get(i).cloned().unwrap_or_default(),
            ..Default::default()
        };
        // SHOT_UI_SCALE: the interface size (prefs ui_scale = egui's zoom factor), in force
        // from the second pass. The frame is then rendered at that many pixels per point.
        if let Some(scale) = std::env::var("SHOT_UI_SCALE").ok().and_then(|v| v.parse().ok()) {
            app.state.prefs.ui_scale = scale;
        }
        let passes: usize = std::env::var("SHOT_PASSES").ok().and_then(|v| v.parse().ok()).unwrap_or(120);
        let mut last = None;
        for i in 0..passes {
            for id in commands_at.get(i).cloned().unwrap_or_default() {
                app.run_command(&id, &Params::new());
            }
            let output = ctx.run_ui(input(i), |ui| app.frame(ui));
            apply(&mut textures, &output.textures_delta);
            last = Some(output);
        }
        let output = last.unwrap();
        std::fs::write(out.join("shapes.txt"), format!("{:#?}", output.shapes)).unwrap();
        std::fs::write(out.join("shapes.lines"), dump_shapes(&output.shapes)).unwrap();
        std::fs::write(out.join("galleys.lines"), dump_galleys(&output.shapes)).unwrap();
        for (id, t) in &textures {
            let mut bytes = Vec::new();
            for p in &t.px { for i in 0..4 { bytes.push((p[i] * 255.0).round() as u8); } }
            let img = acms_core::image::Image::from_rgba_bytes(t.w as u32, t.h as u32, &bytes).unwrap();
            let mut png = Vec::new();
            acms_io::png::encode_png(&img, &mut png).unwrap();
            let lin = if t.linear { "linear" } else { "nearest" };
            std::fs::write(out.join(format!("tex-{}-{lin}.png", tex(*id))), png).unwrap();
        }
        std::fs::write(out.join("pixels_per_point.txt"), format!("{}\n", output.pixels_per_point)).unwrap();
        let prims = ctx.tessellate(output.shapes.clone(), output.pixels_per_point);
        let mut pl = String::new();
        for p in &prims {
            if let Primitive::Mesh(m) = &p.primitive { pl += &format!("prim {} {}\n", rect_s(p.clip_rect), mesh_s(m)); }
        }
        std::fs::write(out.join("prims.lines"), pl).unwrap();
        for (fixed, name) in [(false, "soft.png"), (true, "soft8.png")] {
            let fw = (1280.0 * output.pixels_per_point).round() as usize;
            let fh = (800.0 * output.pixels_per_point).round() as usize;
            let fb = rasterize(&prims, &textures, fw, fh, output.pixels_per_point, [0.0, 0.0, 0.0, 1.0], fixed);
            let mut bytes = Vec::new();
            for p in &fb { for i in 0..4 { bytes.push((p[i] * 255.0).round() as u8); } }
            let img = acms_core::image::Image::from_rgba_bytes(fw as u32, fh as u32, &bytes).unwrap();
            let mut png = Vec::new();
            acms_io::png::encode_png(&img, &mut png).unwrap();
            std::fs::write(out.join(name), png).unwrap();
        }
    }
}
