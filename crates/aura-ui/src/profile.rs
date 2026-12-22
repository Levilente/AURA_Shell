//! Performance profiles and their effect budgets (docs/PERFORMANCE_BUDGET.md).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PerformanceProfile {
    High,
    Balanced,
    BatterySaver,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EffectBudget {
    /// Backdrop blur taps per glass pixel. 1 means no blur (single sample).
    pub blur_taps: u32,
    /// Maximum glass layers on screen at one time.
    pub max_blur_layers: u8,
    /// Dynamic (animated) shadows allowed.
    pub dynamic_shadows: bool,
    /// Multiplier for shadow strength.
    pub shadow_scale: f32,
    /// Multiplier for animation duration. Lower is faster and uses fewer frames.
    pub animation_scale: f32,
    /// Target frames per second for animated content.
    pub target_fps: u32,
}

impl PerformanceProfile {
    /// Automatic selection default: Balanced.
    pub const DEFAULT: PerformanceProfile = PerformanceProfile::Balanced;

    pub fn name(self) -> &'static str {
        match self {
            PerformanceProfile::High => "high",
            PerformanceProfile::Balanced => "balanced",
            PerformanceProfile::BatterySaver => "battery_saver",
        }
    }

    pub fn budget(self) -> EffectBudget {
        match self {
            PerformanceProfile::High => EffectBudget {
                blur_taps: 16,
                max_blur_layers: 3,
                dynamic_shadows: true,
                shadow_scale: 1.0,
                animation_scale: 1.0,
                target_fps: 60,
            },
            PerformanceProfile::Balanced => EffectBudget {
                blur_taps: 8,
                max_blur_layers: 2,
                dynamic_shadows: true,
                shadow_scale: 0.75,
                animation_scale: 1.0,
                target_fps: 60,
            },
            PerformanceProfile::BatterySaver => EffectBudget {
                blur_taps: 1,
                max_blur_layers: 1,
                dynamic_shadows: false,
                shadow_scale: 0.0,
                animation_scale: 0.5,
                target_fps: 30,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn high_has_more_quality_than_balanced() {
        let high = PerformanceProfile::High.budget();
        let balanced = PerformanceProfile::Balanced.budget();
        assert!(high.blur_taps > balanced.blur_taps);
        assert!(high.max_blur_layers >= balanced.max_blur_layers);
        assert!(high.shadow_scale >= balanced.shadow_scale);
    }

    #[test]
    fn battery_saver_drops_blur_and_shadows() {
        let saver = PerformanceProfile::BatterySaver.budget();
        assert_eq!(saver.blur_taps, 1);
        assert_eq!(saver.max_blur_layers, 1);
        assert!(!saver.dynamic_shadows);
        assert_eq!(saver.shadow_scale, 0.0);
        assert!(saver.animation_scale < 1.0);
        assert!(saver.target_fps <= 30);
    }

    #[test]
    fn default_profile_is_balanced() {
        assert_eq!(PerformanceProfile::DEFAULT, PerformanceProfile::Balanced);
    }
}
