//! How fast the UI animates: the desktop's animation speed (KDE's
//! `AnimationDurationFactor`, 0 when the user turned animations off).

use std::path::PathBuf;

/// Multiplier for every UI animation; 1 unless the desktop says otherwise.
pub fn animation_scale() -> f64 {
    kdeglobals().and_then(|path| std::fs::read_to_string(path).ok()).map_or(1.0, |text| scale_in(&text))
}

fn kdeglobals() -> Option<PathBuf> {
    let config = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|dir| dir.is_absolute());
    let config = config.or_else(|| directories::BaseDirs::new().map(|dirs| dirs.config_dir().to_owned()))?;
    Some(config.join("kdeglobals"))
}

/// The factor in the `[KDE]` group of a kdeglobals file.
fn scale_in(kdeglobals: &str) -> f64 {
    let mut in_kde = false;
    for line in kdeglobals.lines().map(str::trim) {
        if line.starts_with('[') {
            in_kde = line == "[KDE]";
        } else if in_kde
            && let Some((key, value)) = line.split_once('=')
            && key.trim() == "AnimationDurationFactor"
        {
            return value.trim().parse::<f64>().ok().filter(|f| f.is_finite() && *f >= 0.0).map_or(1.0, |f| f.min(4.0));
        }
    }
    1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_kde_factor_scales_animations() {
        assert_eq!(
            scale_in("[General]\nAnimationDurationFactor=3\n[KDE]\nwidgetStyle=Breeze\nAnimationDurationFactor=0.5\n"),
            0.5
        );
        assert_eq!(scale_in("[KDE]\nAnimationDurationFactor=0\n"), 0.0);
    }

    #[test]
    fn missing_or_odd_factors_keep_the_normal_speed() {
        assert_eq!(scale_in(""), 1.0);
        assert_eq!(scale_in("[General]\nAnimationDurationFactor=0\n"), 1.0);
        assert_eq!(scale_in("[KDE]\nAnimationDurationFactor=-2\n"), 1.0);
        assert_eq!(scale_in("[KDE]\nAnimationDurationFactor=fast\n"), 1.0);
        assert_eq!(scale_in("[KDE]\nAnimationDurationFactor=100\n"), 4.0);
    }
}
