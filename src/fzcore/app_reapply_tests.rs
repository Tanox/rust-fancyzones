use super::*;

fn settings(zone_set: bool, display: bool) -> Settings {
    Settings {
        zone_set_change_move_windows: zone_set,
        display_or_work_area_change_move_windows: display,
        ..Settings::default()
    }
}

#[test]
fn allows_move_follows_its_own_switch() {
    let both_on = settings(true, true);
    assert!(allows_move(ReapplyReason::ZoneSetChanged, &both_on));
    assert!(allows_move(ReapplyReason::DisplayChanged, &both_on));

    // 默认语义：显示变化移动窗口，分区集变化不移动
    let only_display = settings(false, true);
    assert!(!allows_move(ReapplyReason::ZoneSetChanged, &only_display));
    assert!(allows_move(ReapplyReason::DisplayChanged, &only_display));

    let only_zone = settings(true, false);
    assert!(allows_move(ReapplyReason::ZoneSetChanged, &only_zone));
    assert!(!allows_move(ReapplyReason::DisplayChanged, &only_zone));

    let both_off = settings(false, false);
    assert!(!allows_move(ReapplyReason::ZoneSetChanged, &both_off));
    assert!(!allows_move(ReapplyReason::DisplayChanged, &both_off));
}

#[test]
fn default_settings_allow_move_on_display_change_only() {
    let defaults = Settings::default();
    assert_eq!(
        allows_move(ReapplyReason::DisplayChanged, &defaults),
        defaults.display_or_work_area_change_move_windows
    );
    assert_eq!(
        allows_move(ReapplyReason::ZoneSetChanged, &defaults),
        defaults.zone_set_change_move_windows
    );
}
