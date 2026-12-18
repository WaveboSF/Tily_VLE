use crate::model::{Layout, Screen};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

pub fn frames(plan: &Layout, screen: Screen, origin: [i32; 2]) -> Option<Vec<Frame>> {
    if !plan.fits(screen) {
        return None;
    }
    plan.zones
        .iter()
        .map(|z| {
            let [x, y, w, h] = z.frame(screen, plan.gap());
            let w = w.min(screen.w - x) as i32;
            let h = h.min(screen.h - y) as i32;
            (w > 0 && h > 0).then_some(Frame {
                x: origin[0] + x as i32,
                y: origin[1] + y as i32,
                w,
                h,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn four_windows_preserve_negative_origin_and_reserved_space() {
        let mut plan = crate::model::templates(4).remove(4);
        plan.padding = Some(0);
        let boxes = frames(&plan, Screen { w: 1600., h: 960. }, [-1600, 25]).unwrap();
        assert_eq!(
            boxes[0],
            Frame {
                x: -1600,
                y: 25,
                w: 800,
                h: 480
            }
        );
        assert_eq!(
            boxes[3],
            Frame {
                x: -800,
                y: 505,
                w: 800,
                h: 480
            }
        );
    }
}
