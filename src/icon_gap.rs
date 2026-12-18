use super::{EPS, Layout, Screen};
use serde::{Deserialize, Serialize};

/// Ordered from left to right (axis 0) or top to bottom (axis 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IconPair {
    pub before: usize,
    pub after: usize,
    pub axis: usize,
}

// Only the two inner edges change. Keep their original percentages so that
// choosing another pair does not leave a second hole in the previous one.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct SavedGap {
    pair: IconPair,
    edges: [f64; 2],
}

#[derive(Clone, Copy, Debug)]
pub struct IconGap {
    pub pair: IconPair,
    pub position: f64,
    pub width: f64,
    across: [f64; 2],
    limits: [f64; 4],
}

impl IconGap {
    pub fn frame(self) -> [f64; 4] {
        let [start, end] = self.across;
        if self.pair.axis == 0 {
            [self.position, start, self.width, end - start]
        } else {
            [start, self.position, end - start, self.width]
        }
    }
}

impl Layout {
    /// Only offer a pair when its facing edges share a visible span.
    fn measure_pair(&self, s: Screen, pair: IconPair) -> Option<IconGap> {
        let IconPair {
            before,
            after,
            axis: a,
        } = pair;
        let gap = self.gap();
        if a > 1 || s.size(a) <= gap || before == after {
            return None;
        }
        let b = 1 - a;
        let left = self.zones.get(before)?.frame(s, gap);
        let right = self.zones.get(after)?.frame(s, gap);
        let end = |r: [f64; 4], i: usize| r[i] + r[i + 2];
        let intersects = |r: [f64; 4], t: [f64; 4]| r[b] < end(t, b) && t[b] < end(r, b);
        let position = end(left, a);
        let width = right[a] - position;
        let mut lo = left[a] + 1.;
        let mut hi = end(right, a) - 1.;
        if left[2..]
            .iter()
            .chain(&right[2..])
            .any(|length| *length < 1.)
            || !intersects(left, right)
            || left[a] >= right[a]
            || position >= end(right, a)
            || hi - lo < gap + 1.
        {
            return None;
        }
        let across = [left[b].max(right[b]), end(left, b).min(end(right, b))];
        let mut max_before = hi;
        let mut min_after = lo;
        for (i, z) in self.zones.iter().enumerate() {
            if i == before || i == after {
                continue;
            }
            let other = z.frame(s, gap);
            let start = other[a];
            let stop = end(other, a);
            if other[b] < across[1] && end(other, b) > across[0] {
                // In a cascade the middle may be hidden, but a strip near one
                // side can still be clear. Keep the whole gap in that strip.
                if start >= right[a] {
                    hi = hi.min(start);
                } else if stop <= position {
                    lo = lo.max(stop);
                } else {
                    return None;
                }
            }
            // At a T-junction the longer edge must not slide into a neighbour.
            if intersects(left, other) && start >= position {
                max_before = max_before.min((start - gap).max(position));
            }
            if intersects(right, other) && stop <= right[a] {
                min_after = min_after.max((stop + gap).min(right[a]));
            }
        }
        if hi - lo < gap + 1. || lo > max_before || hi < min_after {
            return None;
        }
        Some(IconGap {
            pair,
            position,
            width,
            across,
            limits: [lo, hi, max_before, min_after],
        })
    }

    pub fn icon_pairs(&self, s: Screen) -> Vec<IconPair> {
        let mut pairs = Vec::new();
        for first in 0..self.zones.len() {
            for second in first + 1..self.zones.len() {
                for axis in 0..2 {
                    let (before, after) =
                        if self.zones[first].start(axis) < self.zones[second].start(axis) {
                            (first, second)
                        } else {
                            (second, first)
                        };
                    let pair = IconPair {
                        before,
                        after,
                        axis,
                    };
                    if self.measure_pair(s, pair).is_some() {
                        pairs.push(pair);
                    }
                }
            }
        }
        pairs
    }

