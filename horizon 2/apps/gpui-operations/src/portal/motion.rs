use std::{cell::Cell, rc::Rc};

use gpui::Pixels;
use web_time::Instant;

pub(super) fn mix(from: f32, to: f32, progress: f32) -> f32 {
    from + (to - from) * progress
}

#[derive(Clone, Copy)]
pub(super) struct Slide {
    from: f32,
    pub(super) open: bool,
    started: Instant,
}

impl Slide {
    pub(super) fn new(from: f32, open: bool, started: Instant) -> Self {
        Self {
            from,
            open,
            started,
        }
    }

    pub(super) fn settled(open: bool, now: Instant) -> Self {
        Self::new(f32::from(open), open, now)
    }

    pub(super) fn sample(self, now: Instant) -> (f32, bool) {
        let to = f32::from(self.open);
        let duration = if self.open { 0.26 } else { 0.22 };
        let t = now.duration_since(self.started).as_secs_f32() / duration;
        if self.from == to || t >= 1. {
            (to, false)
        } else {
            // Ease both ends, including when a second click reverses the slide.
            (mix(self.from, to, t * t * (3. - 2. * t)), true)
        }
    }
}

pub(super) struct CardSlide {
    pub(super) slide: Slide,
    pub(super) natural_height: Rc<Cell<Option<Pixels>>>,
}

impl CardSlide {
    pub(super) fn new(slide: Slide) -> Self {
        Self {
            slide,
            natural_height: Rc::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn slide_reverses_from_its_current_position() {
        let start = Instant::now();
        let open = Slide::new(0., true, start);
        assert_eq!(open.sample(start), (0., true));
        let reverse = start + Duration::from_millis(120);
        let (visible, moving) = open.sample(reverse);
        assert!(moving && visible > 0. && visible < 1.);
        let close = Slide::new(visible, false, reverse);
        assert_eq!(close.sample(reverse), (visible, true));
        assert_eq!(close.sample(reverse + Duration::from_secs(1)), (0., false));
        assert_eq!(open.sample(start + Duration::from_secs(1)), (1., false));
    }
}
