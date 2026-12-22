//! Animation engine: easing curves and interruptible tweens.
//!
//! The host drives tweens with a 16 ms timer only while an animation runs, so
//! an idle shell does no frame work.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Easing {
    Linear,
    EaseInCubic,
    EaseOutCubic,
    EaseInOutCubic,
    /// Overshoots slightly before it settles on the end value.
    EaseOutBack,
}

/// Map an eased value t in 0.0..=1.0.
pub fn ease(easing: Easing, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    match easing {
        Easing::Linear => t,
        Easing::EaseInCubic => t * t * t,
        Easing::EaseOutCubic => {
            let u = 1.0 - t;
            1.0 - u * u * u
        }
        Easing::EaseInOutCubic => {
            if t < 0.5 {
                4.0 * t * t * t
            } else {
                let u = -2.0 * t + 2.0;
                1.0 - (u * u * u) / 2.0
            }
        }
        Easing::EaseOutBack => {
            const C1: f32 = 1.70158;
            const C3: f32 = C1 + 1.0;
            let u = t - 1.0;
            1.0 + C3 * u * u * u + C1 * u * u
        }
    }
}

/// A float value that moves from `from` to `to` over `duration` seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tween {
    from: f32,
    to: f32,
    elapsed: f32,
    delay: f32,
    duration: f32,
    easing: Easing,
    running: bool,
}

impl Tween {
    pub fn new(from: f32, to: f32, duration_secs: f32, easing: Easing) -> Self {
        Self {
            from,
            to,
            elapsed: 0.0,
            delay: 0.0,
            duration: duration_secs.max(0.0),
            easing,
            running: true,
        }
    }

    /// Wait `delay_secs` before the tween starts moving.
    pub fn with_delay(mut self, delay_secs: f32) -> Self {
        self.delay = delay_secs.max(0.0);
        self
    }

    /// Advance by `dt` seconds and return the current value.
    pub fn tick(&mut self, dt: f32) -> f32 {
        if !self.running {
            return self.value();
        }
        let dt = dt.max(0.0);
        if self.delay > 0.0 {
            self.delay -= dt;
            return self.value();
        }
        if self.duration <= 0.0 {
            self.elapsed = 0.0;
            self.running = false;
            return self.to;
        }
        self.elapsed += dt;
        if self.elapsed >= self.duration {
            self.elapsed = self.duration;
            self.running = false;
            return self.to;
        }
        self.value()
    }

    /// Current value without advancing.
    pub fn value(&self) -> f32 {
        if !self.running && self.elapsed >= self.duration {
            return self.to;
        }
        if self.duration <= 0.0 {
            return self.to;
        }
        let t = (self.elapsed / self.duration).clamp(0.0, 1.0);
        self.from + (self.to - self.from) * ease(self.easing, t)
    }

    /// Raw linear progress in 0.0..=1.0 (no easing).
    pub fn progress(&self) -> f32 {
        if self.duration <= 0.0 {
            return 1.0;
        }
        (self.elapsed / self.duration).clamp(0.0, 1.0)
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    /// Jump to the end value.
    pub fn finish(&mut self) {
        self.elapsed = self.duration;
        self.delay = 0.0;
        self.running = false;
    }

    /// Change the target. Starts again from the current value, so an
    /// interrupted animation never jumps.
    pub fn retarget(&mut self, new_to: f32) {
        let current = self.value();
        self.from = current;
        self.to = new_to;
        self.elapsed = 0.0;
        self.running = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easing_endpoints() {
        for easing in [
            Easing::Linear,
            Easing::EaseInCubic,
            Easing::EaseOutCubic,
            Easing::EaseInOutCubic,
            Easing::EaseOutBack,
        ] {
            assert!(ease(easing, 0.0).abs() < 1e-4);
            assert!((ease(easing, 1.0) - 1.0).abs() < 1e-4);
        }
    }

    #[test]
    fn cubic_curves_are_monotonic() {
        for easing in [Easing::EaseInCubic, Easing::EaseOutCubic, Easing::EaseInOutCubic] {
            let mut previous = -1.0;
            for i in 0..=100 {
                let v = ease(easing, i as f32 / 100.0);
                assert!(v >= previous - 1e-6);
                previous = v;
            }
        }
    }

    #[test]
    fn linear_tween_reaches_target_at_duration() {
        let mut tween = Tween::new(0.0, 100.0, 0.5, Easing::Linear);
        assert_eq!(tween.value(), 0.0);
        let mid = tween.tick(0.25);
        assert!((mid - 50.0).abs() < 0.01);
        assert!(tween.is_running());
        let end = tween.tick(0.30);
        assert_eq!(end, 100.0);
        assert!(!tween.is_running());
    }

    #[test]
    fn delay_holds_start_value() {
        let mut tween = Tween::new(0.0, 10.0, 1.0, Easing::Linear).with_delay(0.5);
        assert_eq!(tween.tick(0.25), 0.0);
        assert_eq!(tween.tick(0.25), 0.0);
        let v = tween.tick(0.5);
        assert!((v - 5.0).abs() < 0.01);
    }

    #[test]
    fn retarget_continues_from_current_value() {
        let mut tween = Tween::new(0.0, 100.0, 1.0, Easing::Linear);
        tween.tick(0.5);
        assert!((tween.value() - 50.0).abs() < 0.01);
        tween.retarget(0.0);
        assert!((tween.value() - 50.0).abs() < 0.01);
        let end = tween.tick(1.0);
        assert_eq!(end, 0.0);
        assert!(!tween.is_running());
    }

    #[test]
    fn finish_jumps_to_target() {
        let mut tween = Tween::new(0.0, 1.0, 1.0, Easing::EaseOutCubic);
        tween.finish();
        assert_eq!(tween.value(), 1.0);
        assert!(!tween.is_running());
    }

    #[test]
    fn zero_duration_is_done_at_once() {
        let mut tween = Tween::new(2.0, 5.0, 0.0, Easing::Linear);
        assert_eq!(tween.tick(0.016), 5.0);
        assert!(!tween.is_running());
    }
}
