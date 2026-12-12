//! Geometry stays in KZones percentages. Pixel controls operate on the rounded
//! logical window frames used by KZones 0.9.2, including its asymmetric inset.
use crate::tr;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

pub const MAX_ZONES: usize = 128;
const EPS: f64 = 1e-7;
type Extra = Map<String, Value>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Layout {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub padding: Option<u32>,
    pub zones: Vec<Zone>,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Zone {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    #[serde(flatten)]
    extra: Extra,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Screen {
    pub w: f64,
    pub h: f64,
}

impl Screen {
    pub fn size(self, axis: usize) -> f64 {
        [self.w, self.h][axis]
    }
}

impl Zone {
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
            ..Default::default()
        }
    }

    pub fn start(&self, axis: usize) -> f64 {
        [self.x, self.y][axis]
    }
    pub fn span(&self, axis: usize) -> f64 {
        [self.width, self.height][axis]
    }
    pub fn end(&self, axis: usize) -> f64 {
        self.start(axis) + self.span(axis)
    }

    fn set(&mut self, axis: usize, start: f64, end: f64) {
        let start = start.clamp(0., 100.);
        let span = end.min(100.) - start;
        if axis == 0 {
            self.x = start;
            self.width = span;
        } else {
            self.y = start;
            self.height = span;
        }
    }

    pub fn frame(&self, screen: Screen, gap: f64) -> [f64; 4] {
        let mut frame = [0.; 4];
        for a in 0..2 {
            let span = screen.size(a) - gap;
            frame[a] = (self.start(a) / 100. * span + gap).round();
            frame[a + 2] = (self.span(a) / 100. * span - gap).round();
        }
        frame
    }

    pub fn set_pixel(&mut self, field: usize, value: f64, screen: Screen, gap: f64) {
        let axis = field % 2;
        let unit = (screen.size(axis) - gap) / 100.;
        let min = (gap + 1.) / unit;
        let (s, n) = (self.start(axis), self.span(axis));
        if field < 2 {
            let at = ((value - gap) / unit).clamp(0., (100. - n).max(0.));
            self.set(axis, at, at + n);
        } else {
            self.set(axis, s, s + ((value + gap) / unit).max(min));
        }
    }

    // -1 and 1 designate the leading and trailing resize handles. 0 moves the zone.
    pub fn drag(&mut self, axis: usize, side: i8, delta: f64, min: f64) {
        let (s, e) = (self.start(axis), self.end(axis));
        let min = min.min(e - s);
        match side {
            -1 => self.set(axis, (s + delta).min(e - min), e),
            1 => self.set(axis, s, (e + delta).max(s + min)),
            _ => {
                let d = delta.clamp(-s, (100. - e).max(0.));
                self.set(axis, s + d, e + d);
            }
        }
    }

    fn shares_span(&self, other: &Self, a: usize) -> bool {
        self.end(a).min(other.end(a)) - self.start(a).max(other.start(a)) > EPS
    }

    pub fn intersects(&self, other: &Self) -> bool {
        self.shares_span(other, 0) && self.shares_span(other, 1)
    }
}

#[derive(Clone, Debug)]
pub struct Divider {
    pub axis: usize,
    pub at: f64,
    pub from: f64,
    pub to: f64,
    // true when the zone ends at the divider.
    pub sides: Vec<(usize, bool)>,
}

impl Layout {
    pub fn new(name: &str, padding: u32, zones: Vec<Zone>) -> Self {
        Self {
            name: name.into(),
            padding: Some(padding),
            zones,
            extra: Extra::new(),
        }
    }
    pub fn gap(&self) -> f64 {
        self.padding.unwrap_or(0) as f64
    }

    pub fn valid(&self) -> bool {
        !self.name.trim().is_empty()
            && self.name.chars().count() <= 160
            && self.gap() <= 512.
            && (1..=MAX_ZONES).contains(&self.zones.len())
            && self.zones.iter().all(|z| {
                (0..2).all(|a| z.start(a) >= 0. && z.span(a) > 0. && z.end(a) <= 100. + EPS)
            })
    }

