use eframe::egui::{Pos2, Rect, pos2, vec2};

/// The most panes one tab holds. Only a safety net against runaway files and loops;
/// nobody splits a window this far by hand.
pub const MAX_PANES: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Axis {
    Right,
    Below,
}

/// Where a dragged pane lands on a target pane: swap in place, or dock on one side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropZone {
    Center,
    Left,
    Right,
    Top,
    Bottom,
}

/// Picks whether `pointer` inside `rect` means a center swap (middle 50% × 50%) or
/// docking onto the nearest edge strip.
pub fn drop_zone(rect: Rect, pointer: Pos2) -> DropZone {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return DropZone::Center;
    }
    let nx = ((pointer.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
    let ny = ((pointer.y - rect.top()) / rect.height()).clamp(0.0, 1.0);
    const EDGE: f32 = 0.25;
    if (EDGE..=1.0 - EDGE).contains(&nx) && (EDGE..=1.0 - EDGE).contains(&ny) {
        return DropZone::Center;
    }
    let left = nx;
    let right = 1.0 - nx;
    let top = ny;
    let bottom = 1.0 - ny;
    let min = left.min(right).min(top).min(bottom);
    if min == left {
        DropZone::Left
    } else if min == right {
        DropZone::Right
    } else if min == top {
        DropZone::Top
    } else {
        DropZone::Bottom
    }
}

/// Preview rectangle drawn over a target pane while dragging another pane onto it.
pub fn drop_preview_rect(rect: Rect, zone: DropZone) -> Rect {
    match zone {
        DropZone::Center => rect,
        DropZone::Left => Rect::from_min_max(rect.min, pos2(rect.center().x, rect.max.y)),
        DropZone::Right => Rect::from_min_max(pos2(rect.center().x, rect.min.y), rect.max),
        DropZone::Top => Rect::from_min_max(rect.min, pos2(rect.max.x, rect.center().y)),
        DropZone::Bottom => Rect::from_min_max(pos2(rect.min.x, rect.center().y), rect.max),
    }
}

/// Detects when `pointer` is within the outer edge strip of the tab's pane area so a
/// dragged pane can dock as a full-height column or full-width row.
pub fn outer_drop_zone(bounds: Rect, pointer: Pos2) -> Option<DropZone> {
    if bounds.width() <= 0.0 || bounds.height() <= 0.0 || !bounds.contains(pointer) {
        return None;
    }
    const OUTER_MARGIN: f32 = 22.0;
    let left = pointer.x - bounds.left();
    let right = bounds.right() - pointer.x;
    let top = pointer.y - bounds.top();
    let bottom = bounds.bottom() - pointer.y;
    let min = left.min(right).min(top).min(bottom);
    if min > OUTER_MARGIN {
        return None;
    }
    Some(if min == left {
        DropZone::Left
    } else if min == right {
        DropZone::Right
    } else if min == top {
        DropZone::Top
    } else {
        DropZone::Bottom
    })
}

/// Full-height / full-width preview strip along an outer edge of the tab.
pub fn outer_drop_preview_rect(bounds: Rect, zone: DropZone) -> Rect {
    const SHARE: f32 = 0.28;
    match zone {
        DropZone::Left => Rect::from_min_max(
            bounds.min,
            pos2(bounds.left() + bounds.width() * SHARE, bounds.max.y),
        ),
        DropZone::Right => Rect::from_min_max(
            pos2(bounds.right() - bounds.width() * SHARE, bounds.min.y),
            bounds.max,
        ),
        DropZone::Top => Rect::from_min_max(
            bounds.min,
            pos2(bounds.max.x, bounds.top() + bounds.height() * SHARE),
        ),
        DropZone::Bottom => Rect::from_min_max(
            pos2(bounds.min.x, bounds.bottom() - bounds.height() * SHARE),
            bounds.max,
        ),
        DropZone::Center => bounds,
    }
}

/// Stable pane IDs keep the split tree independent of session storage order.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Layout {
    Pane(u64),
    Split {
        axis: Axis,
        ratio: f32,
        first: Box<Layout>,
        second: Box<Layout>,
    },
}

pub struct Divider {
    pub id: u64,
    pub axis: Axis,
    pub rect: Rect,
}

impl Layout {
    /// Splits `focused` and puts `new` after it. A row (or column) of panes that still
    /// has its even sizes stays even with the new pane in it: two columns become three
    /// thirds. Once a divider in that row has been moved, the sizes are the user's, and
    /// only the split pane is halved.
    pub fn split(&mut self, focused: u64, new: u64, axis: Axis) -> bool {
        self.split_side(focused, new, axis, false)
    }

