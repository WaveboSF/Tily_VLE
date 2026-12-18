use crate::{
    model::{Layout, Screen, Zone},
    tr,
};

pub const PER_GROUP: usize = 4;
pub const FORMATS: [(u8, u8); 4] = [(16, 9), (16, 10), (21, 9), (32, 9)];
pub const ICON_INDEX: usize = (FORMATS.len() - 1) * PER_GROUP + 1;

pub fn nearest(s: Screen) -> usize {
    let ratio = s.w.max(s.h) / s.w.min(s.h);
    FORMATS
        .iter()
        .enumerate()
        .min_by_key(|(_, (w, h))| ((ratio - f64::from(*w) / f64::from(*h)).abs() * 10000.) as u32)
        .unwrap()
        .0
}

pub fn icon_width(display: &crate::storage::Display) -> f64 {
    // Plasma already reports metrics in logical pixels.
    131_f64.min((display.screen.w * 0.12).floor())
}

pub fn with_desktop_icons(display: &crate::storage::Display) -> Layout {
    let s = display.screen;
    let mut layout = Layout::new(
        tr("With icon gap", "Mit Icon-Lücke"),
        0,
        vec![
            Zone::new(0., 0., 26., 100.),
            Zone::new(26., 0., 47., 100.),
            Zone::new(73., 0., 27., 53.),
            Zone::new(73., 53., 27., 47.),
        ],
    );
    layout.align_edges(s);
    layout.set_icon_gap(
        s,
        crate::model::icon_gap::IconPair {
            before: 0,
            after: 1,
            axis: 0,
        },
        (s.w * 0.26).floor(),
        icon_width(display),
    );
    layout
}

pub fn compact(screen: Screen) -> Vec<Layout> {
    let design = |name, gap, rects: &[[u8; 4]]| {
        let zones = rects
            .iter()
            .map(|&edges| {
                let [x, y, r, b] = edges.map(f64::from);
                if screen.h > screen.w {
                    Zone::new(y, x, b - y, r - x)
                } else {
                    Zone::new(x, y, r - x, b - y)
                }
            })
            .collect();
        let mut layout = Layout::new(name, gap, zones);
        layout.align_edges(screen);
        layout
    };
    vec![
        design(
            tr("Notebook", "Notizbuch"),
            0,
            &[[0, 0, 62, 100], [62, 0, 100, 100]],
        ),
        design(
            tr("Writing desk", "Schreibtisch"),
            2,
            &[[0, 0, 64, 100], [64, 0, 100, 62], [64, 62, 100, 100]],
        ),
        design(
            tr("Reference", "Nachschlagen"),
            3,
            &[
                [0, 0, 35, 50],
                [0, 50, 35, 100],
                [35, 0, 100, 72],
                [35, 72, 100, 100],
            ],
        ),
        design(
            tr("Projector", "Leinwand"),
            4,
            &[
                [0, 0, 100, 68],
                [0, 68, 33, 100],
                [33, 68, 67, 100],
                [67, 68, 100, 100],
            ],
        ),
        design(
            tr("Proofreader", "Korrektur"),
            0,
            &[[0, 0, 40, 100], [40, 0, 100, 65], [40, 65, 100, 100]],
        ),
        design(
            tr("Console", "Konsole"),
            2,
            &[[0, 0, 55, 68], [55, 0, 100, 68], [0, 68, 100, 100]],
        ),
        design(
            tr("Drafting table", "Zeichentisch"),
            3,
            &[
                [0, 0, 72, 70],
                [0, 70, 36, 100],
                [36, 70, 72, 100],
                [72, 0, 100, 100],
            ],
        ),
        design(
            tr("Newsroom", "Redaktion"),
            4,
            &[
                [0, 0, 60, 58],
                [60, 0, 100, 58],
                [0, 58, 30, 100],
                [30, 58, 70, 100],
                [70, 58, 100, 100],
            ],
        ),
        design(
            tr("Cinema", "Kino"),
            0,
            &[[0, 0, 76, 100], [76, 0, 100, 50], [76, 50, 100, 100]],
        ),
        design(
            tr("Comparison", "Vergleich"),
            2,
            &[
                [0, 0, 40, 100],
                [40, 0, 80, 100],
                [80, 0, 100, 50],
                [80, 50, 100, 100],
            ],
        ),
        design(
            tr("Workbench", "Werkbank"),
            3,
            &[
                [0, 0, 22, 100],
                [22, 0, 74, 68],
                [22, 68, 74, 100],
                [74, 0, 100, 100],
            ],
        ),
        design(
            tr("Broadcast", "Sendepult"),
            4,
            &[
                [0, 0, 25, 55],
                [0, 55, 25, 100],
                [25, 0, 75, 70],
                [25, 70, 75, 100],
                [75, 0, 100, 55],
                [75, 55, 100, 100],
            ],
        ),
        design(
            tr("Double studio", "Doppelstudio"),
            0,
            &[
                [0, 0, 30, 100],
                [30, 0, 70, 100],
                [70, 0, 100, 55],
                [70, 55, 100, 100],
            ],
        ),
        design(
            tr("Mixing desk", "Mischpult"),
            2,
            &[
                [0, 0, 18, 100],
                [18, 0, 38, 53],
                [18, 53, 38, 100],
                [38, 0, 82, 100],
                [82, 0, 100, 45],
                [82, 45, 100, 100],
            ],
        ),
        design(
            tr("Editing suite", "Schnittplatz"),
            3,
            &[
                [0, 0, 20, 50],
                [0, 50, 20, 100],
                [20, 0, 50, 66],
                [50, 0, 80, 66],
                [20, 66, 80, 100],
                [80, 0, 100, 50],
                [80, 50, 100, 100],
            ],
        ),
        design(
            tr("Control room", "Leitstand"),
            4,
            &[
                [0, 0, 20, 50],
                [0, 50, 20, 100],
                [20, 0, 50, 60],
                [20, 60, 50, 100],
                [50, 0, 80, 60],
                [50, 60, 80, 100],
                [80, 0, 100, 50],
                [80, 50, 100, 100],
            ],
        ),
    ]
}
