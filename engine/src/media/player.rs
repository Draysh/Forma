use crate::{rect, Rect};

/// Editor geometry in logical pixels for a large video, one tabbed inspector
/// and two visible audio lanes. Supply the available content rectangle after
/// native window decorations. A smaller host can switch to its stacked layout.
///
/// The sidebar stays fixed when changing tabs. The transport is part of the
/// timeline header, so it never obscures the video. A 16:9 source needs no crop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlayerLayout {
    pub video: Rect,
    pub sidebar: Rect,
    pub timeline: Rect,
    pub transport: Rect,
}

impl PlayerLayout {
    pub const MIN_WIDTH: f32 = 992.;
    pub const MIN_HEIGHT: f32 = 640.;
    const GAP: f32 = 24.;
    const TOP: f32 = 72.;
    const TRACKS: f32 = 214.;
    const ASPECT: f32 = 16. / 9.;

    /// Returns None when the host needs a compact layout.
    ///
    /// ```
    /// use forma_engine::{media::PlayerLayout, rect};
    /// let editor = PlayerLayout::fit(rect(0., 0., 1280., 840.)).unwrap();
    /// assert_eq!(editor.video, rect(32., 72., 960., 540.));
    /// assert_eq!(editor.sidebar.x, 1016.);
    /// ```
    pub fn fit(bounds: Rect) -> Option<Self> {
        if bounds.w < Self::MIN_WIDTH
            || bounds.h < Self::MIN_HEIGHT
            || ![bounds.x, bounds.y, bounds.right(), bounds.bottom()]
                .iter()
                .all(|n| n.is_finite())
        {
            return None;
        }
        // A 720p display can leave just 640px after browser or host chrome.
        // Reclaim header padding before reducing the picture or hiding a lane.
        let top = bounds.y + Self::TOP - (700. - bounds.h).clamp(0., 8.);
        let row = bounds.bottom() - Self::TRACKS;
        let available = row - 14. - top;
        let width = (bounds.w - 64.).min(available * Self::ASPECT + Self::GAP + 320.);
        let left = bounds.x + (bounds.w - width) * 0.5;
        let w = (width - Self::GAP - 232.).min(available * Self::ASPECT);
        let h = w / Self::ASPECT;
        let video = rect(left, top + (available - h) * 0.5, w, h);
        let sidebar = rect(
            video.right() + Self::GAP,
            top,
            width - w - Self::GAP,
            available,
        );
        let timeline = rect(left, row, width, Self::TRACKS);
        let bar = (width - 594.).min(510.);
        let transport = rect(timeline.cx() + 10. - bar * 0.5, row - 1., bar, 38.);
        Some(Self {
            video,
            sidebar,
            timeline,
            transport,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fit_uses_the_largest_uncropped_picture_and_respects_host_offsets() {
        for (w, h, available) in [
            (992., 640., 348.),
            (1280., 668., 376.),
            (1280., 696., 400.),
            (992., 700., 400.),
            (1280., 840., 540.),
            (1920., 1080., 780.),
            (3840., 2160., 1860.),
            (3440., 900., 600.),
        ] {
            let frame = rect(12., 38., w, h);
            let plan = PlayerLayout::fit(frame).unwrap();
            assert!((plan.video.w / plan.video.h - 16. / 9.).abs() < 0.001);
            assert!((plan.video.w - (w - 320.).min(available * 16. / 9.)).abs() < 0.01);
            assert!(
                plan.video.x >= frame.x + 31.99 && plan.sidebar.right() <= frame.right() - 31.99
            );
            assert!(plan.video.bottom() <= plan.timeline.y - 13.99);
            assert!((231.99..=320.01).contains(&plan.sidebar.w));
            assert_eq!(plan.timeline.bottom(), frame.bottom());
        }
        assert!(PlayerLayout::fit(rect(0., 0., 991., 840.)).is_none());
        assert!(PlayerLayout::fit(rect(0., 0., 1280., 639.)).is_none());
        assert!(PlayerLayout::fit(rect(0., 0., f32::NAN, 840.)).is_none());
    }
}
