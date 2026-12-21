//! Generate a `solidcraft/96` JSON design and loss report from parsed KiCad PCB data.

use serde_json::{Map, Value, json};

use crate::kicad::{BoardData, OutlineItem};

#[derive(Debug, Clone)]
pub struct ImportOptions {
    pub board_thickness: f64,
    pub origin: String,
    pub holes: String,
    pub min_hole_diameter: f64,
    pub components: String,
    pub default_component_height: f64,
    pub keepout_clearance: f64,
    pub board_color: String,
}

impl ImportOptions {
    pub fn from_json(v: &Value) -> Result<Self, (&'static str, String)> {
        let num = |k: &'static str, def: f64, min: f64, max: f64| -> Result<f64, (&'static str, String)> {
            match v.get(k) {
                None | Some(Value::Null) => Ok(def),
                Some(x) => {
                    let n = x.as_f64().ok_or((k, "must be a number".to_string()))?;
                    if n.is_finite() && n >= min && n <= max {
                        Ok(n)
                    } else {
                        Err((k, format!("must be between {min} and {max}")))
                    }
                }
            }
        };
        let choice = |k: &'static str, def: &str, allowed: &[&str]| -> Result<String, (&'static str, String)> {
            match v.get(k) {
                None | Some(Value::Null) => Ok(def.to_string()),
                Some(x) => {
                    let s = x.as_str().ok_or((k, "must be a string".to_string()))?;
                    if allowed.contains(&s) {
                        Ok(s.to_string())
                    } else {
                        Err((k, format!("must be one of: {}", allowed.join(", "))))
                    }
                }
            }
        };
        Ok(Self {
            board_thickness: num("board_thickness", 0.0, 0.0, 20.0)?,
            origin: choice("origin", "bottom-left", &["bottom-left", "center", "kicad"])?,
            holes: choice("holes", "mounting", &["mounting", "npth", "all", "none"])?,
            min_hole_diameter: num("min_hole_diameter", 1.8, 0.4, 50.0)?,
            components: choice("components", "courtyards", &["courtyards", "connectors", "none"])?,
            default_component_height: num("default_component_height", 3.0, 0.5, 80.0)?,
            keepout_clearance: num("keepout_clearance", 0.0, 0.0, 5.0)?,
            board_color: choice(
                "board_color",
                "green",
                &["green", "black", "blue", "red", "white", "purple"],
            )?,
        })
    }
}

fn round6(v: f64) -> f64 {
    let r = (v * 1e6).round() / 1e6;
    if r == 0.0 { 0.0 } else { r }
}

fn board_rgb(color: &str) -> [u8; 3] {
    match color {
        "black" => [34, 38, 43],
        "blue" => [26, 77, 143],
        "red" => [158, 36, 36],
        "white" => [230, 233, 237],
        "purple" => [88, 51, 122],
        _ => [27, 110, 58],
    }
}

