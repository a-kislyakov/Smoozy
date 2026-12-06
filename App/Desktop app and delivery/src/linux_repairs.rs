//! `Desktop app and delivery` *Linux repairs, ruled 2026-11-16*: the web
//! view's drawing route where NVIDIA's own driver is in use. What decides it
//! is plain and tested on every system; the one Linux call is behind the
//! Linux gate and runs first in `main`, before any thread or the shell.

/// WebKitGTK's own switch for its DMA-BUF renderer (WebKit's
/// `AcceleratedBackingStore.cpp`; the sources file under *Linux repairs*).
pub const THE_DRAWING_SWITCH: &str = "WEBKIT_DISABLE_DMABUF_RENDERER";

/// The file NVIDIA's own driver makes (its README, *Proc Interface*). The
/// open-source driver makes none, and is left alone.
pub const NVIDIAS_OWN_DRIVER: &str = "/proc/driver/nvidia/version";

/// **The variable to set, or none**: only where NVIDIA's own driver is in use
/// and the user has not set the switch themselves, either way.
pub fn the_drawing_route(nvidias_own_driver: bool, set_by_the_user: bool) -> Option<(&'static str, &'static str)> {
    (nvidias_own_driver && !set_by_the_user).then_some((THE_DRAWING_SWITCH, "1"))
}

/// **Called first in `main`, on Linux alone**, while the process has one
/// thread, so setting a variable races nothing. WebKitGTK reads it once,
/// later. Compiled everywhere, so every desk builds it.
pub fn the_drawing_route_is_chosen() {
    if let Some((name, value)) = the_drawing_route(
        std::path::Path::new(NVIDIAS_OWN_DRIVER).exists(),
        std::env::var_os(THE_DRAWING_SWITCH).is_some(),
    ) {
        std::env::set_var(name, value);
    }
}
