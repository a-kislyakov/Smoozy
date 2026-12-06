//! `Desktop app and delivery` P11 and P11b: fit and centre in the monitor's work area.
#[derive(Debug, PartialEq)]
pub struct Fit {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub min_width: f64,
    pub min_height: f64,
}

/// Physical work area and monitor scale in, logical client rectangle out.
/// The 16-point side margin and 48-point vertical allowance also leave room
/// for native decorations. A tiny screen lowers the minimum with the size.
pub fn in_work_area(x: i32, y: i32, width: u32, height: u32, scale: f64) -> Fit {
    let scale = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    let w = f64::from(width) / scale;
    let h = f64::from(height) / scale;
    let width = 1180.0_f64.min((w - 32.0).max(1.0));
    let height = 760.0_f64.min((h - 48.0).max(1.0));
    Fit {
        x: f64::from(x) / scale + (w - width) / 2.0,
        y: f64::from(y) / scale + (h - height) / 2.0,
        width,
        height,
        // Desktop app and delivery P11b, as changed 2026-12-06 (the smaller
        // window): 740 reaches the fourth narrowing step, the rail of icons.
        min_width: 740.0_f64.min(width),
        min_height: 560.0_f64.min(height),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_smaller_window_reaches_the_rail_of_icons() {
        let fit = in_work_area(0, 0, 1920, 1080, 1.0);
        assert_eq!(fit.min_width, 740.0);
        assert!(fit.min_width < 780.0, "the fourth narrowing step cannot be reached");
        assert_eq!(fit.min_height, 560.0);
    }
    #[test]
    fn windows_repairs_fit_a_scaled_laptop_above_its_taskbar() {
        let fit = in_work_area(0, 0, 1920, 1000, 1.5);
        assert_eq!(fit.width, 1180.0);
        assert!(fit.height < 620.0);
        assert!(fit.y >= 0.0 && fit.y + fit.height <= 1000.0 / 1.5);
    }
    #[test]
    fn windows_repairs_lower_the_minimum_and_keep_negative_origins() {
        let fit = in_work_area(-500, 100, 350, 480, 1.0);
        assert!(fit.min_width <= fit.width && fit.min_height <= fit.height);
        assert!(fit.x >= -500.0 && fit.x + fit.width <= -150.0);
        assert!(fit.y >= 100.0 && fit.y + fit.height <= 580.0);
        let large = in_work_area(0, 0, 2560, 1440, 1.0);
        assert_eq!((large.width, large.height), (1180.0, 760.0));
        assert_eq!((large.x, large.y), (690.0, 340.0));
    }
}
