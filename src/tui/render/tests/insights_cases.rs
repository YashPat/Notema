//! The insights panel: its tab strip, and the overview, feelings and writing
//! bodies.

use super::*;

#[test]
fn insights_panel_shows_all_tabs_in_its_border() {
    let mut app = app_with_entry();
    focus_insights(&mut app, InsightsTab::Overview);
    // Wide enough that the strip uses full titles rather than short/initials.
    let text = render_text(app, 170, 20);

    for title in ["Overview", "Writing", "Feelings"] {
        assert!(text.contains(title), "tab bar missing {title}: {text}");
    }
}

#[test]
fn insights_overview_tab_shows_journal_summary() {
    let mut app = app_with_entry();
    focus_insights(&mut app, InsightsTab::Overview);
    let text = render_text(app, 140, 20);

    // The paired cards plus the totals in the title box.
    assert!(text.contains("Lifts you"));
    assert!(text.contains("Drains you"));
    assert!(text.contains("Happiest day"));
    assert!(text.contains("Active days"));
    assert!(text.contains("entry") || text.contains("entries"));
}

#[test]
fn insights_switching_tab_changes_the_body() {
    let mut app = app_with_entry();
    focus_insights(&mut app, InsightsTab::Feelings);

    let text = render_text(app, 140, 20);

    // The lone fixture entry has no mood and no feelings, so the merged Feelings tab
    // shows its empty state rather than the Overview cards.
    assert!(text.contains("No mood or feelings logged yet"));
    assert!(!text.contains("Days"));
}

#[test]
fn insights_feelings_tab_renders_frequency_bar() {
    let mut app = app_with_metadata_entry();
    focus_insights(&mut app, InsightsTab::Feelings);

    // Tall enough that the feelings table still fits below Balance + the breakdowns.
    let text = render_text(app, 140, 26);

    assert!(text.contains("calm"));
    assert!(text.contains('▓'), "expected a bar glyph: {text}");
}

/// A journal whose single entry carries `count` distinct feelings, so the
/// Feelings table is a list long enough to scroll.
fn app_with_many_feelings(count: usize) -> AppModel {
    let dir = tempdir().unwrap();
    let entry_dir = dir.path().join("work").join("2026-07-01");
    fs::create_dir_all(&entry_dir).unwrap();
    let feelings: Vec<String> = notema_domain::FEELING_GROUPS
        .iter()
        .flat_map(|group| group.feelings.iter())
        .take(count)
        .map(|feeling| format!("\"{}\"", feeling.name))
        .collect();
    fs::write(
        entry_dir.join("a.md"),
        format!(
            "+++\nschema_version = 1\n\n[entry]\nfeelings = [{}]\nmood = 3\n\n[time]\ncreated_at = \"2026-07-01T10:00:00+02:00\"\n+++\n\n# A\nBody\n",
            feelings.join(", ")
        ),
    )
    .unwrap();
    let config = Config::new(dir.path().to_path_buf());
    let mut app = new_app(config);
    app.select_journal_by_name("work");
    std::mem::forget(dir);
    app
}

#[test]
fn insights_list_scrolls_to_reveal_later_rows() {
    let focused_feelings = |scroll: u16| {
        let mut app = app_with_many_feelings(30);
        focus_insights(&mut app, InsightsTab::Feelings);
        app.nav.insights_fullscreen = true;
        app.nav.scroll.insights = scroll;
        render_text(app, 120, 24)
    };

    // A short panel can't show every feeling: the first row is visible, a late one isn't.
    let top = focused_feelings(0);
    assert!(
        top.contains("│ absorbed  "),
        "first row should be visible: {top}"
    );
    assert!(
        !top.contains("│ thrilled  "),
        "last row should be off-screen: {top}"
    );

    // Jumping to the end (like the End key) reveals the last row and drops the first;
    // the render clamps the saturated offset to the final page.
    let bottom = focused_feelings(u16::MAX);
    assert!(
        bottom.contains("│ thrilled  "),
        "last row should scroll into view: {bottom}"
    );
    assert!(
        !bottom.contains("│ absorbed  "),
        "first row should scroll away: {bottom}"
    );
}

#[test]
fn insights_feelings_tab_shows_balance_and_feeling_table() {
    let mut app = app_with_metadata_entry();
    focus_insights(&mut app, InsightsTab::Feelings);

    let text = render_text(app, 140, 30);

    assert!(
        text.contains("Balance"),
        "feelings tab missing balance: {text}"
    );
    assert!(
        text.contains("calm"),
        "feelings table missing the feeling: {text}"
    );
}

#[test]
fn insights_writing_tab_renders_habit_sections() {
    let mut app = app_with_metadata_entry();
    focus_insights(&mut app, InsightsTab::Writing);
    // Wide + full screen so the weekday/hour charts sit side by side.
    app.nav.insights_fullscreen = true;

    let text = render_text(app, 140, 20);

    assert!(
        text.contains("Streak"),
        "writing tab missing streak: {text}"
    );
    assert!(
        text.contains("By weekday") && text.contains("By hour"),
        "writing tab missing side-by-side histograms: {text}"
    );
}

#[test]
fn insights_feelings_tab_renders_mood_breakdowns() {
    let mut app = app_with_metadata_entry();
    focus_insights(&mut app, InsightsTab::Feelings);
    // Wide + full screen so the three breakdown charts sit side by side.
    app.nav.insights_fullscreen = true;

    let text = render_text(app, 140, 24);

    // The merged tab carries the signed mood breakdowns below Balance...
    assert!(
        text.contains("By year") && text.contains("By weekday") && text.contains("By month"),
        "feelings tab missing the mood breakdown charts: {text}"
    );
    // ...and no separate "Mood over time" series.
    assert!(
        !text.contains("Mood over time"),
        "mood-over-time series should not render: {text}"
    );
}