pub fn build_design(board: &BoardData, opts: &ImportOptions) -> (Value, Value) {
    let thickness = if opts.board_thickness > 0.0 {
        opts.board_thickness
    } else {
        board.thickness_mm
    };

    // Compute board bounding box from outline
    let (mut min_x, mut max_x) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut min_y, mut max_y) = (f64::INFINITY, f64::NEG_INFINITY);
    for item in &board.outline {
        match *item {
            OutlineItem::Line { a, b } => {
                for [x, y] in [a, b] {
                    min_x = min_x.min(x);
                    max_x = max_x.max(x);
                    min_y = min_y.min(y);
                    max_y = max_y.max(y);
                }
            }
            OutlineItem::Arc { center, a, b } => {
                let r = ((a[0] - center[0]).powi(2) + (a[1] - center[1]).powi(2)).sqrt();
                for [x, y] in [a, b, [center[0] - r, center[1] - r], [center[0] + r, center[1] + r]] {
                    min_x = min_x.min(x);
                    max_x = max_x.max(x);
                    min_y = min_y.min(y);
                    max_y = max_y.max(y);
                }
            }
            OutlineItem::Circle { center, radius } => {
                min_x = min_x.min(center[0] - radius);
                max_x = max_x.max(center[0] + radius);
                min_y = min_y.min(center[1] - radius);
                max_y = max_y.max(center[1] + radius);
            }
        }
    }

    let (dx, dy) = match opts.origin.as_str() {
        "center" => (-(min_x + max_x) * 0.5, -(min_y + max_y) * 0.5),
        "kicad" => (0.0, 0.0),
        _ => (-min_x, -min_y),
    };
    let shift = |p: [f64; 2]| -> [f64; 2] { [round6(p[0] + dx), round6(p[1] + dy)] };

    // Build Sketch1 points & curves
    let mut points = vec![json!({"id": "origin", "pos": [0.0, 0.0], "fixed": true})];
    let mut curves = Vec::new();
    let mut l_cnt = 0usize;
    let mut a_cnt = 0usize;
    let mut c_cnt = 0usize;

    fn intern_pt(points: &mut Vec<Value>, pos: [f64; 2], id_hint: &str) -> usize {
        for (idx, p) in points.iter().enumerate().skip(1) {
            if let Some(arr) = p.get("pos").and_then(Value::as_array)
                && let (Some(px), Some(py)) = (arr.first().and_then(Value::as_f64), arr.get(1).and_then(Value::as_f64))
                && (px - pos[0]).abs() < 1e-4
                && (py - pos[1]).abs() < 1e-4
            {
                return idx;
            }
        }
        let idx = points.len();
        points.push(json!({"id": id_hint, "pos": pos, "fixed": false}));
        idx
    }

    for item in &board.outline {
        match *item {
            OutlineItem::Line { a, b } => {
                l_cnt += 1;
                let pa = intern_pt(&mut points, shift(a), &format!("l{l_cnt}.start"));
                let pb = intern_pt(&mut points, shift(b), &format!("l{l_cnt}.end"));
                if pa != pb {
                    curves.push(json!({"id": format!("l{l_cnt}"), "type": "line", "a": pa, "b": pb, "construction": false}));
                }
            }
            OutlineItem::Arc { center, a, b } => {
                a_cnt += 1;
                let pc = points.len();
                points.push(json!({"id": format!("a{a_cnt}.center"), "pos": shift(center), "fixed": false}));
                let pa = intern_pt(&mut points, shift(a), &format!("a{a_cnt}.start"));
                let pb = intern_pt(&mut points, shift(b), &format!("a{a_cnt}.end"));
                curves.push(json!({"id": format!("a{a_cnt}"), "type": "arc", "c": pc, "a": pa, "b": pb, "construction": false}));
            }
            OutlineItem::Circle { center, radius } => {
                c_cnt += 1;
                let pc = points.len();
                points.push(json!({"id": format!("c{c_cnt}.center"), "pos": shift(center), "fixed": false}));
                curves.push(json!({"id": format!("c{c_cnt}"), "type": "circle", "c": pc, "r": round6(radius), "construction": false}));
            }
        }
    }

    let mut features = vec![
        json!({
            "id": 1,
            "name": "Sketch1",
            "suppressed": false,
            "type": "sketch",
            "plane": {"type": "origin", "name": "XY"},
            "sketch": {
                "points": points,
                "curves": curves,
                "constraints": [],
                "counters": {"a": a_cnt, "c": c_cnt, "k": 0, "l": l_cnt}
            }
        }),
        json!({
            "id": 2,
            "name": "Extrude1",
            "suppressed": false,
            "body_names": ["PCB"],
            "requested_body_names": ["PCB"],
            "param_names": ["d1"],
            "type": "extrude",
            "sketch": 1,
            "profiles": {"type": "drawn_material"},
            "extent": {
                "distance": round6(thickness).to_string(),
                "convention": "total_distance",
                "direction": "positive"
            },
            "operation": "new_body"
        }),
    ];

    let mut next_id = 3u64;
    let mut next_param = 2u64;

    // Filter & deduplicate holes
    let mut kept_holes = Vec::new();
    let mut skipped_holes = 0usize;
    for h in &board.holes {
        let keep = match opts.holes.as_str() {
            "none" => false,
            "npth" => h.npth,
            "all" => true,
            _ => h.npth || h.diameter >= opts.min_hole_diameter,
        };
        if !keep {
            skipped_holes += 1;
            continue;
        }
        let pos = shift([h.x, h.y]);
        let dup = kept_holes.iter().any(|&(kx, ky, _): &(f64, f64, f64)| {
            (kx - pos[0]).abs() < 0.05 && (ky - pos[1]).abs() < 0.05
        });
        if !dup {
            kept_holes.push((pos[0], pos[1], h.diameter));
        }
    }

    for (i, (hx, hy, hd)) in kept_holes.iter().enumerate() {
        let p_rad = format!("d{next_param}");
        let p_h = format!("d{}", next_param + 1);
        next_param += 2;
        features.push(json!({
            "id": next_id,
            "name": format!("Hole{}", i + 1),
            "suppressed": false,
            "param_names": [p_rad, p_h],
            "participants": ["PCB"],
            "name_kept_by": [],
            "type": "cylinder",
            "base": [*hx, *hy, -0.5],
            "axis": [0.0, 0.0, 1.0],
            "radius": format!("({} mm) / 2", round6(*hd)),
            "height": round6(thickness + 1.0).to_string(),
            "operation": "cut"
        }));
        next_id += 1;
    }

    // Component keep-outs
    let mut bodies_appearances = Map::new();
    bodies_appearances.insert(
        "PCB".into(),
        json!({"name": "Custom", "color": board_rgb(&opts.board_color), "opacity": 1.0}),
    );

    let mut used_names = std::collections::BTreeSet::from(["PCB".to_string()]);
    let mut kept_components = 0usize;
    let mut skipped_components = 0usize;

    if opts.components != "none" {
        for comp in &board.components {
            if opts.components == "connectors" && !comp.is_connector {
                skipped_components += 1;
                continue;
            }
            let h = if comp.height > 0.0 {
                comp.height
            } else {
                opts.default_component_height
            };
            let cl = opts.keepout_clearance;
            let p_min = shift([comp.min_x - cl, comp.min_y - cl]);
            let p_max = shift([comp.max_x + cl, comp.max_y + cl]);
            let len = round6((p_max[0] - p_min[0]).max(0.5));
            let wid = round6((p_max[1] - p_min[1]).max(0.5));
            let z0 = if comp.bottom_side { round6(-h) } else { round6(thickness) };

            let mut bname = comp.name.clone();
            let mut suffix = 2usize;
            while !used_names.insert(bname.clone()) {
                bname = format!("{}_{}", comp.name, suffix);
                suffix += 1;
            }

            let p1 = format!("d{next_param}");
            let p2 = format!("d{}", next_param + 1);
            let p3 = format!("d{}", next_param + 2);
            next_param += 3;
            features.push(json!({
                "id": next_id,
                "name": bname,
                "suppressed": false,
                "body_names": [bname],
                "requested_body_names": [bname],
                "param_names": [p1, p2, p3],
                "type": "box",
                "corner": [p_min[0], p_min[1], z0],
                "length": len.to_string(),
                "width": wid.to_string(),
                "height": round6(h).to_string(),
                "operation": "new_body"
            }));
            next_id += 1;
            kept_components += 1;

            let color = if comp.is_connector {
                [192, 198, 206]
            } else {
                [60, 66, 74]
            };
            bodies_appearances.insert(bname, json!({"name": "Custom", "color": color, "opacity": 0.85}));
        }
    } else {
        skipped_components = board.components.len();
    }

    let design = json!({
        "format": "solidcraft/96",
        "name": "",
        "units": "mm",
        "params": [],
        "features": features,
        "next_id": next_id,
        "next_component_color_index": 0,
        "appearances": {
            "bodies": bodies_appearances
        }
    });

    let mut loss_items = Vec::new();
    if skipped_holes > 0 {
        loss_items.push(json!({
            "severity": "info",
            "title": "Small or filtered drill holes omitted",
            "subject": format!("{skipped_holes} holes"),
            "message": "Pad drills outside the selected hole filter were skipped.",
            "code": "filtered_drills"
        }));
    }
    if skipped_components > 0 {
        loss_items.push(json!({
            "severity": "info",
            "title": "Footprint keep-outs omitted by option",
            "subject": format!("{skipped_components} footprints"),
            "message": "Footprints excluded by the selected component filter were not generated.",
            "code": "filtered_components"
        }));
    }
    loss_items.push(json!({
        "severity": "info",
        "title": "Copper traces, pads, and silkscreen are not imported",
        "subject": "2D PCB artwork",
        "message": "Only mechanical board outline, drill holes, and 3D component keep-outs are converted.",
        "code": "copper_skipped"
    }));

    let bw = round6((max_x - min_x).max(0.0));
    let bh = round6((max_y - min_y).max(0.0));
    let report = json!({
        "summary": format!(
            "Imported {bw} × {bh} × {t} mm KiCad PCB ({holes} holes, {comps} keep-outs)",
            t = round6(thickness),
            holes = kept_holes.len(),
            comps = kept_components
        ),
        "items": loss_items,
        "details": {
            "board_mm": [bw, bh, round6(thickness)],
            "outline_segments": board.outline.len(),
            "holes_imported": kept_holes.len(),
            "holes_skipped": skipped_holes,
            "components_imported": kept_components
        }
    });

    (design, report)
}