    pub fn fits(&self, screen: Screen) -> bool {
        self.valid()
            && self
                .zones
                .iter()
                .all(|z| z.frame(screen, self.gap())[2..].iter().all(|v| *v >= 1.))
    }

    // KZones rounds position and width separately. Snap the end points once
    // when building a new template so neighboring frames share a pixel edge.
    pub fn align_edges(&mut self, screen: Screen) {
        let gap = self.gap();
        for a in 0..2 {
            let span = screen.size(a) - gap;
            if span < 100. {
                continue;
            }
            let edge = |pct: f64| (pct * span / 100.).round() * 100. / span;
            for z in &mut self.zones {
                z.set(a, edge(z.start(a)), edge(z.end(a)));
            }
        }
    }

    pub fn is_grid(&self) -> bool {
        let area: f64 = self.zones.iter().map(|z| z.width * z.height).sum();
        (area - 10000.).abs() < EPS
            && self
                .zones
                .iter()
                .enumerate()
                .all(|(i, z)| !self.zones[..i].iter().any(|o| z.intersects(o)))
    }

    pub fn split(&mut self, i: usize, axis: usize, at: f64, min: f64) -> bool {
        let z = &mut self.zones[i];
        let (s, e) = (z.start(axis), z.end(axis));
        if at - s < min || e - at < min {
            return false;
        }
        let mut next = z.clone();
        z.set(axis, s, at);
        next.set(axis, at, e);
        self.zones.insert(i + 1, next);
        true
    }

    // At a T junction, move every touching segment together. Separate
    // collinear edges meeting only at a corner remain independently draggable.
    pub fn dividers(&self) -> Vec<Divider> {
        let mut result = vec![];
        for a in 0..2 {
            let mut used = vec![false; self.zones.len()];
            for (i, z) in self.zones.iter().enumerate() {
                let at = z.end(a);
                if used[i] || at >= 100. - EPS {
                    continue;
                }
                let mut d = Divider {
                    axis: a,
                    at,
                    from: z.start(1 - a),
                    to: z.end(1 - a),
                    sides: vec![],
                };
                loop {
                    let before = (d.from, d.to);
                    d.sides.clear();
                    for (j, o) in self.zones.iter().enumerate() {
                        let ends = (o.end(a) - at).abs() < EPS;
                        if (ends || (o.start(a) - at).abs() < EPS)
                            && o.start(1 - a) < d.to - EPS
                            && o.end(1 - a) > d.from + EPS
                        {
                            d.from = d.from.min(o.start(1 - a));
                            d.to = d.to.max(o.end(1 - a));
                            d.sides.push((j, ends));
                            if ends {
                                used[j] = true;
                            }
                        }
                    }
                    if before == (d.from, d.to) {
                        break;
                    }
                }
                if d.sides.iter().any(|(_, ends)| !ends) {
                    result.push(d);
                }
            }
        }
        result
    }

    pub fn slide(&mut self, d: &Divider, target: f64, min: f64) {
        let (mut lo, mut hi) = (0.0_f64, 100.0_f64);
        for &(i, ends) in &d.sides {
            let z = &self.zones[i];
            if ends {
                lo = lo.max(z.start(d.axis) + min)
            } else {
                hi = hi.min(z.end(d.axis) - min)
            }
        }
        let at = target.clamp(lo.min(d.at), hi.max(d.at));
        for &(i, ends) in &d.sides {
            let z = &mut self.zones[i];
            let (s, e) = (z.start(d.axis), z.end(d.axis));
            if ends {
                z.set(d.axis, s, at)
            } else {
                z.set(d.axis, at, e)
            }
        }
    }

    // Expand selection until no partially covered zone is left.
    pub fn selection(&self, mut bounds: Zone) -> Vec<usize> {
        let mut ids = Vec::new();
        loop {
            let count = ids.len();
            ids.clear();
            for (i, z) in self.zones.iter().enumerate() {
                if z.intersects(&bounds) {
                    ids.push(i);
                    for a in 0..2 {
                        bounds.set(
                            a,
                            bounds.start(a).min(z.start(a)),
                            bounds.end(a).max(z.end(a)),
                        );
                    }
                }
            }
            if ids.len() == count {
                return ids;
            }
        }
    }

