//! Pure geometry for placing page webviews inside the content area that the
//! chrome UI reports. Placement (left/right/top/bottom) is handled by the
//! chrome's CSS; this module only splits the viewport between panes.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// Gap between split panes, in logical pixels.
pub const SPLIT_GAP: f64 = 6.0;

/// Splits `viewport` into `n` pane rects (1 to 4): side by side for 2 and 3,
/// a 2×2 grid for 4.
pub fn split_rects(viewport: Rect, n: usize) -> Vec<Rect> {
    let n = n.clamp(1, 4);
    let g = SPLIT_GAP;
    let Rect { x, y, w, h } = viewport;
    match n {
        1 => vec![viewport],
        2 | 3 => {
            let pane_w = ((w - g * (n as f64 - 1.0)) / n as f64).max(0.0);
            (0..n)
                .map(|i| Rect {
                    x: x + i as f64 * (pane_w + g),
                    y,
                    w: pane_w,
                    h,
                })
                .collect()
        }
        _ => {
            let pw = ((w - g) / 2.0).max(0.0);
            let ph = ((h - g) / 2.0).max(0.0);
            vec![
                Rect { x, y, w: pw, h: ph },
                Rect {
                    x: x + pw + g,
                    y,
                    w: pw,
                    h: ph,
                },
                Rect {
                    x,
                    y: y + ph + g,
                    w: pw,
                    h: ph,
                },
                Rect {
                    x: x + pw + g,
                    y: y + ph + g,
                    w: pw,
                    h: ph,
                },
            ]
        }
    }
}

/// A centered rect covering `fraction` of `outer`, used for Peek.
pub fn centered(outer: Rect, fraction: f64) -> Rect {
    let w = (outer.w * fraction).round();
    let h = (outer.h * fraction).round();
    Rect {
        x: outer.x + ((outer.w - w) / 2.0).round(),
        y: outer.y + ((outer.h - h) / 2.0).round(),
        w,
        h,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VP: Rect = Rect {
        x: 10.0,
        y: 20.0,
        w: 1006.0,
        h: 606.0,
    };

    #[test]
    fn single_pane_is_viewport() {
        assert_eq!(split_rects(VP, 1), vec![VP]);
    }

    #[test]
    fn two_panes_side_by_side_with_gap() {
        let r = split_rects(VP, 2);
        assert_eq!(
            r[0],
            Rect {
                x: 10.0,
                y: 20.0,
                w: 500.0,
                h: 606.0
            }
        );
        assert_eq!(
            r[1],
            Rect {
                x: 516.0,
                y: 20.0,
                w: 500.0,
                h: 606.0
            }
        );
    }

    #[test]
    fn three_panes_fill_width() {
        let r = split_rects(
            Rect {
                x: 0.0,
                y: 0.0,
                w: 612.0,
                h: 100.0,
            },
            3,
        );
        assert_eq!(r.len(), 3);
        assert_eq!(r[2].x + r[2].w, 612.0);
    }

    #[test]
    fn four_panes_grid() {
        let r = split_rects(VP, 4);
        assert_eq!(
            r[3],
            Rect {
                x: 516.0,
                y: 326.0,
                w: 500.0,
                h: 300.0
            }
        );
    }

    #[test]
    fn counts_are_clamped_and_tiny_viewports_never_negative() {
        assert_eq!(split_rects(VP, 9).len(), 4);
        assert_eq!(split_rects(VP, 0).len(), 1);
        let tiny = split_rects(
            Rect {
                x: 0.0,
                y: 0.0,
                w: 2.0,
                h: 2.0,
            },
            4,
        );
        assert!(tiny.iter().all(|r| r.w >= 0.0 && r.h >= 0.0));
    }

    #[test]
    fn centered_peek() {
        let r = centered(
            Rect {
                x: 0.0,
                y: 0.0,
                w: 1000.0,
                h: 800.0,
            },
            0.9,
        );
        assert_eq!(
            r,
            Rect {
                x: 50.0,
                y: 40.0,
                w: 900.0,
                h: 720.0
            }
        );
    }
}