    /// Splits `focused` along `axis`, putting `new` before (`before == true`) or after it.
    fn split_side(&mut self, focused: u64, new: u64, axis: Axis, before: bool) -> bool {
        match self.split_in(focused, new, axis, before) {
            Some(even) => {
                if even == Some(true) {
                    self.even_out(axis);
                }
                true
            }
            None => false,
        }
    }

    /// `None` if `focused` is not in here. Otherwise whether this node is part of the run
    /// of `axis` splits holding the new pane and, if so, whether that run was even before.
    fn split_in(
        &mut self,
        focused: u64,
        new: u64,
        axis: Axis,
        before: bool,
    ) -> Option<Option<bool>> {
        let was_even = self.is_even(axis);
        match self {
            Self::Pane(id) if *id == focused => {
                let (first, second) = if before {
                    (Self::Pane(new), Self::Pane(focused))
                } else {
                    (Self::Pane(focused), Self::Pane(new))
                };
                *self = Self::Split {
                    axis,
                    ratio: 0.5,
                    first: Box::new(first),
                    second: Box::new(second),
                };
                Some(Some(true))
            }
            Self::Pane(_) => None,
            Self::Split {
                axis: own,
                first,
                second,
                ..
            } => {
                let (child, inner) = match first.split_in(focused, new, axis, before) {
                    Some(inner) => (first, inner),
                    None => {
                        let inner = second.split_in(focused, new, axis, before)?;
                        (second, inner)
                    }
                };
                if *own == axis {
                    // Still inside the run: whoever is above decides.
                    Some(inner.map(|_| was_even))
                } else {
                    if inner == Some(true) {
                        child.even_out(axis);
                    }
                    Some(None)
                }
            }
        }
    }

    pub fn contains(&self, id: u64) -> bool {
        match self {
            Self::Pane(pane) => *pane == id,
            Self::Split { first, second, .. } => first.contains(id) || second.contains(id),
        }
    }

    /// Swaps two panes in place while keeping every split axis and ratio intact.
    pub fn swap(&mut self, a: u64, b: u64) -> bool {
        if a == b || !self.contains(a) || !self.contains(b) {
            return false;
        }
        self.swap_ids(a, b);
        true
    }

    fn swap_ids(&mut self, a: u64, b: u64) {
        match self {
            Self::Pane(id) if *id == a => *id = b,
            Self::Pane(id) if *id == b => *id = a,
            Self::Pane(_) => {}
            Self::Split { first, second, .. } => {
                first.swap_ids(a, b);
                second.swap_ids(a, b);
            }
        }
    }

    /// Rearranges `source` onto `target`: Center swaps them in place; an edge removes
    /// `source` from its old position and docks it beside `target` on that side.
    pub fn move_pane(&mut self, source: u64, target: u64, zone: DropZone) -> bool {
        if source == target || !self.contains(source) || !self.contains(target) {
            return false;
        }
        if zone == DropZone::Center {
            return self.swap(source, target);
        }
        let (axis, before) = match zone {
            DropZone::Left => (Axis::Right, true),
            DropZone::Right => (Axis::Right, false),
            DropZone::Top => (Axis::Below, true),
            DropZone::Bottom => (Axis::Below, false),
            DropZone::Center => unreachable!(),
        };
        if self.remove(source).is_none() {
            return false;
        }
        self.split_side(target, source, axis, before)
    }

    /// True if `source` already occupies the full-height/full-width outer edge `zone`.
    pub fn is_outer_edge(&self, source: u64, zone: DropZone) -> bool {
        match (self, zone) {
            (
                Self::Split {
                    axis: Axis::Right,
                    first,
                    ..
                },
                DropZone::Left,
            ) => matches!(first.as_ref(), Self::Pane(id) if *id == source),
            (
                Self::Split {
                    axis: Axis::Right,
                    second,
                    ..
                },
                DropZone::Right,
            ) => matches!(second.as_ref(), Self::Pane(id) if *id == source),
            (
                Self::Split {
                    axis: Axis::Below,
                    first,
                    ..
                },
                DropZone::Top,
            ) => matches!(first.as_ref(), Self::Pane(id) if *id == source),
            (
                Self::Split {
                    axis: Axis::Below,
                    second,
                    ..
                },
                DropZone::Bottom,
            ) => matches!(second.as_ref(), Self::Pane(id) if *id == source),
            _ => false,
        }
    }

