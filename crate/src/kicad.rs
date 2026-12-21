//! Extract board outline, mounting holes, and component keep-outs from parsed `.kicad_pcb` S-expressions.

use crate::sexpr::Expr;

#[derive(Debug, Clone, PartialEq)]
pub enum OutlineItem {
    Line { a: [f64; 2], b: [f64; 2] },
    Arc { center: [f64; 2], a: [f64; 2], b: [f64; 2] },
    Circle { center: [f64; 2], radius: f64 },
}

#[derive(Debug, Clone, PartialEq)]
pub struct DrillHole {
    pub x: f64,
    pub y: f64,
    pub diameter: f64,
    pub npth: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ComponentKeepout {
    pub name: String,
    pub value: String,
    pub is_connector: bool,
    pub bottom_side: bool,
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
    pub height: f64,
}

#[derive(Debug, Clone)]
pub struct BoardData {
    pub thickness_mm: f64,
    pub outline: Vec<OutlineItem>,
    pub holes: Vec<DrillHole>,
    pub components: Vec<ComponentKeepout>,
}

pub enum ExtractError {
    Invalid(String),
    Unsupported(String),
}

pub fn extract(root: &Expr) -> Result<BoardData, ExtractError> {
    if root.tag() != Some("kicad_pcb") {
        return Err(ExtractError::Invalid("root expression is not (kicad_pcb ...)".into()));
    }

    let thickness_mm = root
        .child("general")
        .and_then(|g| g.iter().find_map(|item| {
            let l = item.as_list()?;
            (l.first()?.as_atom() == Some("thickness")).then(|| l.get(1)?.as_f64())?
        }))
        .filter(|&t| t > 0.05 && t <= 20.0)
        .unwrap_or(1.6);

    let mut outline = Vec::new();
    let mut holes = Vec::new();
    let mut components = Vec::new();

    let items = root.as_list().unwrap_or(&[]);
    for item in items {
        let Some(tag) = item.tag() else { continue };
        match tag {
            "gr_line" | "gr_rect" | "gr_circle" | "gr_arc" | "gr_poly" => {
                if layer_is(item, "Edge.Cuts") {
                    extract_graphic(item, tag, None, &mut outline);
                }
            }
            "footprint" | "module" => {
                extract_footprint(item, &mut outline, &mut holes, &mut components);
            }
            _ => {}
        }
    }

    if outline.is_empty() {
        return Err(ExtractError::Unsupported(
            "no Edge.Cuts board outline found in this .kicad_pcb file".into(),
        ));
    }

    Ok(BoardData {
        thickness_mm,
        outline,
        holes,
        components,
    })
}

fn layer_is(node: &Expr, want: &str) -> bool {
    if let Some(l) = node.child("layer") {
        return l.get(1).and_then(Expr::as_atom) == Some(want);
    }
    if let Some(l) = node.child("layers") {
        return l.iter().skip(1).any(|a| a.as_atom() == Some(want));
    }
    false
}

fn xy(node: &Expr, tag: &str) -> Option<[f64; 2]> {
    let l = node.child(tag)?;
    let x = l.get(1)?.as_f64()?;
    let y = l.get(2)?.as_f64()?;
    Some([x, y])
}

fn at_xy_deg(node: &Expr) -> ([f64; 2], f64) {
    let Some(l) = node.child("at") else {
        return ([0.0, 0.0], 0.0);
    };
    let x = l.get(1).and_then(Expr::as_f64).unwrap_or(0.0);
    let y = l.get(2).and_then(Expr::as_f64).unwrap_or(0.0);
    let deg = l.get(3).and_then(Expr::as_f64).unwrap_or(0.0);
    ([x, y], deg)
}

/// Transform a footprint-local KiCad point `(lx, ly)` to board KiCad coordinates.
/// KiCad rotates CCW in board space (where +Y is down, so angle > 0 rotates +X toward -Y in KiCad 6/7/8).
fn transform_kicad(local: [f64; 2], fp_pos: [f64; 2], fp_deg: f64) -> [f64; 2] {
    let rad = fp_deg.to_radians();
    let (s, c) = rad.sin_cos();
    let rx = local[0] * c + local[1] * s;
    let ry = -local[0] * s + local[1] * c;
    [fp_pos[0] + rx, fp_pos[1] + ry]
}

/// Convert KiCad board coordinates (mm, +Y down) to SolidCraft CAD coordinates (mm, +Y up).
fn to_cad(p: [f64; 2]) -> [f64; 2] {
    [p[0], -p[1]]
}

fn extract_graphic(
    node: &Expr,
    tag: &str,
    fp_tf: Option<([f64; 2], f64)>,
    out: &mut Vec<OutlineItem>,
) {
    let map_pt = |pt: [f64; 2]| -> [f64; 2] {
        let board_pt = match fp_tf {
            Some((pos, deg)) => transform_kicad(pt, pos, deg),
            None => pt,
        };
        to_cad(board_pt)
    };

    match tag {
        "gr_line" | "fp_line" => {
            if let (Some(s), Some(e)) = (xy(node, "start"), xy(node, "end")) {
                let a = map_pt(s);
                let b = map_pt(e);
                if dist2(a, b) > 1e-8 {
                    out.push(OutlineItem::Line { a, b });
                }
            }
        }
        "gr_rect" | "fp_rect" => {
            if let (Some(s), Some(e)) = (xy(node, "start"), xy(node, "end")) {
                let p1 = map_pt([s[0], s[1]]);
                let p2 = map_pt([e[0], s[1]]);
                let p3 = map_pt([e[0], e[1]]);
                let p4 = map_pt([s[0], e[1]]);
                out.push(OutlineItem::Line { a: p1, b: p2 });
                out.push(OutlineItem::Line { a: p2, b: p3 });
                out.push(OutlineItem::Line { a: p3, b: p4 });
                out.push(OutlineItem::Line { a: p4, b: p1 });
            }
        }
        "gr_circle" | "fp_circle" => {
            if let (Some(cen), Some(end)) = (xy(node, "center"), xy(node, "end")) {
                let c = map_pt(cen);
                let e = map_pt(end);
                let r = dist2(c, e).sqrt();
                if r > 0.05 {
                    out.push(OutlineItem::Circle { center: c, radius: r });
                }
            }
        }
        "gr_arc" | "fp_arc" => {
            if let (Some(s), Some(m), Some(e)) = (xy(node, "start"), xy(node, "mid"), xy(node, "end")) {
                let a = map_pt(s);
                let mid = map_pt(m);
                let b = map_pt(e);
                if let Some(center) = circle_center_3pt(a, mid, b) {
                    // Orient arc CCW in CAD (+Z) from `a` to `b` via `mid`.
                    let cross = (mid[0] - a[0]) * (b[1] - a[1]) - (mid[1] - a[1]) * (b[0] - a[0]);
                    if cross >= 0.0 {
                        out.push(OutlineItem::Arc { center, a, b });
                    } else {
                        out.push(OutlineItem::Arc { center, a: b, b: a });
                    }
                } else {
                    out.push(OutlineItem::Line { a, b });
                }
            } else if let (Some(cen), Some(s), Some(ang)) = (
                xy(node, "start"),
                xy(node, "end"),
                node.child("angle").and_then(|l| l.get(1)?.as_f64()),
            ) {
                // KiCad 5 legacy format: (start center) (end arc_start) (angle deg)
                let c = map_pt(cen);
                let a = map_pt(s);
                let rad = (-ang).to_radians();
                let dx = a[0] - c[0];
                let dy = a[1] - c[1];
                let (sn, cs) = rad.sin_cos();
                let b = [c[0] + dx * cs - dy * sn, c[1] + dx * sn + dy * cs];
                if rad >= 0.0 {
                    out.push(OutlineItem::Arc { center: c, a, b });
                } else {
                    out.push(OutlineItem::Arc { center: c, a: b, b: a });
                }
            }
        }
        "gr_poly" | "fp_poly" => {
            if let Some(pts_list) = node.child("pts") {
                let pts: Vec<[f64; 2]> = pts_list
                    .iter()
                    .skip(1)
                    .filter(|e| e.tag() == Some("xy"))
                    .filter_map(|e| {
                        let l = e.as_list()?;
                        Some(map_pt([l.get(1)?.as_f64()?, l.get(2)?.as_f64()?]))
                    })
                    .collect();
                if pts.len() >= 3 {
                    for w in pts.windows(2) {
                        if dist2(w[0], w[1]) > 1e-8 {
                            out.push(OutlineItem::Line { a: w[0], b: w[1] });
                        }
                    }
                    if let (Some(&first), Some(&last)) = (pts.first(), pts.last())
                        && dist2(last, first) > 1e-8
                    {
                        out.push(OutlineItem::Line { a: last, b: first });
                    }
                }
            }
        }
        _ => {}
    }
}

fn extract_footprint(
    fp: &Expr,
    outline: &mut Vec<OutlineItem>,
    holes: &mut Vec<DrillHole>,
    components: &mut Vec<ComponentKeepout>,
) {
    let (fp_pos, fp_deg) = at_xy_deg(fp);
    let bottom_side = fp
        .child("layer")
        .and_then(|l| l.get(1)?.as_atom())
        .is_some_and(|s| s == "B.Cu");

    let mut reference = String::new();
    let mut value = String::new();

    for prop in fp.children("property") {
        let k = prop.get(1).and_then(Expr::as_atom).unwrap_or("");
        let v = prop.get(2).and_then(Expr::as_atom).unwrap_or("");
        if k == "Reference" {
            reference = v.to_string();
        } else if k == "Value" {
            value = v.to_string();
        }
    }
    if reference.is_empty() || value.is_empty() {
        for ft in fp.children("fp_text") {
            let kind = ft.get(1).and_then(Expr::as_atom).unwrap_or("");
            let txt = ft.get(2).and_then(Expr::as_atom).unwrap_or("");
            if kind == "reference" && reference.is_empty() {
                reference = txt.to_string();
            } else if kind == "value" && value.is_empty() {
                value = txt.to_string();
            }
        }
    }

    let mut crtyd_pts: Vec<[f64; 2]> = Vec::new();
    let mut fab_pts: Vec<[f64; 2]> = Vec::new();
    let mut pad_pts: Vec<[f64; 2]> = Vec::new();

    for child in fp.as_list().unwrap_or(&[]) {
        let Some(tag) = child.tag() else { continue };
        match tag {
            "fp_line" | "fp_rect" | "fp_circle" | "fp_arc" | "fp_poly" => {
                if layer_is(child, "Edge.Cuts") {
                    extract_graphic(child, tag, Some((fp_pos, fp_deg)), outline);
                } else if layer_is(child, "F.CrtYd") || layer_is(child, "B.CrtYd") {
                    collect_graphic_pts(child, tag, fp_pos, fp_deg, &mut crtyd_pts);
                } else if layer_is(child, "F.Fab") || layer_is(child, "B.Fab") {
                    collect_graphic_pts(child, tag, fp_pos, fp_deg, &mut fab_pts);
                }
            }
            "pad" => {
                let kind = child.as_list().and_then(|l| l.get(2)?.as_atom()).unwrap_or("");
                let (pad_local, _) = at_xy_deg(child);
                let p_cad = to_cad(transform_kicad(pad_local, fp_pos, fp_deg));
                pad_pts.push(p_cad);

                if (kind == "thru_hole" || kind == "np_thru_hole")
                    && let Some(drill) = child.child("drill")
                {
                    let d = drill
                        .iter()
                        .skip(1)
                        .filter_map(Expr::as_f64)
                        .fold(0.0_f64, f64::max);
                    if d >= 0.4 {
                        holes.push(DrillHole {
                            x: p_cad[0],
                            y: p_cad[1],
                            diameter: d,
                            npth: kind == "np_thru_hole",
                        });
                    }
                }
            }
            _ => {}
        }
    }

    let pts = if !crtyd_pts.is_empty() {
        &crtyd_pts
    } else if !fab_pts.is_empty() {
        &fab_pts
    } else {
        &pad_pts
    };

    if pts.is_empty() || reference.starts_with("H") && is_mounting_hole(&reference, &value) {
        return;
    }

    let (mut min_x, mut max_x) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut min_y, mut max_y) = (f64::INFINITY, f64::NEG_INFINITY);
    for &[x, y] in pts {
        min_x = min_x.min(x);
        max_x = max_x.max(x);
        min_y = min_y.min(y);
        max_y = max_y.max(y);
    }
    if (max_x - min_x) < 1.0 || (max_y - min_y) < 1.0 {
        return;
    }

