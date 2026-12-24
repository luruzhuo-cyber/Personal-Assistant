use crate::AppState;
use std::{
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Manager};
#[derive(Default)]
pub struct EdgeGate {
    entered: Option<u64>,
    last_fire: Option<u64>,
    latched: bool,
}
impl EdgeGate {
    pub fn sample(&mut self, inside: bool, now: u64) -> bool {
        if !inside {
            self.entered = None;
            self.latched = false;
            return false;
        }
        if self.latched {
            return false;
        }
        let start = *self.entered.get_or_insert(now);
        if now.saturating_sub(start) >= 300
            && self
                .last_fire
                .map_or(true, |t| now.saturating_sub(t) >= 800)
        {
            self.last_fire = Some(now);
            self.latched = true;
            return true;
        }
        false
    }
}
pub fn start(app: AppHandle) {
    thread::spawn(move || {
        let clock = Instant::now();
        let mut gate = EdgeGate::default();
        let mut auto_hide = super::auto_hide::AutoHide::default();
        loop {
            thread::sleep(Duration::from_millis(100));
            let sample_started = Instant::now();
            let state = app.state::<AppState>();
            let active = state.auto_hide.load(std::sync::atomic::Ordering::Relaxed);
            let pinned = state.pinned.load(std::sync::atomic::Ordering::Relaxed);
            let outside = (|| -> Option<bool> {
                let window = app.get_webview_window("panel")?;
                if !window.is_visible().ok()? {
                    return Some(false);
                }
                let point = app.cursor_position().ok()?;
                let position = window.outer_position().ok()?;
                let size = window.outer_size().ok()?;
                Some(
                    point.x < position.x as f64
                        || point.y < position.y as f64
                        || point.x >= position.x as f64 + size.width as f64
                        || point.y >= position.y as f64 + size.height as f64,
                )
            })()
            .unwrap_or(false);
            if auto_hide.sample(
                active,
                pinned,
                state.editing.load(std::sync::atomic::Ordering::Relaxed)
                    || state
                        .tools_editing
                        .load(std::sync::atomic::Ordering::Relaxed)
                    || state
                        .goal_dragging
                        .load(std::sync::atomic::Ordering::Relaxed),
                !outside,
                clock.elapsed().as_millis() as u64,
            ) {
                let handle = app.clone();
                let _ = app.run_on_main_thread(move || {
                    if handle
                        .state::<AppState>()
                        .auto_hide
                        .load(std::sync::atomic::Ordering::Relaxed)
                    {
                        if !handle
                            .state::<AppState>()
                            .editing
                            .load(std::sync::atomic::Ordering::Relaxed)
                            && !handle
                                .state::<AppState>()
                                .tools_editing
                                .load(std::sync::atomic::Ordering::Relaxed)
                            && !handle
                                .state::<AppState>()
                                .goal_dragging
                                .load(std::sync::atomic::Ordering::Relaxed)
                        {
                            let _ = super::panel::hide(&handle);
                        }
                    }
                });
            }
            let enabled = app
                .state::<AppState>()
                .settings
                .lock()
                .map(|s| s.edge_enabled)
                .unwrap_or(false);
            let inside = (|| -> Option<bool> {
                if !enabled {
                    return Some(false);
                }
                if app.get_webview_window("panel")?.is_visible().ok()? {
                    return Some(false);
                }
                let point = app.cursor_position().ok()?;
                let monitors = app.available_monitors().ok()?;
                for m in &monitors {
                    let pos = m.position();
                    let size = m.size();
                    let right = pos.x as f64 + size.width as f64;
                    if point.x >= right - 3.0 * m.scale_factor()
                        && point.x < right
                        && point.y >= pos.y as f64
                        && point.y < (pos.y as f64 + size.height as f64)
                    {
                        let shared = monitors.iter().any(|other| {
                            let p = other.position();
                            let s = other.size();
                            (p.x as f64 - right).abs() < 2.0
                                && point.y >= p.y as f64
                                && point.y < (p.y as f64 + s.height as f64)
                        });
                        return Some(!shared);
                    }
                }
                Some(false)
            })()
            .unwrap_or(false);
            if gate.sample(inside, clock.elapsed().as_millis() as u64) {
                let handle = app.clone();
                let _ = app.run_on_main_thread(move || {
                    if let Err(e) = super::panel::show(&handle, false) {
                        eprintln!("{e}")
                    }
                });
            }
            state
                .edge_samples
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            state.edge_total_us.fetch_add(
                sample_started.elapsed().as_micros() as u64,
                std::sync::atomic::Ordering::Relaxed,
            );
        }
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dwell_and_rearm() {
        let mut g = EdgeGate::default();
        assert!(!g.sample(true, 0));
        assert!(!g.sample(true, 299));
        assert!(g.sample(true, 300));
        assert!(!g.sample(true, 1400));
        g.sample(false, 1401);
        assert!(!g.sample(true, 1500));
        assert!(g.sample(true, 1800));
    }
    #[test]
    fn cooldown() {
        let mut g = EdgeGate::default();
        g.sample(true, 0);
        assert!(g.sample(true, 300));
        g.sample(false, 301);
        g.sample(true, 400);
        assert!(!g.sample(true, 700));
        assert!(g.sample(true, 1100));
    }
    #[test]
    fn interrupted_dwell() {
        let mut g = EdgeGate::default();
        g.sample(true, 0);
        g.sample(false, 200);
        assert!(!g.sample(true, 300));
        assert!(!g.sample(true, 599));
        assert!(g.sample(true, 600));
    }
}
