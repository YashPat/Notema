//! Navigation state for the tabbed insights panel: which tab is showing, the
//! whether the analytic tabs aggregate the selected journal or every journal, and the panel's
//! scroll behavior. The aggregation itself lives in the `notema-analytics`
//! crate; this file is only the UI side that `insights/` renders and the
//! event layer drives.

use crate::tui::app::AppModel;

use super::PAGE_STEP;

impl AppModel {
    /// Scroll the insights list by `delta` rows. The offset saturates here and is
    /// clamped to the list's length when the panel renders, mirroring the entry
    /// view — so `i16::MAX` from an End key just lands on the last page.
    pub(crate) fn scroll_insights(&mut self, delta: i16) {
        if delta.is_negative() {
            self.nav.scroll.insights = self
                .nav
                .scroll
                .insights
                .saturating_sub(delta.unsigned_abs());
        } else {
            self.nav.scroll.insights = self.nav.scroll.insights.saturating_add(delta as u16);
        }
    }

    pub(crate) fn page_insights(&mut self, delta: i16) {
        self.scroll_insights(delta.saturating_mul(PAGE_STEP));
    }
}

/// Which insight the panel is showing. `Overview` is an at-a-glance dashboard;
/// the rest each sharpen the analytics toward "what makes me feel good/bad".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum InsightsTab {
    #[default]
    Overview,
    /// Writing habits: streaks, when you write, and word volume.
    Writing,
    /// Mood balance, the signed mood breakdowns, and the feeling frequency table.
    Feelings,
}

impl InsightsTab {
    pub(crate) const ALL: [InsightsTab; 3] = [Self::Overview, Self::Writing, Self::Feelings];

    /// Whether this tab renders a scrollable list (Feelings' frequency table)
    /// rather than a fixed dashboard — the tabs that record scrollbar geometry
    /// and respond to arrow/page keys.
    pub(crate) fn is_list(self) -> bool {
        matches!(self, Self::Feelings)
    }

    /// Whether this tab's first section is a heading-led block,
    /// which already opens with its own blank row. Such tabs skip the panel's top
    /// margin so the first title sits one row below the border, not two.
    pub(crate) fn leads_with_heading(self) -> bool {
        matches!(self, Self::Feelings)
    }

    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Writing => "Writing",
            Self::Feelings => "Mood / Feelings",
        }
    }

    /// A short label used when the full titles won't fit the tab strip.
    pub(crate) fn short_title(self) -> &'static str {
        match self {
            Self::Overview => "Over",
            Self::Writing => "Writ",
            Self::Feelings => "Mood",
        }
    }

    /// A single-letter label — the last-resort tab strip rung. Each is unique, so
    /// every tab stays visible and clickable even on the narrowest panel.
    pub(crate) fn initial(self) -> &'static str {
        match self {
            Self::Overview => "O",
            Self::Writing => "W",
            Self::Feelings => "M",
        }
    }
}

/// Whether the tabs aggregate only the selected journal or every journal.
/// Overview honors it too: its card switches between the journal name and
/// "All journals".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum InsightsScope {
    #[default]
    Journal,
    All,
}

impl InsightsScope {
    pub(crate) fn toggle(self) -> Self {
        match self {
            Self::Journal => Self::All,
            Self::All => Self::Journal,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Journal => "This journal",
            Self::All => "All journals",
        }
    }
}