    /// Docks `source` as a full-height column (Left/Right) or full-width row (Top/Bottom)
    /// along the outer edge of the entire tab, keeping even runs even.
    pub fn dock_outer(&mut self, source: u64, zone: DropZone) -> bool {
        if zone == DropZone::Center || !self.contains(source) || self.is_outer_edge(source, zone) {
            return false;
        }
        let (axis, before) = match zone {
            DropZone::Left => (Axis::Right, true),
            DropZone::Right => (Axis::Right, false),
            DropZone::Top => (Axis::Below, true),
            DropZone::Bottom => (Axis::Below, false),
            DropZone::Center => unreachable!(),
        };
        if self.remove(source).is_none() {
            return false;
        }
        let was_even = self.is_even(axis);
        let rest = self.clone();
        let (first, second) = if before {
            (Self::Pane(source), rest)
        } else {
            (rest, Self::Pane(source))
        };
        *self = Self::Split {
            axis,
            ratio: 0.5,
            first: Box::new(first),
            second: Box::new(second),
        };
        if was_even {
            self.even_out(axis);
        }
        true
    }

    /// How many panes sit side by side along `axis` in this node.
    fn span(&self, axis: Axis) -> f32 {
        match self {
            Self::Split {
                axis: own,
                first,
                second,
                ..
            } if *own == axis => first.span(axis) + second.span(axis),
            _ => 1.0,
        }
    }

    fn is_even(&self, axis: Axis) -> bool {
        match self {
            Self::Split {
                axis: own,
                ratio,
                first,
                second,
            } if *own == axis => {
                let share = first.span(axis) / (first.span(axis) + second.span(axis));
                (ratio - share).abs() < 0.005 && first.is_even(axis) && second.is_even(axis)
            }
            _ => true,
        }
    }

    fn even_out(&mut self, axis: Axis) {
        if let Self::Split {
            axis: own,
            ratio,
            first,
            second,
        } = self
            && *own == axis
        {
            *ratio = first.span(axis) / (first.span(axis) + second.span(axis));
            first.even_out(axis);
            second.even_out(axis);
        }
    }

    fn first_pane(&self) -> u64 {
        match self {
            Self::Pane(id) => *id,
            Self::Split { first, .. } => first.first_pane(),
        }
    }

    /// Collapse only the removed pane's parent. Its sibling fills that space, and if the
    /// row (or column) the pane sat in still had its even sizes, the panes left in it
    /// share it evenly again: three thirds become two halves. Sizes the user set stay.
    /// The caller removes the whole tab when its last pane closes.
    pub fn remove(&mut self, id: u64) -> Option<u64> {
        let (focus, run) = self.remove_in(id)?;
        if let Some((axis, true)) = run {
            self.even_out(axis);
        }
        Some(focus)
    }

    /// The pane to focus next and, while this node is still part of the run of splits
    /// the pane was removed from, that run's axis and whether it was even before.
    fn remove_in(&mut self, id: u64) -> Option<(u64, Option<(Axis, bool)>)> {
        let Self::Split { axis, .. } = self else {
            return None;
        };
        let own = *axis;
        let was_even = self.is_even(own);
        let Self::Split { first, second, .. } = self else {
            return None;
        };
        let sibling = if matches!(first.as_ref(), Self::Pane(pane) if *pane == id) {
            Some(second.as_ref())
        } else if matches!(second.as_ref(), Self::Pane(pane) if *pane == id) {
            Some(first.as_ref())
        } else {
            None
        };
        if let Some(sibling) = sibling {
            let focus = sibling.first_pane();
            *self = sibling.clone();
            return Some((focus, Some((own, was_even))));
        }
        let (child, (focus, run)) = match first.remove_in(id) {
            Some(found) => (first, found),
            None => {
                let found = second.remove_in(id)?;
                (second, found)
            }
        };
        match run {
            Some((axis, _)) if axis == own => Some((focus, Some((axis, was_even)))),
            Some((axis, true)) => {
                child.even_out(axis);
                Some((focus, None))
            }
            _ => Some((focus, None)),
        }
    }

    pub fn panes(&self, rect: Rect, gap: f32) -> Vec<(u64, Rect)> {
        let mut panes = Vec::with_capacity(4);
        self.place(rect, gap, &mut panes);
        panes
    }