    let is_conn = is_connector_ref(&reference, &value);
    let height = estimate_height(&reference, &value);
    components.push(ComponentKeepout {
        name: sanitize_name(if reference.is_empty() { "Part" } else { &reference }, &value),
        value,
        is_connector: is_conn,
        bottom_side,
        min_x,
        min_y,
        max_x,
        max_y,
        height,
    });
}

fn collect_graphic_pts(
    node: &Expr,
    tag: &str,
    fp_pos: [f64; 2],
    fp_deg: f64,
    pts: &mut Vec<[f64; 2]>,
) {
    let push_pt = |pt: [f64; 2], out: &mut Vec<[f64; 2]>| {
        out.push(to_cad(transform_kicad(pt, fp_pos, fp_deg)));
    };
    match tag {
        "fp_line" | "fp_rect" => {
            if let Some(s) = xy(node, "start") {
                push_pt(s, pts);
            }
            if let Some(e) = xy(node, "end") {
                push_pt(e, pts);
            }
        }
        "fp_circle" => {
            if let (Some(c), Some(e)) = (xy(node, "center"), xy(node, "end")) {
                let r = ((c[0] - e[0]).powi(2) + (c[1] - e[1]).powi(2)).sqrt();
                push_pt([c[0] - r, c[1] - r], pts);
                push_pt([c[0] + r, c[1] + r], pts);
            }
        }
        _ => {}
    }
}

