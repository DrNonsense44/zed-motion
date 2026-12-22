#[cfg(test)]
use std::time::Instant;
#[cfg(not(test))]
use web_time::Instant;

#[derive(Clone, Copy)]
pub(super) struct Segment {
    pub(super) start: Instant,
    pub(super) from: f32,
    pub(super) target: f32,
    pub(super) seconds: f32,
}

pub(super) fn spring(t: f32) -> f32 {
    if t >= 1. {
        return 1.;
    }
    if t <= 0. {
        return 0.;
    }
    let phase = 8.5 * t;
    1. - (-5.85 * t).exp() * (phase.cos() + (5.85 / 8.5) * phase.sin())
}

impl Segment {
    pub(super) fn sample(self, now: Instant) -> f32 {
        let t = (now.duration_since(self.start).as_secs_f32() / self.seconds).min(1.);
        if t >= 1. {
            return self.target;
        }
        let fraction = if self.target > self.from {
            spring(t)
        } else {
            1. - (1. - t).powi(3)
        };
        self.from + (self.target - self.from) * fraction
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn kinetic_peak_is_bounded_and_settles() {
        let peak = (0..=100)
            .map(|i| spring(i as f32 / 100.))
            .fold(0.0_f32, f32::max);
        assert!((1.08..1.13).contains(&peak));
        assert_eq!(spring(0.), 0.);
        assert_eq!(spring(1.), 1.);
    }

    #[test]
    fn reverses_continuously_and_stops() {
        let start = Instant::now();
        let opening = Segment {
            start,
            from: 0.,
            target: 1.,
            seconds: 0.2,
        };
        let middle = start + Duration::from_millis(100);
        let closing = Segment {
            start: middle,
            from: opening.sample(middle),
            target: 0.,
            seconds: 0.16,
        };
        assert_eq!(opening.sample(start), 0.);
        assert!(opening.sample(middle) > 1.);
        assert_eq!(closing.sample(middle), opening.sample(middle));
        assert!(closing.sample(middle + Duration::from_millis(60)) < closing.from);
        assert_eq!(closing.sample(middle + Duration::from_secs(2)), 0.);
        assert_eq!(opening.sample(middle + Duration::from_secs(2)), 1.);
    }
}