    fn partition(rect: Rect, axis: Axis, ratio: f32, gap: f32) -> (Rect, Rect) {
        let mut a = rect;
        let mut b = rect;
        match axis {
            Axis::Right => {
                let gap = gap.min(rect.width());
                a.max.x = rect.left() + (rect.width() - gap) * ratio;
                b.min.x = a.max.x + gap;
            }
            Axis::Below => {
                let gap = gap.min(rect.height());
                a.max.y = rect.top() + (rect.height() - gap) * ratio;
                b.min.y = a.max.y + gap;
            }
        }
        (a, b)
    }

    fn partition_children(
        rect: Rect,
        axis: Axis,
        ratio: f32,
        gap: f32,
        first: &Self,
        second: &Self,
    ) -> (Rect, Rect) {
        let span = (if axis == Axis::Right {
            rect.width()
        } else {
            rect.height()
        } - gap)
            .max(0.0);
        let min_a = first.minimum(axis, gap);
        let min_b = second.minimum(axis, gap);
        // Constrain the displayed ratio as ancestors or the window shrink, but
        // retain the preferred ratio so expanding the window restores it.
        let ratio = if span >= min_a + min_b {
            ratio.clamp(min_a / span, 1.0 - min_b / span)
        } else {
            ratio
        };
        Self::partition(rect, axis, ratio, gap)
    }

    fn place(&self, rect: Rect, gap: f32, panes: &mut Vec<(u64, Rect)>) {
        match self {
            Self::Pane(id) => panes.push((*id, rect)),
            Self::Split {
                axis,
                ratio,
                first,
                second,
            } => {
                let (a, b) = Self::partition_children(rect, *axis, *ratio, gap, first, second);
                first.place(a, gap, panes);
                second.place(b, gap, panes);
            }
        }
    }

    fn minimum(&self, along: Axis, gap: f32) -> f32 {
        match self {
            Self::Pane(_) => {
                if along == Axis::Right {
                    120.0
                } else {
                    80.0
                }
            }
            Self::Split {
                axis,
                first,
                second,
                ..
            } => {
                let a = first.minimum(along, gap);
                let b = second.minimum(along, gap);
                if *axis == along {
                    a + b + gap
                } else {
                    a.max(b)
                }
            }
        }
    }

    fn set_extent(&mut self, rect: Rect, gap: f32, extent: f32) {
        let Self::Split {
            axis,
            ratio,
            first,
            second,
        } = self
        else {
            return;
        };
        let span = (if *axis == Axis::Right {
            rect.width()
        } else {
            rect.height()
        } - gap)
            .max(0.0);
        if span <= 0.0 || !extent.is_finite() {
            return;
        }
        let min_a = first.minimum(*axis, gap);
        let min_b = second.minimum(*axis, gap);
        // When the window itself is too small, share the space proportionally.
        let scale = (span / (min_a + min_b)).min(1.0);
        *ratio = extent.clamp(min_a * scale, (span - min_b * scale).max(min_a * scale)) / span;
    }

    /// Grow the focused leaf at its immediate split, preserving unrelated splits.
    pub fn resize_focused(&mut self, focused: u64, delta: f32, rect: Rect, gap: f32) -> bool {
        let Self::Split {
            axis,
            ratio,
            first,
            second,
        } = self
        else {
            return false;
        };
        let (a, b) = Self::partition_children(rect, *axis, *ratio, gap, first, second);
        let extent = if *axis == Axis::Right {
            a.width()
        } else {
            a.height()
        };
        let change = if matches!(first.as_ref(), Self::Pane(id) if *id == focused) {
            Some(delta)
        } else if matches!(second.as_ref(), Self::Pane(id) if *id == focused) {
            Some(-delta)
        } else {
            None
        };
        if let Some(change) = change {
            self.set_extent(rect, gap, extent + change);
            true
        } else {
            first.resize_focused(focused, delta, a, gap)
                || second.resize_focused(focused, delta, b, gap)
        }
    }

