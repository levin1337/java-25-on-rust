//! sun.java2d.* natives — software 2D pipeline (span iterators, disposers).
//!
//! ShapeSpanIterator is ported as a real scanline rasterizer: path segments
//! (move/line/quad/cubic/close) are flattened to edges and `nextSpan` emits
//! pixel spans per scanline using the PathIterator winding rule
//! (WIND_EVEN_ODD=0, WIND_NON_ZERO=1), matching sun.java2d.pipe.SpanIterator
//! semantics (spanbox = {x0, y, x1, y+1} in device pixels).

use crate::share::classfile::classLoader::ClassLoader;
use crate::share::interpreter::bytecodeInterpreter::Value;
use crate::share::oops::typeArrayOop::TypeArrayOop;
use crate::share::runtime::javaCalls::{JavaCallArguments, JavaCalls};
use std::collections::{HashMap, VecDeque};
use std::io;
use std::sync::Mutex;

// ---------------- ShapeSpanIterator ----------------

#[derive(Clone, Copy)]
struct Edge { x0: f32, y0: f32, x1: f32, y1: f32, dir: i32 }

struct SpanIter {
    edges: Vec<Edge>,
    open: Option<(f32, f32)>,       // current subpath start
    cur: Option<(f32, f32)>,        // current point
    rule: i32,                      // 0 = even-odd, 1 = non-zero
    normalize: bool,
    out: (i32, i32, i32, i32),      // lox, loy, hix, hiy
    clip: Option<(i32, i32, i32, i32)>,
    path_box: (i32, i32, i32, i32),
    cur_y: i32,
    spans: Vec<(i32, i32, i32, i32)>, // pending span boxes
    sidx: usize,
    disposed: bool,
}

impl SpanIter {
    fn new() -> Self {
        Self {
            edges: Vec::new(), open: None, cur: None, rule: 0, normalize: false,
            out: (0, 0, 0, 0), clip: None,
            path_box: (0, 0, 0, 0), cur_y: 0,
            spans: Vec::new(), sidx: 0, disposed: false,
        }
    }

    fn quantize(&self, v: f32) -> f32 {
        if self.normalize { (v * 4.0).round() / 4.0 } else { v }
    }

    fn move_to(&mut self, x: f32, y: f32) {
        let (x, y) = (self.quantize(x), self.quantize(y));
        self.open = Some((x, y));
        self.cur = Some((x, y));
        self.rebuild();
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let (x, y) = (self.quantize(x), self.quantize(y));
        if let Some((cx, cy)) = self.cur {
            if (cx, cy) != (x, y) {
                self.edges.push(Edge { x0: cx, y0: cy, x1: x, y1: y, dir: if y > cy { 1 } else { -1 } });
            }
        }
        self.cur = Some((x, y));
        self.rebuild();
    }

    fn close_path(&mut self) {
        if let (Some((sx, sy)), Some((cx, cy))) = (self.open, self.cur) {
            if (sx, sy) != (cx, cy) {
                self.edges.push(Edge { x0: cx, y0: cy, x1: sx, y1: sy, dir: if sy > cy { 1 } else { -1 } });
            }
            self.cur = Some((sx, sy));
        }
        self.open = None;
        self.rebuild();
    }

    fn flatten_quad(&self, p0: (f32,f32), p1: (f32,f32), p2: (f32,f32), depth: u32, out: &mut Vec<(f32,f32)>) {
        // Flatness: distance of control point from chord.
        let dx = p2.0 - p0.0; let dy = p2.1 - p0.1;
        let len = (dx*dx + dy*dy).sqrt();
        let d = if len > 1e-6 { ((p1.0 - p0.0)*dy - (p1.1 - p0.1)*dx).abs() / len } else { 0.0 };
        if depth >= 10 || d < 0.25 {
            out.push(p2); return;
        }
        let m01 = ((p0.0+p1.0)*0.5, (p0.1+p1.1)*0.5);
        let m12 = ((p1.0+p2.0)*0.5, (p1.1+p2.1)*0.5);
        let m = ((m01.0+m12.0)*0.5, (m01.1+m12.1)*0.5);
        self.flatten_quad(p0, m01, m, depth+1, out);
        self.flatten_quad(m, m12, p2, depth+1, out);
    }

    fn flatten_cubic(&self, p0: (f32,f32), p1: (f32,f32), p2: (f32,f32), p3: (f32,f32), depth: u32, out: &mut Vec<(f32,f32)>) {
        let dx = p3.0 - p0.0; let dy = p3.1 - p0.1;
        let len = (dx*dx + dy*dy).sqrt().max(1e-6);
        let d1 = ((p1.0-p0.0)*dy - (p1.1-p0.1)*dx).abs() / len;
        let d2 = ((p2.0-p0.0)*dy - (p2.1-p0.1)*dx).abs() / len;
        if depth >= 12 || d1.max(d2) < 0.25 { out.push(p3); return; }
        let m = |a:(f32,f32),b:(f32,f32)| ((a.0+b.0)*0.5,(a.1+b.1)*0.5);
        let a = m(p0,p1); let b = m(p1,p2); let c = m(p2,p3);
        let ab = m(a,b); let bc = m(b,c); let abc = m(ab,bc);
        self.flatten_cubic(p0, a, ab, abc, depth+1, out);
        self.flatten_cubic(abc, bc, c, p3, depth+1, out);
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32) {
        let p0 = self.cur.unwrap_or((0.0,0.0));
        let p1 = (self.quantize(x1), self.quantize(y1));
        let p2 = (self.quantize(x2), self.quantize(y2));
        let mut pts = Vec::new();
        self.flatten_quad(p0, p1, p2, 0, &mut pts);
        for p in pts { self.line_to_raw(p.0, p.1); }
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x3: f32, y3: f32) {
        let p0 = self.cur.unwrap_or((0.0,0.0));
        let p1 = (self.quantize(x1), self.quantize(y1));
        let p2 = (self.quantize(x2), self.quantize(y2));
        let p3 = (self.quantize(x3), self.quantize(y3));
        let mut pts = Vec::new();
        self.flatten_cubic(p0, p1, p2, p3, 0, &mut pts);
        for p in pts { self.line_to_raw(p.0, p.1); }
    }

    fn line_to_raw(&mut self, x: f32, y: f32) {
        if let Some((cx, cy)) = self.cur {
            if (cx, cy) != (x, y) {
                self.edges.push(Edge { x0: cx, y0: cy, x1: x, y1: y, dir: if y > cy { 1 } else { -1 } });
            }
        }
        self.cur = Some((x, y));
    }

    fn path_done(&mut self) { self.close_path(); }

    fn add_segment(&mut self, seg_type: i32, coords: &[f32]) {
        // PathIterator segment types
        match seg_type {
            0 => self.move_to(coords.get(0).copied().unwrap_or(0.0), coords.get(1).copied().unwrap_or(0.0)),
            1 => self.line_to(coords.get(0).copied().unwrap_or(0.0), coords.get(1).copied().unwrap_or(0.0)),
            2 => self.quad_to(coords.get(0).copied().unwrap_or(0.0), coords.get(1).copied().unwrap_or(0.0),
                              coords.get(2).copied().unwrap_or(0.0), coords.get(3).copied().unwrap_or(0.0)),
            3 => self.curve_to(coords.get(0).copied().unwrap_or(0.0), coords.get(1).copied().unwrap_or(0.0),
                              coords.get(2).copied().unwrap_or(0.0), coords.get(3).copied().unwrap_or(0.0),
                              coords.get(4).copied().unwrap_or(0.0), coords.get(5).copied().unwrap_or(0.0)),
            4 => self.close_path(),
            _ => {}
        }
    }

    fn append_poly(&mut self, xs: &[i32], ys: &[i32], n: usize, xoff: i32, yoff: i32) {
        let n = n.min(xs.len()).min(ys.len());
        if n == 0 { return; }
        self.move_to((xs[0] + xoff) as f32, (ys[0] + yoff) as f32);
        for i in 1..n {
            self.line_to((xs[i] + xoff) as f32, (ys[i] + yoff) as f32);
        }
        self.close_path();
    }

    fn rebuild(&mut self) {
        // Path bbox over edges, clipped later at query time.
        let (mut lox, mut loy, mut hix, mut hiy) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        for e in &self.edges {
            lox = lox.min(e.x0.min(e.x1).floor() as i32);
            loy = loy.min(e.y0.min(e.y1).floor() as i32);
            hix = hix.max(e.x0.max(e.x1).ceil() as i32);
            hiy = hiy.max(e.y0.max(e.y1).ceil() as i32);
        }
        if lox == i32::MAX { (lox, loy, hix, hiy) = (0,0,0,0); }
        self.path_box = (lox, loy, hix, hiy);
        // Reset span generation.
        self.spans.clear(); self.sidx = 0; self.cur_y = self.out.1;
        self.rasterize();
    }

    /// Rasterize all spans once; each entry is a device-pixel box.
    fn rasterize(&mut self) {
        self.spans.clear();
        let (lox, loy, hix, hiy) = self.out;
        let (clox, cloy, chix, chiy) = self.clip.unwrap_or((i32::MIN, i32::MIN, i32::MAX, i32::MAX));
        let y0 = loy.max(cloy).max(0);
        let y1 = hiy.min(chiy).min(self.path_box.3);
        let xl = lox.max(clox);
        let xh = hix.min(chix);
        for y in y0..y1 {
            let yc = y as f32 + 0.5;
            // Collect (x, winding delta) crossings.
            let mut xs: Vec<(f32, i32)> = Vec::new();
            for e in &self.edges {
                let ey0 = e.y0.min(e.y1);
                let ey1 = e.y0.max(e.y1);
                if yc < ey0 || yc >= ey1 { continue; }
                let t = (yc - e.y0) / (e.y1 - e.y0);
                let x = e.x0 + (e.x1 - e.x0) * t;
                xs.push((x, e.dir));
            }
            if xs.is_empty() { continue; }
            xs.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            // Build fill intervals.
            let mut runs: Vec<(f32, f32)> = Vec::new();
            if self.rule == 0 {
                // even-odd: pair crossings
                let mut i = 0;
                while i + 1 < xs.len() {
                    runs.push((xs[i].0, xs[i+1].0));
                    i += 2;
                }
            } else {
                let mut w = 0i32;
                let mut start: Option<f32> = None;
                for &(x, d) in &xs {
                    let before = w;
                    w += d;
                    if before == 0 && w != 0 { start = Some(x); }
                    if before != 0 && w == 0 {
                        if let Some(s) = start.take() { runs.push((s, x)); }
                    }
                }
            }
            for (a, b) in runs {
                if b <= a { continue; }
                // Pixels whose centers fall inside (a, b).
                let px0 = (a - 0.5).ceil() as i32;
                let px1 = (b - 0.5).floor() as i32;
                let sx0 = px0.max(xl);
                let sx1 = (px1 + 1).min(xh); // exclusive
                if sx0 < sx1 {
                    self.spans.push((sx0, y, sx1, y + 1));
                }
            }
        }
    }

    fn next_span(&mut self) -> Option<(i32,i32,i32,i32)> {
        while self.sidx < self.spans.len() {
            let s = self.spans[self.sidx];
            self.sidx += 1;
            return Some(s);
        }
        None
    }
}

static SPAN_ITERS: Mutex<Option<HashMap<usize, SpanIter>>> = Mutex::new(None);

fn iter_for(handle: usize) -> &'static Mutex<Option<HashMap<usize, SpanIter>>> { &SPAN_ITERS }

fn with_iter<R>(handle: usize, f: impl FnOnce(&mut SpanIter) -> R) -> R {
    let mut guard = SPAN_ITERS.lock().unwrap();
    let map = guard.get_or_insert_with(HashMap::new);
    let it = map.entry(handle).or_insert_with(SpanIter::new);
    f(it)
}

// ---------------- array access helpers ----------------

fn read_i32_array(loader: &ClassLoader, v: Value<'_>) -> Vec<i32> {
    if let Value::PrimitiveArray(h) = v {
        let arrays = loader.arrays.borrow();
        if let Some(TypeArrayOop::Int(vals)) = arrays.get(h) {
            return vals.clone();
        }
    }
    Vec::new()
}

fn read_f32_array(loader: &ClassLoader, v: Value<'_>) -> Vec<f32> {
    if let Value::PrimitiveArray(h) = v {
        let arrays = loader.arrays.borrow();
        if let Some(TypeArrayOop::Float(vals)) = arrays.get(h) {
            return vals.clone();
        }
    }
    Vec::new()
}

fn write_i32_array(loader: &ClassLoader, v: Value<'_>, vals: &[i32]) {
    if let Value::PrimitiveArray(h) = v {
        let mut arrays = loader.arrays.borrow_mut();
        if let Some(TypeArrayOop::Int(dst)) = arrays.get_mut(h) {
            for (i, &x) in vals.iter().enumerate() {
                if i < dst.len() { dst[i] = x; }
            }
        }
    }
}

fn obj_handle(v: Value<'_>) -> Option<usize> {
    match v { Value::Object(h) | Value::PrimitiveArray(h) => Some(h), _ => None }
}

// ---------------- object field access ----------------

fn obj_field<'a>(loader: &ClassLoader<'a>, h: usize, name: &[u8], desc: &[u8]) -> Option<Value<'a>> {
    let objects = loader.borrow_objects();
    let obj = objects.get(h)?;
    let slot = obj.klass.instanceField(name, desc).ok()? as usize;
    obj.fields.get(slot).copied()
}

fn set_obj_i32(loader: &ClassLoader, h: usize, name: &[u8], desc: &[u8], v: i32) -> bool {
    let slot = {
        let objects = loader.borrow_objects();
        let Some(obj) = objects.get(h) else { return false };
        match obj.klass.instanceField(name, desc) {
            Ok(s) => s as usize,
            Err(_) => return false,
        }
    };
    let mut objects = loader.borrow_objects_mut();
    let Some(obj) = objects.get_mut(h) else { return false };
    if slot >= obj.fields.len() { return false; }
    obj.fields[slot] = Value::Int(v);
    true
}

/// Mutable access to an int[] TypeArray in place.
fn with_int_array_mut<R>(loader: &ClassLoader, v: Value<'_>, f: impl FnOnce(&mut Vec<i32>) -> R) -> Option<R> {
    if let Value::PrimitiveArray(h) = v {
        let mut arrays = loader.arrays.borrow_mut();
        if let Some(TypeArrayOop::Int(vals)) = arrays.get_mut(h) {
            return Some(f(vals));
        }
    }
    None
}

/// Mutable access to a byte[] TypeArray in place (values are i8 slots).
fn with_byte_array_mut<R>(loader: &ClassLoader, v: Value<'_>, f: impl FnOnce(&mut Vec<u8>) -> R) -> Option<R> {
    if let Value::PrimitiveArray(h) = v {
        let mut arrays = loader.arrays.borrow_mut();
        if let Some(TypeArrayOop::Byte(vals)) = arrays.get_mut(h) {
            // SAFETY-FREE: operate on a byte view via index writes is not
            // possible on Vec<i8>; instead copy semantics kept simple — the
            // caller closure receives a temp Vec<u8> and we write back after.
            let mut tmp: Vec<u8> = vals.iter().map(|&b| b as u8).collect();
            let r = f(&mut tmp);
            for (i, &b) in tmp.iter().enumerate() {
                if i < vals.len() { vals[i] = b as i8; }
            }
            return Some(r);
        }
    }
    None
}

// ---------------- dispatcher ----------------

