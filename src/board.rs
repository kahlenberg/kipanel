//! Extract the Edge.Cuts outline from a .kicad_pcb S-expression and chain it into closed loops.

use crate::sexpr::Sexp;
use std::collections::HashMap;

pub type Pt = (f64, f64);

/// Model visibility categories, matching KiCad's 3D viewer "Show / Hide 3D Models" menu.
/// A footprint can belong to several categories at once (e.g. SMD + DNP), so each footprint
/// has a bitmask; its 3D model is shown only when all of its categories are enabled.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CompKind {
    /// 通孔模型 / Through-hole
    ThroughHole,
    /// 贴片模型 / SMD
    Smd,
    /// 虚拟（虚设）模型 / Virtual
    Virtual,
    /// POS 文件外的模型 / excluded from position files
    OutsidePos,
    /// 标记为 DNP 的模型 / do not populate
    Dnp,
}

impl CompKind {
    pub const ALL: [CompKind; 5] = [CompKind::ThroughHole, CompKind::Smd, CompKind::Virtual, CompKind::OutsidePos, CompKind::Dnp];
    pub const ALL_BITS: u32 = 0x1f;

    pub fn bit(self) -> u32 {
        1 << (self as u32)
    }

    pub fn label(self) -> &'static str {
        match self {
            CompKind::ThroughHole => crate::i18n::tr("Through-hole"),
            CompKind::Smd => crate::i18n::tr("SMD"),
            CompKind::Virtual => crate::i18n::tr("Virtual"),
            CompKind::OutsidePos => crate::i18n::tr("Outside POS"),
            CompKind::Dnp => crate::i18n::tr("DNP"),
        }
    }

    pub fn tip(self) -> &'static str {
        match self {
            CompKind::ThroughHole => crate::i18n::tr("Through-hole models: show / hide 3D models of THT footprints"),
            CompKind::Smd => crate::i18n::tr("SMD models: show / hide 3D models of surface-mount footprints"),
            CompKind::Virtual => crate::i18n::tr("Virtual models: show / hide 3D models of virtual / board-only footprints"),
            CompKind::OutsidePos => crate::i18n::tr("Outside POS: show / hide 3D models of footprints excluded from position files"),
            CompKind::Dnp => crate::i18n::tr("DNP models: show / hide 3D models of footprints marked Do Not Populate"),
        }
    }
}

/// Map footprint reference -> category bitmask, read from the board's `(attr ...)` and pad types.
/// KiCad names the footprint nodes of its GLB exports by reference, so the 3D view can filter
/// component models without re-running `kicad-cli`.
pub fn footprint_masks(root: &Sexp) -> HashMap<String, u32> {
    let mut map = HashMap::new();
    collect_masks(root, &mut map);
    map
}