    pub fn dividers(&self, rect: Rect, gap: f32) -> Vec<Divider> {
        let mut output = Vec::new();
        self.collect_dividers(1, rect, gap, &mut output);
        output
    }
    fn collect_dividers(&self, id: u64, rect: Rect, gap: f32, output: &mut Vec<Divider>) {
        if let Self::Split {
            axis,
            ratio,
            first,
            second,
        } = self
        {
            let (a, b) = Self::partition_children(rect, *axis, *ratio, gap, first, second);
            let divider = match axis {
                Axis::Right => {
                    Rect::from_min_max(pos2(a.right(), rect.top()), pos2(b.left(), rect.bottom()))
                }
                Axis::Below => {
                    Rect::from_min_max(pos2(rect.left(), a.bottom()), pos2(rect.right(), b.top()))
                }
            };
            output.push(Divider {
                id,
                axis: *axis,
                rect: divider,
            });
            first.collect_dividers(id * 2, a, gap, output);
            second.collect_dividers(id * 2 + 1, b, gap, output);
        }
    }
    pub fn move_divider(&mut self, target: u64, position: f32, rect: Rect, gap: f32) -> bool {
        self.move_divider_at(1, target, position, rect, gap)
    }
    fn move_divider_at(
        &mut self,
        id: u64,
        target: u64,
        position: f32,
        rect: Rect,
        gap: f32,
    ) -> bool {
        let Self::Split {
            axis,
            ratio,
            first,
            second,
        } = self
        else {
            return false;
        };
        if id == target {
            let origin = if *axis == Axis::Right {
                rect.left()
            } else {
                rect.top()
            };
            self.set_extent(rect, gap, position - origin - gap / 2.0);
            true
        } else {
            let (a, b) = Self::partition_children(rect, *axis, *ratio, gap, first, second);
            first.move_divider_at(id * 2, target, position, a, gap)
                || second.move_divider_at(id * 2 + 1, target, position, b, gap)
        }
    }

