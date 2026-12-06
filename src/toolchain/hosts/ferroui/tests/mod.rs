//! End-to-end tests of the FerroUI Osprey Native host: smoke, host lifecycle, every told view
//! node kind, scene surface rendering and input, file picker, and theme resolution.

mod capabilities;
mod conformance;
mod host_smoke;
mod surface_render;
mod view_gallery;

use std::collections::HashMap;

use ferroui_base::{BoxedValue, ObjectType, Ref};
use ferroui_controls::{Border, ContentControl, Control, Panel};
use serde_json::Value;

use crate::rows::{Ask, Control as Row, Fit, Kind, Look as RowLook, Scene, Shown};

/// Builds a checked `Shown` frame from a JSON description of regions, optional theme, scenes, and
/// asks, encoding the told component trees as `Kind::Record` / `Kind::List` / `Kind::Field` rows.
pub(crate) fn shown_from_json(
    regions: &[(&str, Value)],
    theme: Option<Value>,
    scenes: HashMap<usize, Scene>,
    asks: Vec<Ask>,
) -> Shown {
    let mut controls = Vec::new();
    let mut roots = Vec::new();
    if let Some(theme) = theme {
        let index = push_value(&mut controls, "theme", &theme);
        roots.push(index);
    }
    for (key, node) in regions {
        let region_idx = controls.len();
        controls.push(empty_row(Kind::Record, "region"));
        let key_idx = push_field(&mut controls, "key", key, 0.0, 0.0, 0);
        let node_idx = push_value(&mut controls, "node", node);
        controls[region_idx].children = vec![key_idx, node_idx];
        roots.push(region_idx);
    }
    Shown {
        controls,
        roots,
        scenes,
        asks,
    }
}

fn empty_row(kind: Kind, hint: &str) -> Row {
    Row {
        kind,
        action: None,
        words: String::new(),
        hint: hint.to_owned(),
        look: RowLook::default(),
        fit: Fit::default(),
        value: 0,
        children: Vec::new(),
    }
}

fn push_field(
    controls: &mut Vec<Row>,
    name: &str,
    words: &str,
    size: f32,
    weight: f32,
    value: i64,
) -> usize {
    let idx = controls.len();
    let mut row = empty_row(Kind::Field, name);
    row.words = words.to_owned();
    row.look.size = size;
    row.look.weight = weight;
    row.value = value;
    controls.push(row);
    idx
}

fn push_value(controls: &mut Vec<Row>, name: &str, value: &Value) -> usize {
    match value {
        Value::Null => push_field(controls, name, "", 0.0, 0.0, 0),
        Value::Bool(flag) => push_field(controls, name, "", 0.0, 3.0, i64::from(*flag)),
        Value::Number(num) => {
            if let Some(whole) = num.as_i64() {
                push_field(controls, name, "", 0.0, 1.0, whole)
            } else {
                let real = num.as_f64().unwrap_or(0.0);
                let (weight, size) = if real < 0.0 {
                    (4.0, (-real) as f32)
                } else {
                    (2.0, real as f32)
                };
                push_field(controls, name, "", size, weight, 0)
            }
        }
        Value::String(text) => push_field(controls, name, text, 0.0, 0.0, 0),
        Value::Array(items) => {
            let idx = controls.len();
            controls.push(empty_row(Kind::List, name));
            let children: Vec<usize> = items
                .iter()
                .map(|item| push_value(controls, "", item))
                .collect();
            controls[idx].children = children;
            idx
        }
        Value::Object(map) => {
            let idx = controls.len();
            controls.push(empty_row(Kind::Record, name));
            let children: Vec<usize> = map
                .iter()
                .map(|(k, v)| push_value(controls, k, v))
                .collect();
            controls[idx].children = children;
            idx
        }
    }
}

/// Walks a mounted FerroUI control tree and collects every reachable `Control`.
pub(crate) fn collect_controls(root: &Ref<Control>) -> Vec<Ref<Control>> {
    let mut out = Vec::new();
    walk_controls(root, &mut out);
    out
}

fn walk_controls(control: &Ref<Control>, found: &mut Vec<Ref<Control>>) {
    found.push(control.clone());
    if let Some(panel) = control.cast::<Panel>() {
        for child in panel.children().to_vec() {
            walk_controls(&child, found);
        }
    }
    if let Some(border) = control.cast::<Border>() {
        if let Some(child) = border.child() {
            walk_controls(&child, found);
        }
    }
    if let Some(content) = control.cast::<ContentControl>() {
        if let Some(child) = content
            .content()
            .and_then(|value: BoxedValue| value.downcast_ref::<Ref<Control>>().cloned())
        {
            walk_controls(&child, found);
        }
    }
}

/// The text of every `T` among `controls` that has one, in tree order.
pub(crate) fn texts_of<T: ObjectType>(
    controls: &[Ref<Control>],
    text: fn(&T) -> Option<String>,
) -> Vec<String> {
    controls
        .iter()
        .filter_map(|control| control.cast::<T>().and_then(|found| text(&found)))
        .collect()
}