    pub fn icon_gap(&self, s: Screen) -> Option<IconGap> {
        let pair = if let Some(saved) = self.icon_gap {
            saved.pair
        } else {
            // Older versions saved the first two full-height columns as geometry alone.
            let [left, right, rest @ ..] = self.zones.as_slice() else {
                return None;
            };
            if left.x.abs() > EPS
                || (left.height - 100.).abs() > EPS
                || (right.height - 100.).abs() > EPS
                || right.x - left.end(0) <= EPS
                || rest.iter().any(|z| z.x < right.end(0) - EPS)
            {
                return None;
            }
            IconPair {
                before: 0,
                after: 1,
                axis: 0,
            }
        };
        let measured = self.measure_pair(s, pair)?;
        (measured.width > self.gap()).then_some(measured)
    }

    fn set_edges(&mut self, pair: IconPair, edges: [f64; 2]) {
        let IconPair {
            before,
            after,
            axis,
        } = pair;
        let start = self.zones[before].start(axis);
        let end = self.zones[after].end(axis);
        self.zones[before].set(axis, start, edges[0]);
        self.zones[after].set(axis, edges[1], end);
    }

    pub fn without_icon_gap(&self, s: Screen) -> Self {
        let mut base = self.clone();
        base.icon_gap = None;
        if let Some(gap) = self.icon_gap(s) {
            let a = gap.pair.axis;
            let center = (gap.position + (gap.width - self.gap()) * 0.5).round() * 100.
                / (s.size(a) - self.gap());
            let edges = self.icon_gap.map_or([center; 2], |saved| saved.edges);
            if edges.iter().all(|edge| (0.0..=100.).contains(edge)) {
                base.set_edges(gap.pair, edges);
                if [gap.pair.before, gap.pair.after]
                    .iter()
                    .any(|&i| base.zones[i].frame(s, self.gap())[a + 2] < 1.)
                {
                    base.zones.clone_from(&self.zones);
                }
            }
        }
        base
    }

    pub fn choose_icon_gap(&mut self, s: Screen, pair: Option<IconPair>, default_width: f64) {
        let mut base = self.without_icon_gap(s);
        if let Some(pair) = pair {
            let Some(gap) = base.measure_pair(s, pair) else {
                return;
            };
            let width = self
                .icon_gap(s)
                .map_or(default_width.max(gap.width), |old| old.width);
            let position = gap.position + (gap.width - width) * 0.5;
            base.set_icon_gap(s, pair, position, width);
        }
        *self = base;
    }

    pub fn set_icon_gap(&mut self, s: Screen, pair: IconPair, position: f64, width: f64) {
        let Some(measured) = self.measure_pair(s, pair) else {
            return;
        };
        let [lo, hi, max_before, min_after] = measured.limits;
        let padding = self.gap();
        let width = width
            .round()
            .clamp((padding + 1.).max(min_after - max_before), hi - lo);
        let position = position
            .round()
            .clamp(lo.max(min_after - width), (hi - width).min(max_before));
        let a = pair.axis;
        let unit = 100. / (s.size(a) - padding);
        if self.icon_gap.is_none_or(|saved| saved.pair != pair) {
            let mut edges = [
                self.zones[pair.before].end(a),
                self.zones[pair.after].start(a),
            ];
            if self.icon_gap(s).is_some_and(|old| old.pair == pair) {
                edges = [(edges[0] + edges[1]) * 0.5; 2];
            }
            self.icon_gap = Some(SavedGap { pair, edges });
        }
        self.set_edges(pair, [position * unit, (position + width - padding) * unit]);
    }

    pub fn forget_window(&mut self, removed: usize) {
        if let Some(saved) = &mut self.icon_gap {
            let p = &mut saved.pair;
            if p.before == removed || p.after == removed {
                self.icon_gap = None;
            } else {
                p.before -= usize::from(p.before > removed);
                p.after -= usize::from(p.after > removed);
            }
        }
    }
}