    pub fn neighbor(&self, focused: u64, direction: Direction) -> Option<u64> {
        // Relative rectangles preserve adjacency regardless of window size.
        let panes = self.panes(Rect::from_min_size(pos2(0.0, 0.0), vec2(1.0, 1.0)), 0.0);
        let source = panes.iter().find(|(id, _)| *id == focused)?.1;
        panes
            .iter()
            .filter_map(|(id, target)| {
                if *id == focused {
                    return None;
                }
                let (distance, overlap, offset) = match direction {
                    Direction::Left => (
                        source.left() - target.right(),
                        source.bottom().min(target.bottom()) - source.top().max(target.top()),
                        (source.center().y - target.center().y).abs(),
                    ),
                    Direction::Right => (
                        target.left() - source.right(),
                        source.bottom().min(target.bottom()) - source.top().max(target.top()),
                        (source.center().y - target.center().y).abs(),
                    ),
                    Direction::Up => (
                        source.top() - target.bottom(),
                        source.right().min(target.right()) - source.left().max(target.left()),
                        (source.center().x - target.center().x).abs(),
                    ),
                    Direction::Down => (
                        target.top() - source.bottom(),
                        source.right().min(target.right()) - source.left().max(target.left()),
                        (source.center().x - target.center().x).abs(),
                    ),
                };
                (distance >= 0.0 && overlap > 0.0).then_some((*id, distance, offset))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1).then(a.2.total_cmp(&b.2)))
            .map(|(id, _, _)| id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
        Rect::from_min_size(pos2(x, y), vec2(width, height))
    }

    fn right_then_below() -> Layout {
        let mut layout = Layout::Pane(1);
        assert!(layout.split(1, 2, Axis::Right));
        assert!(layout.split(2, 3, Axis::Below));
        layout
    }

    #[test]
    fn resizing_focused_pane_is_a_fixed_step_and_local_to_its_split() {
        let mut layout = right_then_below();
        let bounds = rect(0.0, 0.0, 1000.0, 800.0);
        assert!(layout.resize_focused(3, 40.0, bounds, 0.0));
        assert_eq!(
            layout.panes(bounds, 0.0),
            vec![
                (1, rect(0.0, 0.0, 500.0, 800.0)),
                (2, rect(500.0, 0.0, 500.0, 360.0)),
                (3, rect(500.0, 360.0, 500.0, 440.0)),
            ]
        );
        layout.resize_focused(3, -40.0, bounds, 0.0);
        assert_eq!(layout, right_then_below());
        layout.resize_focused(1, 40.0, bounds, 0.0);
        assert_eq!(layout.panes(bounds, 0.0)[0].1.width(), 540.0);
        assert_eq!(layout.neighbor(3, Direction::Left), Some(1));
    }

    #[test]
    fn resizing_clamps_both_sides_and_preserves_nested_minimums() {
        let mut layout = Layout::Pane(1);
        layout.split(1, 2, Axis::Right);
        layout.split(2, 3, Axis::Right);
        let bounds = rect(10.0, 20.0, 1000.0, 600.0);
        layout.resize_focused(2, -100.0, bounds, 1.0);
        layout.resize_focused(1, 10000.0, bounds, 1.0);
        let panes = layout.panes(bounds, 1.0);
        assert_eq!(panes[0].1.width(), 758.0);
        assert!((panes[1].1.width() - 120.0).abs() < 0.001);
        assert!((panes[2].1.width() - 120.0).abs() < 0.001);
        layout.resize_focused(1, -10000.0, bounds, 1.0);
        assert!((layout.panes(bounds, 1.0)[0].1.width() - 120.0).abs() < 0.001);
        assert!(!layout.resize_focused(999, 40.0, bounds, 1.0));
        assert!(!Layout::Pane(1).resize_focused(1, 40.0, bounds, 1.0));
    }

    #[test]
    fn dragged_divider_uses_absolute_position_and_retains_ratio_on_window_resize() {
        let mut layout = right_then_below();
        let bounds = rect(0.0, 0.0, 1000.0, 800.0);
        let dividers = layout.dividers(bounds, 0.0);
        assert_eq!(dividers.len(), 2);
        assert!(layout.move_divider(dividers[1].id, 300.0, bounds, 0.0));
        assert_eq!(layout.panes(bounds, 0.0)[1].1.height(), 300.0);
        assert_eq!(
            layout.panes(rect(0.0, 0.0, 2000.0, 1600.0), 0.0)[1]
                .1
                .height(),
            600.0
        );
        assert_eq!(layout.remove(1), Some(2));
        assert_eq!(layout.panes(bounds, 0.0)[0].1.height(), 300.0);
    }

    #[test]
    fn a_third_column_makes_three_thirds_unless_a_divider_was_moved() {
        let bounds = rect(0.0, 0.0, 900.0, 600.0);
        let widths = |layout: &Layout| -> Vec<f32> {
            layout
                .panes(bounds, 0.0)
                .iter()
                .map(|(_, r)| r.width().round())
                .collect()
        };
        for target in [1, 2] {
            let mut layout = Layout::Pane(1);
            layout.split(1, 2, Axis::Right);
            layout.split(target, 3, Axis::Right);
            assert_eq!(widths(&layout), [300.0, 300.0, 300.0]);
            layout.split(3, 4, Axis::Right);
            assert_eq!(widths(&layout), [225.0, 225.0, 225.0, 225.0]);
        }
        // A column split into rows still counts as one column.
        let mut layout = right_then_below();
        layout.split(3, 4, Axis::Right);
        assert_eq!(widths(&layout), [450.0, 450.0, 225.0, 225.0]);
        layout.split(1, 5, Axis::Right);
        assert_eq!(widths(&layout), [300.0, 300.0, 300.0, 150.0, 150.0]);
        // A moved divider keeps its place: only the split pane is halved.
        let mut layout = Layout::Pane(1);
        layout.split(1, 2, Axis::Right);
        let divider = layout.dividers(bounds, 0.0)[0].id;
        layout.move_divider(divider, 600.0, bounds, 0.0);
        layout.split(2, 3, Axis::Right);
        assert_eq!(widths(&layout), [600.0, 150.0, 150.0]);
    }

    #[test]
    fn closing_a_column_evens_out_the_rest_unless_a_divider_was_moved() {
        let bounds = rect(0.0, 0.0, 900.0, 600.0);
        let widths = |layout: &Layout| -> Vec<f32> {
            layout
                .panes(bounds, 0.0)
                .iter()
                .map(|(_, r)| r.width().round())
                .collect()
        };
        let thirds = || {
            let mut layout = Layout::Pane(1);
            layout.split(1, 2, Axis::Right);
            layout.split(2, 3, Axis::Right);
            layout
        };
        for closed in [1, 2, 3] {
            let mut layout = thirds();
            assert!(layout.remove(closed).is_some());
            assert_eq!(widths(&layout), [450.0, 450.0]);
        }
        // Rows inside a column are left alone, and the columns still even out.
        let mut layout = thirds();
        layout.split(3, 4, Axis::Below);
        layout.remove(1);
        assert_eq!(widths(&layout), [450.0, 450.0, 450.0]);
        // A moved divider keeps its place.
        let mut layout = thirds();
        let divider = layout.dividers(bounds, 0.0)[0].id;
        layout.move_divider(divider, 500.0, bounds, 0.0);
        layout.remove(3);
        assert_eq!(widths(&layout), [500.0, 400.0]);
    }

    #[test]
    fn splitting_right_pane_below_preserves_full_height_left_pane() {
        let layout = right_then_below();
        assert_eq!(
            layout.panes(rect(0.0, 0.0, 1000.0, 800.0), 0.0),
            vec![
                (1, rect(0.0, 0.0, 500.0, 800.0)),
                (2, rect(500.0, 0.0, 500.0, 400.0)),
                (3, rect(500.0, 400.0, 500.0, 400.0)),
            ]
        );
    }

    #[test]
    fn splitting_earlier_pane_does_not_follow_insertion_order() {
        let mut layout = right_then_below();
        assert!(layout.split(1, 4, Axis::Below));
        assert_eq!(
            layout.panes(rect(0.0, 0.0, 1000.0, 800.0), 0.0),
            vec![
                (1, rect(0.0, 0.0, 500.0, 400.0)),
                (4, rect(0.0, 400.0, 500.0, 400.0)),
                (2, rect(500.0, 0.0, 500.0, 400.0)),
                (3, rect(500.0, 400.0, 500.0, 400.0)),
            ]
        );
        assert_eq!(layout.neighbor(4, Direction::Right), Some(3));
        assert_eq!(layout.neighbor(3, Direction::Left), Some(4));
        assert_eq!(layout.neighbor(4, Direction::Up), Some(1));
        assert_eq!(layout.neighbor(2, Direction::Down), Some(3));
    }

    #[test]
    fn reverse_split_order_and_resizing_keep_local_proportions() {
        let mut layout = Layout::Pane(1);
        layout.split(1, 2, Axis::Below);
        layout.split(2, 3, Axis::Right);
        for (width, height) in [(800.0, 600.0), (1200.0, 900.0)] {
            assert_eq!(
                layout.panes(rect(10.0, 20.0, width, height), 2.0),
                vec![
                    (1, rect(10.0, 20.0, width, height / 2.0 - 1.0)),
                    (
                        2,
                        rect(
                            10.0,
                            21.0 + height / 2.0,
                            width / 2.0 - 1.0,
                            height / 2.0 - 1.0
                        )
                    ),
                    (
                        3,
                        rect(
                            11.0 + width / 2.0,
                            21.0 + height / 2.0,
                            width / 2.0 - 1.0,
                            height / 2.0 - 1.0
                        )
                    ),
                ]
            );
        }
    }

    #[test]
    fn navigation_uses_neighbors_and_stops_at_edges() {
        let layout = right_then_below();
        assert_eq!(layout.neighbor(1, Direction::Right), Some(2));
        assert_eq!(layout.neighbor(2, Direction::Down), Some(3));
        assert_eq!(layout.neighbor(3, Direction::Up), Some(2));
        assert_eq!(layout.neighbor(2, Direction::Left), Some(1));
        assert_eq!(layout.neighbor(3, Direction::Left), Some(1));
        for (id, direction) in [
            (1, Direction::Left),
            (1, Direction::Up),
            (1, Direction::Down),
            (2, Direction::Up),
            (2, Direction::Right),
            (3, Direction::Down),
            (3, Direction::Right),
        ] {
            assert_eq!(layout.neighbor(id, direction), None);
        }
        assert_eq!(layout.neighbor(99, Direction::Right), None);
        assert_eq!(Layout::Pane(1).neighbor(1, Direction::Right), None);
    }

    #[test]
    fn closing_nested_pane_expands_its_sibling_only() {
        for (closed, remaining) in [(2, 3), (3, 2)] {
            let mut layout = right_then_below();
            assert_eq!(layout.remove(closed), Some(remaining));
            assert_eq!(
                layout.panes(rect(0.0, 0.0, 1000.0, 800.0), 0.0),
                vec![
                    (1, rect(0.0, 0.0, 500.0, 800.0)),
                    (remaining, rect(500.0, 0.0, 500.0, 800.0)),
                ]
            );
            assert_eq!(layout.remove(1), Some(remaining));
            assert_eq!(layout, Layout::Pane(remaining));
        }
    }

    #[test]
    fn closing_outer_sibling_preserves_nested_subtree() {
        let mut layout = right_then_below();
        assert_eq!(layout.remove(1), Some(2));
        assert_eq!(
            layout.panes(rect(0.0, 0.0, 1000.0, 800.0), 0.0),
            vec![
                (2, rect(0.0, 0.0, 1000.0, 400.0)),
                (3, rect(0.0, 400.0, 1000.0, 400.0)),
            ]
        );
        assert!(layout.split(3, 4, Axis::Right));
        let before = layout.clone();
        assert!(!layout.split(99, 5, Axis::Below));
        assert_eq!(layout.remove(99), None);
        assert_eq!(layout, before);
        assert_eq!(layout.neighbor(4, Direction::Up), Some(2));
    }

    #[test]
    fn swapping_panes_keeps_layout_and_ratios() {
        let mut layout = right_then_below();
        assert!(layout.move_pane(3, 1, DropZone::Center));
        let placed = layout.panes(rect(0.0, 0.0, 1000.0, 800.0), 0.0);
        assert_eq!(
            placed,
            vec![
                (3, rect(0.0, 0.0, 500.0, 800.0)),
                (2, rect(500.0, 0.0, 500.0, 400.0)),
                (1, rect(500.0, 400.0, 500.0, 400.0)),
            ]
        );
        assert!(!layout.move_pane(1, 1, DropZone::Center));
        assert!(!layout.move_pane(1, 99, DropZone::Center));
    }

    #[test]
    fn moving_pane_to_edge_docks_and_evens_runs() {
        // Three even columns: [1 | 2 | 3]. Move 3 to the left of 1 -> [3 | 1 | 2], still even.
        let mut layout = Layout::Pane(1);
        assert!(layout.split(1, 2, Axis::Right));
        assert!(layout.split(2, 3, Axis::Right));
        assert!(layout.move_pane(3, 1, DropZone::Left));
        let placed = layout.panes(rect(0.0, 0.0, 900.0, 600.0), 0.0);
        assert_eq!(
            placed.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            vec![3, 1, 2]
        );
        for (_, r) in &placed {
            assert!((r.width() - 300.0).abs() < 1.0, "width={}", r.width());
        }
        // Move 2 below 1 -> left column is 3 (450px), right column has 1 over 2 (450px).
        assert!(layout.move_pane(2, 1, DropZone::Bottom));
        let placed = layout.panes(rect(0.0, 0.0, 900.0, 600.0), 0.0);
        assert_eq!(
            placed,
            vec![
                (3, rect(0.0, 0.0, 450.0, 600.0)),
                (1, rect(450.0, 0.0, 450.0, 300.0)),
                (2, rect(450.0, 300.0, 450.0, 300.0)),
            ]
        );
    }

    #[test]
    fn drop_zones_pick_center_and_edges() {
        let r = rect(0.0, 0.0, 400.0, 200.0);
        assert_eq!(drop_zone(r, pos2(200.0, 100.0)), DropZone::Center);
        assert_eq!(drop_zone(r, pos2(20.0, 100.0)), DropZone::Left);
        assert_eq!(drop_zone(r, pos2(380.0, 100.0)), DropZone::Right);
        assert_eq!(drop_zone(r, pos2(200.0, 20.0)), DropZone::Top);
        assert_eq!(drop_zone(r, pos2(200.0, 180.0)), DropZone::Bottom);
    }

    #[test]
    fn docking_to_outer_right_edge_makes_full_height_rightmost_column() {
        // [ 1 | (2 / 3 / 4) ] -> dock 4 to outer right -> [ 1 | (2 / 3) | 4 ] (3 even cols).
        let mut layout = right_then_below();
        assert!(layout.split(3, 4, Axis::Below));
        assert!(layout.dock_outer(4, DropZone::Right));
        let placed = layout.panes(rect(0.0, 0.0, 900.0, 600.0), 0.0);
        let (_, r4) = placed.iter().find(|(id, _)| *id == 4).unwrap();
        assert!((r4.left() - 600.0).abs() < 1.0);
        assert!((r4.width() - 300.0).abs() < 1.0);
        assert!((r4.height() - 600.0).abs() < 1.0);
        // Already the full-height rightmost column -> docking Right again is a no-op.
        assert!(!layout.dock_outer(4, DropZone::Right));
        // Outer zone detection triggers near edges and returns None in the interior.
        let bounds = rect(0.0, 0.0, 900.0, 600.0);
        assert_eq!(
            outer_drop_zone(bounds, pos2(890.0, 300.0)),
            Some(DropZone::Right)
        );
        assert_eq!(
            outer_drop_zone(bounds, pos2(10.0, 300.0)),
            Some(DropZone::Left)
        );
        assert_eq!(
            outer_drop_zone(bounds, pos2(450.0, 10.0)),
            Some(DropZone::Top)
        );
        assert_eq!(
            outer_drop_zone(bounds, pos2(450.0, 590.0)),
            Some(DropZone::Bottom)
        );
        assert_eq!(outer_drop_zone(bounds, pos2(450.0, 300.0)), None);
    }
}