    pub fn merge(&mut self, ids: &[usize]) {
        let mut merged = self.zones[ids[0]].clone();
        for &i in ids[1..].iter().rev() {
            let z = self.zones.remove(i);
            for a in 0..2 {
                merged.set(
                    a,
                    merged.start(a).min(z.start(a)),
                    merged.end(a).max(z.end(a)),
                );
            }
        }
        self.zones[ids[0]] = merged;
    }
}

pub fn templates(n: usize) -> Vec<Layout> {
    let equal = |i: usize, n: usize| i as f64 * 100. / n as f64;
    let columns = (0..n)
        .map(|i| Zone::new(equal(i, n), 0., equal(1, n), 100.))
        .collect();
    let rows = (0..n)
        .map(|i| Zone::new(0., equal(i, n), 100., equal(1, n)))
        .collect();
    let focus = (0..n)
        .map(|i| {
            let p = 5. + equal(i, n - 1) * 0.28;
            Zone::new(p, p, 62., 62.)
        })
        .collect();
    let mut grid = vec![];
    let cols = (n as f64).sqrt().ceil() as usize;
    for i in 0..cols {
        let count = n / cols + usize::from(i < n % cols);
        for j in 0..count {
            grid.push(Zone::new(
                equal(i, cols),
                equal(j, count),
                equal(1, cols),
                equal(1, count),
            ));
        }
    }
    let priority = if n == 2 {
        vec![Zone::new(0., 0., 66., 100.), Zone::new(66., 0., 34., 100.)]
    } else {
        let mut list = vec![Zone::new(25., 0., 50., 100.)];
        for (x, count) in [(0., n / 2), (75., (n - 1) / 2)] {
            for j in 0..count {
                list.push(Zone::new(x, equal(j, count), 25., equal(1, count)));
            }
        }
        list
    };
    vec![
        Layout::new("Solo", 0, vec![Zone::new(0., 0., 100., 100.)]),
        Layout::new("Cascade", 0, focus),
        Layout::new("Side by side", 16, columns),
        Layout::new("Stacked", 16, rows),
        Layout::new("Mosaic", 16, grid),
        Layout::new("Wide center", 16, priority),
    ]
}

#[derive(Deserialize)]
struct Custom {
    #[serde(rename = "custom-layouts")]
    layouts: Vec<CustomLayout>,
}
#[derive(Deserialize)]
struct CustomLayout {
    name: String,
    #[serde(rename = "type")]
    kind: String,
    info: Value,
}
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct CustomGrid {
    rows: usize,
    columns: usize,
    rows_percentage: Vec<u32>,
    columns_percentage: Vec<u32>,
    cell_child_map: Vec<Vec<u32>>,
    show_spacing: bool,
    spacing: u32,
}
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct CustomCanvas {
    ref_width: f64,
    ref_height: f64,
    zones: Vec<CustomZone>,
}
#[derive(Deserialize)]
struct CustomZone {
    #[serde(rename = "X", alias = "x")]
    x: f64,
    #[serde(rename = "Y", alias = "y")]
    y: f64,
    width: f64,
    height: f64,
}

fn edges(weights: &[u32], count: usize) -> Result<Vec<f64>, String> {
    let sum: u64 = weights.iter().map(|&v| u64::from(v)).sum();
    if weights.len() != count || weights.contains(&0) || sum == 0 {
        return Err(tr("Invalid grid dimensions", "Ungültige Abmessungen im Import").into());
    }
    let mut v = vec![0.];
    let mut pos = 0.;
    for &w in weights {
        pos += w as f64;
        v.push(pos * 100. / sum as f64);
    }
    Ok(v)
}