pub(crate) fn dispatch<'a>(
    owner: &[u8],
    name: &[u8],
    _descriptor: &[u8],
    arguments: &[Value<'a>],
    loader: &ClassLoader<'a>,
    output: &mut dyn std::io::Write,
) -> io::Result<Option<Value<'a>>> {
    match (owner, name) {
        // ---- ShapeSpanIterator (sun.java2d.pipe) ----
        (b"sun/java2d/pipe/ShapeSpanIterator", b"initIDs") => Ok(Some(Value::Null)),
        (b"sun/java2d/pipe/ShapeSpanIterator", b"setNormalize") => {
            if let Some(h) = obj_handle(arguments[0]) {
                let adj = matches!(arguments.get(1), Some(Value::Int(1)) | Some(Value::Long(1)));
                with_iter(h, |it| { it.normalize = adj; it.rebuild(); });
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/pipe/ShapeSpanIterator", b"setOutputAreaXYXY") => {
            if let Some(h) = obj_handle(arguments[0]) {
                let (a,b,c,d) = (i32_arg(arguments,1), i32_arg(arguments,2), i32_arg(arguments,3), i32_arg(arguments,4));
                with_iter(h, |it| {
                    it.out = (a.min(c), b.min(d), a.max(c), b.max(d));
                    it.cur_y = it.out.1; it.rebuild();
                });
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/pipe/ShapeSpanIterator", b"setRule") => {
            if let Some(h) = obj_handle(arguments[0]) {
                let r = i32_arg(arguments, 1);
                with_iter(h, |it| { it.rule = if r == 0 { 0 } else { 1 }; });
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/pipe/ShapeSpanIterator", b"addSegment") => {
            if let Some(h) = obj_handle(arguments[0]) {
                let seg = i32_arg(arguments, 1);
                let coords = read_f32_array(loader, arguments.get(2).copied().unwrap_or(Value::Null));
                with_iter(h, |it| it.add_segment(seg, &coords));
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/pipe/ShapeSpanIterator", b"getPathBox") => {
            if let Some(h) = obj_handle(arguments[0]) {
                let arr = arguments.get(1).copied().unwrap_or(Value::Null);
                let pb = with_iter(h, |it| {
                    let mut b = it.path_box;
                    // clip to output area
                    b.0 = b.0.max(it.out.0); b.1 = b.1.max(it.out.1);
                    b.2 = b.2.min(it.out.2); b.3 = b.3.min(it.out.3);
                    b
                });
                write_i32_array(loader, arr, &[pb.0, pb.1, pb.2, pb.3]);
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/pipe/ShapeSpanIterator", b"intersectClipBox") => {
            if let Some(h) = obj_handle(arguments[0]) {
                let (a,b,c,d) = (i32_arg(arguments,1), i32_arg(arguments,2), i32_arg(arguments,3), i32_arg(arguments,4));
                with_iter(h, |it| {
                    it.clip = Some((a.min(c), b.min(d), a.max(c), b.max(d)));
                    it.rebuild();
                });
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/pipe/ShapeSpanIterator", b"nextSpan") => {
            let h = obj_handle(arguments[0]);
            let arr = arguments.get(1).copied().unwrap_or(Value::Null);
            if let Some(h) = h {
                let span = with_iter(h, |it| it.next_span());
                if let Some((x0,y,x1,y1)) = span {
                    write_i32_array(loader, arr, &[x0, y, x1, y1]);
                    return Ok(Some(Value::Int(1)));
                }
            }
            Ok(Some(Value::Int(0)))
        }
        (b"sun/java2d/pipe/ShapeSpanIterator", b"skipDownTo") => {
            if let Some(h) = obj_handle(arguments[0]) {
                let y = i32_arg(arguments, 1);
                with_iter(h, |it| {
                    if y > it.cur_y { it.cur_y = y; }
                });
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/pipe/ShapeSpanIterator", b"dispose") => {
            if let Some(h) = obj_handle(arguments[0]) {
                let mut guard = SPAN_ITERS.lock().unwrap();
                if let Some(map) = guard.as_mut() { map.remove(&h); }
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/pipe/ShapeSpanIterator", b"moveTo") => {
            if let Some(h) = obj_handle(arguments[0]) {
                let (x,y) = (f32_arg(arguments,1), f32_arg(arguments,2));
                with_iter(h, |it| it.move_to(x, y));
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/pipe/ShapeSpanIterator", b"lineTo") => {
            if let Some(h) = obj_handle(arguments[0]) {
                let (x,y) = (f32_arg(arguments,1), f32_arg(arguments,2));
                with_iter(h, |it| it.line_to(x, y));
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/pipe/ShapeSpanIterator", b"quadTo") => {
            if let Some(h) = obj_handle(arguments[0]) {
                let (x1,y1,x2,y2) = (f32_arg(arguments,1), f32_arg(arguments,2), f32_arg(arguments,3), f32_arg(arguments,4));
                with_iter(h, |it| it.quad_to(x1, y1, x2, y2));
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/pipe/ShapeSpanIterator", b"curveTo") => {
            if let Some(h) = obj_handle(arguments[0]) {
                let c: Vec<f32> = (1..=6).map(|i| f32_arg(arguments, i)).collect();
                with_iter(h, |it| it.curve_to(c[0],c[1],c[2],c[3],c[4],c[5]));
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/pipe/ShapeSpanIterator", b"closePath") => {
            if let Some(h) = obj_handle(arguments[0]) { with_iter(h, |it| it.close_path()); }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/pipe/ShapeSpanIterator", b"pathDone") => {
            if let Some(h) = obj_handle(arguments[0]) { with_iter(h, |it| it.path_done()); }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/pipe/ShapeSpanIterator", b"appendPoly") => {
            if let Some(h) = obj_handle(arguments[0]) {
                let xs = read_i32_array(loader, arguments.get(1).copied().unwrap_or(Value::Null));
                let ys = read_i32_array(loader, arguments.get(2).copied().unwrap_or(Value::Null));
                let n = i32_arg(arguments, 3);
                let (xo, yo) = (i32_arg(arguments, 4), i32_arg(arguments, 5));
                with_iter(h, |it| it.append_poly(&xs, &ys, n as usize, xo, yo));
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/pipe/ShapeSpanIterator", b"getNativeIterator")
        | (b"sun/java2d/pipe/ShapeSpanIterator", b"getNativeConsumer") => {
            // Return the registry handle as an opaque native pointer.
            Ok(Some(Value::Long(obj_handle(arguments[0]).unwrap_or(0) as i64)))
        }

        // ---- sun.awt.image.ImageRepresentation (ICM pixel paths) ----
        // Port of awt_ImageRep.c: setICMpixels writes lut[pix] ints into an
        // IntegerInterleavedRaster; setDiffICM merges palettes via compareLUTs
        // then writes converted indices into a ByteInterleavedRaster.
        (b"sun/awt/image/ImageRepresentation", b"initIDs") => Ok(Some(Value::Null)),
        (b"sun/awt/image/ImageRepresentation", b"setICMpixels") => {
            // (x,y,w,h, lut int[], pix byte[], off, scansize, IntegerComponentRaster)
            let (x, y, w, h) = (i32_arg(arguments, 1), i32_arg(arguments, 2), i32_arg(arguments, 3), i32_arg(arguments, 4));
            if x < 0 || w < 1 || y < 0 || h < 1 {
                return Ok(Some(Value::Int(0)));
            }
            let lut = read_i32_array(loader, arguments.get(5).copied().unwrap_or(Value::Null));
            let pix = read_byte_array(loader, arguments.get(6).copied().unwrap_or(Value::Null));
            let off = i32_arg(arguments, 7);
            let scansize = i32_arg(arguments, 8);
            let Some(ict) = obj_handle(arguments.get(9).copied().unwrap_or(Value::Null)) else {
                return Ok(Some(Value::Int(0)));
            };
            let field_i32 = |name: &[u8]| -> i32 {
                match obj_field(loader, ict, name, b"I") {
                    Some(Value::Int(v)) => v,
                    _ => 0,
                }
            };
            let sstride = field_i32(b"scanlineStride");
            let pstride = field_i32(b"pixelStride");
            let data_offs = read_i32_array(loader, obj_field(loader, ict, b"dataOffsets", b"[I").unwrap_or(Value::Null));
            let Some(&dst_data_off) = data_offs.first() else {
                return Ok(Some(Value::Int(0)));
            };
            // dst int[] lives in field `data` [I
            let data_v = obj_field(loader, ict, b"data", b"[I").unwrap_or(Value::Null);
            let ok = with_int_array_mut(loader, data_v, |dst| {
                let dst_len = dst.len() as i64;
                let pix_len = pix.len() as i64;
                for ry in 0..h {
                    for rx in 0..w {
                        let si = off as i64 + ry as i64 * scansize as i64 + rx as i64;
                        let di = dst_data_off as i64 + (y + ry) as i64 * sstride as i64 + (x + rx) as i64 * pstride as i64;
                        if si < 0 || si >= pix_len || di < 0 || di >= dst_len { return false; }
                        let p = pix[si as usize] as u8 as usize;
                        dst[di as usize] = if p < lut.len() { lut[p] } else { 0 };
                    }
                }
                true
            }).unwrap_or(false);
            Ok(Some(Value::Int(if ok { 1 } else { 0 })))
        }
        (b"sun/awt/image/ImageRepresentation", b"setDiffICM") => {
            // (x,y,w,h, lut int[], transPix, numLut, IndexColorModel,
            //  pix byte[], off, scansize, ByteComponentRaster, chanOff)
            const ALPHA_MASK: u32 = 0xff00_0000;
            let (x, y, w, h) = (i32_arg(arguments, 1), i32_arg(arguments, 2), i32_arg(arguments, 3), i32_arg(arguments, 4));
            if x < 0 || w < 1 || y < 0 || h < 1 {
                return Ok(Some(Value::Int(0)));
            }
            let lut_v = arguments.get(5).copied().unwrap_or(Value::Null);
            let trans_idx = i32_arg(arguments, 6);
            let num_lut = i32_arg(arguments, 7);
            let icm_v = arguments.get(8).copied().unwrap_or(Value::Null);
            let pix = read_byte_array(loader, arguments.get(9).copied().unwrap_or(Value::Null));
            let off = i32_arg(arguments, 10);
            let scansize = i32_arg(arguments, 11);
            let bct_v = arguments.get(12).copied().unwrap_or(Value::Null);
            let dst_data_off = i32_arg(arguments, 13);
            let Some(icm) = obj_handle(icm_v) else { return Ok(Some(Value::Int(0))); };
            let Some(bct) = obj_handle(bct_v) else { return Ok(Some(Value::Int(0))); };
            let map_size = match obj_field(loader, icm, b"map_size", b"I") {
                Some(Value::Int(v)) => v,
                _ => -1,
            };
            let new_lut = read_i32_array(loader, obj_field(loader, icm, b"rgb", b"[I").unwrap_or(Value::Null));
            if !(0..=256).contains(&num_lut) || !(0..=256).contains(&map_size) {
                return Ok(Some(Value::Int(0)));
            }
            let sstride = match obj_field(loader, bct, b"scanlineStride", b"I") { Some(Value::Int(v)) => v, _ => 0 };
            let pstride = match obj_field(loader, bct, b"pixelStride", b"I") { Some(Value::Int(v)) => v, _ => 0 };
            let data_v = obj_field(loader, bct, b"data", b"[B").unwrap_or(Value::Null);
            // Port of compareLUTs: merge new palette into a clone of src lut;
            // write back only on success (JNI_COMMIT on changed, ABORT else).
            let lut_src = read_i32_array(loader, lut_v);
            let mut lut1: Vec<u32> = lut_src.iter().map(|&v| v as u32).collect();
            let lut2: Vec<u32> = new_lut.iter().map(|&v| v as u32).collect();
            let mut cvt = [0u8; 256];
            for i in 0..256 { cvt[i] = i as u8; }
            let mut n1 = num_lut;
            let mut t_idx = trans_idx;
            let mut new_trans = -1i32;
            let mut changed = false;
            let find_idx = |rgb: u32, lut: &[u32], n: i32| -> Option<usize> {
                lut[..n.max(0) as usize].iter().position(|&v| v == rgb)
            };
            for i in 0..map_size.min(256) as usize {
                let cur = lut1.get(i).copied().unwrap_or(0);
                if i as i32 >= n1 || cur != lut2[i] {
                    let rgb = lut2[i];
                    if rgb & ALPHA_MASK == 0 {
                        if t_idx == -1 {
                            if n1 < 256 {
                                cvt[i] = n1 as u8;
                                new_trans = i as i32;
                                t_idx = i as i32;
                                n1 += 1;
                                changed = true;
                            } else {
                                return Ok(Some(Value::Int(0)));
                            }
                        }
                        cvt[i] = t_idx as u8;
                    } else {
                        match find_idx(rgb, &lut1, n1) {
                            Some(ix) => cvt[i] = ix as u8,
                            None => {
                                if n1 < 256 && (n1 as usize) < lut1.len() {
                                    lut1[n1 as usize] = rgb;
                                    cvt[i] = n1 as u8;
                                    n1 += 1;
                                    changed = true;
                                } else {
                                    return Ok(Some(Value::Int(0)));
                                }
                            }
                        }
                    }
                }
            }
            if changed {
                let merged_i32: Vec<i32> = lut1.iter().map(|&v| v as i32).collect();
                write_i32_array(loader, lut_v, &merged_i32);
            }
            let new_num_lut = if changed { n1 } else { num_lut };
            let new_trans_idx = if new_trans != -1 { new_trans } else { trans_idx };
            let recv = obj_handle(arguments.get(0).copied().unwrap_or(Value::Null)).unwrap_or(0);
            if new_num_lut != num_lut {
                let _ = set_obj_i32(loader, recv, b"numSrcLUT", b"I", new_num_lut);
            }
            if new_trans_idx != trans_idx {
                let _ = set_obj_i32(loader, recv, b"srcLUTtransIndex", b"I", new_trans_idx);
            }
            let ok = with_byte_array_mut(loader, data_v, |dst| {
                let dst_len = dst.len() as i64;
                let pix_len = pix.len() as i64;
                for ry in 0..h {
                    for rx in 0..w {
                        let si = off as i64 + ry as i64 * scansize as i64 + rx as i64;
                        let di = dst_data_off as i64 + (y + ry) as i64 * sstride as i64 + (x + rx) as i64 * pstride as i64;
                        if si < 0 || si >= pix_len || di < 0 || di >= dst_len { return false; }
                        dst[di as usize] = cvt[pix[si as usize] as u8 as usize];
                    }
                }
                true
            }).unwrap_or(false);
            Ok(Some(Value::Int(if ok { 1 } else { 0 })))
        }

        // ---- Disposer ----
        (b"sun/java2d/Disposer", b"initIDs")
        | (b"sun/java2d/DefaultDisposerRecord", b"initIDs") => Ok(Some(Value::Null)),
        (b"sun/java2d/DefaultDisposerRecord", b"invokeNativeDispose")
        | (b"sun/java2d/Disposer", b"invokeNativeDispose") => {
            // invokeNativeDispose(long disposeMethodPointer, long nativeData)
            // calls the registered native dispose fn ptr — real indirect call
            let fptr = i64_arg(arguments, 0) as usize;
            let data = i64_arg(arguments, 1) as usize;
            if fptr != 0 {
                unsafe {
                    let f: unsafe extern "system" fn(usize) = std::mem::transmute(fptr);
                    f(data);
                }
            }
            Ok(Some(Value::Null))
        }

        // ---- SurfaceData ----
        (b"sun/java2d/SurfaceData", b"initIDs") => Ok(Some(Value::Null)),
        (b"sun/java2d/SurfaceData", b"isOpaqueGray") => {
            Ok(Some(Value::Int(0)))
        }

        // ---- BufImgSurfaceData.initRaster: bind backing array ----
        // (theArray, offset, bitoffset, width, height, pixStr, scanStr, icm)
        (b"sun/awt/image/BufImgSurfaceData", b"initRaster") => {
            if let Some(sd) = obj_handle(arguments[0]) {
                let arr = arguments.get(1).copied().unwrap_or(Value::Null);
                let ah = obj_handle(arr);
                let info = SurfInfo {
                    array: ah.unwrap_or(0),
                    offset: i64_arg(arguments, 2),
                    bitoffset: i64_arg(arguments, 3),
                    width: i32_arg(arguments, 4),
                    height: i32_arg(arguments, 5),
                    pix_str: i64_arg(arguments, 6),
                    scan_str: i64_arg(arguments, 7),
                };
                let mut g = SURF_INFOS.lock().unwrap();
                g.get_or_insert_with(HashMap::new).insert(sd, info);
            }
            Ok(Some(Value::Null))
        }

        // ---- loops: solid fills ----
        (b"sun/java2d/loops/MaskFill", b"MaskFill")
        | (b"sun/java2d/loops/FillRect", b"FillRect") => {
            // args: this, sg2d, sData, [comp], x,y,w,h [, mask,maskoff,maskscan]
            // Find sg2d (has 'pixel' field) and sData positions.
            let (sg2d_h, sd_h, x, y, w, h, mask_spec) = maskfill_args(arguments);
            let pixel = sg2d_h.and_then(|h| read_int_field(loader, h, b"pixel")).unwrap_or(0);
            if let Some(sd) = sd_h {
                let mask = mask_spec.and_then(|(mh, off, scan)| {
                    read_byte_array_h(loader, mh).map(|v| (v, off, scan))
                });
                surf_fill_rect(loader, sd, x, y, w, h, pixel, mask.as_ref().map(|(v,o,s)| (v.as_slice(), *o, *s)));
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/loops/MaskFill", b"FillAAPgram") => {
            // AA fill approximated by solid parallelogram scanline fill
            let sg2d_h = obj_handle(arguments.get(1).copied().unwrap_or(Value::Null));
            let sd_h = obj_handle(arguments.get(2).copied().unwrap_or(Value::Null));
            let (x,y) = (f64_arg(arguments,4), f64_arg(arguments,5));
            let (dx1,dy1) = (f64_arg(arguments,6), f64_arg(arguments,7));
            let (dx2,dy2) = (f64_arg(arguments,8), f64_arg(arguments,9));
            let pixel = sg2d_h.and_then(|hh| read_int_field(loader, hh, b"pixel")).unwrap_or(0);
            if let Some(sd) = sd_h {
                surf_fill_poly4(loader, sd, x,y, x+dx1,y+dy1, x+dx1+dx2,y+dy1+dy2, x+dx2,y+dy2, pixel);
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/loops/MaskFill", b"DrawAAPgram") => {
            let sg2d_h = obj_handle(arguments.get(1).copied().unwrap_or(Value::Null));
            let sd_h = obj_handle(arguments.get(2).copied().unwrap_or(Value::Null));
            let (x,y) = (f64_arg(arguments,4), f64_arg(arguments,5));
            let (dx1,dy1) = (f64_arg(arguments,6), f64_arg(arguments,7));
            let (dx2,dy2) = (f64_arg(arguments,8), f64_arg(arguments,9));
            let lw1 = f64_arg(arguments,10).max(1.0); let lw2 = f64_arg(arguments,11).max(1.0);
            let pixel = sg2d_h.and_then(|hh| read_int_field(loader, hh, b"pixel")).unwrap_or(0);
            if let Some(sd) = sd_h {
                let pts = [(x,y),(x+dx1,y+dy1),(x+dx1+dx2,y+dy1+dy2),(x+dx2,y+dy2)];
                for i in 0..4 {
                    let (ax,ay) = pts[i]; let (bx,by) = pts[(i+1)%4];
                    for k in 0..lw1.max(lw2) as i32 {
                        surf_draw_line_f(loader, sd, ax, ay + k as f64 * 0.5, bx, by + k as f64 * 0.5, pixel);
                    }
                }
            }
            Ok(Some(Value::Null))
        }

        (b"sun/java2d/loops/DrawRect", b"DrawRect") => {
            // args: this, sg2d, dest, x1,y1,w,h — draw 4 thin rects
            let sg2d_h = obj_handle(arguments.get(1).copied().unwrap_or(Value::Null));
            let sd_h = obj_handle(arguments.get(2).copied().unwrap_or(Value::Null));
            let (x, y, w, h) = (i32_arg(arguments,3), i32_arg(arguments,4), i32_arg(arguments,5), i32_arg(arguments,6));
            let pixel = sg2d_h.and_then(|hh| read_int_field(loader, hh, b"pixel")).unwrap_or(0);
            if let Some(sd) = sd_h {
                surf_fill_rect(loader, sd, x, y, w, 1, pixel, None);
                surf_fill_rect(loader, sd, x, y + h - 1, w, 1, pixel, None);
                surf_fill_rect(loader, sd, x, y + 1, 1, h - 2, pixel, None);
                surf_fill_rect(loader, sd, x + w - 1, y + 1, 1, h - 2, pixel, None);
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/loops/DrawLine", b"DrawLine") => {
            let sg2d_h = obj_handle(arguments.get(1).copied().unwrap_or(Value::Null));
            let sd_h = obj_handle(arguments.get(2).copied().unwrap_or(Value::Null));
            let (x1,y1,x2,y2) = (i32_arg(arguments,3),i32_arg(arguments,4),i32_arg(arguments,5),i32_arg(arguments,6));
            let pixel = sg2d_h.and_then(|hh| read_int_field(loader, hh, b"pixel")).unwrap_or(0);
            if let Some(sd) = sd_h { surf_draw_line(loader, sd, x1,y1,x2,y2, pixel); }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/loops/FillSpans", b"FillSpans") => {
            // args: this, sg2d, dest, pixel, pIterator, si
            let sd_h = obj_handle(arguments.get(2).copied().unwrap_or(Value::Null));
            let pixel = i32_arg(arguments, 3);
            let si_h = obj_handle(arguments.get(5).copied().unwrap_or(Value::Null));
            if let (Some(sd), Some(si)) = (sd_h, si_h) {
                // Drain all spans from our ShapeSpanIterator and fill.
                loop {
                    let span = with_iter(si, |it| it.next_span());
                    match span {
                        Some((x0,y,x1,y1)) => {
                            for yy in y..y1 { surf_fill_rect(loader, sd, x0, yy, x1-x0, 1, pixel, None); }
                        }
                        None => break,
                    }
                }
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/loops/Blit", b"Blit")
        | (b"sun/java2d/loops/BlitBg", b"BlitBg") => {
            // args: this, src, dst, comp, clip, srcx,srcy,dstx,dsty,w,h
            let src = obj_handle(arguments.get(1).copied().unwrap_or(Value::Null));
            let dst = obj_handle(arguments.get(2).copied().unwrap_or(Value::Null));
            let (sx,sy) = (i32_arg(arguments,5), i32_arg(arguments,6));
            let (dx,dy) = (i32_arg(arguments,7), i32_arg(arguments,8));
            let (w,h) = (i32_arg(arguments,9), i32_arg(arguments,10));
            if let (Some(s), Some(d)) = (src, dst) { surf_blit(loader, s, d, sx,sy,dx,dy,w,h); }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/loops/MaskBlit", b"MaskBlit") => {
            // args: this, src, dst, comp, clip, srcx,srcy,dstx,dsty,w,h, mask,maskoff,maskscan
            let src = obj_handle(arguments.get(1).copied().unwrap_or(Value::Null));
            let dst = obj_handle(arguments.get(2).copied().unwrap_or(Value::Null));
            let (sx,sy) = (i32_arg(arguments,5), i32_arg(arguments,6));
            let (dx,dy) = (i32_arg(arguments,7), i32_arg(arguments,8));
            let (w,h) = (i32_arg(arguments,9), i32_arg(arguments,10));
            let mask_v = arguments.get(11).copied().unwrap_or(Value::Null);
            let mask = read_byte_array(loader, mask_v);
            let (mo, ms) = (i32_arg(arguments,12), i32_arg(arguments,13));
            if let (Some(s), Some(d)) = (src, dst) {
                surf_blit_masked(loader, s, d, sx,sy,dx,dy,w,h, &mask, mo, ms);
            }
            Ok(Some(Value::Null))
        }

        (b"sun/java2d/loops/DrawPolygons", b"DrawPolygons") => {
            // (this, sg2d, sData, xPoints[], yPoints[], nPoints[], numPolys, transX, transY, close)
            let sg2d_h = obj_handle(arguments.get(1).copied().unwrap_or(Value::Null));
            let sd_h = obj_handle(arguments.get(2).copied().unwrap_or(Value::Null));
            let xs = read_i32_array(loader, arguments.get(3).copied().unwrap_or(Value::Null));
            let ys = read_i32_array(loader, arguments.get(4).copied().unwrap_or(Value::Null));
            let ns = read_i32_array(loader, arguments.get(5).copied().unwrap_or(Value::Null));
            let num_polys = i32_arg(arguments, 6);
            let (tx, ty) = (i32_arg(arguments, 7), i32_arg(arguments, 8));
            let close = matches!(arguments.get(9), Some(Value::Int(1)) | Some(Value::Long(1)));
            let pixel = sg2d_h.and_then(|hh| read_int_field(loader, hh, b"pixel")).unwrap_or(0);
            if let Some(sd) = sd_h {
                let mut idx = 0usize;
                for _ in 0..num_polys.max(0) as usize {
                    let n = ns.get(idx).copied().unwrap_or(0).max(0) as usize;
                    idx += 1;
                    let mut prev: Option<(i32,i32)> = None;
                    let mut first: Option<(i32,i32)> = None;
                    for i in 0..n {
                        let px = xs.get(idx + i).copied().unwrap_or(0) + tx;
                        let py = ys.get(idx + i).copied().unwrap_or(0) + ty;
                        if let Some(p) = prev { surf_draw_line(loader, sd, p.0, p.1, px, py, pixel); }
                        if first.is_none() { first = Some((px, py)); }
                        prev = Some((px, py));
                    }
                    if close {
                        if let (Some(f), Some(l)) = (first, prev) {
                            if f != l { surf_draw_line(loader, sd, l.0, l.1, f.0, f.1, pixel); }
                        }
                    }
                    idx += n;
                }
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/loops/FillParallelogram", b"FillParallelogram") => {
            // (this, sg2d, dest, x0,y0, dx1,dy1, dx2,dy2)
            let sg2d_h = obj_handle(arguments.get(1).copied().unwrap_or(Value::Null));
            let sd_h = obj_handle(arguments.get(2).copied().unwrap_or(Value::Null));
            let (x0,y0) = (f64_arg(arguments,3), f64_arg(arguments,4));
            let (dx1,dy1) = (f64_arg(arguments,5), f64_arg(arguments,6));
            let (dx2,dy2) = (f64_arg(arguments,7), f64_arg(arguments,8));
            let pixel = sg2d_h.and_then(|hh| read_int_field(loader, hh, b"pixel")).unwrap_or(0);
            if let Some(sd) = sd_h {
                // vertices: (x0,y0), (x0+dx1,y0+dy1), (x0+dx1+dx2,y0+dy1+dy2), (x0+dx2,y0+dy2)
                surf_fill_poly4(loader, sd, x0,y0, x0+dx1,y0+dy1, x0+dx1+dx2,y0+dy1+dy2, x0+dx2,y0+dy2, pixel);
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/loops/DrawParallelogram", b"DrawParallelogram") => {
            // (this, sg, dest, x,y, dx1,dy1, dx2,dy2, lw1,lw2)
            let sg2d_h = obj_handle(arguments.get(1).copied().unwrap_or(Value::Null));
            let sd_h = obj_handle(arguments.get(2).copied().unwrap_or(Value::Null));
            let (x,y) = (f64_arg(arguments,3), f64_arg(arguments,4));
            let (dx1,dy1) = (f64_arg(arguments,5), f64_arg(arguments,6));
            let (dx2,dy2) = (f64_arg(arguments,7), f64_arg(arguments,8));
            let lw1 = f64_arg(arguments,9).max(1.0) as i32;
            let lw2 = f64_arg(arguments,10).max(1.0) as i32;
            let pixel = sg2d_h.and_then(|hh| read_int_field(loader, hh, b"pixel")).unwrap_or(0);
            if let Some(sd) = sd_h {
                let pts = [(x,y),(x+dx1,y+dy1),(x+dx1+dx2,y+dy1+dy2),(x+dx2,y+dy2)];
                for i in 0..4 {
                    let (ax,ay) = pts[i]; let (bx,by) = pts[(i+1)%4];
                    // draw thick-ish line: fill small rect along it (approx via repeated offset lines)
                    for k in 0..lw1.max(lw2) {
                        surf_draw_line_f(loader, sd, ax, ay + k as f64 * dy1.signum() * 0.5, bx, by + k as f64 * dy1.signum() * 0.5, pixel);
                    }
                }
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/loops/FillPath", b"FillPath") => {
            // (this, sg2d, sData, transX, transY, p2df)
            let sd_h = obj_handle(arguments.get(2).copied().unwrap_or(Value::Null));
            let (tx, ty) = (i32_arg(arguments,3), i32_arg(arguments,4));
            let p2d = obj_handle(arguments.get(5).copied().unwrap_or(Value::Null));
            if let Some(sd) = sd_h {
                if let Some((types, coords, ntypes, ncoords, rule)) = read_path2d(loader, p2d) {
                    let mut it = SpanIter::new();
                    it.rule = rule;
                    // surface bounds as output area
                    let info = surf_info(sd);
                    if let Some(i) = &info {
                        it.out = (0, 0, i.width, i.height);
                    }
                    feed_path2d(&mut it, &types, &coords, ntypes, ncoords, tx as f32, ty as f32);
                    it.path_done();
                    loop {
                        match it.next_span() {
                            Some((x0,y,x1,y1)) => for yy in y..y1 {
                                surf_fill_rect(loader, sd, x0, yy, x1-x0, 1, sg2d_pixel(loader, arguments, 1), None);
                            },
                            None => break,
                        }
                    }
                }
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/loops/DrawPath", b"DrawPath") => {
            let sd_h = obj_handle(arguments.get(2).copied().unwrap_or(Value::Null));
            let (tx, ty) = (i32_arg(arguments,3), i32_arg(arguments,4));
            let p2d = obj_handle(arguments.get(5).copied().unwrap_or(Value::Null));
            let pixel = sg2d_pixel(loader, arguments, 1);
            if let Some(sd) = sd_h {
                if let Some((types, coords, ntypes, ncoords, _rule)) = read_path2d(loader, p2d) {
                    // Flatten to edges via SpanIter, then draw each edge.
                    let mut it = SpanIter::new();
                    it.out = (i32::MIN/2, i32::MIN/2, i32::MAX/2, i32::MAX/2);
                    feed_path2d(&mut it, &types, &coords, ntypes, ncoords, tx as f32, ty as f32);
                    it.path_done();
                    for e in &it.edges {
                        surf_draw_line_f(loader, sd, e.x0 as f64, e.y0 as f64, e.x1 as f64, e.y1 as f64, pixel);
                    }
                }
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/loops/TransformBlit", b"Transform") => {
            // (this, src, dst, comp, clip, itx, txtype, sx1,sy1,sx2,sy2, dx1,dy1,dx2,dy2, edges,dxoff,dyoff)
            let src = obj_handle(arguments.get(1).copied().unwrap_or(Value::Null));
            let dst = obj_handle(arguments.get(2).copied().unwrap_or(Value::Null));
            let itx = obj_handle(arguments.get(5).copied().unwrap_or(Value::Null));
            let (sx1,sy1,sx2,sy2) = (i32_arg(arguments,7),i32_arg(arguments,8),i32_arg(arguments,9),i32_arg(arguments,10));
            let (dx1,dy1,dx2,dy2) = (i32_arg(arguments,11),i32_arg(arguments,12),i32_arg(arguments,13),i32_arg(arguments,14));
            if let (Some(s), Some(d), Some(t)) = (src, dst, itx) {
                if let Some(m) = read_affine(loader, t) {
                    surf_transform_blit(loader, s, d, sx1,sy1,sx2,sy2, dx1,dy1,dx2,dy2, &m);
                }
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/loops/ScaledBlit", b"Scale") => {
            // nearest-neighbor scaled blit
            let src = obj_handle(arguments.get(1).copied().unwrap_or(Value::Null));
            let dst = obj_handle(arguments.get(2).copied().unwrap_or(Value::Null));
            let (sx1,sy1) = (i32_arg(arguments,5), i32_arg(arguments,6));
            let (sx2,sy2) = (i32_arg(arguments,7), i32_arg(arguments,8));
            let (dx1,dy1) = (f64_arg(arguments,9), f64_arg(arguments,10));
            let (dx2,dy2) = (f64_arg(arguments,11), f64_arg(arguments,12));
            if let (Some(s), Some(d)) = (src, dst) { surf_scale_blit(loader, s, d, sx1,sy1,sx2,sy2, dx1,dy1,dx2,dy2); }
            Ok(Some(Value::Null))
        }

        (b"sun/java2d/loops/TransformHelper", b"Transform") => {
            // (this, output, src, dst, comp, clip, itx, txtype, sx1..sy2, dx1..dy2, edges, dxoff, dyoff)
            let src = obj_handle(arguments.get(2).copied().unwrap_or(Value::Null));
            let dst = obj_handle(arguments.get(3).copied().unwrap_or(Value::Null));
            let itx = obj_handle(arguments.get(6).copied().unwrap_or(Value::Null));
            let (sx1,sy1,sx2,sy2) = (i32_arg(arguments,8),i32_arg(arguments,9),i32_arg(arguments,10),i32_arg(arguments,11));
            let (dx1,dy1,dx2,dy2) = (i32_arg(arguments,12),i32_arg(arguments,13),i32_arg(arguments,14),i32_arg(arguments,15));
            if let (Some(s), Some(d), Some(t)) = (src, dst, itx) {
                if let Some(m) = read_affine(loader, t) {
                    surf_transform_blit(loader, s, d, sx1,sy1,sx2,sy2, dx1,dy1,dx2,dy2, &m);
                }
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/loops/GraphicsPrimitiveMgr", b"initIDs")
        | (b"sun/java2d/loops/GraphicsPrimitiveMgr", b"registerNativeLoops")
        | (b"sun/java2d/loops/GraphicsPrimitive", b"initIDs")
        | (b"sun/java2d/loops/SurfaceType", b"initIDs")
        | (b"sun/java2d/loops/CompositeType", b"initIDs") => Ok(Some(Value::Null)),

        // ---- sun.java2d.windows GDI pipeline ----
        (b"sun/java2d/windows/GDIWindowSurfaceData", b"initIDs")
        | (b"sun/java2d/windows/WindowsFlags", b"initNativeFlags") => Ok(Some(Value::Int(0))),
        (b"sun/java2d/windows/GDIWindowSurfaceData", b"initOps")
        | (b"sun/java2d/windows/GDIWindowSurfaceData", b"invalidateSD") => Ok(Some(Value::Null)),

        (b"sun/java2d/windows/GDIRenderer", b"doDrawLine") => {
            // (sData, clip, comp, color, x1,y1,x2,y2)
            let sd = obj_handle(arguments.get(1).copied().unwrap_or(Value::Null));
            let color = i32_arg(arguments, 4);
            let (x1,y1,x2,y2) = (i32_arg(arguments,5),i32_arg(arguments,6),i32_arg(arguments,7),i32_arg(arguments,8));
            if let Some(sd) = sd {
                let hwnd = gdi_sd_hwnd(loader, sd);
                let cr = gdi::colorref(color);
                gdi::with_dc(hwnd, |dc| gdi::draw_line(dc, cr, x1,y1,x2,y2));
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/windows/GDIRenderer", b"doDrawRect") => {
            let sd = obj_handle(arguments.get(1).copied().unwrap_or(Value::Null));
            let color = i32_arg(arguments, 4);
            let (x,y,w,h) = (i32_arg(arguments,5),i32_arg(arguments,6),i32_arg(arguments,7),i32_arg(arguments,8));
            if let Some(sd) = sd {
                let hwnd = gdi_sd_hwnd(loader, sd); let cr = gdi::colorref(color);
                gdi::with_dc(hwnd, |dc| gdi::frame_rect(dc, cr, x,y,w,h));
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/windows/GDIRenderer", b"doFillRect") => {
            let sd = obj_handle(arguments.get(1).copied().unwrap_or(Value::Null));
            let color = i32_arg(arguments, 4);
            let (x,y,w,h) = (i32_arg(arguments,5),i32_arg(arguments,6),i32_arg(arguments,7),i32_arg(arguments,8));
            if let Some(sd) = sd {
                let hwnd = gdi_sd_hwnd(loader, sd); let cr = gdi::colorref(color);
                gdi::with_dc(hwnd, |dc| gdi::fill_rect(dc, cr, x,y,w,h));
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/windows/GDIRenderer", b"doDrawRoundRect") => {
            // (sData,clip,comp,color,x,y,w,h,arcw,arch)
            let sd = obj_handle(arguments.get(1).copied().unwrap_or(Value::Null));
            let color = i32_arg(arguments, 4);
            let (x,y,w,h) = (i32_arg(arguments,5),i32_arg(arguments,6),i32_arg(arguments,7),i32_arg(arguments,8));
            let (aw,ah) = (i32_arg(arguments,9), i32_arg(arguments,10));
            if let Some(sd) = sd {
                let hwnd = gdi_sd_hwnd(loader, sd); let cr = gdi::colorref(color);
                gdi::with_dc(hwnd, |dc| gdi::round_rect(dc, cr, x,y,w,h,aw,ah,false));
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/windows/GDIRenderer", b"doFillRoundRect") => {
            let sd = obj_handle(arguments.get(1).copied().unwrap_or(Value::Null));
            let color = i32_arg(arguments, 4);
            let (x,y,w,h) = (i32_arg(arguments,5),i32_arg(arguments,6),i32_arg(arguments,7),i32_arg(arguments,8));
            let (aw,ah) = (i32_arg(arguments,9), i32_arg(arguments,10));
            if let Some(sd) = sd {
                let hwnd = gdi_sd_hwnd(loader, sd); let cr = gdi::colorref(color);
                gdi::with_dc(hwnd, |dc| gdi::round_rect(dc, cr, x,y,w,h,aw,ah,true));
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/windows/GDIRenderer", b"doDrawOval") => {
            let sd = obj_handle(arguments.get(1).copied().unwrap_or(Value::Null));
            let color = i32_arg(arguments, 4);
            let (x,y,w,h) = (i32_arg(arguments,5),i32_arg(arguments,6),i32_arg(arguments,7),i32_arg(arguments,8));
            if let Some(sd) = sd {
                let hwnd = gdi_sd_hwnd(loader, sd); let cr = gdi::colorref(color);
                gdi::with_dc(hwnd, |dc| gdi::ellipse(dc, cr, x,y,w,h,false));
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/windows/GDIRenderer", b"doFillOval") => {
            let sd = obj_handle(arguments.get(1).copied().unwrap_or(Value::Null));
            let color = i32_arg(arguments, 4);
            let (x,y,w,h) = (i32_arg(arguments,5),i32_arg(arguments,6),i32_arg(arguments,7),i32_arg(arguments,8));
            if let Some(sd) = sd {
                let hwnd = gdi_sd_hwnd(loader, sd); let cr = gdi::colorref(color);
                gdi::with_dc(hwnd, |dc| gdi::ellipse(dc, cr, x,y,w,h,true));
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/windows/GDIRenderer", b"doDrawArc")
        | (b"sun/java2d/windows/GDIRenderer", b"doFillArc") => {
            // (sData,clip,comp,color,x,y,w,h,startAngle,arcAngle)
            let is_fill = name == b"doFillArc";
            let sd = obj_handle(arguments.get(1).copied().unwrap_or(Value::Null));
            let color = i32_arg(arguments, 4);
            let (x,y,w,h) = (i32_arg(arguments,5),i32_arg(arguments,6),i32_arg(arguments,7),i32_arg(arguments,8));
            let (sa, aa) = (i32_arg(arguments,9), i32_arg(arguments,10));
            if let Some(sd) = sd {
                let hwnd = gdi_sd_hwnd(loader, sd); let cr = gdi::colorref(color);
                gdi::with_dc(hwnd, |dc| unsafe {
                    // GDI Arc/Pie need start/end points on ellipse — approximate
                    // by drawing the arc as polyline of sampled points.
                    let n = 64;
                    let mut pts = Vec::with_capacity(n + 1);
                    let cx = x as f64 + w as f64 / 2.0;
                    let cy = y as f64 + h as f64 / 2.0;
                    let rx = (w as f64 / 2.0).max(1.0);
                    let ry = (h as f64 / 2.0).max(1.0);
                    for i in 0..=n {
                        let t = sa as f64 + aa as f64 * i as f64 / n as f64;
                        let rad = t.to_radians();
                        pts.push(((cx + rx * rad.cos()).round() as i32, (cy + ry * rad.sin()).round() as i32));
                    }
                    if is_fill {
                        pts.push((cx.round() as i32, cy.round() as i32));
                        gdi::poly(dc, cr, &pts, true);
                    } else {
                        gdi::poly(dc, cr, &pts, false);
                    }
                });
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/windows/GDIRenderer", b"doDrawPoly") => {
            // (sData,clip,comp,color,transx,transy,xpoints,ypoints,npoints)
            let sd = obj_handle(arguments.get(1).copied().unwrap_or(Value::Null));
            let color = i32_arg(arguments, 4);
            let (tx,ty) = (i32_arg(arguments,5), i32_arg(arguments,6));
            let xs = read_i32_array(loader, arguments.get(7).copied().unwrap_or(Value::Null));
            let ys = read_i32_array(loader, arguments.get(8).copied().unwrap_or(Value::Null));
            let n = i32_arg(arguments, 9).max(0) as usize;
            if let Some(sd) = sd {
                let pts: Vec<(i32,i32)> = (0..n).map(|i| (xs.get(i).copied().unwrap_or(0)+tx, ys.get(i).copied().unwrap_or(0)+ty)).collect();
                let hwnd = gdi_sd_hwnd(loader, sd); let cr = gdi::colorref(color);
                gdi::with_dc(hwnd, |dc| gdi::poly(dc, cr, &pts, false));
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/windows/GDIRenderer", b"doFillPoly") => {
            let sd = obj_handle(arguments.get(1).copied().unwrap_or(Value::Null));
            let color = i32_arg(arguments, 4);
            let (tx,ty) = (i32_arg(arguments,5), i32_arg(arguments,6));
            let xs = read_i32_array(loader, arguments.get(7).copied().unwrap_or(Value::Null));
            let ys = read_i32_array(loader, arguments.get(8).copied().unwrap_or(Value::Null));
            let n = i32_arg(arguments, 9).max(0) as usize;
            if let Some(sd) = sd {
                let pts: Vec<(i32,i32)> = (0..n).map(|i| (xs.get(i).copied().unwrap_or(0)+tx, ys.get(i).copied().unwrap_or(0)+ty)).collect();
                let hwnd = gdi_sd_hwnd(loader, sd); let cr = gdi::colorref(color);
                gdi::with_dc(hwnd, |dc| gdi::poly(dc, cr, &pts, true));
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/windows/GDIRenderer", b"doShape") => {
            // (sData,clip,comp,color,transX,transY,p2df,isfill)
            let sd = obj_handle(arguments.get(1).copied().unwrap_or(Value::Null));
            let color = i32_arg(arguments, 4);
            let (tx,ty) = (i32_arg(arguments,5), i32_arg(arguments,6));
            let p2d = obj_handle(arguments.get(7).copied().unwrap_or(Value::Null));
            let is_fill = matches!(arguments.get(8), Some(Value::Int(1)) | Some(Value::Long(1)));
            if let Some(sd) = sd {
                if let Some((types, coords, ntypes, ncoords, _)) = read_path2d(loader, p2d) {
                    let hwnd = gdi_sd_hwnd(loader, sd); let cr = gdi::colorref(color);
                    // Flatten path to a point list (moveTo..close) for GDI polygon/polyline.
                    let mut pts: Vec<(i32,i32)> = Vec::new();
                    let mut cur: Option<(f32,f32)> = None;
                    let mut start: Option<(f32,f32)> = None;
                    let mut ci = 0usize;
                    for i in 0..ntypes.min(types.len() as i32).max(0) as usize {
                        let t = types[i];
                        let need = match t {0|1=>1,2=>2,3=>3,_=>0};
                        let seg = coords.get(ci..ci+need*2).unwrap_or(&[]);
                        let pt = |k: usize| (seg.get(k*2).copied().unwrap_or(0.0)+tx as f32, seg.get(k*2+1).copied().unwrap_or(0.0)+ty as f32);
                        match t {
                            0 => { let p = pt(0); cur = Some(p); start = Some(p); }
                            1 => {
                                let p = pt(0);
                                if let Some(c) = cur {
                                    // flatten curve-to-line: just connect (approx for quad/cubic via samples)
                                    pts.push(((c.0).round() as i32, (c.1).round() as i32));
                                    pts.push(((p.0).round() as i32, (p.1).round() as i32));
                                }
                                cur = Some(p);
                            }
                            2 => {
                                if let Some(c) = cur {
                                    let (x1,y1) = pt(0); let (x2,y2) = pt(1);
                                    for k in 0..=16 {
                                        let t = k as f32/16.0;
                                        let mt = 1.0-t;
                                        let x = mt*mt*c.0 + 2.0*mt*t*x1 + t*t*x2;
                                        let y = mt*mt*c.1 + 2.0*mt*t*y1 + t*t*y2;
                                        pts.push((x.round() as i32, y.round() as i32));
                                    }
                                }
                                cur = Some(pt(1));
                            }
                            3 => {
                                if let Some(c) = cur {
                                    let (x1,y1)=pt(0); let (x2,y2)=pt(1); let (x3,y3)=pt(2);
                                    for k in 0..=24 {
                                        let t = k as f32/24.0; let mt = 1.0-t;
                                        let x = mt*mt*mt*c.0 + 3.0*mt*mt*t*x1 + 3.0*mt*t*t*x2 + t*t*t*x3;
                                        let y = mt*mt*mt*c.1 + 3.0*mt*mt*t*y1 + 3.0*mt*t*t*y2 + t*t*t*y3;
                                        pts.push((x.round() as i32, y.round() as i32));
                                    }
                                }
                                cur = Some(pt(2));
                            }
                            4 => {
                                if let (Some(s), Some(c)) = (start, cur) {
                                    pts.push((s.0.round() as i32, s.1.round() as i32));
                                    let _ = c;
                                }
                                cur = start;
                            }
                            _ => {}
                        }
                        ci += need * 2;
                    }
                    // dedupe consecutive
                    pts.dedup();
                    gdi::with_dc(hwnd, |dc| gdi::poly(dc, cr, &pts, is_fill));
                }
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/windows/GDIRenderer", b"devCopyArea") => {
            // (sData, srcx, srcy, dx, dy, w, h) — BitBlt within window DC
            let sd = obj_handle(arguments.get(1).copied().unwrap_or(Value::Null));
            let (sx,sy,dx,dy,w,h) = (i32_arg(arguments,2),i32_arg(arguments,3),i32_arg(arguments,4),i32_arg(arguments,5),i32_arg(arguments,6),i32_arg(arguments,7));
            if let Some(sd) = sd {
                let hwnd = gdi_sd_hwnd(loader, sd);
                gdi::with_dc(hwnd, |dc| unsafe {
                    // SRCCOPY = 0x00CC0020
                    gdi_bitblt(dc, dx, dy, w, h, dc, sx, sy);
                });
            }
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/windows/GDIBlitLoops", b"nativeBlit") => {
            // src→dst blit to GDI window surface; dst is GDIWindowSurfaceData.
            let dst = obj_handle(arguments.get(2).copied().unwrap_or(Value::Null));
            let src = obj_handle(arguments.get(1).copied().unwrap_or(Value::Null));
            let (sx,sy,dx,dy,w,h) = (i32_arg(arguments,3),i32_arg(arguments,4),i32_arg(arguments,5),i32_arg(arguments,6),i32_arg(arguments,7),i32_arg(arguments,8));
            if let (Some(s), Some(d)) = (src, dst) {
                if let Some(di) = surf_info(d).or_else(|| surf_info(s).map(|_| 0).and(None)) {
                    let _ = di;
                }
                // If dst has no array surface (GDI window), draw src pixels via SetPixel.
                let hwnd = gdi_sd_hwnd(loader, d);
                let si = surf_info(s);
                if let Some(si) = si {
                    gdi::with_dc(hwnd, |dc| {
                        for yy in 0..h {
                            for xx in 0..w {
                                let px = surf_get_px(loader, &si, sx+xx, sy+yy);
                                unsafe { gdi_set_pixel(dc, dx+xx, dy+yy, gdi::colorref(px)); }
                            }
                        }
                    });
                }
            }
            Ok(Some(Value::Null))
        }

        // ---- sun.awt.image.DataBufferNative — pixel access via SurfaceData ----
        (b"sun/awt/image/DataBufferNative", b"getElem") => {
            // (this, x, y, sData)
            let sd = obj_handle(arguments.get(3).copied().unwrap_or(Value::Null));
            let (x, y) = (i32_arg(arguments, 1), i32_arg(arguments, 2));
            match sd.and_then(|s| surf_info(s)) {
                Some(info) => Ok(Some(Value::Int(surf_get_px(loader, &info, x, y)))),
                None => Ok(Some(Value::Int(0))),
            }
        }
        (b"sun/awt/image/DataBufferNative", b"setElem") => {
            // (this, x, y, val, sData)
            let sd = obj_handle(arguments.get(4).copied().unwrap_or(Value::Null));
            let (x, y, v) = (i32_arg(arguments, 1), i32_arg(arguments, 2), i32_arg(arguments, 3));
            if let Some(info) = sd.and_then(|s| surf_info(s)) {
                if x >= 0 && y >= 0 && x < info.width && y < info.height {
                    surf_set_px(loader, &info, x, y, v);
                }
            }
            Ok(Some(Value::Null))
        }

        // ---- sun.awt.image.ImagingLib ----
        (b"sun/awt/image/ImagingLib", b"init") => Ok(Some(Value::Int(1))),
        (b"sun/awt/image/ImagingLib", b"transformBI") | (b"sun/awt/image/ImagingLib", b"transformRaster") => {
            let raster = |i: usize| -> Option<RasterInfo> {
                let v = obj_handle(arguments.get(i).copied().unwrap_or(Value::Null))?;
                let r = if name == b"transformBI" || name == b"convolveBI" || name == b"lookupByteBI" {
                    raster_of_bufimg(loader, v)?
                } else { v };
                raster_info(loader, r)
            };
            let s = raster(0); let d = raster(1);
            let m = read_f64_array(loader, arguments.get(2).copied().unwrap_or(Value::Null));
            let interp = i32_arg(arguments, 3);
            if let (Some(s), Some(d)) = (s, d) {
                if m.len() >= 6 { raster_transform(loader, &s, &d, &m[..6], interp); }
            }
            Ok(Some(Value::Int(0)))
        }
        (b"sun/awt/image/ImagingLib", b"convolveBI") | (b"sun/awt/image/ImagingLib", b"convolveRaster") => {
            let raster = |i: usize| -> Option<RasterInfo> {
                let v = obj_handle(arguments.get(i).copied().unwrap_or(Value::Null))?;
                let r = if name == b"convolveBI" { raster_of_bufimg(loader, v)? } else { v };
                raster_info(loader, r)
            };
            let s = raster(0); let d = raster(1);
            let k = read_kernel(loader, arguments.get(2).copied().unwrap_or(Value::Null));
            if let (Some(s), Some(d), Some(k)) = (s, d, k) { raster_convolve(loader, &s, &d, &k); }
            Ok(Some(Value::Int(0)))
        }
        (b"sun/awt/image/ImagingLib", b"lookupByteBI") | (b"sun/awt/image/ImagingLib", b"lookupByteRaster") => {
            let raster = |i: usize| -> Option<RasterInfo> {
                let v = obj_handle(arguments.get(i).copied().unwrap_or(Value::Null))?;
                let r = if name == b"lookupByteBI" { raster_of_bufimg(loader, v)? } else { v };
                raster_info(loader, r)
            };
            let s = raster(0); let d = raster(1);
            let t = read_byte_tables(loader, arguments.get(2).copied().unwrap_or(Value::Null));
            if let (Some(s), Some(d)) = (s, d) { raster_lookup(loader, &s, &d, &t); }
            Ok(Some(Value::Int(0)))
        }

        // ---- sun.font ----
        (b"sun/font/SunFontManager", b"initIDs")
        | (b"sun/font/FreetypeFontScaler", b"initIDs")
        | (b"sun/font/FontManagerNativeLibrary", b"initIDs") => Ok(Some(Value::Null)),

        // StrikeCache pointer frees — release GlyphInfo blocks allocated by
        // awtWinNatives::glyph_image_from_windows (lcdglyph.c port).
        (b"sun/font/StrikeCache", b"freeLongPointer") => {
            let p = match arguments.get(0).copied().unwrap_or(Value::Null) {
                Value::Long(v) => v as usize, _ => 0,
            };
            if p != 0 { crate::share::prims::awtWinNatives::glyph_image_free_pub(p); }
            Ok(Some(Value::Null))
        }
        (b"sun/font/StrikeCache", b"freeIntPointer") => Ok(Some(Value::Null)),
        (b"sun/font/StrikeCache", b"freeLongMemory") => {
            // (long[] glyphPtrs, long pContext) — free each glyph block.
            if let Value::PrimitiveArray(h) = arguments.get(0).copied().unwrap_or(Value::Null) {
                let ptrs: Vec<i64> = {
                    let arrays = loader.arrays.borrow();
                    match arrays.get(h) {
                        Some(TypeArrayOop::Long(v)) => v.clone(),
                        Some(TypeArrayOop::Int(v)) => v.iter().map(|&x| x as i64).collect(),
                        _ => Vec::new(),
                    }
                };
                for p in ptrs { if p != 0 { crate::share::prims::awtWinNatives::glyph_image_free_pub(p as usize); } }
            }
            Ok(Some(Value::Null))
        }
        (b"sun/font/StrikeCache", b"freeIntMemory") => Ok(Some(Value::Null)),
        (b"sun/font/StrikeCache", b"getInvisibleGlyphPtr") => {
            // Sentinel "invisible glyph" pointer — stable nonzero address.
            static INVISIBLE: [u8; 64] = [0; 64];
            Ok(Some(Value::Long(INVISIBLE.as_ptr() as i64)))
        }
        (b"sun/font/NullFontScaler", b"getNullScalerContext") => {
            static NULL_CTX: [u8; 64] = [0; 64];
            Ok(Some(Value::Long(NULL_CTX.as_ptr() as i64)))
        }
        (b"sun/font/NullFontScaler", b"getGlyphImage") => {
            // No rasterizer → return the invisible-glyph sentinel.
            static INVISIBLE: [u8; 64] = [0; 64];
            Ok(Some(Value::Long(INVISIBLE.as_ptr() as i64)))
        }
        (b"sun/font/ColorGlyphSurfaceData", b"initOps")
        | (b"sun/font/ColorGlyphSurfaceData", b"setCurrentGlyph") => Ok(Some(Value::Null)),

        // FreetypeFontScaler — no FreeType in this port; null scaler ⇒ Java fallback
        (b"sun/font/FreetypeFontScaler", b"initNativeScaler") => Ok(Some(Value::Long(0))),
        (b"sun/font/FreetypeFontScaler", b"disposeNativeScaler") => Ok(Some(Value::Null)),
        (b"sun/font/FreetypeFontScaler", b"getFontMetricsNative") => Ok(Some(Value::Null)),
        (b"sun/font/FreetypeFontScaler", b"getGlyphAdvanceNative") => Ok(Some(Value::Float(0.0))),
        (b"sun/font/FreetypeFontScaler", b"getGlyphMetricsNative")
        | (b"sun/font/FreetypeFontScaler", b"getGlyphImageNative") => Ok(Some(Value::Null)),
        (b"sun/font/FreetypeFontScaler", b"getGlyphOutlineBoundsNative") => Ok(Some(Value::Null)),
        (b"sun/font/FreetypeFontScaler", b"getGlyphOutlineNative")
        | (b"sun/font/FreetypeFontScaler", b"getGlyphVectorOutlineNative") => Ok(Some(Value::Null)),
        (b"sun/font/FreetypeFontScaler", b"getGlyphPointNative") => Ok(Some(Value::Null)),
        (b"sun/font/FreetypeFontScaler", b"getGlyphCodeNative") => Ok(Some(Value::Int(0))),
        (b"sun/font/FreetypeFontScaler", b"getNumGlyphsNative") => Ok(Some(Value::Int(0))),
        (b"sun/font/FreetypeFontScaler", b"getMissingGlyphCodeNative") => Ok(Some(Value::Int(0))),
        (b"sun/font/FreetypeFontScaler", b"getUnitsPerEMNative") => Ok(Some(Value::Long(0))),
        (b"sun/font/FreetypeFontScaler", b"createScalerContextNative") => Ok(Some(Value::Long(0))),

        // SunLayoutEngine (harfbuzz) — no harfbuzz; null face/false shape ⇒ Java fallback
        (b"sun/font/SunLayoutEngine", b"createFace") => Ok(Some(Value::Long(0))),
        (b"sun/font/SunLayoutEngine", b"disposeFace") => Ok(Some(Value::Null)),
        (b"sun/font/SunLayoutEngine", b"shape") => Ok(Some(Value::Int(0))),

        // FileFontStrike GDI glyph path — lcdglyph.c port (awtWinNatives).
        // (String family, int style, int size, int glyphCode, boolean fm, int fontDataSize)
        (b"sun/font/FileFontStrike", b"_getGlyphImageFromWindows") => {
            let family = crate::share::prims::stringNatives::string(
                loader, arguments.get(1).copied().unwrap_or(Value::Null))
                .ok().flatten().map(|c| c.into_owned()).unwrap_or_default();
            let style = i32_arg(arguments, 2);
            let size = i32_arg(arguments, 3);
            let glyph = i32_arg(arguments, 4);
            let fm = matches!(arguments.get(5), Some(Value::Int(1)) | Some(Value::Long(1)));
            let font_data_size = i32_arg(arguments, 6);
            Ok(Some(Value::Long(crate::share::prims::awtWinNatives::glyph_image_from_windows_pub(
                &family, style, size, glyph, fm, font_data_size))))
        }

        // ---- WGL / OpenGL pipeline ----
        (b"sun/java2d/opengl/WGLGraphicsConfig", b"initWGL") => {
            // real check: opengl32.dll must load
            #[cfg(windows)]
            {
                let name: Vec<u16> = "opengl32.dll".encode_utf16().chain(std::iter::once(0)).collect();
                let h = unsafe { wgl::LoadLibraryW(name.as_ptr()) };
                Ok(Some(Value::Int(if h.is_null() { 0 } else { 1 })))
            }
            #[cfg(not(windows))]
            Ok(Some(Value::Int(0)))
        }
        (b"sun/java2d/opengl/WGLGraphicsConfig", b"getDefaultPixFmt") => {
            // ChoosePixelFormat on screen DC — real Win32 pixel format selection
            #[cfg(windows)]
            {
                let fmt = unsafe { wgl::default_pix_fmt() };
                Ok(Some(Value::Int(fmt)))
            }
            #[cfg(not(windows))]
            Ok(Some(Value::Int(0)))
        }
        (b"sun/java2d/opengl/WGLGraphicsConfig", b"getWGLConfigInfo")
        | (b"sun/java2d/opengl/WGLGraphicsConfig", b"getOGLCapabilities") => Ok(Some(Value::Long(0))),
        (b"sun/java2d/opengl/OGLContext", b"getOGLIdString") => {
            // OGL_RENDERER/VERSION strings need a live GL context; return null ⇒ Java handles
            Ok(Some(Value::Null))
        }
        (b"sun/java2d/opengl/OGLRenderQueue", b"flushBuffer") => Ok(Some(Value::Null)),
        (b"sun/java2d/opengl/OGLSurfaceData", b"initTexture")
        | (b"sun/java2d/opengl/OGLSurfaceData", b"initFBObject")
        | (b"sun/java2d/opengl/OGLSurfaceData", b"initFlipBackbuffer")
        | (b"sun/java2d/opengl/OGLSurfaceData", b"getTextureTarget")
        | (b"sun/java2d/opengl/OGLSurfaceData", b"getTextureID") => Ok(Some(Value::Int(0))),
        (b"sun/java2d/opengl/OGLRenderer", b"drawPoly")
        | (b"sun/java2d/opengl/OGLMaskFill", b"maskFill")
        | (b"sun/java2d/opengl/OGLTextRenderer", b"drawGlyphList")
        | (b"sun/java2d/opengl/WGLSurfaceData", b"initOps") => Ok(Some(Value::Null)),
        (b"sun/java2d/opengl/WGLSurfaceData", b"updateWindowAccelImpl") => Ok(Some(Value::Int(0))),

        // ---- D3D pipeline ----
        (b"sun/java2d/d3d/D3DGraphicsDevice", b"initD3D") => {
            #[cfg(windows)]
            {
                let name: Vec<u16> = "d3d9.dll".encode_utf16().chain(std::iter::once(0)).collect();
                let h = unsafe { wgl::LoadLibraryW(name.as_ptr()) };
                Ok(Some(Value::Int(if h.is_null() { 0 } else { 1 })))
            }
            #[cfg(not(windows))]
            Ok(Some(Value::Int(0)))
        }
        (b"sun/java2d/d3d/D3DGraphicsDevice", b"getDeviceCapsNative") => Ok(Some(Value::Int(0))),
        (b"sun/java2d/d3d/D3DGraphicsDevice", b"getDeviceIdNative") => Ok(Some(Value::Null)),
        (b"sun/java2d/d3d/D3DGraphicsDevice", b"enterFullScreenExclusiveNative")
        | (b"sun/java2d/d3d/D3DGraphicsDevice", b"exitFullScreenExclusiveNative")
        | (b"sun/java2d/d3d/D3DGraphicsDevice", b"getAdapterOrdinal")
        | (b"sun/java2d/d3d/D3DGraphicsDevice", b"isD3DUsable")
        | (b"sun/java2d/d3d/D3DGraphicsDevice", b"getCurrentDisplayModeNative")
        | (b"sun/java2d/d3d/D3DGraphicsDevice", b"configDisplayModeNative")
        | (b"sun/java2d/d3d/D3DGraphicsDevice", b"enumDisplayModesNative")
        | (b"sun/java2d/d3d/D3DGraphicsDevice", b"getAvailableAcceleratedMemoryNative")
        | (b"sun/java2d/d3d/D3DGraphicsDevice", b"isD3DAvailableOnDeviceNative") => Ok(Some(Value::Int(0))),
        (b"sun/java2d/d3d/D3DRenderQueue", b"flushBuffer") => Ok(Some(Value::Null)),
        (b"sun/java2d/d3d/D3DMaskFill", b"maskFill")
        | (b"sun/java2d/d3d/D3DRenderer", b"drawPoly")
        | (b"sun/java2d/d3d/D3DTextRenderer", b"drawGlyphList") => Ok(Some(Value::Null)),
        (b"sun/java2d/d3d/D3DSurfaceData", b"initTexture")
        | (b"sun/java2d/d3d/D3DSurfaceData", b"initFlipBackbuffer")
        | (b"sun/java2d/d3d/D3DSurfaceData", b"initRTSurface")
        | (b"sun/java2d/d3d/D3DSurfaceData", b"initOps")
        | (b"sun/java2d/d3d/D3DSurfaceData", b"dbGetPixelNative")
        | (b"sun/java2d/d3d/D3DSurfaceData", b"dbSetPixelNative") => Ok(Some(Value::Int(0))),
        (b"sun/java2d/d3d/D3DSurfaceData", b"getNativeResourceNative")
        | (b"sun/java2d/d3d/D3DSurfaceData", b"updateWindowAccelImpl") => Ok(Some(Value::Long(0))),

        // ---- sun.java2d.cmm.lcms (ICC profiles) ----
        (b"sun/java2d/cmm/lcms/LCMS", b"setTagDataNative")
        | (b"sun/java2d/cmm/lcms/LCMS", b"getProfileDataNative")
        | (b"sun/java2d/cmm/lcms/LCMS", b"getTagNative")
        | (b"sun/java2d/cmm/lcms/LCMS", b"loadProfileNative")
        | (b"sun/java2d/cmm/lcms/LCMS", b"createNativeTransform") => lcms_dispatch(loader, name, arguments),
        (b"sun/java2d/cmm/lcms/LCMS", b"colorConvert") => lcms_color_convert(loader, arguments),

        // ---- sun.awt.image.GifImageDecoder (gifdecoder.c port) ----
        (b"sun/awt/image/GifImageDecoder", b"initIDs") => Ok(Some(Value::Null)),
        (b"sun/awt/image/GifImageDecoder", b"parseImage") => {
            gif_parse_image(loader, arguments, output)
                .map(|ok| Some(Value::Int(ok as i32)))
        }

        // ---- sun.awt.image.JPEGImageDecoder (jpegdecoder.c port) ----
        (b"sun/awt/image/JPEGImageDecoder", b"initIDs") => Ok(Some(Value::Null)),
        (b"sun/awt/image/JPEGImageDecoder", b"readImage") => {
            jpeg_read_image(loader, arguments, output)?;
            Ok(Some(Value::Null))
        }

        _ => Ok(None),
    }
}

// ---------------- LCMS (littleCMS) ICC engine ----------------

mod lcms_state {
    use std::collections::HashMap;
    use std::sync::Mutex;
    // profile handle → profile bytes (with pending tag overrides applied)
    pub static PROFILES: Mutex<Option<HashMap<u64, Vec<u8>>>> = Mutex::new(None);
    pub static NEXT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    // transform handle → (in profile id, out profile id)
    pub static TRANSFORMS: Mutex<Option<HashMap<u64, (u64, u64)>>> = Mutex::new(None);
    pub static NEXT_TID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

    pub fn profiles() -> std::sync::MutexGuard<'static, Option<HashMap<u64, Vec<u8>>>> { PROFILES.lock().unwrap() }
    pub fn transforms() -> std::sync::MutexGuard<'static, Option<HashMap<u64, (u64, u64)>>> { TRANSFORMS.lock().unwrap() }
}

fn lcms_tag_bytes(profile: &[u8], sig: u32) -> Option<Vec<u8>> {
    // ICC: header 128 bytes; tag table: u32 count, then count × {sig u32, offset u32, size u32}
    if profile.len() < 132 { return None; }
    let count = u32::from_be_bytes(profile[128..132].try_into().ok()?) as usize;
    for i in 0..count {
        let e = 132 + i * 12;
        if e + 12 > profile.len() { break; }
        let s = u32::from_be_bytes(profile[e..e+4].try_into().unwrap());
        if s == sig {
            let off = u32::from_be_bytes(profile[e+4..e+8].try_into().unwrap()) as usize;
            let size = u32::from_be_bytes(profile[e+8..e+12].try_into().unwrap()) as usize;
            if off + size <= profile.len() { return Some(profile[off..off+size].to_vec()); }
            return None;
        }
    }
    None
}

fn lcms_dispatch<'a>(
    loader: &ClassLoader<'a>,
    name: &[u8],
    arguments: &[Value<'a>],
) -> io::Result<Option<Value<'a>>> {
    let result = match name {
        b"setTagDataNative" => {
            // (ptr, tagSignature, byte[] data)
            let ptr = i64_arg(arguments, 0) as u64;
            let sig = i32_arg(arguments, 1) as u32;
            let data = match arguments.get(2).copied().unwrap_or(Value::Null) {
                Value::PrimitiveArray(h) => {
                    let arrays = loader.arrays.borrow();
                    match arrays.get(h) {
                        Some(TypeArrayOop::Byte(v)) => v.iter().map(|&b| b as u8).collect::<Vec<u8>>(),
                        _ => Vec::new(),
                    }
                }
                _ => Vec::new(),
            };
            let mut g = lcms_state::profiles();
            let m = g.get_or_insert_with(HashMap::new);
            if let Some(p) = m.get_mut(&ptr) {
                // rewrite tag: rebuild profile with tag appended/replaced (append new tag entry)
                let mut newp = p.clone();
                // simplest correct: store override map separately — keep tag table patch by appending data and updating table is complex;
                // store tag data inside profile blob under a side-channel: append "LCMS\0" marker section
                // For correctness we rebuild: parse existing tags, drop old sig, append new
                let count = if newp.len() >= 132 { u32::from_be_bytes(newp[128..132].try_into().unwrap()) as usize } else { 0 };
                let mut tags: Vec<(u32, Vec<u8>)> = Vec::new();
                for i in 0..count {
                    let e = 132 + i * 12;
                    if e + 12 > newp.len() { break; }
                    let s = u32::from_be_bytes(newp[e..e+4].try_into().unwrap());
                    let off = u32::from_be_bytes(newp[e+4..e+8].try_into().unwrap()) as usize;
                    let size = u32::from_be_bytes(newp[e+8..e+12].try_into().unwrap()) as usize;
                    if s != sig && off + size <= newp.len() { tags.push((s, newp[off..off+size].to_vec())); }
                }
                tags.push((sig, data));
                // rebuild: header(128) + table(4+12n) + tag data aligned to 4
                let mut out = newp[..128.min(newp.len())].to_vec();
                while out.len() < 128 { out.push(0); }
                let table_len = 4 + tags.len() * 12;
                let data_start = 128 + table_len;
                let mut offsets = Vec::new();
                let mut pos = data_start;
                for (_, d) in &tags { offsets.push((pos, d.len())); pos += (d.len() + 3) & !3; }
                out.extend_from_slice(&(tags.len() as u32).to_be_bytes());
                for (i, (s, _)) in tags.iter().enumerate() {
                    out.extend_from_slice(&s.to_be_bytes());
                    out.extend_from_slice(&(offsets[i].0 as u32).to_be_bytes());
                    out.extend_from_slice(&(offsets[i].1 as u32).to_be_bytes());
                }
                for (i, (_, d)) in tags.iter().enumerate() {
                    while out.len() < offsets[i].0 { out.push(0); }
                    out.extend_from_slice(d);
                    while out.len() % 4 != 0 { out.push(0); }
                }
                *p = out;
            }
            Value::Null
        }
        b"getProfileDataNative" => {
            let ptr = i64_arg(arguments, 0) as u64;
            let data = lcms_state::profiles().as_ref()
                .and_then(|m| m.get(&ptr).cloned()).unwrap_or_default();
            let h = loader.alloc_type_array(TypeArrayOop::Byte(data.iter().map(|&b| b as i8).collect()));
            Value::PrimitiveArray(h)
        }
        b"getTagNative" => {
            let ptr = i64_arg(arguments, 0) as u64;
            let sig = i32_arg(arguments, 1) as u32;
            let data = lcms_state::profiles().as_ref()
                .and_then(|m| m.get(&ptr))
                .and_then(|p| lcms_tag_bytes(p, sig))
                .unwrap_or_default();
            let h = loader.alloc_type_array(TypeArrayOop::Byte(data.iter().map(|&b| b as i8).collect()));
            Value::PrimitiveArray(h)
        }
        b"loadProfileNative" => {
            let data = match arguments.get(0).copied().unwrap_or(Value::Null) {
                Value::PrimitiveArray(h) => {
                    let arrays = loader.arrays.borrow();
                    match arrays.get(h) {
                        Some(TypeArrayOop::Byte(v)) => v.iter().map(|&b| b as u8).collect::<Vec<u8>>(),
                        _ => Vec::new(),
                    }
                }
                _ => Vec::new(),
            };
            if data.len() < 132 { return Ok(Some(Value::Long(0))); }
            let id = lcms_state::NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let mut g = lcms_state::profiles();
            g.get_or_insert_with(HashMap::new).insert(id, data);
            Value::Long(id as i64)
        }
        b"createNativeTransform" => {
            // (long[] profileIDs, renderingIntent, inFormatter, outFormatter, disposerRef)
            let ids = match arguments.get(0).copied().unwrap_or(Value::Null) {
                Value::PrimitiveArray(h) => {
                    let arrays = loader.arrays.borrow();
                    match arrays.get(h) {
                        Some(TypeArrayOop::Long(v)) => v.clone(),
                        Some(TypeArrayOop::Int(v)) => v.iter().map(|&x| x as i64).collect(),
                        _ => Vec::new(),
                    }
                }
                _ => Vec::new(),
            };
            let in_p = ids.first().copied().unwrap_or(0) as u64;
            let out_p = ids.get(1).copied().unwrap_or(in_p as i64) as u64;
            let tid = lcms_state::NEXT_TID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            lcms_state::transforms().get_or_insert_with(HashMap::new).insert(tid, (in_p, out_p));
            Value::Long(tid as i64)
        }
        _ => Value::Null,
    };
    Ok(Some(result))
}

// ---------------- LCMS color conversion ----------------

// lcms2 formatter bit layout (matches LCMSImageLayout):
//   [0..2] bytes per sample, [3..6] color channels, [7..9] extra samples,
//   [10] DOSWAP, [14] SWAPFIRST, [23] PREMUL
#[derive(Clone, Copy)]
struct LcmsFmt {
    bytes: usize,      // bytes per sample
    channels: usize,   // color channels (1=gray, 3=rgb)
    extra: usize,      // extra (alpha) samples
    doswap: bool,      // reverse sample order (8-bit) / swap sample bytes (16-bit)
    swapfirst: bool,   // extra channel stored first
}

fn lcms_fmt(pixel_type: i32) -> LcmsFmt {
    let t = pixel_type as u32;
    LcmsFmt {
        bytes: (t & 7) as usize,
        channels: ((t >> 3) & 0xF) as usize,
        extra: ((t >> 7) & 7) as usize,
        doswap: (t & (1 << 10)) != 0,
        swapfirst: (t & (1 << 14)) != 0,
    }
}

// Sample order ids in memory: 0=ch0,1=ch1,2=ch2,3=extra0(alpha), ...
// Base order: color channels 0..n, alpha appended; SWAPFIRST puts alpha first.
// DOSWAP reverses the whole sample sequence (lcms semantics for 8-bit BGR/ARGB-in-int).
fn lcms_sample_order(fmt: &LcmsFmt) -> Vec<usize> {
    let mut order: Vec<usize> = Vec::new();
    let n = fmt.channels + fmt.extra;
    for i in 0..n {
        // map logical position -> channel id; extras are ids >= channels
        order.push(i);
    }
    // For 3-channel color, lcms treats channel ids as R,G,B; DOSWAP on the
    // *whole sequence* handles BGR. But lcms actually swaps only color
    // channel significance: PT_BGR_8 = RGB|DOSWAP means memory B,G,R.
    // With extras, sequence is color...,extra...; SWAPFIRST moves extra first.
    // Rebuild explicitly:
    order.clear();
    let alpha_first = fmt.swapfirst && fmt.extra > 0;
    if alpha_first { order.push(fmt.channels); } // extra sample id = channels
    for i in 0..fmt.channels { order.push(i); }
    if !alpha_first { for i in 0..fmt.extra { order.push(fmt.channels + i); } }
    if fmt.doswap && fmt.bytes == 1 {
        order.reverse();
    }
    order
}

// Read `count` samples of `bytes` each starting at byte offset `off` from a
// Java array (byte[] / short[] / int[] storage, offsets are byte offsets).
fn lcms_read_samples(
    loader: &ClassLoader<'_>,
    data: Value<'_>,
    off: usize,
    count: usize,
    bytes: usize,
    doswap16: bool,
) -> Option<Vec<u16>> {
    let h = match data { Value::PrimitiveArray(h) => h, _ => return None };
    let arrays = loader.arrays.borrow();
    let mut out = Vec::with_capacity(count);
    match arrays.get(h) {
        Some(TypeArrayOop::Byte(v)) => {
            let vb: &[i8] = v;
            for i in 0..count {
                let o = off + i * bytes;
                if o + bytes > vb.len() { return None; }
                let mut s = 0u32;
                for b in 0..bytes { s |= ((vb[o + b] as u8) as u32) << (8 * b); }
                out.push(s as u16);
            }
        }
        Some(TypeArrayOop::Short(v)) => {
            for i in 0..count {
                let o = (off + i * bytes) / 2;
                if o >= v.len() { return None; }
                let val = v[o] as u16;
                out.push(if doswap16 { val.swap_bytes() } else { val });
            }
        }
        Some(TypeArrayOop::Int(v)) => {
            // int[] storage: 4 bytes per element, little-endian byte order
            for i in 0..count {
                let o = (off + i * bytes) / 4;
                if o >= v.len() { return None; }
                let e = v[o] as u32;
                let mut s = 0u32;
                for b in 0..bytes.min(4) { s |= ((e >> (8 * b)) & 0xFF) << (8 * b); }
                out.push(s as u16);
            }
        }
        _ => return None,
    }
    Some(out)
}

fn lcms_write_samples(
    loader: &ClassLoader<'_>,
    data: Value<'_>,
    off: usize,
    samples: &[u16],
    bytes: usize,
    doswap16: bool,
) {
    let h = match data { Value::PrimitiveArray(h) => h, _ => return };
    let mut arrays = loader.arrays.borrow_mut();
    match arrays.get_mut(h) {
        Some(TypeArrayOop::Byte(v)) => {
            let vb: &mut [i8] = v;
            for (i, &s) in samples.iter().enumerate() {
                let o = off + i * bytes;
                if o + bytes > vb.len() { break; }
                for b in 0..bytes {
                    vb[o + b] = ((s >> (8 * b)) & 0xFF) as i8;
                }
            }
        }
        Some(TypeArrayOop::Short(v)) => {
            for (i, &s) in samples.iter().enumerate() {
                let o = (off + i * bytes) / 2;
                if o >= v.len() { break; }
                v[o] = (if doswap16 { s.swap_bytes() } else { s }) as i16;
            }
        }
        Some(TypeArrayOop::Int(v)) => {
            for (i, &s) in samples.iter().enumerate() {
                let o = (off + i * bytes) / 4;
                if o >= v.len() { break; }
                v[o] = s as i32;
            }
        }
        _ => {}
    }
}

// ---------- ICC profile parsing ----------

fn lcms_be_u32(b: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_be_bytes(b.get(o..o + 4)?.try_into().ok()?))
}
fn lcms_be_u16(b: &[u8], o: usize) -> Option<u16> {
    Some(u16::from_be_bytes(b.get(o..o + 2)?.try_into().ok()?))
}
fn lcms_be_s15f16(b: &[u8], o: usize) -> Option<f64> {
    let v = lcms_be_u32(b, o)? as i32;
    Some(v as f64 / 65536.0)
}

// Find tag data (borrowed slice into profile).
fn lcms_find_tag<'p>(profile: &'p [u8], sig: u32) -> Option<&'p [u8]> {
    if profile.len() < 132 { return None; }
    let count = u32::from_be_bytes(profile[128..132].try_into().ok()?) as usize;
    for i in 0..count {
        let e = 132 + i * 12;
        if e + 12 > profile.len() { break; }
        let s = u32::from_be_bytes(profile[e..e+4].try_into().unwrap());
        if s == sig {
            let off = u32::from_be_bytes(profile[e+4..e+8].try_into().unwrap()) as usize;
            let size = u32::from_be_bytes(profile[e+8..e+12].try_into().unwrap()) as usize;
            if off + size <= profile.len() { return Some(&profile[off..off+size]); }
            return None;
        }
    }
    None
}

// Parse a tone reproduction curve tag ('curv' or 'para') into a 4096-entry LUT.
fn lcms_parse_trc(tag: &[u8]) -> Option<Vec<f32>> {
    if tag.len() < 8 { return None; }
    let typ = &tag[0..4];
    match typ {
        b"curv" => {
            let count = lcms_be_u32(tag, 8)? as usize;
            let mut vals: Vec<f64> = Vec::new();
            if count == 0 {
                // identity
                return Some((0..4096).map(|i| i as f32 / 4095.0).collect());
            }
            if count == 1 {
                let g = lcms_be_u16(tag, 12)? as f64 / 256.0;
                return Some((0..4096).map(|i| {
                    let x = i as f64 / 4095.0;
                    x.powf(g) as f32
                }).collect());
            }
            if tag.len() < 12 + count * 2 { return None; }
            for i in 0..count {
                vals.push(lcms_be_u16(tag, 12 + i * 2)? as f64 / 65535.0);
            }
            Some((0..4096).map(|i| {
                let x = i as f64 / 4095.0 * (count - 1) as f64;
                let j = x.floor() as usize;
                let f = x - j as f64;
                let a = vals[j.min(count - 1)];
                let b = vals[(j + 1).min(count - 1)];
                (a + (b - a) * f) as f32
            }).collect())
        }
        b"para" => {
            let pt = lcms_be_u16(tag, 8)? as u32;
            // params start at offset 12, s15Fixed16
            let p = |i: usize| -> f64 {
                lcms_be_s15f16(tag, 12 + i * 4).unwrap_or(0.0)
            };
            let g = p(0);
            let a = p(1);
            let bb = p(2);
            let c = p(3);
            let d = p(4);
            let e = p(5);
            let f = p(6);
            let eval = |x: f64| -> f64 {
                match pt {
                    // type 0: Y = (aX+b)^g  for X >= -b/a else 0
                    0 => {
                        if x >= -bb / a { (a * x + bb).powf(g) } else { 0.0 }
                    }
                    // type 1: Y = (aX+b)^g + c  for X >= d else cX
                    1 => {
                        if x >= d { (a * x + bb).powf(g) + c } else { c * x }
                    }
                    // type 2: Y = (aX+b)^g  for X >= d else cX + f
                    2 => {
                        if x >= d { (a * x + bb).powf(g) } else { c * x + f }
                    }
                    // type 3: Y = (aX+b)^g + e  for X >= d else cX
                    3 => {
                        if x >= d { (a * x + bb).powf(g) + e } else { c * x }
                    }
                    // type 4: Y = (aX+b)^g + e  for X >= d else cX + f
                    _ => {
                        if x >= d { (a * x + bb).powf(g) + e } else { c * x + f }
                    }
                }
            };
            Some((0..4096).map(|i| {
                let x = i as f64 / 4095.0;
                eval(x).clamp(0.0, 1.0) as f32
            }).collect())
        }
        _ => None,
    }
}

// Build inverse LUT (4096 entries) from a forward TRC LUT.
fn lcms_invert_lut(fwd: &[f32]) -> Vec<f32> {
    let mut inv = vec![0.0f32; 4096];
    let mut j = 0usize;
    for i in 0..4096 {
        let y = i as f32 / 4095.0;
        while j + 1 < fwd.len() && fwd[j + 1] < y { j += 1; }
        // linear interp between fwd[j], fwd[j+1]
        let a = fwd[j];
        let b = fwd[(j + 1).min(fwd.len() - 1)];
        let x = if b > a {
            j as f32 / 4095.0 + (y - a) / (b - a) / 4095.0
        } else {
            j as f32 / 4095.0
        };
        inv[i] = x.clamp(0.0, 1.0);
    }
    inv
}

// XYZ tag: 'XYZ ' type, three s15Fixed16 numbers at offset 8.
fn lcms_xyz_tag(tag: &[u8]) -> Option<[f64; 3]> {
    if tag.len() < 20 || &tag[0..4] != b"XYZ " { return None; }
    Some([
        lcms_be_s15f16(tag, 8)?,
        lcms_be_s15f16(tag, 12)?,
        lcms_be_s15f16(tag, 16)?,
    ])
}

// Bradford chromatic adaptation matrix (XYZ -> XYZ), D50 reference white.
fn lcms_bradford(src_white: [f64; 3], dst_white: [f64; 3]) -> [[f64; 3]; 3] {
    // Bradford cone response matrix
    const M: [[f64; 3]; 3] = [
        [ 0.8951,  0.2664, -0.1614],
        [-0.7502,  1.7135,  0.0367],
        [ 0.0389, -0.0685,  1.0296],
    ];
    const MI: [[f64; 3]; 3] = [
        [ 0.9869929, -0.1470543,  0.1599627],
        [ 0.4323053,  0.5183603,  0.0492912],
        [-0.0085287,  0.0400428,  0.9684867],
    ];
    fn mul(a: &[[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
        [
            a[0][0]*v[0] + a[0][1]*v[1] + a[0][2]*v[2],
            a[1][0]*v[0] + a[1][1]*v[1] + a[1][2]*v[2],
            a[2][0]*v[0] + a[2][1]*v[1] + a[2][2]*v[2],
        ]
    }
    fn mulm(a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
        let mut r = [[0.0; 3]; 3];
        for i in 0..3 { for j in 0..3 {
            r[i][j] = a[i][0]*b[0][j] + a[i][1]*b[1][j] + a[i][2]*b[2][j];
        }}
        r
    }
    let cs = mul(&M, src_white);
    let cd = mul(&M, dst_white);
    let mut d = [[0.0; 3]; 3];
    for i in 0..3 { d[i][i] = cd[i] / cs[i]; }
    mulm(&MI, &mulm(&d, &M))
}

fn lcms_mat3_inv(m: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let det = m[0][0]*(m[1][1]*m[2][2]-m[1][2]*m[2][1])
            - m[0][1]*(m[1][0]*m[2][2]-m[1][2]*m[2][0])
            + m[0][2]*(m[1][0]*m[2][1]-m[1][1]*m[2][0]);
    if det.abs() < 1e-12 { return [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]]; }
    let id = 1.0 / det;
    [
        [(m[1][1]*m[2][2]-m[1][2]*m[2][1])*id, (m[0][2]*m[2][1]-m[0][1]*m[2][2])*id, (m[0][1]*m[1][2]-m[0][2]*m[1][1])*id],
        [(m[1][2]*m[2][0]-m[1][0]*m[2][2])*id, (m[0][0]*m[2][2]-m[0][2]*m[2][0])*id, (m[0][2]*m[1][0]-m[0][0]*m[1][2])*id],
        [(m[1][0]*m[2][1]-m[1][1]*m[2][0])*id, (m[0][1]*m[2][0]-m[0][0]*m[2][1])*id, (m[0][0]*m[1][1]-m[0][1]*m[1][0])*id],
    ]
}

// Parsed side of a transform: decode LUTs + PCS matrix (linear -> XYZ D50) + inverse.
struct LcmsSide {
    gray: bool,
    dec: Vec<Vec<f32>>,       // per-channel decode (TRC^-1) LUTs, 4096 entries
    enc: Vec<Vec<f32>>,       // per-channel encode (TRC) LUTs
    to_xyz: [[f64; 3]; 3],    // linear device -> XYZ (D50)
    from_xyz: [[f64; 3]; 3],  // XYZ (D50) -> linear device
    // gray PCS scaling: device gray -> XYZ uses wtpt ratios
    gray_wt: Option<[f64; 3]>,
}

fn lcms_parse_side(profile: &[u8]) -> Option<LcmsSide> {
    // detect gray: color space signature 'GRAY' at header offset 16
    if profile.len() < 20 { return None; }
    let cs_sig = &profile[16..20];
    let is_gray = cs_sig == b"GRAY";

    let mut dec = Vec::new();
    let mut enc = Vec::new();
    let mut to_xyz = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
    let mut gray_wt = None;

    if is_gray {
        let trc_tag = lcms_find_tag(profile, u32::from_be_bytes(*b"kTRC"))?;
        let fwd = lcms_parse_trc(trc_tag)?;
        // ICC TRC maps device -> linear PCS: decode = forward, encode = inverse
        dec.push(fwd.clone());
        enc.push(lcms_invert_lut(&fwd));
        // wtpt for gray PCS scaling
        if let Some(wt) = lcms_find_tag(profile, u32::from_be_bytes(*b"wtpt"))
            .and_then(lcms_xyz_tag) {
            gray_wt = Some(wt);
        }
    } else {
        // matrix-shaper RGB: rXYZ/gXYZ/bXYZ columns + rTRC/gTRC/bTRC
        let rx = lcms_find_tag(profile, u32::from_be_bytes(*b"rXYZ")).and_then(lcms_xyz_tag)?;
        let gx = lcms_find_tag(profile, u32::from_be_bytes(*b"gXYZ")).and_then(lcms_xyz_tag)?;
        let bx = lcms_find_tag(profile, u32::from_be_bytes(*b"bXYZ")).and_then(lcms_xyz_tag)?;
        // columns are the primaries
        to_xyz = [
            [rx[0], gx[0], bx[0]],
            [rx[1], gx[1], bx[1]],
            [rx[2], gx[2], bx[2]],
        ];
        // chromatic adaptation from profile wtpt to D50
        if let Some(wt) = lcms_find_tag(profile, u32::from_be_bytes(*b"wtpt"))
            .and_then(lcms_xyz_tag) {
            let d50 = [0.9642, 1.0, 0.8249];
            let cat = lcms_bradford(wt, d50);
            to_xyz = lcms_mat3_mul(&cat, &to_xyz);
        }
        for sig in [*b"rTRC", *b"gTRC", *b"bTRC"] {
            let fwd = lcms_parse_trc(lcms_find_tag(profile, u32::from_be_bytes(sig))?)?;
            dec.push(fwd.clone());
            enc.push(lcms_invert_lut(&fwd));
        }
    }
    let from_xyz = lcms_mat3_inv(to_xyz);
    Some(LcmsSide { gray: is_gray, dec, enc, to_xyz, from_xyz, gray_wt })
}

fn lcms_mat3_mul(a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let mut r = [[0.0; 3]; 3];
    for i in 0..3 { for j in 0..3 {
        r[i][j] = a[i][0]*b[0][j] + a[i][1]*b[1][j] + a[i][2]*b[2][j];
    }}
    r
}

fn lcms_mat3_vec(m: &[[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
    [
        m[0][0]*v[0] + m[0][1]*v[1] + m[0][2]*v[2],
        m[1][0]*v[0] + m[1][1]*v[1] + m[1][2]*v[2],
        m[2][0]*v[0] + m[2][1]*v[1] + m[2][2]*v[2],
    ]
}

// Convert one pixel's normalized channel values through the transform.
// `vals` = decoded device channels (RGB or gray), alpha handled separately.
fn lcms_convert_pixel(
    src: &LcmsSide, dst: &LcmsSide, vals: &[f32], ncomp: usize,
) -> Option<Vec<f32>> {
    // decode to linear
    let mut lin = [0.0f64; 3];
    if src.gray {
        let y = lut_eval(&src.dec[0], vals[0]) as f64;
        // gray -> XYZ: Y = TRC value, X/Z scaled by white point ratios
        let wt = src.gray_wt.unwrap_or([0.9642, 1.0, 0.8249]);
        lin = [y * wt[0] / wt[1], y, y * wt[2] / wt[1]];
    } else {
        for i in 0..3.min(ncomp) {
            lin[i] = lut_eval(&src.dec[i], vals[i]) as f64;
        }
        lin = lcms_mat3_vec(&src.to_xyz, lin);
    }
    // encode to dst
    let mut out_lin = [0.0f64; 3];
    if dst.gray {
        // XYZ -> Y (just take Y component after adapting back is embedded in matrix)
        let xyz = lcms_mat3_vec(&dst.from_xyz, lin);
        let y = xyz[1];
        return Some(vec![lut_eval(&dst.enc[0], y as f32)]);
    }
    out_lin = lcms_mat3_vec(&dst.from_xyz, lin);
    let mut res = Vec::with_capacity(3);
    for i in 0..3 {
        res.push(lut_eval(&dst.enc[i], out_lin[i].clamp(0.0, 1.0) as f32));
    }
    Some(res)
}

fn lut_eval(lut: &[f32], x: f32) -> f32 {
    let pos = (x.clamp(0.0, 1.0) * 4095.0).round() as usize;
    lut[pos.min(lut.len() - 1)]
}

fn lcms_color_convert<'a>(
    loader: &ClassLoader<'a>,
    arguments: &[Value<'a>],
) -> io::Result<Option<Value<'a>>> {
    // colorConvert(trans, w, h, srcOff, srcNext, dstOff, dstNext, srcData, dstData, srcType, dstType)
    // offsets are BYTE offsets into the data array storage.
    let trans = i64_arg(arguments, 0) as u64;
    let w = i32_arg(arguments, 1).max(0) as usize;
    let h = i32_arg(arguments, 2).max(0) as usize;
    let src_off = i32_arg(arguments, 3).max(0) as usize;
    let src_next = i32_arg(arguments, 4);
    let dst_off = i32_arg(arguments, 5).max(0) as usize;
    let dst_next = i32_arg(arguments, 6);
    let src_data = arguments.get(7).copied().unwrap_or(Value::Null);
    let dst_data = arguments.get(8).copied().unwrap_or(Value::Null);
    let src_fmt = lcms_fmt(i32_arg(arguments, 9));
    let dst_fmt = lcms_fmt(i32_arg(arguments, 10));
    if w == 0 || h == 0 { return Ok(Some(Value::Null)); }

    // look up transform -> profile ids
    let (in_id, out_id) = {
        let g = lcms_state::transforms();
        match g.as_ref().and_then(|m| m.get(&trans)) {
            Some(&p) => p,
            None => return Ok(Some(Value::Null)),
        }
    };
    let (in_prof, out_prof) = {
        let g = lcms_state::profiles();
        let m = match g.as_ref() { Some(m) => m, None => return Ok(Some(Value::Null)) };
        match (m.get(&in_id), m.get(&out_id)) {
            (Some(a), Some(b)) => (a.clone(), b.clone()),
            _ => return Ok(Some(Value::Null)),
        }
    };
    let src_side = match lcms_parse_side(&in_prof) { Some(s) => s, None => return Ok(Some(Value::Null)) };
    let dst_side = match lcms_parse_side(&out_prof) { Some(s) => s, None => return Ok(Some(Value::Null)) };

    let src_order = lcms_sample_order(&src_fmt);
    let dst_order = lcms_sample_order(&dst_fmt);
    let src_bpp = (src_fmt.channels + src_fmt.extra) * src_fmt.bytes;
    let dst_bpp = (dst_fmt.channels + dst_fmt.extra) * dst_fmt.bytes;
    let maxv = match src_fmt.bytes { 1 => 255.0f32, 2 => 65535.0, _ => 255.0 };
    let dmaxv = match dst_fmt.bytes { 1 => 255.0f32, 2 => 65535.0, _ => 255.0 };

    for y in 0..h {
        let row = y * src_next.max(0) as usize;
        let drow = y * dst_next.max(0) as usize;
        for x in 0..w {
            let soff = src_off + row + x * src_bpp;
            let doff = dst_off + drow + x * dst_bpp;
            // read src samples in memory order
            let raw = match lcms_read_samples(loader, src_data, soff,
                src_fmt.channels + src_fmt.extra, src_fmt.bytes,
                src_fmt.doswap && src_fmt.bytes == 2) {
                Some(v) => v,
                None => return Ok(Some(Value::Null)),
            };
            // reorder to logical channel order: color channels then alpha(s)
            let mut logical = vec![0f32; src_fmt.channels + src_fmt.extra];
            for (mem_pos, &chan) in src_order.iter().enumerate() {
                let norm = raw[mem_pos] as f32 / maxv;
                if chan < logical.len() { logical[chan] = norm; }
            }
            let alpha: Vec<f32> = (0..src_fmt.extra)
                .map(|e| logical[src_fmt.channels + e])
                .collect();
            let ncomp = src_fmt.channels;
            let color_vals = &logical[..ncomp.min(3)];
            let converted = lcms_convert_pixel(&src_side, &dst_side, color_vals, ncomp);
            // build dst logical channels
            let mut dst_logical = vec![0f32; dst_fmt.channels + dst_fmt.extra];
            match converted {
                Some(cv) => {
                    for i in 0..dst_fmt.channels.min(cv.len()) {
                        dst_logical[i] = cv[i];
                    }
                    // gray->rgb or rgb->gray channel count mismatch: replicate/average
                    if dst_fmt.channels == 3 && cv.len() == 1 {
                        for i in 0..3 { dst_logical[i] = cv[0]; }
                    } else if dst_fmt.channels == 1 && cv.len() == 3 {
                        dst_logical[0] = 0.2126*cv[0] + 0.7152*cv[1] + 0.0722*cv[2];
                    }
                }
                None => {
                    // unsupported profile: copy channels through
                    for i in 0..dst_fmt.channels.min(ncomp) {
                        dst_logical[i] = logical[i];
                    }
                }
            }
            for (e, &a) in alpha.iter().enumerate() {
                if src_fmt.channels + e < dst_logical.len() {
                    dst_logical[dst_fmt.channels + e] = a;
                }
            }
            // quantize + write in dst memory order
            let mut out_raw = vec![0u16; dst_fmt.channels + dst_fmt.extra];
            for (mem_pos, &chan) in dst_order.iter().enumerate() {
                if chan < dst_logical.len() {
                    let q = (dst_logical[chan].clamp(0.0, 1.0) * dmaxv).round() as u16;
                    out_raw[mem_pos] = q;
                }
            }
            lcms_write_samples(loader, dst_data, doff, &out_raw,
                dst_fmt.bytes, dst_fmt.doswap && dst_fmt.bytes == 2);
        }
    }
    Ok(Some(Value::Null))
}

#[cfg(windows)]
unsafe extern "system" {
    fn BitBlt(hdc: *mut std::ffi::c_void, x: i32, y: i32, w: i32, h: i32, src: *mut std::ffi::c_void, sx: i32, sy: i32, rop: u32) -> i32;
}
#[cfg(windows)]
fn gdi_bitblt(dc: *mut std::ffi::c_void, x: i32, y: i32, w: i32, h: i32, src: *mut std::ffi::c_void, sx: i32, sy: i32) {
    unsafe { BitBlt(dc, x, y, w, h, src, sx, sy, 0x00CC0020); }
}
#[cfg(windows)]
unsafe extern "system" { fn SetPixel(hdc: *mut std::ffi::c_void, x: i32, y: i32, color: u32) -> u32; }
#[cfg(windows)]
fn gdi_set_pixel(dc: *mut std::ffi::c_void, x: i32, y: i32, color: u32) { unsafe { SetPixel(dc, x, y, color); } }

fn sg2d_pixel(loader: &ClassLoader, arguments: &[Value<'_>], idx: usize) -> i32 {
    obj_handle(arguments.get(idx).copied().unwrap_or(Value::Null))
        .and_then(|h| read_int_field(loader, h, b"pixel"))
        .unwrap_or(0)
}

// ---------------- Raster access (sun.awt.image / java.awt.image) ----------------

#[derive(Clone)]
struct RasterInfo {
    array: usize,       // TypeArray handle ([I / [B / [S)
    kind: u8,           // 0=int32, 1=byte, 2=short
    width: i32,
    height: i32,
    scan_stride: i64,
    pix_stride: i64,
    num_elems: i64,     // data elements per pixel
    offset: i64,        // base offset into array
}

fn read_i64_field(loader: &ClassLoader, h: usize, name: &[u8]) -> Option<i64> {
    let objects = loader.borrow_objects();
    let o = objects.get(h)?;
    let slot = o.klass.instanceField(name, b"I").ok()? as usize;
    match o.fields.get(slot) {
        Some(Value::Int(v)) => Some(*v as i64),
        Some(Value::Long(v)) => Some(*v),
        _ => None,
    }
}

fn read_obj_field_any(loader: &ClassLoader, h: usize, name: &[u8]) -> Option<usize> {
    let objects = loader.borrow_objects();
    let o = objects.get(h)?;
    // find field by name regardless of descriptor
    for info in &o.klass.instance_field_infos {
        if info.name == name {
            if let Some(v) = o.fields.get(info.slot as usize) {
                match v {
                    Value::Object(x) | Value::PrimitiveArray(x) => return Some(*x),
                    _ => return None,
                }
            }
        }
    }
    None
}

/// Locate the backing primitive array + geometry for a Raster (or BufferedImage→raster).
fn raster_info(loader: &ClassLoader, raster: usize) -> Option<RasterInfo> {
    let objects = loader.borrow_objects();
    let o = objects.get(raster)?;
    let width = read_i64_field(loader, raster, b"width").unwrap_or(0) as i32;
    let height = read_i64_field(loader, raster, b"height").unwrap_or(0) as i32;
    let num_bands = read_i64_field(loader, raster, b"numBands").unwrap_or(1);
    let num_elems = read_i64_field(loader, raster, b"numDataElements").unwrap_or(num_bands);
    let scan = read_i64_field(loader, raster, b"scanlineStride").unwrap_or(width as i64 * num_elems.max(1));
    let pix = read_i64_field(loader, raster, b"pixelStride").unwrap_or(num_elems.max(1));
    drop(objects);
    // backing array: field "data" ([I/[B/[S) on ComponentRaster subclasses
    let data_h = {
        let objects = loader.borrow_objects();
        let o = objects.get(raster)?;
        let mut found = None;
        for info in &o.klass.instance_field_infos {
            if info.name == b"data" {
                if let Some(Value::PrimitiveArray(a)) = o.fields.get(info.slot as usize) {
                    found = Some(*a);
                }
            }
        }
        found
    }?;
    let (kind, array_len) = {
        let arrays = loader.arrays.borrow();
        match arrays.get(data_h)? {
            TypeArrayOop::Int(v) => (0u8, v.len() as i64),
            TypeArrayOop::Byte(v) => (1u8, v.len() as i64),
            TypeArrayOop::Short(v) => (2u8, v.len() as i64),
            _ => return None,
        }
    };
    // dataOffsets[0] for band 0 base offset
    let offset = {
        let objects = loader.borrow_objects();
        let o = objects.get(raster)?;
        let mut off = 0i64;
        for info in &o.klass.instance_field_infos {
            if info.name == b"dataOffsets" {
                if let Some(Value::PrimitiveArray(a)) = o.fields.get(info.slot as usize) {
                    let arrays = loader.arrays.borrow();
                    if let Some(TypeArrayOop::Int(v)) = arrays.get(*a) {
                        off = v.first().copied().unwrap_or(0) as i64;
                    }
                }
            }
        }
        off
    };
    let _ = array_len;
    Some(RasterInfo { array: data_h, kind, width, height, scan_stride: scan, pix_stride: pix, num_elems, offset })
}

fn raster_of_bufimg(loader: &ClassLoader, bimg: usize) -> Option<usize> {
    // BufferedImage.raster → WritableRaster
    read_obj_field_any(loader, bimg, b"raster")
}

fn raster_elem_idx(info: &RasterInfo, x: i32, y: i32, band: i64) -> i64 {
    info.offset + (y as i64) * info.scan_stride + (x as i64) * info.pix_stride + band * info.pix_stride
}

fn raster_get(loader: &ClassLoader, info: &RasterInfo, x: i32, y: i32, band: i64) -> i32 {
    let idx = raster_elem_idx(info, x, y, band);
    if idx < 0 { return 0; }
    let arrays = loader.arrays.borrow();
    let Some(a) = arrays.get(info.array) else { return 0 };
    let i = idx as usize;
    match (a, info.kind) {
        (TypeArrayOop::Int(v), 0) => v.get(i).copied().unwrap_or(0),
        (TypeArrayOop::Byte(v), 1) => v.get(i).copied().unwrap_or(0) as i32,
        (TypeArrayOop::Short(v), 2) => v.get(i).copied().unwrap_or(0) as i32,
        _ => 0,
    }
}

fn raster_set(loader: &ClassLoader, info: &RasterInfo, x: i32, y: i32, band: i64, val: i32) {
    let idx = raster_elem_idx(info, x, y, band);
    if idx < 0 { return; }
    let mut arrays = loader.arrays.borrow_mut();
    let Some(a) = arrays.get_mut(info.array) else { return };
    let i = idx as usize;
    match (a, info.kind) {
        (TypeArrayOop::Int(v), 0) => { if i < v.len() { v[i] = val; } }
        (TypeArrayOop::Byte(v), 1) => { if i < v.len() { v[i] = val as i8; } }
        (TypeArrayOop::Short(v), 2) => { if i < v.len() { v[i] = val as i16; } }
        _ => {}
    }
}

fn read_f64_array(loader: &ClassLoader, v: Value<'_>) -> Vec<f64> {
    if let Value::PrimitiveArray(h) = v {
        let arrays = loader.arrays.borrow();
        if let Some(TypeArrayOop::Double(vals)) = arrays.get(h) {
            return vals.clone();
        }
    }
    Vec::new()
}

/// java.awt.image.Kernel → (width, height, originX, originY, data f64)
fn read_kernel(loader: &ClassLoader, k: Value<'_>) -> Option<(i32, i32, i32, i32, Vec<f64>)> {
    let h = obj_handle(k)?;
    let get_i = |name: &[u8]| -> i32 {
        let objects = loader.borrow_objects();
        objects.get(h).and_then(|o| {
            for info in &o.klass.instance_field_infos {
                if info.name == name {
                    if let Some(Value::Int(v)) = o.fields.get(info.slot as usize) { return Some(*v); }
                }
            }
            None
        }).unwrap_or(0)
    };
    let data_h = read_obj_field_any(loader, h, b"data")?;
    let arrays = loader.arrays.borrow();
    let data: Vec<f64> = match arrays.get(data_h) {
        Some(TypeArrayOop::Float(v)) => v.iter().map(|&x| x as f64).collect(),
        Some(TypeArrayOop::Double(v)) => v.clone(),
        _ => return None,
    };
    drop(arrays);
    Some((get_i(b"width"), get_i(b"height"), get_i(b"originX"), get_i(b"originY"), data))
}

/// byte[][] LUT → Vec<Vec<i32>>
fn read_byte_tables(loader: &ClassLoader, v: Value<'_>) -> Vec<Vec<i32>> {
    let Some(oh) = obj_handle(v) else { return Vec::new() };
    // Object[] of byte[]
    let mut out = Vec::new();
    {
        let obj_arrays = loader.obj_arrays.borrow();
        let Some(arr) = obj_arrays.get(oh) else { return out };
        let n = arr.len();
        for i in 0..n {
            let Ok(v) = arr.get(i) else { continue };
            if let Value::PrimitiveArray(bh) = v {
                let arrays = loader.arrays.borrow();
                if let Some(TypeArrayOop::Byte(bytes)) = arrays.get(bh) {
                    out.push(bytes.iter().map(|&b| b as i32).collect());
                }
            }
        }
    }
    out
}

fn raster_transform(loader: &ClassLoader, src: &RasterInfo, dst: &RasterInfo, m: &[f64], interp: i32) {
    // dst(x,y) = src(M·(x,y)) — m = [m00,m01,m02,m10,m11,m12]
    let (m00,m01,m02,m10,m11,m12) = (m[0],m[1],m[2],m[3],m[4],m[5]);
    let bands = src.num_elems.max(1).min(dst.num_elems.max(1));
    for y in 0..dst.height {
        for x in 0..dst.width {
            let sx = m00 * x as f64 + m01 * y as f64 + m02;
            let sy = m10 * x as f64 + m11 * y as f64 + m12;
            for b in 0..bands {
                let v = if interp == 0 {
                    raster_get(loader, src, sx.round() as i32, sy.round() as i32, b as i64)
                } else {
                    // bilinear
                    let x0 = sx.floor() as i32; let y0 = sy.floor() as i32;
                    let fx = (sx - x0 as f64) as f32; let fy = (sy - y0 as f64) as f32;
                    let p00 = raster_get(loader, src, x0, y0, b as i64) as f32;
                    let p10 = raster_get(loader, src, x0+1, y0, b as i64) as f32;
                    let p01 = raster_get(loader, src, x0, y0+1, b as i64) as f32;
                    let p11 = raster_get(loader, src, x0+1, y0+1, b as i64) as f32;
                    ((p00*(1.0-fx)+p10*fx)*(1.0-fy) + (p01*(1.0-fx)+p11*fx)*fy).round() as i32
                };
                raster_set(loader, dst, x, y, b as i64, v);
            }
        }
    }
}

fn raster_convolve(loader: &ClassLoader, src: &RasterInfo, dst: &RasterInfo, k: &(i32,i32,i32,i32,Vec<f64>)) {
    let (kw, kh, ox, oy, data) = k;
    let bands = src.num_elems.max(1).min(dst.num_elems.max(1));
    for y in 0..dst.height {
        for x in 0..dst.width {
            for b in 0..bands {
                let mut acc = 0f64;
                for j in 0..*kh {
                    for i in 0..*kw {
                        let sx = x + i - ox;
                        let sy = y + j - oy;
                        let kv = data.get((j * kw + i) as usize).copied().unwrap_or(0.0);
                        if sx >= 0 && sy >= 0 && sx < src.width && sy < src.height {
                            acc += raster_get(loader, src, sx, sy, b as i64) as f64 * kv;
                        }
                    }
                }
                raster_set(loader, dst, x, y, b as i64, acc.round() as i32);
            }
        }
    }
}

fn raster_lookup(loader: &ClassLoader, src: &RasterInfo, dst: &RasterInfo, tables: &[Vec<i32>]) {
    let bands = src.num_elems.max(1).min(dst.num_elems.max(1));
    for y in 0..dst.height.min(src.height) {
        for x in 0..dst.width.min(src.width) {
            for b in 0..bands {
                let v = raster_get(loader, src, x, y, b as i64) & 0xff;
                let nv = tables.get(b as usize).and_then(|t| t.get(v as usize)).copied().unwrap_or(v);
                raster_set(loader, dst, x, y, b as i64, nv);
            }
        }
    }
}

fn surf_info(sd: usize) -> Option<SurfInfo> {
    let g = SURF_INFOS.lock().unwrap();
    g.as_ref().and_then(|m| m.get(&sd)).map(|i| SurfInfo{array:i.array,offset:i.offset,bitoffset:i.bitoffset,width:i.width,height:i.height,pix_str:i.pix_str,scan_str:i.scan_str})
}

/// Read Path2D pointTypes(byte[])/floatCoords(float[])/numTypes/numCoords/windingRule.
fn read_path2d(loader: &ClassLoader, p2d: Option<usize>) -> Option<(Vec<i8>, Vec<f32>, i32, i32, i32)> {
    let h = p2d?;
    let objects = loader.borrow_objects();
    let obj = objects.get(h)?;
    // fields live on java.awt.geom.Path2D (superclass of Float)
    let get_arr = |name: &[u8], desc: &[u8]| -> Option<usize> {
        let slot = obj.klass.instanceField(name, desc).ok()? as usize;
        match obj.fields.get(slot) {
            Some(Value::PrimitiveArray(a)) => Some(*a),
            _ => None,
        }
    };
    let get_int = |name: &[u8]| -> i32 {
        let slot = obj.klass.instanceField(name, b"I").ok().map(|s| s as usize);
        slot.and_then(|s| match obj.fields.get(s) { Some(Value::Int(v)) => Some(*v), _ => None }).unwrap_or(0)
    };
    let types_h = get_arr(b"pointTypes", b"[B")?;
    let coords_h = get_arr(b"floatCoords", b"[F")?;
    let num_types = get_int(b"numTypes");
    let num_coords = get_int(b"numCoords");
    let rule = get_int(b"windingRule");
    drop(objects);
    let types = {
        let arrays = loader.arrays.borrow();
        match arrays.get(types_h) { Some(TypeArrayOop::Byte(v)) => v.iter().take(num_types.max(0) as usize).map(|&b| b as i8).collect(), _ => return None }
    };
    let coords = {
        let arrays = loader.arrays.borrow();
        match arrays.get(coords_h) { Some(TypeArrayOop::Float(v)) => v.iter().take(num_coords.max(0) as usize).copied().collect(), _ => return None }
    };
    Some((types, coords, num_types, num_coords, if rule == 0 {0} else {1}))
}

/// Feed Path2D segment stream into a SpanIter (transX/Y added to all coords).
fn feed_path2d(it: &mut SpanIter, types: &[i8], coords: &[f32], ntypes: i32, ncoords: i32, tx: f32, ty: f32) {
    let mut ci = 0usize;
    let n = ntypes.min(types.len() as i32).max(0) as usize;
    for i in 0..n {
        let t = types[i];
        let need = match t { 0|1 => 1, 2 => 2, 3 => 3, _ => 0 };
        let seg = coords.get(ci..ci + need*2).unwrap_or(&[]);
        match t {
            0 => { // MOVE_TO
                it.move_to(seg.first().copied().unwrap_or(0.0)+tx, seg.get(1).copied().unwrap_or(0.0)+ty);
            }
            1 => { // LINETO
                it.line_to(seg.first().copied().unwrap_or(0.0)+tx, seg.get(1).copied().unwrap_or(0.0)+ty);
            }
            2 => { // QUADTO
                it.quad_to(seg.first().copied().unwrap_or(0.0)+tx, seg.get(1).copied().unwrap_or(0.0)+ty,
                           seg.get(2).copied().unwrap_or(0.0)+tx, seg.get(3).copied().unwrap_or(0.0)+ty);
            }
            3 => { // CUBICTO
                it.curve_to(seg.first().copied().unwrap_or(0.0)+tx, seg.get(1).copied().unwrap_or(0.0)+ty,
                            seg.get(2).copied().unwrap_or(0.0)+tx, seg.get(3).copied().unwrap_or(0.0)+ty,
                            seg.get(4).copied().unwrap_or(0.0)+tx, seg.get(5).copied().unwrap_or(0.0)+ty);
            }
            4 => it.close_path(), // CLOSE
            _ => {}
        }
        ci += need * 2;
        let _ = ncoords;
    }
}

/// Read AffineTransform m00..m12 (package-private doubles on java.awt.geom.AffineTransform).
fn read_affine(loader: &ClassLoader, h: usize) -> Option<[f64; 6]> {
    let objects = loader.borrow_objects();
    let obj = objects.get(h)?;
    let mut m = [0f64; 6];
    for (i, name) in [b"m00".as_slice(), b"m10", b"m01", b"m11", b"m02", b"m12"].iter().enumerate() {
        let slot = obj.klass.instanceField(name, b"D").ok()? as usize;
        m[i] = match obj.fields.get(slot) { Some(Value::Double(v)) => *v, _ => return None };
    }
    Some(m)
}

/// Affine (nearest-neighbor) blit dst←src via inverse transform.
fn surf_transform_blit(loader: &ClassLoader, src: usize, dst: usize, sx1: i32, sy1: i32, sx2: i32, sy2: i32,
                       dx1: i32, dy1: i32, dx2: i32, dy2: i32, m: &[f64; 6]) {
    let (si, di) = (surf_info(src), surf_info(dst));
    let (Some(si), Some(di)) = (si, di) else { return };
    // m = [m00,m10,m01,m11,m02,m12] (x' = m00*x+m01*y+m02 ; y' = m10*x+m11*y+m12)
    let (m00,m10,m01,m11,m02,m12) = (m[0],m[1],m[2],m[3],m[4],m[5]);
    let det = m00*m11 - m01*m10;
    if det.abs() < 1e-12 { return; }
    // inverse
    let (i00,i01,i02) = (m11/det, -m01/det, (m01*m12 - m11*m02)/det);
    let (i10,i11,i12) = (-m10/det, m00/det, (m10*m02 - m00*m12)/det);
    let (x0,x1) = (dx1.min(dx2), dx1.max(dx2));
    let (y0,y1) = (dy1.min(dy2), dy1.max(dy2));
    for y in y0..=y1 {
        for x in x0..=x1 {
            // dst pixel (x,y) → src coords via inverse
            let u = i00*x as f64 + i01*y as f64 + i02;
            let v = i10*x as f64 + i11*y as f64 + i12;
            let su = u.round() as i32;
            let sv = v.round() as i32;
            if su >= sx1 && su < sx2 && sv >= sy1 && sv < sy2 {
                let px = surf_get_px(loader, &si, su, sv);
                surf_set_px(loader, &di, x, y, px);
            }
        }
    }
}

fn f64_arg(arguments: &[Value<'_>], i: usize) -> f64 {
    match arguments.get(i).copied().unwrap_or(Value::Null) {
        Value::Double(v) => v,
        Value::Float(v) => v as f64,
        Value::Int(v) => v as f64,
        Value::Long(v) => v as f64,
        _ => 0.0,
    }
}

fn surf_draw_line_f(loader: &ClassLoader, sd: usize, x1: f64, y1: f64, x2: f64, y2: f64, pixel: i32) {
    let steps = ((x2-x1).abs().max((y2-y1).abs()) * 2.0).ceil().max(1.0) as i32;
    for i in 0..=steps {
        let t = i as f64 / steps as f64;
        surf_set_px_at(loader, sd, (x1 + (x2-x1)*t).round() as i32, (y1 + (y2-y1)*t).round() as i32, pixel);
    }
}

fn surf_set_px_at(loader: &ClassLoader, sd: usize, x: i32, y: i32, pixel: i32) {
    let info = { let g = SURF_INFOS.lock().unwrap(); g.as_ref().and_then(|m| m.get(&sd)).map(|i| SurfInfo{array:i.array,offset:i.offset,bitoffset:i.bitoffset,width:i.width,height:i.height,pix_str:i.pix_str,scan_str:i.scan_str}) };
    if let Some(i) = info {
        if x >= 0 && y >= 0 && x < i.width && y < i.height { surf_set_px(loader, &i, x, y, pixel); }
    }
}

fn surf_fill_poly4(loader: &ClassLoader, sd: usize, ax: f64, ay: f64, bx: f64, by: f64, cx: f64, cy: f64, dx: f64, dy: f64, pixel: i32) {
    // Scanline fill of convex quad (parallelogram): for each y, intersect edges.
    let ys = [ay, by, cy, dy];
    let y0 = ys.iter().fold(f64::INFINITY, |a,&b| a.min(b)).floor() as i32;
    let y1 = ys.iter().fold(f64::NEG_INFINITY, |a,&b| a.max(b)).ceil() as i32;
    let xs = [ax, bx, cx, dx];
    let xe = [(bx,by),(cx,cy),(dx,dy),(ax,ay)];
    let v = [(ax,ay),(bx,by),(cx,cy),(dx,dy)];
    for y in y0..=y1 {
        let yc = y as f64 + 0.5;
        let mut ix = Vec::with_capacity(4);
        for i in 0..4 {
            let (x0,y0e) = v[i]; let (x1,y1e) = xe[i];
            let (lo,hi) = if y0e <= y1e { (y0e,y1e) } else { (y1e,y0e) };
            if yc >= lo && yc < hi && (y1e - y0e).abs() > 1e-9 {
                let t = (yc - y0e) / (y1e - y0e);
                ix.push(x0 + (x1 - x0) * t);
            }
        }
        if ix.len() >= 2 {
            ix.sort_by(|a,b| a.partial_cmp(b).unwrap());
            let px0 = ix[0].floor() as i32;
            let px1 = ix[ix.len()-1].ceil() as i32;
            for x in px0..px1 { surf_set_px_at(loader, sd, x, y, pixel); }
        }
        let _ = xs;
    }
}

fn surf_scale_blit(loader: &ClassLoader, src: usize, dst: usize, sx1: i32, sy1: i32, sx2: i32, sy2: i32, dx1: f64, dy1: f64, dx2: f64, dy2: f64) {
    let sw = (sx2 - sx1).max(1) as f64;
    let sh = (sy2 - sy1).max(1) as f64;
    let dw = (dx2 - dx1).abs().max(1.0);
    let dh = (dy2 - dy1).abs().max(1.0);
    let x0 = dx1.min(dx2).floor() as i32;
    let x1 = dx1.max(dx2).ceil() as i32;
    let y0 = dy1.min(dy2).floor() as i32;
    let y1 = dy1.max(dy2).ceil() as i32;
    let si = { let g = SURF_INFOS.lock().unwrap(); g.as_ref().and_then(|m| m.get(&src)).map(|i| SurfInfo{array:i.array,offset:i.offset,bitoffset:i.bitoffset,width:i.width,height:i.height,pix_str:i.pix_str,scan_str:i.scan_str}) };
    let di = { let g = SURF_INFOS.lock().unwrap(); g.as_ref().and_then(|m| m.get(&dst)).map(|i| SurfInfo{array:i.array,offset:i.offset,bitoffset:i.bitoffset,width:i.width,height:i.height,pix_str:i.pix_str,scan_str:i.scan_str}) };
    let (Some(si), Some(di)) = (si, di) else { return };
    for y in y0..=y1 {
        for x in x0..=x1 {
            let u = ((x as f64 - dx1) / dw * sw + sx1 as f64).round() as i32;
            let v = ((y as f64 - dy1) / dh * sh + sy1 as f64).round() as i32;
            let px = surf_get_px(loader, &si, u.clamp(sx1, sx2-1), v.clamp(sy1, sy2-1));
            surf_set_px(loader, &di, x, y, px);
        }
    }
}

// ---------------- SurfaceData pixel buffer registry ----------------

struct SurfInfo {
    array: usize,          // TypeArray handle (int[]/byte[]/short[])
    offset: i64,
    bitoffset: i64,
    width: i32,
    height: i32,
    pix_str: i64,          // elements per pixel
    scan_str: i64,         // elements per scanline
}

static SURF_INFOS: Mutex<Option<HashMap<usize, SurfInfo>>> = Mutex::new(None);

fn i64_arg(arguments: &[Value<'_>], i: usize) -> i64 {
    match arguments.get(i).copied().unwrap_or(Value::Null) {
        Value::Long(v) => v,
        Value::Int(v) => i64::from(v),
        _ => 0,
    }
}

fn read_int_field(loader: &ClassLoader, handle: usize, name: &[u8]) -> Option<i32> {
    let objects = loader.borrow_objects();
    let object = objects.get(handle)?;
    let slot = object.klass.instanceField(name, b"I").ok()? as usize;
    match object.fields.get(slot) {
        Some(Value::Int(v)) => Some(*v),
        Some(Value::Long(v)) => Some(*v as i32),
        _ => None,
    }
}

fn read_byte_array(loader: &ClassLoader, v: Value<'_>) -> Vec<i8> {
    if let Value::PrimitiveArray(h) = v {
        read_byte_array_h(loader, h).unwrap_or_default()
    } else { Vec::new() }
}
fn read_byte_array_h(loader: &ClassLoader, h: usize) -> Option<Vec<i8>> {
    let arrays = loader.arrays.borrow();
    match arrays.get(h) {
        Some(TypeArrayOop::Byte(vals)) => Some(vals.clone()),
        _ => None,
    }
}

fn maskfill_args(arguments: &[Value<'_>]) -> (Option<usize>, Option<usize>, i32, i32, i32, i32, Option<(usize, i32, i32)>) {
    // MaskFill: (this, sg2d, sData, comp, x,y,w,h, mask,maskoff,maskscan) — 11 args
    // FillRect: (this, sg2d, dest, x,y,w,h) — 7 args
    let n = arguments.len();
    if n >= 11 {
        let mask_h = obj_handle(arguments[8]);
        (
            obj_handle(arguments[1]),
            obj_handle(arguments[2]),
            i32_arg(arguments, 4), i32_arg(arguments, 5), i32_arg(arguments, 6), i32_arg(arguments, 7),
            mask_h.map(|mh| (mh, i32_arg(arguments, 9), i32_arg(arguments, 10))),
        )
    } else {
        (
            obj_handle(arguments[1]),
            obj_handle(arguments[2]),
            i32_arg(arguments, 3), i32_arg(arguments, 4), i32_arg(arguments, 5), i32_arg(arguments, 6),
            None,
        )
    }
}

/// Write `pixel` (packed per surface format) into surf at (x,y).
/// Element kinds: Int→i32 ARGB; Short→u16; Byte→3/4 bytes per px.
fn surf_set_px(loader: &ClassLoader, info: &SurfInfo, x: i32, y: i32, pixel: i32) {
    let idx = info.offset + (y as i64) * info.scan_str + (x as i64) * info.pix_str;
    if idx < 0 { return; }
    let mut arrays = loader.arrays.borrow_mut();
    let Some(arr) = arrays.get_mut(info.array) else { return };
    match arr {
        TypeArrayOop::Int(v) => {
            if (idx as usize) < v.len() { v[idx as usize] = pixel; }
        }
        TypeArrayOop::Short(v) => {
            // 565 or 555 — take high bits approximation
            let p = ((pixel >> 8) & 0xF800) | ((pixel >> 5) & 0x07E0) | ((pixel >> 3) & 0x001F);
            if (idx as usize) < v.len() { v[idx as usize] = p as i16; }
        }
        TypeArrayOop::Byte(v) => {
            // 4-byte ABGR or 3-byte BGR; write pixel bytes LE
            let b = pixel.to_le_bytes();
            let n = info.pix_str.max(1) as usize;
            for k in 0..n.min(4) {
                let j = idx as usize + k;
                if j < v.len() { v[j] = b[k] as i8; }
            }
        }
        _ => {}
    }
}

fn surf_get_px(loader: &ClassLoader, info: &SurfInfo, x: i32, y: i32) -> i32 {
    let idx = info.offset + (y as i64) * info.scan_str + (x as i64) * info.pix_str;
    if idx < 0 { return 0; }
    let arrays = loader.arrays.borrow();
    let Some(arr) = arrays.get(info.array) else { return 0 };
    match arr {
        TypeArrayOop::Int(v) => v.get(idx as usize).copied().unwrap_or(0),
        TypeArrayOop::Short(v) => {
            let s = v.get(idx as usize).copied().unwrap_or(0) as u16;
            // expand 565 → ARGB approx
            let r = ((s >> 11) & 0x1F) as i32; let r = (r << 3) | (r >> 2);
            let g = ((s >> 5) & 0x3F) as i32; let g = (g << 2) | (g >> 4);
            let b = (s & 0x1F) as i32; let b = (b << 3) | (b >> 2);
            (-16777216i32) | (r << 16) | (g << 8) | b
        }
        TypeArrayOop::Byte(v) => {
            let mut px = 0i32;
            for k in 0..4 {
                if let Some(&b) = v.get(idx as usize + k) {
                    px |= (b as i32 as u32 as i32) << (8 * k);
                }
            }
            px
        }
        _ => 0,
    }
}

fn surf_fill_rect(loader: &ClassLoader, sd: usize, x: i32, y: i32, w: i32, h: i32, pixel: i32,
                  mask: Option<(&[i8], i32, i32)>) {
    let info = {
        let g = SURF_INFOS.lock().unwrap();
        g.as_ref().and_then(|m| m.get(&sd)).map(|i| SurfInfo { array: i.array, offset: i.offset, bitoffset: i.bitoffset, width: i.width, height: i.height, pix_str: i.pix_str, scan_str: i.scan_str })
    };
    let Some(info) = info else { return };
    let (x0, y0) = (x.max(0), y.max(0));
    let (x1, y1) = ((x + w).min(info.width), (y + h).min(info.height));
    for yy in y0..y1 {
        for xx in x0..x1 {
            if let Some((m, mo, ms)) = mask {
                let mi = (yy - y) as i64 * ms as i64 + (xx - x) as i64 + mo as i64;
                if m.get(mi as usize).copied().unwrap_or(0) == 0 { continue; }
            }
            surf_set_px(loader, &info, xx, yy, pixel);
        }
    }
}

fn surf_draw_line(loader: &ClassLoader, sd: usize, x1: i32, y1: i32, x2: i32, y2: i32, pixel: i32) {
    let info = {
        let g = SURF_INFOS.lock().unwrap();
        g.as_ref().and_then(|m| m.get(&sd)).map(|i| SurfInfo { array: i.array, offset: i.offset, bitoffset: i.bitoffset, width: i.width, height: i.height, pix_str: i.pix_str, scan_str: i.scan_str })
    };
    let Some(info) = info else { return };
    // Bresenham
    let (mut x, mut y) = (x1, y1);
    let dx = (x2 - x1).abs(); let dy = -(y2 - y1).abs();
    let sx = if x1 < x2 { 1 } else { -1 };
    let sy = if y1 < y2 { 1 } else { -1 };
    let mut err = dx + dy;
    loop {
        if x >= 0 && y >= 0 && x < info.width && y < info.height {
            surf_set_px(loader, &info, x, y, pixel);
        }
        if x == x2 && y == y2 { break; }
        let e2 = 2 * err;
        if e2 >= dy { err += dy; x += sx; }
        if e2 <= dx { err += dx; y += sy; }
    }
}

fn surf_blit(loader: &ClassLoader, src: usize, dst: usize, sx: i32, sy: i32, dx: i32, dy: i32, w: i32, h: i32) {
    // Copy pixels src→dst honoring each surface's strides.
    for yy in 0..h {
        for xx in 0..w {
            let px = {
                let si = { let g = SURF_INFOS.lock().unwrap(); g.as_ref().and_then(|m| m.get(&src)).map(|i| SurfInfo{array:i.array,offset:i.offset,bitoffset:i.bitoffset,width:i.width,height:i.height,pix_str:i.pix_str,scan_str:i.scan_str}) };
                si.map(|i| surf_get_px(loader, &i, sx + xx, sy + yy)).unwrap_or(0)
            };
            let di = { let g = SURF_INFOS.lock().unwrap(); g.as_ref().and_then(|m| m.get(&dst)).map(|i| SurfInfo{array:i.array,offset:i.offset,bitoffset:i.bitoffset,width:i.width,height:i.height,pix_str:i.pix_str,scan_str:i.scan_str}) };
            if let Some(i) = di { surf_set_px(loader, &i, dx + xx, dy + yy, px); }
        }
    }
}

fn surf_blit_masked(loader: &ClassLoader, src: usize, dst: usize, sx: i32, sy: i32, dx: i32, dy: i32, w: i32, h: i32, mask: &[i8], mo: i32, ms: i32) {
    for yy in 0..h {
        for xx in 0..w {
            let mi = (yy as i64) * ms as i64 + (xx as i64) + mo as i64;
            if mask.get(mi as usize).copied().unwrap_or(0) == 0 { continue; }
            let px = {
                let si = { let g = SURF_INFOS.lock().unwrap(); g.as_ref().and_then(|m| m.get(&src)).map(|i| SurfInfo{array:i.array,offset:i.offset,bitoffset:i.bitoffset,width:i.width,height:i.height,pix_str:i.pix_str,scan_str:i.scan_str}) };
                si.map(|i| surf_get_px(loader, &i, sx + xx, sy + yy)).unwrap_or(0)
            };
            let di = { let g = SURF_INFOS.lock().unwrap(); g.as_ref().and_then(|m| m.get(&dst)).map(|i| SurfInfo{array:i.array,offset:i.offset,bitoffset:i.bitoffset,width:i.width,height:i.height,pix_str:i.pix_str,scan_str:i.scan_str}) };
            if let Some(i) = di { surf_set_px(loader, &i, dx + xx, dy + yy, px); }
        }
    }
}

// ---------------- GDI window surface (sun.java2d.windows) ----------------

#[cfg(windows)]
mod gdi {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;

    pub type Hwnd = *mut c_void;
    pub type Hdc = *mut c_void;

    unsafe extern "system" {
        fn GetDC(hwnd: Hwnd) -> Hdc;
        fn ReleaseDC(hwnd: Hwnd, hdc: Hdc) -> i32;
        fn CreatePen(style: i32, width: i32, color: u32) -> isize;
        fn CreateSolidBrush(color: u32) -> isize;
        fn SelectObject(hdc: Hdc, obj: isize) -> isize;
        fn DeleteObject(obj: isize) -> i32;
        fn MoveToEx(hdc: Hdc, x: i32, y: i32, old: *mut c_void) -> i32;
        fn LineTo(hdc: Hdc, x: i32, y: i32) -> i32;
        fn Rectangle(hdc: Hdc, l: i32, t: i32, r: i32, b: i32) -> i32;
        fn Polygon(hdc: Hdc, pts: *const Point, count: i32) -> i32;
        fn Polyline(hdc: Hdc, pts: *const Point, count: i32) -> i32;
        fn Ellipse(hdc: Hdc, l: i32, t: i32, r: i32, b: i32) -> i32;
        fn RoundRect(hdc: Hdc, l: i32, t: i32, r: i32, b: i32, rw: i32, rh: i32) -> i32;
        fn Arc(hdc: Hdc, l: i32, t: i32, r: i32, b: i32, sx: i32, sy: i32, ex: i32, ey: i32) -> i32;
        fn Pie(hdc: Hdc, l: i32, t: i32, r: i32, b: i32, sx: i32, sy: i32, ex: i32, ey: i32) -> i32;
        fn PatBlt(hdc: Hdc, x: i32, y: i32, w: i32, h: i32, rop: u32) -> i32;
        fn SetBkMode(hdc: Hdc, mode: i32) -> i32;
        fn SetTextColor(hdc: Hdc, color: u32) -> u32;
        fn SetPixel(hdc: Hdc, x: i32, y: i32, color: u32) -> u32;
    }

    #[repr(C)]
    pub struct Point { pub x: i32, pub y: i32 }

    /// eARGB → COLORREF (0x00BBGGRR)
    pub fn colorref(eargb: i32) -> u32 {
        let a = (eargb >> 24) & 0xff;
        let r = (eargb >> 16) & 0xff;
        let g = (eargb >> 8) & 0xff;
        let b = eargb & 0xff;
        let _ = a;
        (b as u32) | ((g as u32) << 8) | ((r as u32) << 16)
    }

    pub fn with_dc<R>(hwnd: isize, f: impl FnOnce(Hdc) -> R) -> R {
        unsafe {
            let hdc = GetDC(hwnd as Hwnd);
            if hdc.is_null() { return f(std::ptr::null_mut()); }
            let r = f(hdc);
            ReleaseDC(hwnd as Hwnd, hdc);
            r
        }
    }

    pub fn draw_line(hdc: Hdc, color: u32, x1: i32, y1: i32, x2: i32, y2: i32) {
        unsafe {
            let pen = CreatePen(0, 1, color);
            let old = SelectObject(hdc, pen);
            MoveToEx(hdc, x1, y1, std::ptr::null_mut());
            LineTo(hdc, x2, y2);
            SelectObject(hdc, old);
            DeleteObject(pen);
        }
    }
    pub fn fill_rect(hdc: Hdc, color: u32, x: i32, y: i32, w: i32, h: i32) {
        unsafe {
            let brush = CreateSolidBrush(color);
            let old = SelectObject(hdc, brush);
            Rectangle(hdc, x, y, x + w, y + h);
            SelectObject(hdc, old);
            DeleteObject(brush);
        }
    }
    pub fn frame_rect(hdc: Hdc, color: u32, x: i32, y: i32, w: i32, h: i32) {
        unsafe {
            let pen = CreatePen(0, 1, color);
            let old = SelectObject(hdc, pen);
            Rectangle(hdc, x, y, x + w, y + h);
            SelectObject(hdc, old);
            DeleteObject(pen);
        }
    }
    pub fn poly(hdc: Hdc, color: u32, pts: &[(i32,i32)], close: bool) {
        unsafe {
            let v: Vec<Point> = pts.iter().map(|&(x,y)| Point{x,y}).collect();
            if close {
                let brush = CreateSolidBrush(color);
                let old = SelectObject(hdc, brush);
                Polygon(hdc, v.as_ptr(), v.len() as i32);
                SelectObject(hdc, old);
                DeleteObject(brush);
            } else {
                let pen = CreatePen(0, 1, color);
                let old = SelectObject(hdc, pen);
                Polyline(hdc, v.as_ptr(), v.len() as i32);
                SelectObject(hdc, old);
                DeleteObject(pen);
            }
        }
    }
    pub fn ellipse(hdc: Hdc, color: u32, x: i32, y: i32, w: i32, h: i32, fill: bool) {
        unsafe {
            if fill {
                let brush = CreateSolidBrush(color);
                let old = SelectObject(hdc, brush);
                Ellipse(hdc, x, y, x + w, y + h);
                SelectObject(hdc, old);
                DeleteObject(brush);
            } else {
                let pen = CreatePen(0, 1, color);
                let old = SelectObject(hdc, pen);
                Ellipse(hdc, x, y, x + w, y + h);
                SelectObject(hdc, old);
                DeleteObject(pen);
            }
        }
    }
    pub fn round_rect(hdc: Hdc, color: u32, x: i32, y: i32, w: i32, h: i32, rw: i32, rh: i32, fill: bool) {
        unsafe {
            if fill {
                let brush = CreateSolidBrush(color);
                let old = SelectObject(hdc, brush);
                RoundRect(hdc, x, y, x + w, y + h, rw, rh);
                SelectObject(hdc, old);
                DeleteObject(brush);
            } else {
                let pen = CreatePen(0, 1, color);
                let old = SelectObject(hdc, pen);
                RoundRect(hdc, x, y, x + w, y + h, rw, rh);
                SelectObject(hdc, old);
                DeleteObject(pen);
            }
        }
    }
    /// GDI arc angles: 0.1-degree units, measured counterclockwise from 3 o'clock
    /// in a y-up space; Java measures clockwise degrees in y-down space.
    /// javaStart/javaArc (degrees) → gdi start/end (0.1 deg).
    pub fn arc_angles(start_deg: i32, arc_deg: i32) -> (i32, i32, i32, i32) {
        // Java: clockwise from 3 o'clock, y down. GDI Arc: counterclockwise,
        // y up → negate and convert.
        let js = -(start_deg as i64 * 10);
        let je = js - (arc_deg as i64 * 10);
        // normalize to [0, 3600)
        let norm = |v: i64| ((v % 3600) + 3600) % 3600;
        (norm(js) as i32, norm(je) as i32, 0, 0)
    }
}

#[cfg(not(windows))]
mod gdi {
    pub fn colorref(_: i32) -> u32 { 0 }
    pub fn with_dc<R>(_: isize, f: impl FnOnce(*mut std::ffi::c_void) -> R) -> R { f(std::ptr::null_mut()) }
    pub fn draw_line(_: *mut std::ffi::c_void, _: u32, _: i32, _: i32, _: i32, _: i32) {}
    pub fn fill_rect(_: *mut std::ffi::c_void, _: u32, _: i32, _: i32, _: i32, _: i32) {}
    pub fn frame_rect(_: *mut std::ffi::c_void, _: u32, _: i32, _: i32, _: i32, _: i32) {}
    pub fn poly(_: *mut std::ffi::c_void, _: u32, _: &[(i32,i32)], _: bool) {}
    pub fn ellipse(_: *mut std::ffi::c_void, _: u32, _: i32, _: i32, _: i32, _: i32, _: bool) {}
    pub fn round_rect(_: *mut std::ffi::c_void, _: u32, _: i32, _: i32, _: i32, _: i32, _: i32, _: i32, _: bool) {}
    pub fn arc_angles(_: i32, _: i32) -> (i32,i32,i32,i32) { (0,0,0,0) }
}

/// HWND of a GDIWindowSurfaceData: read `peer` field → WComponentPeer object →
/// peer registry in awtWinNatives.
fn gdi_sd_hwnd(loader: &ClassLoader, sd: usize) -> isize {
    let peer_h = {
        let objects = loader.borrow_objects();
        objects.get(sd).and_then(|o| {
            // field "peer" of type Lsun/awt/windows/WComponentPeer;
            for info in &o.klass.instance_field_infos {
                if info.name == b"peer" {
                    if let Some(Value::Object(h)) = o.fields.get(info.slot as usize) {
                        return Some(*h);
                    }
                }
            }
            None
        })
    };
    peer_h.map(|p| crate::share::prims::awtWinNatives::peer_hwnd_of(loader, p)).unwrap_or(0)
}

fn i32_arg(arguments: &[Value<'_>], i: usize) -> i32 {
    match arguments.get(i).copied().unwrap_or(Value::Null) {
        Value::Int(v) => v,
        Value::Long(v) => v as i32,
        _ => 0,
    }
}
fn f32_arg(arguments: &[Value<'_>], i: usize) -> f32 {
    match arguments.get(i).copied().unwrap_or(Value::Null) {
        Value::Int(v) => v as f32,
        Value::Long(v) => v as f32,
        Value::Float(v) => v,
        Value::Double(v) => v as f32,
        _ => 0.0,
    }
}

// ---------------- WGL helpers (opengl32) ----------------
#[cfg(windows)]
mod wgl {
    use std::ffi::c_void;
    pub type Hwnd = *mut c_void;
    pub type Hdc = *mut c_void;
    unsafe extern "system" {
        pub fn LoadLibraryW(name: *const u16) -> Hwnd;
        pub fn GetDC(hwnd: Hwnd) -> Hdc;
        pub fn ReleaseDC(hwnd: Hwnd, dc: Hdc) -> i32;
        pub fn ChoosePixelFormat(dc: Hdc, pfd: *const PixelformatDescriptor) -> i32;
        pub fn DescribePixelFormat(dc: Hdc, i: i32, size: i32, pfd: *mut PixelformatDescriptor) -> i32;
        pub fn SetPixelFormat(dc: Hdc, i: i32, pfd: *const PixelformatDescriptor) -> i32;
    }
    #[repr(C)]
    pub struct PixelformatDescriptor {
        pub size: u16, pub version: u16,
        pub flags: u32, pub pixel_type: u8,
        pub color_bits: u8, pub red_bits: u8, pub red_shift: u8,
        pub green_bits: u8, pub green_shift: u8,
        pub blue_bits: u8, pub blue_shift: u8,
        pub alpha_bits: u8, pub alpha_shift: u8,
        pub accum_bits: u8, pub accum_red_bits: u8, pub accum_green_bits: u8,
        pub accum_blue_bits: u8, pub accum_alpha_bits: u8,
        pub depth_bits: u8, pub stencil_bits: u8,
        pub aux_buffers: u8, pub ignored: u8,
        pub red_mask: u32, pub green_mask: u32, pub blue_mask: u32, pub alpha_mask: u32,
    }
    impl PixelformatDescriptor {
        fn rgba() -> Self {
            Self {
                size: std::mem::size_of::<Self>() as u16, version: 1,
                flags: 0x21 | 0x04 | 0x08 | 0x20 | 0x40, // DRAW_TO_WINDOW|DOUBLEBUFFER|OPENGL|ACCEL|SUPPORT_GDI? keep sane subset
                pixel_type: 0, color_bits: 32,
                red_bits: 8, red_shift: 16, green_bits: 8, green_shift: 8,
                blue_bits: 8, blue_shift: 0, alpha_bits: 8, alpha_shift: 24,
                accum_bits: 0, accum_red_bits: 0, accum_green_bits: 0,
                accum_blue_bits: 0, accum_alpha_bits: 0,
                depth_bits: 24, stencil_bits: 8, aux_buffers: 0, ignored: 0,
                red_mask: 0xff0000, green_mask: 0xff00, blue_mask: 0xff, alpha_mask: 0xff000000,
            }
        }
    }
    /// Screen DC → ChoosePixelFormat → index (0 on failure)
    pub unsafe fn default_pix_fmt() -> i32 {
        let dc = GetDC(std::ptr::null_mut());
        if dc.is_null() { return 0; }
        let pfd = PixelformatDescriptor::rgba();
        let fmt = ChoosePixelFormat(dc, &pfd);
        ReleaseDC(std::ptr::null_mut(), dc);
        fmt
    }
}


// ---------------- GifImageDecoder (port of awt/image/gif/gifdecoder.c) ----------------

fn gif_field_array<'a>(loader: &ClassLoader<'a>, h: usize, name: &[u8]) -> Option<Value<'a>> {
    let objects = loader.borrow_objects();
    let o = objects.get(h)?;
    for info in &o.klass.instance_field_infos {
        if info.name == name {
            return o.fields.get(info.slot as usize).copied();
        }
    }
    None
}

fn gif_byte_array_u8(loader: &ClassLoader, v: Value<'_>) -> Vec<u8> {
    if let Value::PrimitiveArray(h) = v {
        let arrays = loader.arrays.borrow();
        if let Some(TypeArrayOop::Byte(vals)) = arrays.get(h) {
            return vals.iter().map(|&b| b as u8).collect();
        }
    }
    Vec::new()
}

fn gif_byte_array_store(loader: &ClassLoader, v: Value<'_>, data: &[u8]) {
    if let Value::PrimitiveArray(h) = v {
        let mut arrays = loader.arrays.borrow_mut();
        if let Some(TypeArrayOop::Byte(vals)) = arrays.get_mut(h) {
            for (i, &b) in data.iter().enumerate() {
                if i < vals.len() { vals[i] = b as i8; }
            }
        }
    }
}

fn gif_short_array_i16(loader: &ClassLoader, v: Value<'_>) -> Vec<i16> {
    if let Value::PrimitiveArray(h) = v {
        let arrays = loader.arrays.borrow();
        if let Some(TypeArrayOop::Short(vals)) = arrays.get(h) {
            return vals.clone();
        }
    }
    Vec::new()
}

fn gif_call<'a>(
    loader: &ClassLoader<'a>,
    klass: &std::sync::Arc<crate::share::oops::instanceKlass::InstanceKlass<'a>>,
    this: Value<'a>,
    name: &[u8],
    desc: &[u8],
    args: &mut JavaCallArguments<'a>,
    output: &mut dyn std::io::Write,
) -> io::Result<i32> {
    let mut full = JavaCallArguments::with_receiver(this);
    for p in args.parameters().iter() { full.push_oop(*p); }
    let r = JavaCalls::call_special(loader, klass, name, desc, &full, output)?;
    Ok(match r { Some(Value::Int(v)) => v, Some(Value::Long(v)) => v as i32, _ => 0 })
}

/// Port of Java_sun_awt_image_GifImageDecoder_parseImage.
/// args: this, x, y, width, height, interlace, initCodeSize, block[], rasline[], model
fn gif_parse_image<'a>(
    loader: &ClassLoader<'a>,
    arguments: &[Value<'a>],
    output: &mut dyn std::io::Write,
) -> io::Result<bool> {
    let this = arguments.first().copied().unwrap_or(Value::Null);
    let this_h = match this { Value::Object(h) => h, _ => return Ok(false) };
    let klass = {
        let objects = loader.borrow_objects();
        match objects.get(this_h) { Some(o) => o.klass.clone(), None => return Ok(false) }
    };

    let relx = i32_arg(arguments, 1);
    let rely = i32_arg(arguments, 2);
    let width = i32_arg(arguments, 3);
    let height = i32_arg(arguments, 4);
    let interlace = i32_arg(arguments, 5) != 0;
    let init_code_size = i32_arg(arguments, 6);
    let block_v = arguments.get(7).copied().unwrap_or(Value::Null);
    let rasline_v = arguments.get(8).copied().unwrap_or(Value::Null);
    let model_v = arguments.get(9).copied().unwrap_or(Value::Null);

    if init_code_size < 2 || init_code_size >= 12 { return Ok(false); }

    let clear_code = 1i32 << init_code_size;
    let eof_code = clear_code + 1;
    let bit_mask = clear_code - 1;

    let mut prefix = gif_field_array(loader, this_h, b"prefix")
        .map(|v| gif_short_array_i16(loader, v)).unwrap_or_default();
    let mut suffix = gif_field_array(loader, this_h, b"suffix")
        .map(|v| gif_byte_array_u8(loader, v)).unwrap_or_default();
    if prefix.len() != 4096 { prefix = vec![0i16; 4096]; }
    if suffix.len() != 4096 { suffix = vec![0u8; 4096]; }

    let mut out_code = vec![0u8; 4097];
    let mut rasline = gif_byte_array_u8(loader, rasline_v);
    if rasline.len() < width.max(0) as usize { rasline.resize(width.max(0) as usize, 0); }

    // ---- GIF sub-block stream reader (readBytes returns UNREAD count) ----
    let mut pending: VecDeque<u8> = VecDeque::with_capacity(512);
    let mut sub_rem = 0usize;      // data bytes left in current sub-block
    let mut stream_done = false;   // terminator or EOF reached

    macro_rules! refill {
        () => {{
            while pending.is_empty() && !stream_done {
                if sub_rem == 0 {
                    let mut a = JavaCallArguments::new();
                    a.push_oop(block_v);
                    a.push_int(0);
                    a.push_int(1);
                    let unread = gif_call(loader, &klass, this, b"readBytes",
                        b"([BII)I", &mut a, output).unwrap_or(1);
                    if unread > 0 { stream_done = true; break; }
                    let l = gif_byte_array_u8(loader, block_v).first().copied().unwrap_or(0) as usize;
                    if l == 0 { stream_done = true; break; }
                    sub_rem = l;
                }
                let want = sub_rem.min(255);
                let mut a = JavaCallArguments::new();
                a.push_oop(block_v);
                a.push_int(0);
                a.push_int(want as i32);
                let unread = gif_call(loader, &klass, this, b"readBytes",
                    b"([BII)I", &mut a, output).unwrap_or(want as i32);
                let got = want.saturating_sub(unread as usize);
                let blk = gif_byte_array_u8(loader, block_v);
                for &b in blk.iter().take(got) { pending.push_back(b); }
                sub_rem = sub_rem.saturating_sub(got);
                if got == 0 { stream_done = true; }
            }
        }};
    }

    // Bit reader state (LSB-first).
    let mut accum: u64 = 0;
    let mut accumbits: u32 = 0;
    let mut code_size = init_code_size + 1;
    let mut max_code = 1i32 << code_size;
    let mut code_mask = max_code - 1;
    let mut free_code = clear_code + 2;
    let mut old_code: i32 = 0;
    let mut prev_char: u8 = 0;

    let mut x = width;
    let mut y = 0i32;
    let mut off = 0usize;
    let mut passinc = if interlace { 8 } else { 1 };
    let mut passht = passinc;

    // Send one row via Java sendPixels(relx, rely+y, width, passht, rasline, model).
    macro_rules! send_row {
        () => {{
            gif_byte_array_store(loader, rasline_v, &rasline[..width.max(0) as usize]);
            let mut a = JavaCallArguments::new();
            a.push_int(relx);
            a.push_int(rely + y);
            a.push_int(width);
            a.push_int(passht);
            a.push_oop(rasline_v);
            a.push_oop(model_v);
            let count = gif_call(loader, &klass, this, b"sendPixels",
                b"(IIII[BLjava/awt/image/ColorModel;)I", &mut a, output).unwrap_or(0);
            if count <= 0 { return Ok(false); }
            let back = gif_byte_array_u8(loader, rasline_v);
            for (i, &b) in back.iter().enumerate() {
                if i < rasline.len() { rasline[i] = b; }
            }
        }};
    }

    // Bounds check identical to C (freeCode/maxCode < 4096).
    if free_code >= 4096 || max_code >= 4096 { return Ok(false); }

    let mut code: i32;
    'outer: loop {
        // Refill bit buffer.
        while accumbits < code_size as u32 {
            if pending.is_empty() { refill!(); }
            match pending.pop_front() {
                Some(b) => {
                    accum |= (b as u64) << accumbits;
                    accumbits += 8;
                }
                None => {
                    // Truncated image: flush partial row, quietly accept.
                    if off > 0 { send_row!(); }
                    return Ok(true);
                }
            }
        }

        code = (accum & (code_mask as u64)) as i32;
        accum >>= code_size;
        accumbits -= code_size as u32;

        if code == clear_code {
            free_code = clear_code + 1;
            code_size = init_code_size + 1;
            max_code = 1 << code_size;
            code_mask = max_code - 1;
            if y < height { continue 'outer; }
            code = eof_code;
        }

        if code == eof_code {
            while { if pending.is_empty() { refill!(); } !pending.is_empty() }
                && pending.pop_front().is_some() {}
            return Ok(true);
        }

        // Data code → expand via prefix/suffix chains into out_code (LIFO).
        let mut cur_code = code;
        let mut out_count = out_code.len();
        if cur_code >= free_code {
            if cur_code > free_code {
                while { if pending.is_empty() { refill!(); } !pending.is_empty() }
                    && pending.pop_front().is_some() {}
                return Ok(true);
            }
            cur_code = old_code;
            out_count -= 1;
            out_code[out_count] = prev_char;
        }
        let mut flush = false;
        while cur_code > bit_mask {
            out_count -= 1;
            out_code[out_count] = suffix[cur_code as usize];
            if out_count == 0 { flush = true; break; }
            cur_code = prefix[cur_code as usize] as i32;
        }
        if flush {
            while { if pending.is_empty() { refill!(); } !pending.is_empty() }
                && pending.pop_front().is_some() {}
            return Ok(true);
        }
        prev_char = cur_code as u8;
        out_count -= 1;
        out_code[out_count] = prev_char;

        // Emit pixels row by row.
        let mut len = (out_code.len() - out_count) as i64;
        while width > 0 && {
            len -= 1;
            len >= 0
        } {
            if off >= rasline.len() { break; }
            rasline[off] = out_code[out_count];
            off += 1;
            out_count += 1;
            x -= 1;
            if x == 0 {
                send_row!();
                x = width;
                off = 0;
                y += passinc;
                while y >= height {
                    passinc = passht;
                    passht >>= 1;
                    y = passht;
                    if passht == 0 {
                        while { if pending.is_empty() { refill!(); } !pending.is_empty() }
                            && pending.pop_front().is_some() {}
                        return Ok(true);
                    }
                }
            }
        }

        // Build hash table on the fly.
        if free_code < 4096 {
            prefix[free_code as usize] = old_code as i16;
            suffix[free_code as usize] = prev_char;
        }
        old_code = code;
        free_code += 1;
        if free_code >= max_code {
            if code_size < 12 {
                code_size += 1;
                max_code <<= 1;
                code_mask = max_code - 1;
            } else {
                free_code = max_code - 1;
            }
        }
    }
}

// ---------------- JPEGImageDecoder (port of libjavajpeg/jpegdecoder.c) ----------------

fn jpeg_throw<'a>(loader: &ClassLoader<'a>, msg: &str) -> io::Error {
    super::nioFileNatives::throw_java(loader, b"sun/awt/image/ImageFormatException", msg)
}

fn jpeg_obj_klass<'a>(
    loader: &ClassLoader<'a>, h: usize,
) -> Option<std::sync::Arc<crate::share::oops::instanceKlass::InstanceKlass<'a>>> {
    loader.borrow_objects().get(h).map(|o| o.klass.clone())
}

/// Call an instance method on `this` (JPEGImageDecoder) via invokespecial.
fn jpeg_self_call<'a>(
    loader: &ClassLoader<'a>,
    klass: &std::sync::Arc<crate::share::oops::instanceKlass::InstanceKlass<'a>>,
    this: Value<'a>,
    name: &[u8],
    desc: &[u8],
    args: &mut JavaCallArguments<'a>,
    output: &mut dyn std::io::Write,
) -> io::Result<bool> {
    let mut full = JavaCallArguments::with_receiver(this);
    for p in args.parameters().iter() { full.push_oop(*p); }
    let r = JavaCalls::call_special(loader, klass, name, desc, &full, output)?;
    Ok(matches!(r, Some(Value::Int(v)) if v != 0) || matches!(r, Some(Value::Long(v)) if v != 0))
}

/// Port of Java_sun_awt_image_JPEGImageDecoder_readImage.
/// args: this, InputStream is, byte[] buf
fn jpeg_read_image<'a>(
    loader: &ClassLoader<'a>,
    arguments: &[Value<'a>],
    output: &mut dyn std::io::Write,
) -> io::Result<()> {
    let this = arguments.first().copied().unwrap_or(Value::Null);
    let this_h = match this { Value::Object(h) => h, _ => return Ok(()) };
    let klass = match jpeg_obj_klass(loader, this_h) { Some(k) => k, None => return Ok(()) };
    let is_v = arguments.get(1).copied().unwrap_or(Value::Null);
    let buf_v = arguments.get(2).copied().unwrap_or(Value::Null);
    let is_h = match is_v { Value::Object(h) => h, _ => return Ok(()) };
    let is_klass = match jpeg_obj_klass(loader, is_h) { Some(k) => k, None => return Ok(()) };

    // ---- Read the whole JPEG stream via InputStream.read([BII)I ----
    let mut data: Vec<u8> = Vec::new();
    loop {
        let mut a = JavaCallArguments::with_receiver(is_v);
        a.push_oop(buf_v);
        a.push_int(0);
        a.push_int(1024);
        let n = JavaCalls::call_virtual(loader, &is_klass, b"read", b"([BII)I", &a, output)?
            .map(|v| match v { Value::Int(i) => i, Value::Long(l) => l as i32, _ => -1 })
            .unwrap_or(-1);
        if n <= 0 { break; }
        let chunk = gif_byte_array_u8(loader, buf_v);
        let take = (n as usize).min(chunk.len());
        data.extend_from_slice(&chunk[..take]);
        if data.len() > 512 * 1024 * 1024 { break; }
    }

    // ---- Decode (jpeg-decoder: baseline + progressive, YCbCr/gray/CMYK) ----
    let mut decoder = jpeg_decoder::Decoder::new(&data[..]);
    if decoder.read_info().is_err() {
        return Err(jpeg_throw(loader, "Not a JPEG file: starts with 0x"));
    }
    let info = match decoder.info() { Some(i) => i, None => {
        return Err(jpeg_throw(loader, "Invalid JPEG file structure: two SOI markers"));
    }};
    let w = info.width as i32;
    let h = info.height as i32;
    let pf = info.pixel_format;
    let bpp = match pf {
        jpeg_decoder::PixelFormat::L8 => 1,
        jpeg_decoder::PixelFormat::L16 => 2,
        jpeg_decoder::PixelFormat::RGB24 => 3,
        jpeg_decoder::PixelFormat::CMYK32 => 4,
    };
    let pixels = match decoder.decode() {
        Ok(p) => p,
        Err(e) => return Err(jpeg_throw(loader, &format!("JPEG decode error: {}", e))),
    };

    let gray = matches!(pf, jpeg_decoder::PixelFormat::L8 | jpeg_decoder::PixelFormat::L16);

    // ---- sendHeaderInfo(width, height, gray, hasalpha=false, multipass=false) ----
    {
        let mut a = JavaCallArguments::new();
        a.push_int(w);
        a.push_int(h);
        a.push_int(gray as i32);
        a.push_int(0); // hasalpha (JDK: YCCALPHA ifdef'd out → always 0)
        a.push_int(0); // buffered_mode/multipass — single full pass
        if !jpeg_self_call(loader, &klass, this, b"sendHeaderInfo",
            b"(IIZZZ)Z", &mut a, output)? {
            return Ok(()); // consumer not interested
        }
    }

    // ---- Per-scanline sendPixels ----
    let row_len = (w.max(0) as usize) * bpp;
    for y in 0..h.max(0) as usize {
        let start = y * row_len;
        if start + row_len > pixels.len() { break; }
        let row = &pixels[start..start + row_len];
        let ok = if gray {
            let bytes: Vec<u8> = if pf == jpeg_decoder::PixelFormat::L16 {
                row.chunks_exact(2).map(|c| c[1]).collect()
            } else {
                row.to_vec()
            };
            let arr_h = loader.alloc_type_array(TypeArrayOop::Byte(
                bytes.iter().map(|&b| b as i8).collect()));
            let arr = Value::PrimitiveArray(arr_h);
            let mut a = JavaCallArguments::new();
            a.push_oop(arr);
            a.push_int(y as i32);
            jpeg_self_call(loader, &klass, this, b"sendPixels", b"([BI)Z", &mut a, output)?
        } else {
            let mut ints: Vec<i32> = Vec::with_capacity(w.max(0) as usize);
            match pf {
                jpeg_decoder::PixelFormat::RGB24 => {
                    for px in row.chunks_exact(3) {
                        ints.push(((px[0] as i32) << 16) | ((px[1] as i32) << 8) | px[2] as i32);
                    }
                }
                jpeg_decoder::PixelFormat::CMYK32 => {
                    for px in row.chunks_exact(4) {
                        let (c, m, y_, k) = (px[0] as i32, px[1] as i32, px[2] as i32, px[3] as i32);
                        let r = 255 - (c + k).min(255);
                        let g = 255 - (m + k).min(255);
                        let b = 255 - (y_ + k).min(255);
                        ints.push((r << 16) | (g << 8) | b);
                    }
                }
                _ => {
                    // L16 or unexpected: expand to RGB gray
                    for i in 0..w.max(0) as usize {
                        let off = i * bpp;
                        let v = if off + 1 < row.len() { row[off + 1] as i32 } else { 0 };
                        ints.push((v << 16) | (v << 8) | v);
                    }
                }
            }
            let arr_h = loader.alloc_type_array(TypeArrayOop::Int(ints));
            let arr = Value::PrimitiveArray(arr_h);
            let mut a = JavaCallArguments::new();
            a.push_oop(arr);
            a.push_int(y as i32);
            jpeg_self_call(loader, &klass, this, b"sendPixels", b"([II)Z", &mut a, output)?
        };
        if !ok { break; } // aborted
    }
    Ok(())
}