/// Nothing clips a tab body back to its panel, so every tab has to fit the area
/// it is handed: on a terminal too short for its full layout it must degrade, not
/// draw over the panel's bottom border (Overview's card grid used to).
#[test]
fn insights_tabs_stay_inside_their_panel_on_tiny_terminals() {
    // The panel under test is the focused one, so it carries the thick border set.
    let default_theme = theme::Theme::terminal_default();
    let borders = default_theme.glyphs().block_set(true);
    for tab in [
        InsightsTab::Overview,
        InsightsTab::Writing,
        InsightsTab::Feelings,
    ] {
        for (width, height) in [(140u16, 16u16), (80, 15), (80, 12), (60, 12), (40, 10)] {
            for fullscreen in [false, true] {
                let mut app = app_with_metadata_entry();
                focus_insights(&mut app, tab);
                app.nav.insights_fullscreen = fullscreen;

                let mut view = crate::tui::ui::ViewState::default();
                let rows =
                    render_to_rows(width, height, |frame| draw_app(frame, &mut app, &mut view));

                // The insights body renders into its own column, or into the
                // reader pane when the layout has no room for one.
                let layout = view.layout.expect("layout recorded");
                let Some(panel) = layout.insights.or(layout.reader) else {
                    continue;
                };
                let bottom: Vec<char> = rows[panel.area.bottom() as usize - 1].chars().collect();
                let left = panel.area.x as usize;
                let right = panel.area.right() as usize - 1;
                let case = format!("{tab:?} at {width}x{height} (fullscreen: {fullscreen})");
                assert_eq!(
                    bottom[left].to_string(),
                    borders.bottom_left,
                    "{case}: panel corner overdrawn: {:?}",
                    bottom.iter().collect::<String>()
                );
                assert_eq!(
                    bottom[right].to_string(),
                    borders.bottom_right,
                    "{case}: panel corner overdrawn: {:?}",
                    bottom.iter().collect::<String>()
                );
                // The border between the corners carries only the rule and the
                // panel's own footnote — never a tab's content.
                assert!(
                    !bottom[left..=right]
                        .iter()
                        .collect::<String>()
                        .contains("Active days"),
                    "{case}: a stat card spilled onto the border: {:?}",
                    bottom.iter().collect::<String>()
                );
            }
        }
    }
}

#[test]
fn insights_tab_hit_test_maps_border_columns_to_tabs() {
    // Inner width 47 fits all three full labels: " Overview · Writing · Mood /
    // Feelings", the title starting one past the corner at 75.
    let area = Rect::new(74, 0, 49, 19);
    assert_eq!(
        insights_tab_at(&theme::Theme::terminal_default(), area, 78, 0),
        Some(InsightsTab::Overview) // 76..84
    );
    assert_eq!(
        insights_tab_at(&theme::Theme::terminal_default(), area, 90, 0),
        Some(InsightsTab::Writing)
    ); // 87..94
    assert_eq!(
        insights_tab_at(&theme::Theme::terminal_default(), area, 100, 0),
        Some(InsightsTab::Feelings) // 97..112
    );
    // The corner, the gaps, and other rows are not tabs.
    assert_eq!(
        insights_tab_at(&theme::Theme::terminal_default(), area, 74, 0),
        None
    );
    assert_eq!(
        insights_tab_at(&theme::Theme::terminal_default(), area, 85, 0),
        None
    ); // " · " between Overview and Writing
    assert_eq!(
        insights_tab_at(&theme::Theme::terminal_default(), area, 96, 0),
        None
    ); // " · " between Writing and Mood / Feelings
    assert_eq!(
        insights_tab_at(&theme::Theme::terminal_default(), area, 78, 1),
        None
    );
}

#[test]
fn insights_active_tab_inverts_only_when_panel_is_focused() {
    // Focused: the active tab in the border uses the reversed style.
    let mut focused = app_with_entry();
    focus_insights(&mut focused, InsightsTab::Overview);
    let backend = render_app(focused, 140, 20);
    assert!(
        insights_border_has_reversed_text(&backend, 140),
        "focused panel should invert its active tab"
    );

    // Unfocused (Journals): the active tab is bold, not reversed. A focused
    // Journals panel reverses its own title, so the check is scoped to the insights
    // column to ignore that.
    let mut unfocused = app_with_entry();
    unfocused.nav.selected_entry_index = None;
    unfocused.nav.focus = Focus::Journals;
    let backend = render_app(unfocused, 140, 20);
    assert!(
        !insights_border_has_reversed_text(&backend, 140),
        "unfocused panel must not invert its active tab"
    );
}

/// Whether any non-blank cell in the insights panel's top border row is reversed —
/// the mark of the focused active tab. Scoped to the right-hand insights column
/// (past the journal + entry columns) so a focused Journals title doesn't count.
fn insights_border_has_reversed_text(backend: &TestBackend, width: u16) -> bool {
    const STATS_COLUMN_X: usize = 74;
    backend
        .buffer()
        .content()
        .iter()
        .take(width as usize)
        .skip(STATS_COLUMN_X)
        .any(|cell| cell.symbol() != " " && cell.modifier.contains(Modifier::REVERSED))
}