fn json_error(e: serde_json::Error) -> String {
    format!(
        "{} · {e}",
        tr("Invalid layout JSON", "Ungültiges Layout-JSON")
    )
}

impl CustomLayout {
    fn convert(self) -> Result<Layout, String> {
        let mut layout = Layout::new(&self.name, 0, vec![]);
        match self.kind.as_str() {
            "grid" => {
                let grid: CustomGrid = serde_json::from_value(self.info).map_err(json_error)?;
                let x = edges(&grid.columns_percentage, grid.columns)?;
                let y = edges(&grid.rows_percentage, grid.rows)?;
                if grid.show_spacing {
                    layout.padding = Some(grid.spacing);
                }
                if grid.cell_child_map.len() != grid.rows {
                    return Err(tr("Invalid row count", "Ungültige Zeilenzahl").into());
                }
                let mut cells = BTreeMap::new();
                for (j, row) in grid.cell_child_map.iter().enumerate() {
                    if row.len() != grid.columns {
                        return Err(tr("Invalid column count", "Ungültige Spaltenzahl").into());
                    }
                    for (i, &id) in row.iter().enumerate() {
                        let (l, t, r, b, count) = cells.entry(id).or_insert((i, j, i, j, 0usize));
                        *l = i.min(*l);
                        *r = i.max(*r);
                        *t = j.min(*t);
                        *b = j.max(*b);
                        *count += 1;
                    }
                }
                for (l, t, r, b, count) in cells.into_values() {
                    if (r - l + 1) * (b - t + 1) != count {
                        return Err(tr(
                            "Non-rectangular grid cell",
                            "Das importierte Fenster ist nicht rechteckig",
                        )
                        .into());
                    }
                    layout
                        .zones
                        .push(Zone::new(x[l], y[t], x[r + 1] - x[l], y[b + 1] - y[t]));
                }
            }
            "canvas" => {
                let c: CustomCanvas = serde_json::from_value(self.info).map_err(json_error)?;
                if c.ref_width <= 0. || c.ref_height <= 0. {
                    return Err(tr("Invalid canvas size", "Ungültige Arbeitsfläche").into());
                }
                for z in c.zones {
                    layout.zones.push(Zone::new(
                        z.x * 100. / c.ref_width,
                        z.y * 100. / c.ref_height,
                        z.width * 100. / c.ref_width,
                        z.height * 100. / c.ref_height,
                    ));
                }
            }
            _ => {
                return Err(tr(
                    "Unsupported layout type",
                    "Dieses Importformat wird nicht unterstützt",
                )
                .into());
            }
        }
        Ok(layout)
    }
}

pub fn decode(bytes: &[u8], allow_custom: bool) -> Result<Vec<Layout>, String> {
    let bytes = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(bytes);
    let layouts: Vec<Layout> =
        if allow_custom && bytes.iter().find(|c| !c.is_ascii_whitespace()) == Some(&b'{') {
            let root: Custom = serde_json::from_slice(bytes).map_err(json_error)?;
            root.layouts
                .into_iter()
                .map(CustomLayout::convert)
                .collect::<Result<_, _>>()?
        } else {
            serde_json::from_slice(bytes).map_err(json_error)?
        };
    if layouts.is_empty() || layouts.len() > 256 || !layouts.iter().all(Layout::valid) {
        return Err(tr(
            "Invalid layout name, zone count or coordinates",
            "Name, Fensteranzahl oder Koordinaten ungültig",
        )
        .into());
    }
    Ok(layouts)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Format {
    KZones,
    Magnetile,
    PlasmaZones,
}

impl Layout {
    pub fn for_export(&self, format: Format, geometry_only: bool) -> Self {
        let mut copy = self.clone();
        if geometry_only {
            copy.extra.clear();
        }
        for z in &mut copy.zones {
            if geometry_only {
                z.extra.clear();
            } else if format != Format::Magnetile {
                z.extra.retain(|key, _| {
                    matches!(
                        key.as_str(),
                        "applications" | "indicator" | "color" | "fullscreen"
                    )
                });
            }
        }
        copy
    }
}
