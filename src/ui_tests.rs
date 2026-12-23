//! The window, headless: Tab, Enter, arrows, panels and shortcuts.
use super::*;
use i_slint_backend_testing::ElementQuery;
use i_slint_backend_testing::testing_backend::mock_elapsed_time;
use i_slint_core::accessibility::AccessibleStringProperty;
use i_slint_core::item_tree::ParentItemTraversalMode;
use i_slint_core::items::AccessibleRole;
use i_slint_core::window::WindowInner;
use slint::platform::{Key, WindowEvent};

fn window() -> AppWindow {
    thread_local!(static STARTED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
    if !STARTED.replace(true) {
        i_slint_backend_testing::init_no_event_loop();
    }
    let ui = AppWindow::new().unwrap();
    ui.window().set_size(slint::LogicalSize::new(1200.0, 680.0));
    ui.show().unwrap();
    settle();
    ui
}

/// Let the timers and `changed` handlers run, as the event loop would.
fn settle() {
    for _ in 0..4 {
        mock_elapsed_time(70);
    }
}

fn press(ui: &AppWindow, key: impl Into<slint::SharedString>) {
    let text = key.into();
    ui.window()
        .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    ui.window()
        .dispatch_event(WindowEvent::KeyReleased { text });
    settle();
}

fn tab(ui: &AppWindow) {
    press(ui, Key::Tab);
}

fn shift_tab(ui: &AppWindow) {
    ui.window().dispatch_event(WindowEvent::KeyPressed {
        text: Key::Shift.into(),
    });
    press(ui, Key::Tab);
    ui.window().dispatch_event(WindowEvent::KeyReleased {
        text: Key::Shift.into(),
    });
}

fn ctrl(ui: &AppWindow, key: &str) {
    ui.window().dispatch_event(WindowEvent::KeyPressed {
        text: Key::Control.into(),
    });
    press(ui, key);
    ui.window().dispatch_event(WindowEvent::KeyReleased {
        text: Key::Control.into(),
    });
    settle();
}

/// What a screen reader would say for the focused control: its name,
/// "(window)" when only the window's own scope has the focus, `None` when
/// nothing has it (then no shortcut works).
fn focused(ui: &AppWindow) -> Option<String> {
    let inner = WindowInner::from_pub(ui.window());
    let mut item = inner.focus_item.borrow().upgrade()?;
    loop {
        if item.is_accessible() {
            return item
                .accessible_string_property(AccessibleStringProperty::Label)
                .map(|s| s.to_string());
        }
        match item.parent_item(ParentItemTraversalMode::StopAtPopups) {
            Some(parent) => item = parent,
            // The window's own scope: it holds the shortcuts.
            None => return Some("(window)".into()),
        }
    }
}

/// Tab until the focused control is called `name` (at most `max` presses).
fn tab_to(ui: &AppWindow, name: &str) {
    for _ in 0..80 {
        if focused(ui).as_deref() == Some(name) {
            return;
        }
        tab(ui);
    }
    panic!("Tab never reached {name:?}, now on {:?}", focused(ui));
}

fn labels_by_tab(ui: &AppWindow, n: usize) -> Vec<String> {
    (0..n)
        .map(|_| {
            tab(ui);
            focused(ui).unwrap_or_else(|| "(nothing)".into())
        })
        .collect()
}

fn mods(names: &[&str]) -> ModelRc<ModRow> {
    ModelRc::new(VecModel::from(
        names
            .iter()
            .map(|n| ModRow {
                id: n.to_lowercase().into(),
                name: (*n).into(),
                kind: "skin".into(),
                enabled: true,
                ..Default::default()
            })
            .collect::<Vec<_>>(),
    ))
}

#[test]
fn tab_walks_the_sidebar_in_reading_order_and_wraps() {
    let ui = window();
    let order = labels_by_tab(&ui, 11);
    assert_eq!(
        order,
        [
            "Collapse",
            "Home",
            "My mods",
            "Store",
            "FPS",
            "My games",
            "Share",
            "Settings",
            "Profile: Principal",
            "No mods",
            "Collapse"
        ]
    );
    shift_tab(&ui);
    assert_eq!(focused(&ui).as_deref(), Some("No mods"));
}

#[test]
fn enter_and_space_press_and_arrows_move_between_tabs() {
    let ui = window();
    tab_to(&ui, "Store");
    press(&ui, Key::Return);
    assert_eq!(ui.get_page(), 2);
    // The tab keeps the focus after the page behind it was rebuilt.
    assert_eq!(focused(&ui).as_deref(), Some("Store"));
    press(&ui, Key::DownArrow);
    assert_eq!(focused(&ui).as_deref(), Some("FPS"));
    press(&ui, " ");
    assert_eq!(ui.get_page(), 3);
    press(&ui, Key::UpArrow);
    press(&ui, Key::UpArrow);
    assert_eq!(focused(&ui).as_deref(), Some("My mods"));
    press(&ui, Key::Return);
    assert_eq!(ui.get_page(), 1);
}

fn trash_rows() -> ModelRc<TrashRow> {
    ModelRc::new(VecModel::from(vec![
        TrashRow {
            id: "a".into(),
            name: "Alpha".into(),
            days: 5,
        },
        TrashRow {
            id: "b".into(),
            name: "Beta".into(),
            days: 5,
        },
    ]))
}

#[test]
fn a_panel_keeps_tab_inside_and_gives_the_focus_back() {
    let ui = window();
    ui.set_page(1);
    ui.set_trash(trash_rows());
    ui.on_open_trash({
        let weak = ui.as_weak();
        move || weak.unwrap().set_trash_open(true)
    });
    settle();
    tab_to(&ui, "Trash (2)");
    press(&ui, Key::Return);
    assert!(ui.get_trash_open());
    // Focus moved in, on the first control.
    assert_eq!(focused(&ui).as_deref(), Some("Close"));
    // Forward and backward, never out of the panel, and it wraps.
    let inside = ["Close", "Restore Alpha", "Restore Beta"];
    for name in labels_by_tab(&ui, 9) {
        assert!(inside.contains(&name.as_str()), "left the panel: {name}");
    }
    for _ in 0..9 {
        shift_tab(&ui);
        let name = focused(&ui).unwrap();
        assert!(inside.contains(&name.as_str()), "left the panel: {name}");
    }
    // Escape closes it and the control that opened it has the focus again.
    press(&ui, Key::Escape);
    assert!(!ui.get_trash_open());
    assert_eq!(focused(&ui).as_deref(), Some("Trash (2)"));
}

#[test]
fn a_panel_opened_by_the_program_leaves_the_focus_somewhere_that_works() {
    let ui = window();
    ui.set_page(1);
    ui.set_trash(trash_rows());
    settle();
    ui.set_trash_open(true);
    settle();
    // Opened by the app: the panel has the focus, no button is pressed for the player.
    assert_eq!(focused(&ui).as_deref(), Some("(window)"));
    tab(&ui);
    assert_eq!(focused(&ui).as_deref(), Some("Close"));
    // The page behind cannot take the focus.
    for name in labels_by_tab(&ui, 6) {
        assert!(
            name == "Close" || name.starts_with("Restore"),
            "left the panel: {name}"
        );
    }
    // A press that removes the focused button (the row is restored and gone).
    ui.on_restore({
        let weak = ui.as_weak();
        move |_| weak.unwrap().set_trash(ModelRc::new(VecModel::default()))
    });
    tab_to(&ui, "Restore Alpha");
    press(&ui, Key::Return);
    assert_eq!(
        focused(&ui).as_deref(),
        Some("Close"),
        "the focus went back into the panel"
    );
    ui.set_trash_open(false);
    settle();
    // Nothing opened it: the focus still has to be somewhere the shortcuts reach.
    ctrl(&ui, "3");
    assert_eq!(ui.get_page(), 2);
}

#[test]
fn shortcuts_work_wherever_the_focus_is_even_after_its_page_is_gone() {
    let ui = window();
    ui.set_page(1);
    settle();
    tab_to(&ui, "Search my mods");
    ctrl(&ui, "1");
    assert_eq!(ui.get_page(), 0);
    ctrl(&ui, "4");
    assert_eq!(ui.get_page(), 3);
    // A control of the page, then the page changes under it.
    tab_to(&ui, "Save my lines");
    ctrl(&ui, "6");
    assert_eq!(ui.get_page(), 5);
    assert!(focused(&ui).is_some(), "nothing has the focus");
    ctrl(&ui, "2");
    assert_eq!(ui.get_page(), 1);
}

#[test]
fn the_mod_list_has_names_states_and_arrows_in_two_columns() {
    let ui = window();
    ui.window().set_size(slint::LogicalSize::new(2400.0, 900.0));
    ui.set_page(1);
    ui.set_lib_rows(mods(&["Alpha", "Beta", "Gamma", "Delta"]));
    settle();
    tab_to(&ui, "Alpha, On");
    press(&ui, Key::RightArrow);
    assert_eq!(focused(&ui).as_deref(), Some("Beta, On"));
    press(&ui, Key::DownArrow);
    assert_eq!(focused(&ui).as_deref(), Some("Delta, On"));
    press(&ui, Key::LeftArrow);
    assert_eq!(focused(&ui).as_deref(), Some("Gamma, On"));
    press(&ui, Key::UpArrow);
    assert_eq!(focused(&ui).as_deref(), Some("Alpha, On"));
    // The row's own switch is the next stop, named after the mod.
    tab(&ui);
    assert_eq!(focused(&ui).as_deref(), Some("Alpha"));
}

#[test]
fn rows_changed_in_place_keep_the_focus() {
    let ui = window();
    ui.set_page(1);
    ui.set_lib_rows(mods(&["Alpha", "Beta"]));
    settle();
    tab_to(&ui, "Beta, On");
    let shown = ui.get_lib_rows();
    ui.set_lib_rows(fill(shown, mods_vec(&["Alpha", "Beta", "Gamma"])));
    settle();
    assert_eq!(focused(&ui).as_deref(), Some("Beta, On"));
}

fn mods_vec(names: &[&str]) -> Vec<ModRow> {
    let model = mods(names);
    (0..model.row_count())
        .filter_map(|i| model.row_data(i))
        .collect()
}

#[test]
fn reduce_motion_is_a_switch_on_the_settings_page() {
    let ui = window();
    ui.set_page(5);
    let asked = std::rc::Rc::new(std::cell::Cell::new(None));
    ui.on_set_reduce_motion({
        let asked = asked.clone();
        move |on| asked.set(Some(on))
    });
    settle();
    tab_to(&ui, "Reduce motion");
    press(&ui, " ");
    assert_eq!(asked.get(), Some(true));
}

/// The controls of the page and the sidebar: none may take the focus while a
/// panel is up.
const BEHIND: [&str; 10] = [
    "Collapse",
    "Home",
    "My mods",
    "Store",
    "FPS",
    "Share",
    "Settings",
    "Profile: Principal",
    "No mods",
    "Search my mods",
];

/// Tab and Shift+Tab around a panel: the focus never leaves it.
fn stays_inside(ui: &AppWindow, what: &str) {
    // A panel opened by the app holds the focus itself ("(window)"); one
    // opened by a press is on its first control. Never on the page.
    let first = focused(ui);
    assert!(
        first.as_deref().is_some_and(|f| !BEHIND.contains(&f)),
        "{what}: the focus did not move in, it is on {first:?}"
    );
    for _ in 0..30 {
        tab(ui);
        let now = focused(ui);
        assert!(
            now.as_deref()
                .is_some_and(|f| !BEHIND.contains(&f) && f != "(window)"),
            "{what}: Tab left the panel for {now:?}"
        );
    }
    for _ in 0..30 {
        shift_tab(ui);
        let now = focused(ui);
        assert!(
            now.as_deref()
                .is_some_and(|f| !BEHIND.contains(&f) && f != "(window)"),
            "{what}: Shift+Tab left the panel for {now:?}"
        );
    }
}

#[test]
fn every_modal_keeps_the_focus_inside() {
    // What's new.
    let ui = window();
    ui.set_whats_new("Notes of the version".into());
    settle();
    stays_inside(&ui, "What's new");
    press(&ui, Key::Escape);
    assert!(ui.get_whats_new().is_empty() || ui.get_whats_new() == "Notes of the version");

    // Updates, then the untested-build question.
    let ui = window();
    ui.set_update_rows(ModelRc::new(VecModel::from(vec![UpdateRow {
        id: "a".into(),
        name: "Alpha".into(),
        choose: true,
    }])));
    ui.set_updates_auto(1);
    ui.set_updates_open(true);
    settle();
    stays_inside(&ui, "updates");
    let ui = window();
    ui.set_untested_open(true);
    settle();
    stays_inside(&ui, "untested build");

    // The search for a faulty mod, over a panel open before it or after it.
    for first in [true, false] {
        let ui = window();
        ui.set_updates_open(first);
        ui.set_culprit_stage(1);
        ui.set_culprit_open(true);
        settle();
        ui.set_updates_open(true);
        settle();
        stays_inside(&ui, "faulty mod");
        press(&ui, Key::Escape);
        assert!(ui.get_culprit_open() && ui.get_updates_open());
    }

    // Share preview.
    let ui = window();
    ui.set_page(4);
    ui.set_share_preview_names(ModelRc::new(VecModel::from(vec![
        "Alpha".into(),
        "Beta".into(),
    ])));
    ui.set_share_preview_has_fps(true);
    ui.set_share_preview_open(true);
    settle();
    stays_inside(&ui, "share preview");

    // First launch, and the unreadable library over it.
    let ui = window();
    ui.set_first_run(true);
    settle();
    stays_inside(&ui, "first launch");
    ui.set_library_broken(true);
    settle();
    stays_inside(&ui, "unreadable library");
}

#[test]
fn a_mod_sheet_traps_the_focus_and_gives_it_back_to_its_row() {
    let ui = window();
    ui.set_page(1);
    ui.set_lib_rows(mods(&["Alpha", "Beta"]));
    ui.on_open_mod({
        let weak = ui.as_weak();
        move |_| {
            let ui = weak.unwrap();
            ui.set_detail_name("Alpha".into());
            ui.set_detail_mod("alpha".into());
            ui.set_detail_installed(true);
            ui.set_detail_open(true);
        }
    });
    ui.on_store_close_detail({
        let weak = ui.as_weak();
        move || weak.unwrap().set_detail_open(false)
    });
    settle();
    tab_to(&ui, "Beta, On");
    press(&ui, Key::Return);
    assert!(ui.get_detail_open());
    stays_inside(&ui, "mod sheet");
    // Another panel over it takes the focus too, and gives it back to the sheet.
    ui.set_whats_new("Notes".into());
    settle();
    stays_inside(&ui, "what's new over the sheet");
    ui.set_whats_new("".into());
    settle();
    assert!(focused(&ui).is_some_and(|f| !BEHIND.contains(&f.as_str())));
    press(&ui, Key::Escape);
    assert!(!ui.get_detail_open());
    assert_eq!(focused(&ui).as_deref(), Some("Beta, On"));
}

#[test]
fn the_profile_menu_opens_on_its_rows_and_closes_on_its_button() {
    let ui = window();
    tab_to(&ui, "Profile: Principal");
    press(&ui, Key::Return);
    assert_eq!(focused(&ui).as_deref(), Some("Principal"));
    press(&ui, Key::DownArrow);
    assert_eq!(focused(&ui).as_deref(), Some("New profile…"));
    for _ in 0..12 {
        tab(&ui);
        let now = focused(&ui).unwrap();
        assert!(
            ["Principal", "New profile…", "Rename", "Delete"].contains(&now.as_str()),
            "left the menu: {now}"
        );
    }
    press(&ui, Key::Escape);
    assert_eq!(focused(&ui).as_deref(), Some("Profile: Principal"));
}

#[test]
fn the_store_hero_picker_traps_and_returns() {
    let ui = window();
    ui.set_page(2);
    ui.set_store_heroes(ModelRc::new(VecModel::from(vec![
        HeroTile {
            key: "a".into(),
            name: "Abrams".into(),
            ..Default::default()
        },
        HeroTile {
            key: "b".into(),
            name: "Bebop".into(),
            ..Default::default()
        },
    ])));
    settle();
    tab_to(&ui, "Hero: All heroes");
    press(&ui, Key::Return);
    let inside = ["All heroes", "Abrams", "Bebop"];
    assert_eq!(focused(&ui).as_deref(), Some("All heroes"));
    for _ in 0..8 {
        tab(&ui);
        let now = focused(&ui).unwrap();
        assert!(inside.contains(&now.as_str()), "left the picker: {now}");
    }
    press(&ui, Key::RightArrow);
    press(&ui, Key::Escape);
    assert_eq!(focused(&ui).as_deref(), Some("Hero: All heroes"));
}

#[test]
fn controls_say_what_they_are() {
    let ui = window();
    ui.set_page(5);
    settle();
    let switches = ElementQuery::from_root(&ui)
        .match_accessible_role(AccessibleRole::Switch)
        .find_all();
    let motion = switches
        .iter()
        .find(|e| e.accessible_label().as_deref() == Some("Reduce motion"))
        .expect("a switch named Reduce motion");
    assert_eq!(motion.accessible_checked(), Some(false));
    motion.invoke_accessible_default_action();
    // The app (not this test) turns it on; the switch only asks.
    let tabs = ElementQuery::from_root(&ui)
        .match_accessible_role(AccessibleRole::Tab)
        .find_all();
    assert_eq!(tabs.len(), 7);
    // Wrapped in a tab list, the tabs sit where they sat: 44 px each, 4 px apart.
    for pair in tabs.windows(2) {
        assert_eq!(pair[0].size().height, 44.0);
        assert_eq!(
            pair[1].absolute_position().y - pair[0].absolute_position().y,
            48.0
        );
    }
    assert_eq!(
        tabs.iter()
            .filter(|t| t.accessible_item_selected() == Some(true))
            .count(),
        1
    );
}

/// The focus ring (4 px outside the control) must fit inside every clipping
/// parent of the control that has the focus. Returns what cuts it, if anything.
fn ring_cut(ui: &AppWindow) -> Option<String> {
    let inner = WindowInner::from_pub(ui.window());
    let item = inner.focus_item.borrow().upgrade()?;
    // A text field draws its own frame, inside itself.
    if item.downcast::<i_slint_core::items::TextInput>().is_some() {
        return None;
    }
    // The focus scope is as big as the ring.
    let g = item.geometry();
    let origin = item.map_to_window(g.origin);
    let (x0, y0, x1, y1) = (
        origin.x,
        origin.y,
        origin.x + g.size.width,
        origin.y + g.size.height,
    );
    let mut up = item.parent_item(ParentItemTraversalMode::StopAtPopups);
    while let Some(parent) = up {
        if parent.borrow().as_ref().clips_children() {
            let pg = parent.geometry();
            let po = parent.map_to_window(pg.origin);
            let eps = 0.01;
            if x0 < po.x - eps
                || y0 < po.y - eps
                || x1 > po.x + pg.size.width + eps
                || y1 > po.y + pg.size.height + eps
            {
                return Some(format!(
                    "ring ({x0:.0},{y0:.0})-({x1:.0},{y1:.0}) cut by a clip at ({:.0},{:.0}) {:.0}x{:.0}",
                    po.x, po.y, pg.size.width, pg.size.height
                ));
            }
        }
        up = parent.parent_item(ParentItemTraversalMode::StopAtPopups);
    }
    None
}

/// Tab round a page and report every control whose ring would be cut.
fn rings_of(ui: &AppWindow, what: &str) -> Vec<String> {
    let mut cut = vec![];
    let mut seen = std::collections::HashSet::new();
    for _ in 0..120 {
        tab(ui);
        // Let the list finish scrolling to the control.
        mock_elapsed_time(1000);
        let name = focused(ui).unwrap_or_default();
        if !seen.insert(name.clone()) && seen.len() > 3 && name == "Collapse" {
            break;
        }
        if let Some(why) = ring_cut(ui) {
            cut.push(format!("{what}: {name}: {why}"));
        }
    }
    cut
}

#[test]
fn no_focus_ring_is_cut_by_a_clipping_parent() {
    let ui = window();
    let mut cut = vec![];

    // Home with a problem message and an update message (Message clips).
    ui.set_home_state(2);
    ui.set_updates_auto(1);
    ui.set_home_problems(ModelRc::new(VecModel::from(vec![
        ProblemRow {
            code: "conflict".into(),
            subject: "A".into(),
            other: "B".into(),
            blocking: false,
            level: 1,
            count: 1,
        },
        ProblemRow {
            code: "updates-auto".into(),
            subject: "1".into(),
            other: "".into(),
            blocking: false,
            level: 2,
            count: 1,
        },
    ])));
    cut.extend(rings_of(&ui, "home"));
    ui.set_home_state(1);

    // My mods: heroes, filters, rows, trash link.
    ui.set_page(1);
    ui.set_lib_heroes(ModelRc::new(VecModel::from(vec![
        HeroTile {
            key: "a".into(),
            name: "Abrams".into(),
            ..Default::default()
        },
        HeroTile {
            key: "b".into(),
            name: "Bebop".into(),
            ..Default::default()
        },
    ])));
    ui.set_lib_rows(mods(&["Alpha", "Beta", "Gamma"]));
    ui.set_trash(trash_rows());
    settle();
    cut.extend(rings_of(&ui, "my mods"));

    // Store: rails, filters, tiles.
    ui.set_page(2);
    ui.set_store_heroes(ModelRc::new(VecModel::from(vec![HeroTile {
        key: "a".into(),
        name: "Abrams".into(),
        ..Default::default()
    }])));
    ui.set_store_cards(ModelRc::new(VecModel::from(
        (0..6)
            .map(|i| StoreCard {
                id: i,
                name: format!("Mod {i}").into(),
                slot: i,
                ..Default::default()
            })
            .collect::<Vec<_>>(),
    )));
    settle();
    cut.extend(rings_of(&ui, "store"));

    ui.set_games(ModelRc::new(VecModel::from(vec![GameRow {
        hero: "Haze".into(),
        ..Default::default()
    }])));
    for page in [3, 4, 5, 6] {
        ui.set_page(page);
        settle();
        cut.extend(rings_of(&ui, &format!("page {page}")));
    }

    // Panels over the page: a mod sheet with pictures, files and an install
    // button, the update list, the first launch.
    ui.set_page(2);
    ui.set_downloads(ModelRc::new(VecModel::from(vec![DownloadRow {
        id: 1,
        name: "Mod 1".into(),
        done: 0.4,
        error: "".into(),
    }])));
    ui.set_detail_name("Mod 1".into());
    let picture = slint::Image::from_rgba8(slint::SharedPixelBuffer::new(16, 9));
    ui.set_detail_images(ModelRc::new(VecModel::from(vec![picture.clone(), picture])));
    ui.set_detail_files(ModelRc::new(VecModel::from(vec![
        FileRow {
            id: 1,
            name: "a.vpk".into(),
            size_kb: 10.0,
            checked: true,
        },
        FileRow {
            id: 2,
            name: "b.vpk".into(),
            size_kb: 2000.0,
            checked: false,
        },
    ])));
    ui.set_detail_open(true);
    settle();
    cut.extend(rings_of(&ui, "mod sheet"));
    ui.set_detail_open(false);
    ui.set_update_rows(ModelRc::new(VecModel::from(vec![UpdateRow {
        id: "a".into(),
        name: "Alpha".into(),
        choose: true,
    }])));
    ui.set_updates_open(true);
    settle();
    cut.extend(rings_of(&ui, "updates"));
    ui.set_updates_open(false);
    ui.set_first_run(true);
    settle();
    cut.extend(rings_of(&ui, "first launch"));
    assert!(cut.is_empty(), "{}", cut.join("\n"));
}

/// The height of the tallest notice bar, one millisecond after the game starts.
fn bar_height_after_a_millisecond(reduce: bool) -> f32 {
    let ui = window();
    ui.global::<Motion>().set_reduce(reduce);
    ui.set_page(1);
    settle();
    ui.set_game_running(true);
    mock_elapsed_time(1);
    ElementQuery::from_root(&ui)
        .match_type_name("Message")
        .find_all()
        .iter()
        .map(|m| m.size().height)
        .fold(0.0, f32::max)
}

#[test]
fn reduce_motion_makes_fades_and_slides_instant() {
    let slow = bar_height_after_a_millisecond(false);
    let instant = bar_height_after_a_millisecond(true);
    assert!(
        slow < 20.0,
        "the bar grows over 220 ms, it is {slow} after 1 ms"
    );
    assert!(
        instant >= 46.0,
        "reduced: the bar is there at once, it is {instant}"
    );
}

#[test]
fn the_mods_page_has_a_check_for_updates_button() {
    let ui = window();
    my_mods(&ui);
    settle();
    let button = by_label(&ui, "Check for updates");
    assert_eq!(button.accessible_enabled(), Some(true));
    ui.set_updates_checking(true);
    settle();
    let button = by_label(&ui, "Checking…");
    assert_eq!(button.accessible_enabled(), Some(false));
}

/// Every control a screen reader can reach has a name.
fn unnamed(ui: &AppWindow, what: &str) -> Vec<String> {
    use AccessibleRole as R;
    let mut out = vec![];
    for role in [
        R::Button,
        R::Switch,
        R::Tab,
        R::ListItem,
        R::Checkbox,
        R::TextInput,
    ] {
        for e in ElementQuery::from_root(ui)
            .match_accessible_role(role)
            .find_all()
        {
            let label = e.accessible_label().unwrap_or_default();
            if label.trim().is_empty() {
                out.push(format!(
                    "{what}: a {role:?} at {:?} has no name",
                    e.absolute_position()
                ));
            }
        }
    }
    out
}

#[test]
fn every_control_has_a_name() {
    let ui = window();
    let mut bad = vec![];
    ui.set_home_state(2);
    ui.set_updates_auto(1);
    ui.set_updates_choose(1);
    ui.set_home_loadout(ModelRc::new(VecModel::from(vec![PicTile {
        id: "a".into(),
        name: "Alpha".into(),
        ..Default::default()
    }])));
    settle();
    bad.extend(unnamed(&ui, "home"));
    ui.set_page(1);
    ui.set_lib_heroes(ModelRc::new(VecModel::from(vec![HeroTile {
        key: "a".into(),
        name: "Abrams".into(),
        ..Default::default()
    }])));
    ui.set_lib_rows(ModelRc::new(VecModel::from(vec![ModRow {
        id: "a".into(),
        name: "Alpha".into(),
        kind: "skin".into(),
        enabled: true,
        update: true,
        beaten_by: "Beta".into(),
        ..Default::default()
    }])));
    ui.set_trash(trash_rows());
    settle();
    bad.extend(unnamed(&ui, "my mods"));
    ui.set_page(2);
    ui.set_store_cards(ModelRc::new(VecModel::from(vec![StoreCard {
        id: 1,
        name: "Mod".into(),
        installed: true,
        ..Default::default()
    }])));
    ui.set_store_categories(ModelRc::new(VecModel::from(vec![Category {
        id: 1,
        name: "Cat".into(),
    }])));
    ui.set_downloads(ModelRc::new(VecModel::from(vec![DownloadRow {
        id: 1,
        name: "Mod".into(),
        done: 0.5,
        error: "".into(),
    }])));
    settle();
    bad.extend(unnamed(&ui, "store"));
    ui.set_games(ModelRc::new(VecModel::from(vec![GameRow {
        hero: "Haze".into(),
        ..Default::default()
    }])));
    for page in [3, 4, 5, 6] {
        ui.set_page(page);
        settle();
        bad.extend(unnamed(&ui, &format!("page {page}")));
    }
    ui.set_detail_open(true);
    ui.set_detail_mod("a".into());
    ui.set_detail_name("Alpha".into());
    ui.set_detail_audio(true);
    ui.set_detail_web(true);
    ui.set_detail_images(ModelRc::new(VecModel::from(vec![
        slint::Image::default(),
        slint::Image::default(),
    ])));
    settle();
    bad.extend(unnamed(&ui, "mod sheet"));
    let buttons = ElementQuery::from_root(&ui)
        .match_accessible_role(AccessibleRole::Button)
        .find_all();
    assert!(
        buttons.len() >= 6,
        "the query finds the sheet's buttons: {}",
        buttons.len()
    );
    ui.set_detail_open(false);
    ui.set_first_run(true);
    settle();
    bad.extend(unnamed(&ui, "first launch"));
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn texts_that_only_measure_or_repeat_are_not_exposed() {
    let ui = window();
    ui.set_whats_new("The notes".into());
    settle();
    let texts = ElementQuery::from_root(&ui)
        .match_accessible_role(AccessibleRole::Text)
        .find_all();
    let said = |t: &str| {
        texts
            .iter()
            .filter(|e| {
                e.accessible_label().as_deref() == Some(t)
                    || e.accessible_value().as_deref() == Some(t)
            })
            .count()
    };
    // The notes are read once (the hidden copy that sizes the panel is not),
    // and the "Play" label that sizes the Play button is not a text of its own.
    assert_eq!(said("The notes"), 1);
    assert_eq!(said("PLAY"), 0);
}

#[test]
fn a_panel_opened_with_the_mouse_shows_no_ring_but_one_opened_with_the_keyboard_does() {
    // The ring shows when `Focus.by-key` is set: a click clears it, Tab or any
    // key on a control sets it. Read through the one thing that follows it.
    let ui = window();
    ui.set_page(1);
    ui.set_trash(trash_rows());
    settle();
    let mouse = ElementQuery::from_root(&ui)
        .match_accessible_label("Trash (2)")
        .find_first()
        .unwrap();
    ui.on_open_trash({
        let weak = ui.as_weak();
        move || weak.unwrap().set_trash_open(true)
    });
    mouse.mock_single_click(i_slint_core::items::PointerEventButton::Left);
    settle();
    let by_key = |ui: &AppWindow| ui.global::<Focus>().get_by_key();
    assert!(!by_key(&ui), "a click must not turn the ring on");
    assert_eq!(focused(&ui).as_deref(), Some("Close"));
    tab(&ui);
    assert!(by_key(&ui), "Tab turns it on");
    ui.set_trash_open(false);
    settle();
    mouse.mock_single_click(i_slint_core::items::PointerEventButton::Left);
    assert!(!by_key(&ui), "and a click turns it off again");
}

/// What the window does when another one takes the foreground and gives it back.
fn activate(ui: &AppWindow, active: bool) {
    // The app's winit hook does the second line on a real window.
    ui.window()
        .dispatch_event(WindowEvent::WindowActiveChanged(active));
    ui.global::<Focus>().set_active(active);
}

/// A press, then the window loses the foreground before the focus check ran.
fn press_and_leave(ui: &AppWindow, key: impl Into<slint::SharedString>) {
    let text = key.into();
    ui.window()
        .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    ui.window()
        .dispatch_event(WindowEvent::KeyReleased { text });
    mock_elapsed_time(30);
    activate(ui, false);
    // The game runs for a while.
    for _ in 0..10 {
        mock_elapsed_time(500);
    }
}

#[test]
fn leaving_the_window_after_a_press_loses_nothing() {
    let ui = window();
    tab_to(&ui, "Collapse");
    press_and_leave(&ui, Key::Return);
    activate(&ui, true);
    settle();
    // The same control (its name follows the fold it just did).
    assert_eq!(focused(&ui).as_deref(), Some("Expand"));
    // And it works: the key still goes to it.
    press(&ui, Key::Return);
    assert_eq!(focused(&ui).as_deref(), Some("Collapse"));
}

#[test]
fn coming_back_still_rescues_a_control_that_went_away_meanwhile() {
    let ui = window();
    ui.set_page(1);
    ui.set_trash(trash_rows());
    ui.set_trash_open(true);
    ui.on_restore({
        let weak = ui.as_weak();
        move |_| weak.unwrap().set_trash(ModelRc::new(VecModel::default()))
    });
    settle();
    tab_to(&ui, "Restore Alpha");
    press_and_leave(&ui, Key::Return);
    activate(&ui, true);
    settle();
    assert_eq!(focused(&ui).as_deref(), Some("Close"));
}

#[test]
fn a_panel_opened_by_the_app_does_not_take_the_players_keys_or_place() {
    let ui = window();
    ui.set_page(1);
    ui.set_lib_rows(mods(&["Alpha"]));
    settle();
    tab_to(&ui, "Search my mods");
    press(&ui, "a");
    press(&ui, "b");
    assert_eq!(ui.get_library_query(), "ab");
    // The app opens What's new while the player types.
    ui.set_whats_new("Notes".into());
    settle();
    press(&ui, " ");
    press(&ui, Key::Return);
    assert_eq!(
        ui.get_whats_new(),
        "Notes",
        "no button was pressed by those keys"
    );
    // The first Tab reaches the first control; Shift+Tab does not leave the panel.
    tab(&ui);
    assert_eq!(focused(&ui).as_deref(), Some("What's new"));
    shift_tab(&ui);
    assert!(focused(&ui).is_some_and(|f| !BEHIND.contains(&f.as_str())));
    // It closes: the player is back in the search field, and keeps typing.
    ui.set_whats_new("".into());
    settle();
    assert_eq!(focused(&ui).as_deref(), Some("Search my mods"));
    press(&ui, "c");
    assert_eq!(ui.get_library_query(), "abc");
}

#[test]
fn a_panel_that_takes_anothers_place_still_gives_the_focus_back() {
    let ui = window();
    ui.set_page(1);
    ui.set_lib_rows(mods(&["Alpha"]));
    ui.set_update_rows(ModelRc::new(VecModel::from(vec![UpdateRow {
        id: "a".into(),
        name: "Alpha".into(),
        choose: true,
    }])));
    ui.on_update_mod({
        let weak = ui.as_weak();
        move |_| weak.unwrap().set_detail_open(true)
    });
    ui.on_store_close_detail({
        let weak = ui.as_weak();
        move || weak.unwrap().set_detail_open(false)
    });
    settle();
    tab_to(&ui, "Alpha, On");
    ui.set_updates_open(true);
    settle();
    tab_to(&ui, "Choose a new version of Alpha");
    press(&ui, Key::Return);
    // The prompt left, the sheet came: still one panel up, the focus inside it.
    assert!(ui.get_detail_open() && !ui.get_updates_open());
    assert!(
        focused(&ui).is_some_and(|f| !BEHIND.contains(&f.as_str())),
        "{:?}",
        focused(&ui)
    );
    press(&ui, Key::Escape);
    assert!(!ui.get_detail_open());
    assert_eq!(focused(&ui).as_deref(), Some("Alpha, On"));
}

#[test]
fn two_panels_closing_together_give_the_focus_back_once() {
    let ui = window();
    ui.set_page(1);
    ui.set_lib_rows(mods(&["Alpha"]));
    settle();
    tab_to(&ui, "Alpha, On");
    ui.set_trash_open(true);
    settle();
    ui.set_whats_new("Notes".into());
    settle();
    ui.set_trash_open(false);
    ui.set_whats_new("".into());
    settle();
    assert_eq!(focused(&ui).as_deref(), Some("Alpha, On"));
    // Nothing stale is left: the next panel returns to the new place.
    tab_to(&ui, "Search my mods");
    ui.set_trash_open(true);
    settle();
    ui.set_trash_open(false);
    settle();
    assert_eq!(focused(&ui).as_deref(), Some("Search my mods"));
}

#[test]
fn a_press_during_the_check_restarts_it() {
    let ui = window();
    ui.set_page(1);
    ui.set_trash(trash_rows());
    ui.set_trash_open(true);
    ui.on_restore({
        let weak = ui.as_weak();
        move |_| weak.unwrap().set_trash(ModelRc::new(VecModel::default()))
    });
    settle();
    tab_to(&ui, "Restore Alpha");
    // The first tick of a check started by an earlier press has run...
    ui.global::<Focus>().invoke_settle();
    mock_elapsed_time(65);
    // ...then the press that removes the focused button arrives.
    ui.window().dispatch_event(WindowEvent::KeyPressed {
        text: Key::Return.into(),
    });
    // The check begins again instead of ending on the old one.
    mock_elapsed_time(65);
    mock_elapsed_time(65);
    assert_eq!(focused(&ui).as_deref(), Some("Close"));
}

#[test]
fn typing_and_one_press_one_action() {
    let ui = window();
    // Text fields still take Space, Enter, Home, End and the arrows.
    ui.set_page(1);
    settle();
    tab_to(&ui, "Search my mods");
    for k in ["a", " ", "b"] {
        press(&ui, k);
    }
    press(&ui, Key::Home);
    press(&ui, "x");
    press(&ui, Key::End);
    press(&ui, "y");
    press(&ui, Key::LeftArrow);
    press(&ui, "z");
    press(&ui, Key::Return);
    assert_eq!(ui.get_library_query(), "xa bzy");
    // The FPS lines box too: Enter makes a new line.
    ui.set_page(3);
    settle();
    tab_to(&ui, "CUSTOM LINES");
    for k in ["f", " ", "1"] {
        press(&ui, k);
    }
    press(&ui, Key::Return);
    press(&ui, "g");
    press(&ui, Key::Home);
    press(&ui, "#");
    assert_eq!(ui.get_custom_text(), "f 1\n#g");
    // One key press fires an action once; the repeats of a held key do not.
    ui.set_page(0);
    settle();
    let fired = std::rc::Rc::new(std::cell::Cell::new(0));
    ui.on_set_sidebar({
        let fired = fired.clone();
        move |_| fired.set(fired.get() + 1)
    });
    tab_to(&ui, "Collapse");
    ui.window().dispatch_event(WindowEvent::KeyPressed {
        text: Key::Return.into(),
    });
    for _ in 0..5 {
        ui.window().dispatch_event(WindowEvent::KeyPressRepeated {
            text: Key::Return.into(),
        });
    }
    ui.window().dispatch_event(WindowEvent::KeyReleased {
        text: Key::Return.into(),
    });
    settle();
    assert_eq!(fired.get(), 1);
}

#[test]
fn clicking_the_text_of_a_scroller_puts_the_ring_away() {
    let ui = window();
    ui.set_whats_new("Notes of the version".into());
    settle();
    ui.global::<Focus>().set_by_key(true);
    let notes = ElementQuery::from_root(&ui)
        .match_accessible_role(AccessibleRole::Groupbox)
        .find_all();
    assert!(!notes.is_empty());
    notes[0].mock_single_click(i_slint_core::items::PointerEventButton::Left);
    assert!(!ui.global::<Focus>().get_by_key());
}

#[test]
fn the_mouse_reaches_the_buttons_of_a_panel() {
    let ui = window();
    let done = std::rc::Rc::new(std::cell::Cell::new(0));
    ui.on_whats_new_done({
        let done = done.clone();
        move || done.set(done.get() + 1)
    });
    ui.set_whats_new("Notes".into());
    settle();
    let got = ElementQuery::from_root(&ui)
        .match_accessible_label("Got it")
        .find_first()
        .unwrap();
    got.mock_single_click(i_slint_core::items::PointerEventButton::Left);
    assert_eq!(
        done.get(),
        1,
        "the end sentinel of the focus trap must let clicks through"
    );
}

fn click(e: &i_slint_backend_testing::ElementHandle) {
    e.mock_single_click(i_slint_core::items::PointerEventButton::Left);
}

fn by_label(ui: &AppWindow, label: &str) -> i_slint_backend_testing::ElementHandle {
    ElementQuery::from_root(ui)
        .match_accessible_label(label)
        .find_first()
        .unwrap_or_else(|| panic!("no control named {label:?}"))
}

fn sheet_with_files(ui: &AppWindow) {
    ui.set_detail_name("Alpha".into());
    ui.set_detail_updatable(true);
    ui.set_detail_mod("a".into());
    ui.set_detail_kind("skin".into());
    ui.set_detail_files(ModelRc::new(VecModel::from(vec![
        FileRow {
            id: 1,
            name: "a.vpk".into(),
            size_kb: 10.0,
            checked: true,
        },
        FileRow {
            id: 2,
            name: "b.vpk".into(),
            size_kb: 2000.0,
            checked: false,
        },
    ])));
    ui.set_detail_open(true);
    settle();
}

#[test]
fn what_scrolls_in_the_sheet_still_answers_the_mouse() {
    // File rows.
    let ui = window();
    let toggled = std::rc::Rc::new(std::cell::Cell::new(-1));
    ui.on_store_toggle_file({
        let toggled = toggled.clone();
        move |i| toggled.set(i)
    });
    sheet_with_files(&ui);
    click(&by_label(&ui, "b.vpk"));
    assert_eq!(toggled.get(), 1, "a click on a file row");
    // Type chips that wait in the scroll when the window is short.
    let ui = window();
    ui.window().set_size(slint::LogicalSize::new(1200.0, 500.0));
    let kind = std::rc::Rc::new(std::cell::RefCell::new(String::new()));
    ui.on_set_kind({
        let kind = kind.clone();
        move |_, k| *kind.borrow_mut() = k.to_string()
    });
    sheet_with_files(&ui);
    click(&by_label(&ui, "Audio"));
    assert_eq!(
        *kind.borrow(),
        "audio",
        "a click on a type chip in the scroll"
    );
}

#[test]
fn a_click_does_not_move_the_focus_or_the_list() {
    // A partly visible Store card: the grid stays where it is.
    let ui = window();
    ui.window().set_size(slint::LogicalSize::new(1200.0, 700.0));
    ui.set_page(2);
    ui.set_store_cards(ModelRc::new(VecModel::from(
        (0..24)
            .map(|i| StoreCard {
                id: i,
                name: format!("Mod {i}").into(),
                slot: i,
                ..Default::default()
            })
            .collect::<Vec<_>>(),
    )));
    settle();
    mock_elapsed_time(1000);
    // Whichever card the bottom edge cuts.
    let card = (0..24)
        .filter_map(|i| {
            ElementQuery::from_root(&ui)
                .match_accessible_label(format!("Mod {i}"))
                .find_first()
        })
        .find(|c| {
            let (y, h) = (c.absolute_position().y, c.size().height);
            y + h > 680.0 && y < 660.0
        })
        .expect("a card is partly visible");
    let label = card.accessible_label().unwrap_or_default();
    let before_y = card.absolute_position().y;
    let x = card.absolute_position().x + 20.0;
    let at = slint::LogicalPosition::new(x, before_y + 12.0);
    ui.window()
        .dispatch_event(WindowEvent::PointerMoved { position: at });
    ui.window().dispatch_event(WindowEvent::PointerPressed {
        position: at,
        button: slint::platform::PointerEventButton::Left,
    });
    mock_elapsed_time(50);
    ui.window().dispatch_event(WindowEvent::PointerReleased {
        position: at,
        button: slint::platform::PointerEventButton::Left,
    });
    settle();
    mock_elapsed_time(1000);
    assert_eq!(
        by_label(&ui, &label).absolute_position().y,
        before_y,
        "the grid did not scroll"
    );

    // A chip clicked while typing in the search field: the field keeps the focus.
    let ui = window();
    ui.set_page(1);
    settle();
    tab_to(&ui, "Search my mods");
    press(&ui, "a");
    click(&by_label(&ui, "Skins"));
    settle();
    assert_eq!(focused(&ui).as_deref(), Some("Search my mods"));
    press(&ui, "b");
    assert_eq!(ui.get_library_query(), "ab");
}

#[test]
fn a_panel_opened_with_the_mouse_gives_the_focus_back_to_what_opened_it() {
    let ui = window();
    ui.set_page(1);
    ui.set_lib_rows(mods(&["Alpha", "Beta"]));
    ui.on_open_mod({
        let weak = ui.as_weak();
        move |_| weak.unwrap().set_detail_open(true)
    });
    ui.on_store_close_detail({
        let weak = ui.as_weak();
        move || weak.unwrap().set_detail_open(false)
    });
    settle();
    // The focus is in the search field; the player clicks a row.
    tab_to(&ui, "Search my mods");
    click(&by_label(&ui, "Beta, On"));
    settle();
    assert!(ui.get_detail_open());
    press(&ui, Key::Escape);
    assert_eq!(focused(&ui).as_deref(), Some("Beta, On"));

    // The app opens a panel while the player types, after a chip was clicked.
    tab_to(&ui, "Search my mods");
    press(&ui, "a");
    click(&by_label(&ui, "Skins"));
    mock_elapsed_time(1000);
    ui.set_whats_new("Notes".into());
    settle();
    ui.set_whats_new("".into());
    settle();
    assert_eq!(focused(&ui).as_deref(), Some("Search my mods"));
}

#[test]
fn a_deferred_check_forgets_the_press() {
    let ui = window();
    tab_to(&ui, "Collapse");
    press_and_leave(&ui, Key::Return);
    assert!(!ui.global::<Focus>().get_armed());
    // A panel the app opens meanwhile takes the focus itself.
    ui.set_whats_new("Notes".into());
    settle();
    activate(&ui, true);
    settle();
    assert_eq!(focused(&ui).as_deref(), Some("(window)"));
}

/// One state of the window: the page, then maybe a panel over it.
struct State {
    name: &'static str,
    page: fn(&AppWindow),
    panel: Option<fn(&AppWindow)>,
}

fn pic(id: &str, name: &str) -> PicTile {
    PicTile {
        id: id.into(),
        name: name.into(),
        subtitle: "sub".into(),
        ..Default::default()
    }
}

fn home(ui: &AppWindow) {
    ui.set_home_state(2);
    ui.set_updates_auto(1);
    ui.set_updates_choose(1);
    ui.set_home_problems(ModelRc::new(VecModel::from(vec![
        ProblemRow {
            code: "conflict".into(),
            subject: "A".into(),
            other: "B".into(),
            blocking: false,
            level: 1,
            count: 1,
        },
        ProblemRow {
            code: "updates-auto".into(),
            subject: "1".into(),
            other: "".into(),
            blocking: false,
            level: 2,
            count: 1,
        },
    ])));
    ui.set_home_loadout(ModelRc::new(VecModel::from(vec![
        pic("a", "Alpha"),
        pic("b", "Beta"),
    ])));
    ui.set_home_fresh(ModelRc::new(VecModel::from(vec![pic("c", "Gamma")])));
    ui.set_home_mod_count(9);
    ui.set_home_news_latest(NewsItem {
        title: "Patch".into(),
        url: "https://x".into(),
        excerpt: "Words".into(),
        ..Default::default()
    });
    ui.set_home_news_rest(ModelRc::new(VecModel::from(vec![NewsItem {
        title: "Older".into(),
        url: "https://y".into(),
        day: "1".into(),
        month: "2".into(),
        ..Default::default()
    }])));
    ui.set_home_notes_lines(ModelRc::new(VecModel::from(vec!["One".into()])));
}

fn my_mods(ui: &AppWindow) {
    ui.set_page(1);
    ui.set_updates_auto(1);
    ui.set_updates_choose(1);
    ui.set_lib_heroes(ModelRc::new(VecModel::from(vec![HeroTile {
        key: "a".into(),
        name: "Abrams".into(),
        ..Default::default()
    }])));
    ui.set_lib_rows(ModelRc::new(VecModel::from(vec![
        ModRow {
            id: "a".into(),
            name: "Alpha".into(),
            kind: "skin".into(),
            enabled: true,
            update: true,
            beaten_by: "Beta".into(),
            ..Default::default()
        },
        ModRow {
            id: "b".into(),
            name: "Beta".into(),
            kind: "ui".into(),
            ..Default::default()
        },
    ])));
    ui.set_trash(trash_rows());
}

fn store(ui: &AppWindow) {
    ui.set_page(2);
    ui.set_store_error("offline".into());
    ui.set_store_categories(ModelRc::new(VecModel::from(vec![Category {
        id: 1,
        name: "Cat".into(),
    }])));
    ui.set_store_heroes(ModelRc::new(VecModel::from(vec![HeroTile {
        key: "a".into(),
        name: "Abrams".into(),
        ..Default::default()
    }])));
    ui.set_store_cards(ModelRc::new(VecModel::from(
        (0..4)
            .map(|i| StoreCard {
                id: i,
                name: format!("Mod {i}").into(),
                slot: i,
                ..Default::default()
            })
            .collect::<Vec<_>>(),
    )));
    ui.set_downloads(ModelRc::new(VecModel::from(vec![
        DownloadRow {
            id: 1,
            name: "Mod 1".into(),
            done: 0.4,
            error: "".into(),
        },
        DownloadRow {
            id: 2,
            name: "Mod 2".into(),
            done: 0.0,
            error: "failed".into(),
        },
    ])));
}

fn store_empty(ui: &AppWindow) {
    ui.set_page(2);
    ui.set_store_ended(true);
    ui.set_store_hide_installed(true);
}

fn fps(ui: &AppWindow) {
    ui.set_page(3);
    ui.set_cfg_listing("a 1".into());
    ui.set_cfg_stops(ModelRc::new(VecModel::from(vec![
        CfgStop {
            id: "".into(),
            label: "Off".into(),
            position: 0.0,
            ..Default::default()
        },
        CfgStop {
            id: "lean".into(),
            label: "Lean".into(),
            position: 0.5,
            ..Default::default()
        },
        CfgStop {
            id: "c:piggy".into(),
            label: "Piggy".into(),
            community: true,
            position: 0.7,
            ..Default::default()
        },
    ])));
    ui.set_cfg_focus("lean".into());
}

fn share(ui: &AppWindow) {
    ui.set_page(4);
    ui.set_share_busy(true);
}

fn settings(ui: &AppWindow) {
    ui.set_page(5);
}

fn sheet(ui: &AppWindow) {
    ui.set_detail_name("Alpha".into());
    ui.set_detail_audio(true);
    ui.set_detail_web(true);
    ui.set_detail_images(ModelRc::new(VecModel::from(vec![
        slint::Image::default(),
        slint::Image::default(),
    ])));
    ui.set_detail_files(ModelRc::new(VecModel::from(vec![
        FileRow {
            id: 1,
            name: "a.vpk".into(),
            size_kb: 10.0,
            checked: true,
        },
        FileRow {
            id: 2,
            name: "b.vpk".into(),
            size_kb: 2000.0,
            checked: false,
        },
    ])));
    ui.set_detail_open(true);
}

fn sheet_installed(ui: &AppWindow) {
    ui.set_detail_mod("a".into());
    ui.set_detail_kind("skin".into());
    ui.set_detail_installed(true);
    ui.set_detail_updatable(true);
    sheet(ui);
}

fn my_mods_short(ui: &AppWindow) {
    ui.window().set_size(slint::LogicalSize::new(1200.0, 500.0));
    my_mods(ui);
}

fn click_label(ui: &AppWindow, label: &str) {
    click(&by_label(ui, label));
    settle();
}

fn states() -> Vec<State> {
    fn s(name: &'static str, page: fn(&AppWindow), panel: Option<fn(&AppWindow)>) -> State {
        State { name, page, panel }
    }
    vec![
        s("home", home, None),
        s("my mods", my_mods, None),
        s("store", store, None),
        s("store, nothing found", store_empty, None),
        s("fps", fps, None),
        s("share", share, None),
        s("settings", settings, None),
        s(
            "whats new",
            home,
            Some(|ui| ui.set_whats_new("Notes".into())),
        ),
        s("trash", my_mods, Some(|ui| ui.set_trash_open(true))),
        s(
            "updates",
            my_mods,
            Some(|ui| {
                ui.set_update_rows(ModelRc::new(VecModel::from(vec![UpdateRow {
                    id: "a".into(),
                    name: "Alpha".into(),
                    choose: true,
                }])));
                ui.set_updates_open(true)
            }),
        ),
        s("untested", home, Some(|ui| ui.set_untested_open(true))),
        s(
            "shared files",
            my_mods,
            Some(|ui| {
                let row = |path: &str, files, open| PickRow {
                    path: path.into(),
                    files,
                    open,
                    mods: ModelRc::new(VecModel::from(vec!["Alpha".into(), "Beta".into()])),
                    winner: 0,
                };
                ui.set_pick_rows(ModelRc::new(VecModel::from(vec![
                    row("panorama/hud", 2, true),
                    row("x.vxml_c", 0, false),
                ])));
                ui.set_picks_open(true)
            }),
        ),
        s(
            "space",
            my_mods,
            Some(|ui| {
                ui.set_space_rows(ModelRc::new(VecModel::from(vec![SpaceRow {
                    id: "a".into(),
                    name: "Alpha".into(),
                    mb: 12.0,
                    days: 40,
                }])));
                ui.set_space_trash(3.0);
                ui.set_space_open(true)
            }),
        ),
        s(
            "faulty mod, a try",
            home,
            Some(|ui| {
                ui.set_culprit_stage(1);
                ui.set_culprit_open(true)
            }),
        ),
        s(
            "faulty mod, found",
            home,
            Some(|ui| {
                ui.set_culprit_stage(2);
                ui.set_culprit_open(true)
            }),
        ),
        s(
            "share preview",
            share,
            Some(|ui| {
                ui.set_share_preview_names(ModelRc::new(VecModel::from(vec!["Alpha".into()])));
                ui.set_share_preview_has_fps(true);
                ui.set_share_preview_open(true)
            }),
        ),
        s("first launch", home, Some(|ui| ui.set_first_run(true))),
        s(
            "first launch, folder",
            home,
            Some(|ui| {
                ui.set_onboarding_has_game(false);
                ui.set_first_run(true)
            }),
        ),
        s(
            "unreadable library",
            home,
            Some(|ui| ui.set_library_broken(true)),
        ),
        s("sheet", store, Some(sheet)),
        s("sheet, installed", my_mods, Some(sheet_installed)),
        s("sheet, short window", my_mods_short, Some(sheet_installed)),
        s(
            "profile menu",
            home,
            Some(|ui| click_label(ui, "Profile: Principal")),
        ),
        s(
            "hero picker",
            store,
            Some(|ui| click_label(ui, "Hero: All heroes")),
        ),
    ]
}

/// What a click at the centre must reach, and cannot: named, with why.
const COVERED: [(&str, &str); 3] = [
    // Below the fold: their centre is outside the page's scroll area.
    ("home", "Older"),
    ("home", "All my mods"),
    ("settings", "Open the log"),
];

type Spot = (String, i32, i32);

/// The controls of the window that a click could press: name, role, centre.
fn controls(ui: &AppWindow) -> Vec<(Spot, i_slint_backend_testing::ElementHandle)> {
    use AccessibleRole as R;
    let mut out = vec![];
    for role in [R::Button, R::Switch, R::Tab, R::ListItem, R::Checkbox] {
        for e in ElementQuery::from_root(ui)
            .match_accessible_role(role)
            .find_all()
        {
            let (size, p) = (e.size(), e.absolute_position());
            if e.accessible_enabled() == Some(false) || size.width < 1.0 || size.height < 1.0 {
                continue;
            }
            let spot = (
                e.accessible_label().unwrap_or_default().to_string(),
                (p.x + size.width / 2.0).round() as i32,
                (p.y + size.height / 2.0).round() as i32,
            );
            out.push((spot, e));
        }
    }
    out
}

fn prepared(state: &State) -> (AppWindow, Vec<Spot>) {
    let ui = window();
    (state.page)(&ui);
    settle();
    mock_elapsed_time(1000);
    let behind: Vec<Spot> = controls(&ui).into_iter().map(|(spot, _)| spot).collect();
    if let Some(panel) = state.panel {
        panel(&ui);
        settle();
        mock_elapsed_time(1000);
    }
    (ui, behind)
}

/// One in five of the states each, so that they run at the same time.
macro_rules! click_every_control {
    ($($name:ident $part:literal)*) => {$(
        #[test]
        fn $name() {
            clicks_press_once($part);
        }
    )*};
}
click_every_control! {
    a_click_at_the_centre_of_every_control_presses_it_exactly_once 0
    a_click_at_the_centre_of_every_control_presses_it_exactly_once_2 1
    a_click_at_the_centre_of_every_control_presses_it_exactly_once_3 2
    a_click_at_the_centre_of_every_control_presses_it_exactly_once_4 3
    a_click_at_the_centre_of_every_control_presses_it_exactly_once_5 4
}

fn clicks_press_once(part: usize) {
    let mut failures = vec![];
    let mut tried = 0;
    for state in states().into_iter().skip(part).step_by(5) {
        let (ui, behind) = prepared(&state);
        let wanted: Vec<Spot> = controls(&ui)
            .into_iter()
            .map(|(spot, _)| spot)
            .filter(|spot| state.panel.is_none() || !behind.contains(spot))
            .collect();
        drop(ui);
        for (label, x, y) in wanted {
            if COVERED.contains(&(state.name, label.as_str())) {
                continue;
            }
            // A new window for each click: a press may close or change the panel.
            let (ui, _) = prepared(&state);
            let focus = ui.global::<Focus>();
            let before = focus.get_presses();
            let at = slint::LogicalPosition::new(x as f32, y as f32);
            ui.window()
                .dispatch_event(WindowEvent::PointerMoved { position: at });
            ui.window().dispatch_event(WindowEvent::PointerPressed {
                position: at,
                button: slint::platform::PointerEventButton::Left,
            });
            mock_elapsed_time(50);
            ui.window().dispatch_event(WindowEvent::PointerReleased {
                position: at,
                button: slint::platform::PointerEventButton::Left,
            });
            tried += 1;
            let n = focus.get_presses() - before;
            if n != 1 {
                failures.push(format!(
                    "{}: {label:?} at ({x},{y}) pressed {n} times",
                    state.name
                ));
            }
        }
    }
    assert!(tried > 25, "the sweep tried {tried} controls");
    assert!(
        failures.is_empty(),
        "{tried} tried\n{}",
        failures.join("\n")
    );
}

#[test]
fn a_sheet_picture_opens_big_and_closes_back_on_it() {
    let ui = window();
    ui.set_page(1);
    let picture = || slint::Image::from_rgba8(slint::SharedPixelBuffer::new(16, 9));
    ui.set_detail_name("Alpha".into());
    ui.set_detail_mod("alpha".into());
    ui.set_detail_installed(true);
    ui.set_detail_images(ModelRc::new(VecModel::from(vec![picture(), picture()])));
    ui.set_detail_open(true);
    settle();
    tab_to(&ui, "Enlarge picture");
    press(&ui, Key::Return);
    // The viewer takes the focus and keeps it.
    assert_eq!(focused(&ui).as_deref(), Some("Close"));
    for _ in 0..6 {
        tab(&ui);
        let now = focused(&ui).unwrap_or_default();
        assert!(
            ["Close", "Next picture"].contains(&now.as_str()),
            "left the viewer: {now}"
        );
    }
    // The arrows go through the pictures; at the last one, Next goes and the focus stays in.
    press(&ui, Key::RightArrow);
    assert!(focused(&ui).is_some_and(|f| ["Close", "Previous picture"].contains(&f.as_str())));
    press(&ui, Key::Escape);
    assert!(
        ui.get_detail_open(),
        "Escape closes the picture, not the sheet"
    );
    assert_eq!(focused(&ui).as_deref(), Some("Enlarge picture"));
}

#[test]
fn an_updating_mod_sheet_says_what_happens() {
    let ui = window();
    ui.set_page(1);
    sheet_with_files(&ui);
    ui.set_detail_open(true);
    settle();
    let has = |label: &str| {
        ElementQuery::from_root(&ui)
            .match_accessible_label(label)
            .find_first()
            .is_some()
    };
    ui.set_detail_progress(0.4);
    settle();
    assert_eq!(
        by_label(&ui, "Downloading… 40%").accessible_enabled(),
        Some(false)
    );
    assert!(has("Downloading the new version…"));
    // A refusal shows on the sheet, not only behind it.
    ui.set_detail_progress(-1.0);
    ui.set_notice_error(true);
    ui.set_notice_code("game-running".into());
    settle();
    let said = by_label(&ui, "Deadlock is running: close it to change your mods.");
    let (name, at) = (by_label(&ui, "Close"), said.absolute_position());
    assert!(at.y > name.absolute_position().y && at.x < name.absolute_position().x);
    assert!(at.x > 600.0, "in the sheet's right column: {at:?}");
}

#[test]
fn an_installed_mod_sheet_checks_its_own_updates() {
    let ui = window();
    ui.set_page(1);
    ui.set_detail_name("Alpha".into());
    ui.set_detail_mod("alpha".into());
    ui.set_detail_installed(true);
    ui.set_detail_open(true);
    let asked = Rc::new(RefCell::new(String::new()));
    ui.on_check_mod_update({
        let asked = asked.clone();
        move |id| *asked.borrow_mut() = id.to_string()
    });
    settle();
    click(&by_label(&ui, "Check Alpha for updates"));
    settle();
    assert_eq!(*asked.borrow(), "alpha");
    ui.set_detail_check("checking".into());
    settle();
    assert_eq!(by_label(&ui, "Checking…").accessible_enabled(), Some(false));
    // A mod added from the PC has nothing to check.
    ui.set_detail_check("local".into());
    settle();
    let checks = ElementQuery::from_root(&ui)
        .match_accessible_label("Check Alpha for updates")
        .find_all();
    assert!(checks.is_empty());
}

#[test]
fn a_new_store_list_starts_at_its_top_but_a_longer_one_does_not_move() {
    let list = |from: i32| {
        std::rc::Rc::new(VecModel::from(
            (0..120)
                .map(|i| StoreCard {
                    id: from + i,
                    name: format!("Mod {}", from + i).into(),
                    slot: i,
                    ..Default::default()
                })
                .collect::<Vec<_>>(),
        ))
    };
    let ui = window();
    ui.set_page(2);
    let first = list(0);
    ui.set_store_cards(first.clone().into());
    settle();
    mock_elapsed_time(1000);
    let top = by_label(&ui, "Mod 0").absolute_position().y;
    ui.window().dispatch_event(WindowEvent::PointerScrolled {
        position: slint::LogicalPosition::new(700.0, 500.0),
        delta_x: 0.0,
        delta_y: -100.0,
    });
    // The wheel glides, a step per tick.
    for _ in 0..60 {
        mock_elapsed_time(16);
    }
    let down = by_label(&ui, "Mod 0").absolute_position().y;
    assert!(down < top - 90.0, "scrolled: {top} -> {down}");
    first.push(StoreCard {
        id: 120,
        slot: 120,
        ..Default::default()
    });
    settle();
    mock_elapsed_time(1000);
    assert_eq!(by_label(&ui, "Mod 0").absolute_position().y, down);
    ui.set_store_cards(list(500).into());
    settle();
    mock_elapsed_time(1000);
    assert_eq!(by_label(&ui, "Mod 500").absolute_position().y, top);
}

fn enabled(ui: &AppWindow, label: &str) -> bool {
    by_label(ui, label).accessible_enabled() != Some(false)
}

#[test]
fn a_search_is_answered_only_with_the_game_closed() {
    let ui = window();
    ui.set_culprit_stage(1);
    ui.set_culprit_open(true);
    settle();
    let answers = ["Try again", "No, it works", "Yes, it is back"];
    assert!(answers.iter().all(|a| enabled(&ui, a)));
    ui.set_game_running(true);
    settle();
    assert!(answers.iter().all(|a| !enabled(&ui, a)));
    assert!(enabled(&ui, "Stop"));
    // Mods on their way to another drive: not started yet.
    ui.set_game_running(false);
    ui.set_home_state(4);
    settle();
    assert!(answers.iter().all(|a| !enabled(&ui, a)));
}

#[test]
fn looking_for_a_faulty_mod_takes_two_mods() {
    let ui = window();
    ui.set_page(1);
    ui.set_home_mod_count(1);
    settle();
    let label = "A mod causes a problem?";
    let links = |ui: &AppWindow| {
        let found = i_slint_backend_testing::ElementHandle::find_by_accessible_label(ui, label);
        found.count()
    };
    assert_eq!(links(&ui), 0);
    ui.set_home_mod_count(2);
    settle();
    assert_eq!(links(&ui), 1);
}

/// The app with three mods on, in a folder of its own. The window has no event
/// loop here, so nothing can start the game.
fn app_with_mods(tmp: &Path) -> (App, [String; 3]) {
    let game = game::GamePaths {
        root: tmp.join("Deadlock"),
    };
    std::fs::create_dir_all(game.addons()).unwrap();
    let mut lib = Library::load(&tmp.join("data")).unwrap();
    let ids = ["a", "b", "c"].map(|name| {
        let id = add_mod(&mut lib, tmp, name);
        lib.set_enabled(&id, true, &game).unwrap();
        id
    });
    let settings = config::Settings::default();
    let app = App::new(
        tmp.join("data"),
        tmp.join("cache"),
        settings,
        Some(game),
        lib,
    );
    (app, ids)
}

fn add_mod(lib: &mut Library, tmp: &Path, name: &str) -> String {
    let file = tmp.join(format!("{name}.vpk"));
    let path = format!("sounds/{name}.vsnd_c");
    std::fs::write(&file, vpk::build(&[(&path, name.as_bytes())])).unwrap();
    let source = library::Source::Local;
    lib.add(name, classify::Kind::Audio, None, source, vec![file])
        .unwrap()
}

/// The names of the mods whose files are in the game.
fn in_game(app: &App) -> Vec<&str> {
    let placed: Vec<_> = app.lib.placed().values().collect();
    let mods = app.lib.mods.iter();
    mods.filter(|m| placed.contains(&&m.vpks[0].stored))
        .map(|m| m.name.as_str())
        .collect()
}

#[test]
fn a_faulty_mod_is_found_then_left_off() {
    let tmp = tempfile::tempdir().unwrap();
    let (ui, (mut app, ids)) = (window(), app_with_mods(tmp.path()));
    open_search(&ui, &mut app);
    assert!(ui.get_culprit_open() && ui.get_culprit_stage() == 0);
    assert_eq!((ui.get_culprit_count(), ui.get_culprit_tries()), (3, 3));
    // "b" breaks the game.
    try_mods(&ui, &mut app);
    let mut tries = vec![];
    while ui.get_culprit_stage() == 1 {
        tries.push(in_game(&app).join(" "));
        let back = in_game(&app).contains(&"b");
        answer_search(&ui, &mut app, back);
    }
    assert_eq!(tries, ["a b", "a", "a c"]);
    assert_eq!(ui.get_culprit_stage(), 2);
    assert_eq!(ui.get_culprit_accused(), "b");
    assert!(app.lib.mods.iter().all(|m| m.enabled), "nothing off yet");

    finish_search(&ui, &mut app, true);
    assert!(!ui.get_culprit_open() && app.search.is_none() && !app.vanilla_run);
    assert_eq!(in_game(&app), ["a", "c"]);
    let off: Vec<&String> = app
        .lib
        .mods
        .iter()
        .filter(|m| !m.enabled)
        .map(|m| &m.id)
        .collect();
    assert_eq!(off, [&ids[1]]);
    assert_eq!(app.notice.as_ref().unwrap().code, "culprit-off");
}

#[test]
fn an_innocent_game_keeps_every_mod() {
    let tmp = tempfile::tempdir().unwrap();
    let (ui, (mut app, _)) = (window(), app_with_mods(tmp.path()));
    open_search(&ui, &mut app);
    try_mods(&ui, &mut app);
    while ui.get_culprit_stage() == 1 {
        answer_search(&ui, &mut app, true);
    }
    assert_eq!(ui.get_culprit_stage(), 3);
    finish_search(&ui, &mut app, false);
    assert_eq!(in_game(&app), ["a", "b", "c"]);
    assert!(app.lib.mods.iter().all(|m| m.enabled));
}

#[test]
fn a_search_cut_short_puts_every_mod_back() {
    let tmp = tempfile::tempdir().unwrap();
    let (ui, (mut app, _)) = (window(), app_with_mods(tmp.path()));
    // Cancelled before the first try: nothing to put back, nothing said.
    open_search(&ui, &mut app);
    stop_search(&ui, &mut app);
    assert!(app.search.is_none() && app.notice.is_none() && !app.vanilla_run);

    // Stopped while the check before the launch runs: that one is void.
    open_search(&ui, &mut app);
    try_mods(&ui, &mut app);
    let run = app.check_run;
    app.play_after_copy = true;
    assert!(app.play_pending && in_game(&app).len() == 2);
    stop_search(&ui, &mut app);
    assert!(!app.play_pending && !app.play_after_copy && app.check_run > run);
    assert_eq!(in_game(&app).len(), 3);
    assert_eq!(app.notice.as_ref().unwrap().code, "culprit-stopped");

    // The window closed in the middle.
    open_search(&ui, &mut app);
    try_mods(&ui, &mut app);
    let closed = close_window(&ui, &mut app);
    assert!(matches!(closed, slint::CloseRequestResponse::HideWindow));
    assert_eq!(in_game(&app).len(), 3);
}

#[test]
fn a_mod_tried_alone_leaves_the_others_as_they_were() {
    let tmp = tempfile::tempdir().unwrap();
    let (ui, (mut app, ids)) = (window(), app_with_mods(tmp.path()));
    let game = app.game.clone().unwrap();
    app.lib.set_enabled(&ids[1], false, &game).unwrap();
    // A mod that is off can be tried too, and stays off.
    try_alone(&ui, &mut app, &ids[1]);
    assert_eq!(in_game(&app), ["b"]);
    assert!(app.play_pending && app.lib.synced(&game));
    assert!(!app.lib.mods[1].enabled);

    // The game closes: the ones that are on are back.
    put_mods_back(&mut app);
    assert_eq!(in_game(&app), ["a", "c"]);
    assert!(app.lib.only.is_none() && !app.vanilla_run);

    // Closed before Deadlock even started.
    app.play_pending = false;
    try_alone(&ui, &mut app, &ids[0]);
    assert_eq!(in_game(&app), ["a"]);
    close_window(&ui, &mut app);
    assert_eq!(in_game(&app), ["a", "c"]);
}

#[test]
fn shared_files_are_chosen_by_folder_or_one_by_one() {
    let tmp = tempfile::tempdir().unwrap();
    let (ui, (mut app, _)) = (window(), app_with_mods(tmp.path()));
    let game = app.game.clone().unwrap();
    let ids = ["hud a", "hud b"].map(|name| {
        let file = tmp.path().join(format!("{name}.vpk"));
        let files =
            ["panorama/hud/x.vxml_c", "panorama/hud/y.vxml_c"].map(|p| (p, name.as_bytes()));
        std::fs::write(&file, vpk::build(&files)).unwrap();
        let source = library::Source::Local;
        let id = app
            .lib
            .add(name, classify::Kind::Ui, None, source, vec![file]);
        let id = id.unwrap();
        app.lib.set_enabled(&id, true, &game).unwrap();
        id
    });
    // Closed: the folder alone, and it comes from the first mod.
    let rows = files_in_common(&app);
    assert_eq!(
        (rows.len(), rows[0].path.as_str(), rows[0].winner),
        (1, "panorama/hud", Some(0))
    );
    assert_eq!(rows[0].mods, ids);
    app.lib.choose(&rows[0].files, &ids[1], &game).unwrap();
    assert_eq!(files_in_common(&app)[0].winner, Some(1));

    // Open: a row per file too, and a folder of both once one goes back.
    app.picks_folder = rows[0].path.clone();
    let rows = files_in_common(&app);
    assert_eq!(rows.len(), 3);
    app.lib.choose(&rows[1].files, &ids[0], &game).unwrap();
    let winners: Vec<_> = files_in_common(&app).iter().map(|r| r.winner).collect();
    assert_eq!(winners, [None, Some(0), Some(1)]);
    show_picks(&ui, &app);
    let row = ui.get_pick_rows().row_data(1).unwrap();
    assert_eq!(
        (row.path.as_str(), row.files, row.winner),
        ("x.vxml_c", 0, 0)
    );
}

#[test]
fn a_search_stops_when_the_active_mods_change() {
    let tmp = tempfile::tempdir().unwrap();
    let (ui, (mut app, _)) = (window(), app_with_mods(tmp.path()));
    open_search(&ui, &mut app);
    try_mods(&ui, &mut app);
    // A download ends and switches its mod on.
    let game = app.game.clone().unwrap();
    let id = add_mod(&mut app.lib, tmp.path(), "d");
    app.lib.set_enabled(&id, true, &game).unwrap();
    assert_eq!(in_game(&app), ["a", "b"], "not part of this try");
    answer_search(&ui, &mut app, true);
    assert!(!ui.get_culprit_open() && app.search.is_none());
    assert_eq!(app.notice.as_ref().unwrap().code, "culprit-changed");
    assert_eq!(in_game(&app).len(), 4);
}

/// Draws the Store as the app does by default, on the processor, while the
/// pointer goes over eight cards in a row. More than the card left and the
/// card reached drawn again at each frame, and the hover lags.
#[test]
fn going_over_the_store_cards_only_redraws_those_two() {
    use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
    use std::rc::Rc;
    use std::time::Duration;
    thread_local!(static NOW: std::cell::Cell<Duration> = const { std::cell::Cell::new(Duration::ZERO) });
    struct Screen(Rc<MinimalSoftwareWindow>);
    impl slint::platform::Platform for Screen {
        fn create_window_adapter(
            &self,
        ) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
            Ok(self.0.clone())
        }
        fn duration_since_start(&self) -> Duration {
            NOW.get()
        }
    }
    const W: u32 = 1600;
    const H: u32 = 1000;
    let screen = MinimalSoftwareWindow::new(RepaintBufferType::ReusedBuffer);
    slint::platform::set_platform(Box::new(Screen(screen.clone()))).unwrap();
    let ui = AppWindow::new().unwrap();
    screen.set_size(slint::PhysicalSize::new(W, H));
    ui.show().unwrap();
    ui.set_page(2);
    let thumb = slint::Image::from_rgba8(slint::SharedPixelBuffer::clone_from_slice(
        &[180u8, 90, 40, 255].repeat(118 * 118),
        118,
        118,
    ));
    ui.set_store_cards(ModelRc::new(VecModel::from(
        (0..100)
            .map(|i| StoreCard {
                id: i,
                name: format!("Mod number {i} with a name on two lines").into(),
                kind: "skin".into(),
                stat: "12.3K".into(),
                stat_downloads: true,
                thumb: thumb.clone(),
                slot: i,
                ..Default::default()
            })
            .collect::<Vec<_>>(),
    )));
    let mut pixels = vec![slint::Rgb8Pixel::default(); (W * H) as usize];
    // One frame on screen: the share of the window it redrew.
    let mut frame = || {
        NOW.set(NOW.get() + Duration::from_millis(16));
        slint::platform::update_timers_and_animations();
        let mut drawn = 0;
        screen.draw_if_needed(|renderer| {
            let region = renderer.render(&mut pixels, W as usize);
            drawn = region.iter().map(|(_, s)| s.width * s.height).sum();
        });
        drawn as f32 / (W * H) as f32
    };
    // The page and its cards have arrived.
    (0..200).for_each(|_| _ = frame());
    assert_eq!(frame(), 0.0, "nothing moves at rest");
    // All on the first row: two far apart are redrawn with all that is between.
    let cards: Vec<_> = (0..8)
        .map(|i| by_label(&ui, &format!("Mod number {i} with a name on two lines")))
        .map(|c| (c.absolute_position(), c.size()))
        .collect();
    let mut most = 0.0f32;
    for (at, size) in cards {
        let position =
            slint::LogicalPosition::new(at.x + size.width / 2.0, at.y + size.height / 2.0);
        ui.window()
            .dispatch_event(WindowEvent::PointerMoved { position });
        for _ in 0..12 {
            most = most.max(frame());
        }
    }
    assert!(most < 0.06, "{:.0} % of the window redrawn", most * 100.0);
}