fn collect_masks(node: &Sexp, map: &mut HashMap<String, u32>) {
    for c in node.children() {
        match c.name() {
            Some("footprint") => {
                let reference = c
                    .children_named("property")
                    .find(|p| p.atom(1) == Some("Reference"))
                    .and_then(|p| p.atom(2))
                    .or_else(|| c.children_named("fp_text").find(|p| p.atom(1) == Some("reference")).and_then(|p| p.atom(2)))
                    .map(|s| s.to_string());
                if let Some(refn) = reference {
                    let attrs: Vec<&str> = c
                        .child("attr")
                        .map(|a| {
                            a.children()
                                .iter()
                                .skip(1)
                                .filter_map(|x| match x {
                                    Sexp::Atom(s, false) => Some(s.as_str()),
                                    _ => None,
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    let mut mask = 0u32;
                    if attrs.iter().any(|&a| a == "virtual" || a == "board_only") {
                        mask |= CompKind::Virtual.bit();
                    }
                    if attrs.iter().any(|&a| a == "through_hole") {
                        mask |= CompKind::ThroughHole.bit();
                    }
                    if attrs.iter().any(|&a| a == "smd") {
                        mask |= CompKind::Smd.bit();
                    }
                    if attrs.iter().any(|&a| a == "exclude_from_pos_files") {
                        mask |= CompKind::OutsidePos.bit();
                    }
                    if attrs.iter().any(|&a| a == "dnp") {
                        mask |= CompKind::Dnp.bit();
                    }
                    if mask & (CompKind::ThroughHole.bit() | CompKind::Smd.bit() | CompKind::Virtual.bit()) == 0 {
                        // Infer the package type from pads when neither attr nor virtual was set.
                        let mut tht = false;
                        let mut smd = false;
                        for pad in c.children_named("pad") {
                            if let Some(t) = pad.atom(2) {
                                if t == "thru_hole" || t == "np_thru" {
                                    tht = true;
                                } else if t == "smd" || t == "connect" {
                                    smd = true;
                                }
                            }
                        }
                        if tht {
                            mask |= CompKind::ThroughHole.bit();
                        } else if smd {
                            mask |= CompKind::Smd.bit();
                        }
                    }
                    map.insert(refn, mask);
                }
                collect_masks(c, map);
            }
            _ => collect_masks(c, map),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Outline {
    /// Closed loops (first point != last point). Index 0 = outer (largest area).
    pub loops: Vec<Vec<Pt>>,
    /// Segments that could not be closed into loops (outline error).
    pub open: Vec<Vec<Pt>>,
    pub min: Pt,
    pub max: Pt,
    /// number of additional outlines outside the main board (ignored)
    pub separate: usize,
    /// If the outer outline is a circle: (center, radius) in board coordinates.
    pub circle: Option<(Pt, f64)>,
}

impl Outline {
    pub fn width(&self) -> f64 {
        self.max.0 - self.min.0
    }
    pub fn height(&self) -> f64 {
        self.max.1 - self.min.1
    }
}

const EDGE: &str = "Edge.Cuts";
const TOL: f64 = 1e-3; // mm, endpoint matching tolerance
const ARC_SEG_DEG: f64 = 2.0;

fn on_edge(n: &Sexp) -> bool {
    n.child("layer").and_then(|l| l.atom(1)) == Some(EDGE)
}

fn arc_points(s: Pt, m: Pt, e: Pt) -> Vec<Pt> {
    // circle through 3 points
    let (ax, ay) = s;
    let (bx, by) = m;
    let (cx, cy) = e;
    let d = 2.0 * (ax * (by - cy) + bx * (cy - ay) + cx * (ay - by));
    if d.abs() < 1e-12 {
        return vec![s, e];
    }
    let ux = ((ax * ax + ay * ay) * (by - cy) + (bx * bx + by * by) * (cy - ay) + (cx * cx + cy * cy) * (ay - by)) / d;
    let uy = ((ax * ax + ay * ay) * (cx - bx) + (bx * bx + by * by) * (ax - cx) + (cx * cx + cy * cy) * (bx - ax)) / d;
    let r = ((ax - ux).powi(2) + (ay - uy).powi(2)).sqrt();
    let a0 = (ay - uy).atan2(ax - ux);
    let am = (by - uy).atan2(bx - ux);
    let a1 = (cy - uy).atan2(cx - ux);
    let tau = std::f64::consts::TAU;
    let norm = |a: f64| ((a % tau) + tau) % tau;
    // sweep direction: does going CCW from a0 pass am before a1?
    let ccw_to_end = norm(a1 - a0);
    let ccw_to_mid = norm(am - a0);
    let sweep = if ccw_to_mid < ccw_to_end { ccw_to_end } else { ccw_to_end - tau };
    let n = ((sweep.abs().to_degrees() / ARC_SEG_DEG).ceil() as usize).max(2);
    (0..=n)
        .map(|i| {
            let a = a0 + sweep * i as f64 / n as f64;
            (ux + r * a.cos(), uy + r * a.sin())
        })
        .collect()
}

fn circle_points(c: Pt, r: f64) -> Vec<Pt> {
    let n = (360.0 / ARC_SEG_DEG) as usize;
    (0..n)
        .map(|i| {
            let a = std::f64::consts::TAU * i as f64 / n as f64;
            (c.0 + r * a.cos(), c.1 + r * a.sin())
        })
        .collect()
}

/// Collect Edge.Cuts primitives. Closed shapes go straight into `closed`, the rest into `segs`.
/// Footprint placement transform (KiCad: positive angle = counter-clockwise on screen, Y down).
#[derive(Clone, Copy)]
struct Xf {
    dx: f64,
    dy: f64,
    c: f64,
    s: f64,
    sx: f64,
    sy: f64,
}

impl Xf {
    const ID: Xf = Xf { dx: 0.0, dy: 0.0, c: 1.0, s: 0.0, sx: 1.0, sy: 1.0 };
    fn apply(&self, p: Pt) -> Pt {
        let (x, y) = (p.0 * self.sx, p.1 * self.sy);
        (self.dx + x * self.c + y * self.s, self.dy - x * self.s + y * self.c)
    }
}

/// KiCad ≤ 10: `(at x y [angle])`. KiCad 11: `(transform (translate x y) (rotate a) (scale sx sy))`.
fn footprint_xf(fp: &Sexp) -> Xf {
    let (x, y, ang) = if let Some(at) = fp.child("at") {
        (at.f64_at(1).unwrap_or(0.0), at.f64_at(2).unwrap_or(0.0), at.f64_at(3).unwrap_or(0.0))
    } else if let Some(t) = fp.child("transform") {
        let (x, y) = t.xy("translate").unwrap_or((0.0, 0.0));
        let a = t.child("rotate").and_then(|r| r.f64_at(1)).unwrap_or(0.0);
        (x, y, a)
    } else {
        (0.0, 0.0, 0.0)
    };
    let (sx, sy) = fp
        .child("transform")
        .and_then(|t| t.child("scale"))
        .map(|s| (s.f64_at(1).unwrap_or(1.0), s.f64_at(2).unwrap_or(1.0)))
        .unwrap_or((1.0, 1.0));
    let ang = ang.to_radians();
    Xf { dx: x, dy: y, c: ang.cos(), s: ang.sin(), sx, sy }
}

fn add(p: Pt, xf: Xf) -> Pt {
    xf.apply(p)
}

fn collect(node: &Sexp, segs: &mut Vec<Vec<Pt>>, closed: &mut Vec<Vec<Pt>>, offset: Xf) {
    for n in node.children() {
        match n.name() {
            Some("gr_line") | Some("fp_line") if on_edge(n) => {
                if let (Some(s), Some(e)) = (n.xy("start"), n.xy("end")) {
                    segs.push(vec![add(s, offset), add(e, offset)]);
                }
            }
            Some("gr_arc") | Some("fp_arc") if on_edge(n) => {
                if let (Some(s), Some(m), Some(e)) = (n.xy("start"), n.xy("mid"), n.xy("end")) {
                    segs.push(arc_points(add(s, offset), add(m, offset), add(e, offset)));
                }
            }
            Some("gr_circle") | Some("fp_circle") if on_edge(n) => {
                if let (Some(c), Some(e)) = (n.xy("center"), n.xy("end")) {
                    let r = ((e.0 - c.0).powi(2) + (e.1 - c.1).powi(2)).sqrt();
                    closed.push(circle_points(add(c, offset), r));
                }
            }
            Some("gr_rect") | Some("fp_rect") if on_edge(n) => {
                if let (Some(s), Some(e)) = (n.xy("start"), n.xy("end")) {
                    let corners = [s, (e.0, s.1), e, (s.0, e.1)];
                    closed.push(corners.iter().map(|&p| add(p, offset)).collect());
                }
            }
            Some("gr_poly") | Some("fp_poly") if on_edge(n) => {
                if let Some(pts) = n.child("pts") {
                    let p: Vec<Pt> = pts
                        .children_named("xy")
                        .filter_map(|x| Some(add((x.f64_at(1)?, x.f64_at(2)?), offset)))
                        .collect();
                    if p.len() >= 3 {
                        closed.push(p);
                    }
                }
            }
            Some("footprint") => {
                // Edge.Cuts inside footprints (e.g. cutouts): local coords, transformed by the footprint
                collect(n, segs, closed, footprint_xf(n));
            }
            _ => {}
        }
    }
}

fn near(a: Pt, b: Pt) -> bool {
    (a.0 - b.0).abs() < TOL && (a.1 - b.1).abs() < TOL
}

/// Chain open polylines into closed loops by matching endpoints.
fn chain(mut segs: Vec<Vec<Pt>>) -> (Vec<Vec<Pt>>, Vec<Vec<Pt>>) {
    let mut loops = Vec::new();
    let mut open = Vec::new();
    while let Some(mut cur) = segs.pop() {
        loop {
            if cur.len() > 2 && near(cur[0], *cur.last().unwrap()) {
                cur.pop();
                loops.push(cur);
                break;
            }
            let end = *cur.last().unwrap();
            let found = segs.iter().position(|s| near(s[0], end) || near(*s.last().unwrap(), end));
            match found {
                Some(i) => {
                    let mut s = segs.swap_remove(i);
                    if !near(s[0], end) {
                        s.reverse();
                    }
                    cur.extend(s.into_iter().skip(1));
                }
                None => {
                    open.push(cur);
                    break;
                }
            }
        }
    }
    (loops, open)
}

fn area(p: &[Pt]) -> f64 {
    let n = p.len();
    (0..n)
        .map(|i| {
            let (a, b) = (p[i], p[(i + 1) % n]);
            a.0 * b.1 - b.0 * a.1
        })
        .sum::<f64>()
        .abs()
        / 2.0
}

pub fn extract_outline(root: &Sexp) -> Result<Outline, String> {
    let mut segs = Vec::new();
    let mut closed = Vec::new();
    collect(root, &mut segs, &mut closed, Xf::ID);
    let (mut loops, open) = chain(segs);
    loops.extend(closed);
    if loops.is_empty() && open.is_empty() {
        return Err("no Edge.Cuts outline found".into());
    }
    loops.sort_by(|a, b| area(b).partial_cmp(&area(a)).unwrap());

    // keep the largest loop + loops inside it (cutouts); separate outlines are dropped
    let mut separate = 0;
    if let Some(outer) = loops.first().cloned() {
        let mut kept = vec![outer.clone()];
        for l in loops.into_iter().skip(1) {
            if point_in(&outer, l[0]) {
                kept.push(l);
            } else {
                separate += 1;
            }
        }
        loops = kept;
    }

    let all = loops.iter().take(1).chain(open.iter()).flatten();
    let mut min = (f64::MAX, f64::MAX);
    let mut max = (f64::MIN, f64::MIN);
    for &(x, y) in all {
        min = (min.0.min(x), min.1.min(y));
        max = (max.0.max(x), max.1.max(y));
    }
    let circle = loops.first().and_then(|l| circle_of(l));
    if let Some((c, r)) = circle {
        // exact bounds of the circle (the polyline sampling can fall a hair short)
        min = (c.0 - r, c.1 - r);
        max = (c.0 + r, c.1 + r);
    }
    Ok(Outline { loops, open, min, max, separate, circle })
}

/// Detect whether a closed loop is a circle (from `gr_circle`, 4 arcs, or a fine polygon).
fn circle_of(p: &[Pt]) -> Option<(Pt, f64)> {
    if p.len() < 12 {
        return None;
    }
    let mut min = (f64::MAX, f64::MAX);
    let mut max = (f64::MIN, f64::MIN);
    for &(x, y) in p {
        min = (min.0.min(x), min.1.min(y));
        max = (max.0.max(x), max.1.max(y));
    }
    let w = max.0 - min.0;
    let h = max.1 - min.1;
    if w <= 0.0 || (w - h).abs() > 0.05_f64.max(w * 0.003) {
        return None;
    }
    let c = ((min.0 + max.0) / 2.0, (min.1 + max.1) / 2.0);
    let r = (w + h) / 4.0;
    let tol = 0.05_f64.max(r * 0.003);
    if p.iter().all(|&q| (((q.0 - c.0).powi(2) + (q.1 - c.1).powi(2)).sqrt() - r).abs() <= tol) {
        Some((c, r))
    } else {
        None
    }
}

fn point_in(poly: &[Pt], p: Pt) -> bool {
    let mut inside = false;
    let n = poly.len();
    let mut j = n - 1;
    for i in 0..n {
        let (a, b) = (poly[i], poly[j]);
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 {
            inside = !inside;
        }
        j = i;
    }
    inside
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sexpr::parse;

    #[test]
    fn detects_circular_outline() {
        let src = r#"(kicad_pcb (gr_circle (center 50 50) (end 60 50) (layer "Edge.Cuts") (stroke (width 0.05))))"#;
        let o = extract_outline(&parse(src).unwrap()).unwrap();
        assert_eq!(o.circle, Some(((50.0, 50.0), 10.0)));
        assert_eq!((o.min, o.max), ((40.0, 40.0), (60.0, 60.0)));
        assert_eq!((o.width(), o.height()), (20.0, 20.0));
        assert!(o.open.is_empty());
    }

    #[test]
    fn footprint_category_masks() {
        let src = r#"(kicad_pcb
            (footprint "R_0402" (property "Reference" "R1") (attr smd dnp))
            (footprint "Conn_01x02" (property "Reference" "J1") (attr through_hole exclude_from_pos_files))
            (footprint "MountHole" (property "Reference" "H1") (attr board_only exclude_from_pos_files exclude_from_bom))
        )"#;
        let m = footprint_masks(&parse(src).unwrap());
        assert_eq!(m["R1"], CompKind::Smd.bit() | CompKind::Dnp.bit());
        assert_eq!(m["J1"], CompKind::ThroughHole.bit() | CompKind::OutsidePos.bit());
        assert_eq!(m["H1"], CompKind::Virtual.bit() | CompKind::OutsidePos.bit());
    }

    #[test]
    fn footprint_edge_cuts_use_kicad11_transform() {
        // a 10 x 10 mm cutout drawn inside a footprint, placed at (100 50) with a 90° rotation
        let shape = r#"(fp_rect (start 0 0) (end 10 10) (layer "Edge.Cuts") (stroke (width 0.05)))"#;
        for place in [
            "(at 100 50 90)",
            "(transform (translate 100 50) (rotate 90) (scale 1 1))",
        ] {
            let src = format!(r#"(kicad_pcb (footprint "Cutout" {place} {shape}))"#);
            let o = extract_outline(&parse(&src).unwrap()).unwrap();
            // the 90° rotation maps (0,0)-(10,10) to a 10 x 10 box anchored at (100,50)
            assert_eq!(o.loops.len(), 1, "placement {place}: loops {:?}", o.loops);
            assert!((o.min.0 - 100.0).abs() < 1e-6 && (o.min.1 - 40.0).abs() < 1e-6, "placement {place}: min {:?}", o.min);
            assert!((o.max.0 - 110.0).abs() < 1e-6 && (o.max.1 - 50.0).abs() < 1e-6, "placement {place}: max {:?}", o.max);
        }
    }
}