fn is_mounting_hole(reference: &str, value: &str) -> bool {
    let v = value.to_ascii_lowercase();
    reference.starts_with("MH") || reference.starts_with("H") && v.contains("mountinghole")
}

fn is_connector_ref(reference: &str, value: &str) -> bool {
    let r = reference.to_ascii_uppercase();
    let v = value.to_ascii_uppercase();
    r.starts_with('J')
        || r.starts_with('P')
        || r.starts_with("CN")
        || r.starts_with("USB")
        || r.starts_with("SW")
        || r.starts_with("BTN")
        || v.contains("USB")
        || v.contains("CONN")
        || v.contains("HEADER")
        || v.contains("RJ45")
}

fn estimate_height(reference: &str, value: &str) -> f64 {
    let r = reference.to_ascii_uppercase();
    let v = value.to_ascii_uppercase();
    if v.contains("RJ45") || v.contains("ETHERNET") {
        13.5
    } else if v.contains("USB") {
        3.5
    } else if r.starts_with('J') || r.starts_with('P') || r.starts_with("CN") || v.contains("HEADER") {
        8.5
    } else if r.starts_with("SW") || r.starts_with("BTN") {
        4.5
    } else if r.starts_with('L') || v.contains("INDUCTOR") {
        4.0
    } else if r.starts_with('U') || r.starts_with("IC") {
        2.5
    } else {
        0.0 // use user default_component_height
    }
}

