use super::*;
use molette_core::config::PresenterButton;

const SLIDES: &str = "c:\\office16\\powerpnt.exe";

fn bound_keys(orch: &Orchestrator) -> Vec<u16> {
    let bindings = orch.shared().keyboard_bindings;
    let bindings = bindings.read().expect("bindings");
    bindings.keys().map(|trigger| trigger.keycode).collect()
}

/// The remote types the arrows of an ordinary keyboard, so its bindings must
/// never outlive the receiver or the application they were chosen for.
#[test]
fn presenter_keys_need_both_the_receiver_and_a_chosen_application() {
    let mut config = Config::default();
    config
        .presenter
        .bindings
        .insert(PresenterButton::Up, Action::Copy);
    config.presenter.apps.insert("exe:powerpnt.exe".to_owned());
    let f1 = "f1".parse().expect("trigger");
    config.set_keyboard_binding(f1, Some(Action::Paste));

    let mut orch = orchestrator(config);
    let only_f1 = bound_keys(&orch);
    assert_eq!(only_f1.len(), 1);

    let slides = || Some(ForegroundApp::unnamed(SLIDES.to_owned()));
    orch.set_current_app(slides());
    assert_eq!(bound_keys(&orch), only_f1, "no receiver");

    orch.set_presenter_connected(true);
    assert!(bound_keys(&orch).contains(&PresenterButton::Up.keycode()));

    orch.set_current_app(Some(ForegroundApp::unnamed("c:\\notepad.exe".to_owned())));
    assert_eq!(bound_keys(&orch), only_f1, "another application");

    orch.set_current_app(slides());
    orch.set_presenter_connected(false);
    assert_eq!(bound_keys(&orch), only_f1, "receiver removed");
}