fn sanitize_name(reference: &str, value: &str) -> String {
    let mut out = String::new();
    for ch in reference.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            out.push(ch);
        } else {
            out.push('_');
        }
    }
    if !value.is_empty() && value.len() <= 16 {
        out.push('_');
        for ch in value.chars() {
            if ch.is_ascii_alphanumeric() {
                out.push(ch);
            } else if ch == '-' || ch == '_' || ch == ' ' {
                out.push('_');
            }
        }
    }
    if out.is_empty() {
        "Part".into()
    } else {
        out
    }
}

fn dist2(a: [f64; 2], b: [f64; 2]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    dx * dx + dy * dy
}

fn circle_center_3pt(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> Option<[f64; 2]> {
    let d = 2.0 * (a[0] * (b[1] - c[1]) + b[0] * (c[1] - a[1]) + c[0] * (a[1] - b[1]));
    if d.abs() < 1e-8 {
        return None;
    }
    let a2 = a[0] * a[0] + a[1] * a[1];
    let b2 = b[0] * b[0] + b[1] * b[1];
    let c2 = c[0] * c[0] + c[1] * c[1];
    let ux = (a2 * (b[1] - c[1]) + b2 * (c[1] - a[1]) + c2 * (a[1] - b[1])) / d;
    let uy = (a2 * (c[0] - b[0]) + b2 * (a[0] - c[0]) + c2 * (b[0] - a[0])) / d;
    Some([ux, uy])
}
