use super::*;
use crate::config::{FunctionKey, PresenterButton};

fn config() -> Config {
    let mut config = Config::default();
    config
        .presenter
        .bindings
        .insert(PresenterButton::Down, Action::NextTab);
    config.presenter.apps.insert("exe:powerpnt.exe".to_owned());
    config
}

#[test]
fn the_presenter_section_survives_a_save() {
    let config = config();
    assert_eq!(write_and_read(&config).presenter, config.presenter);
}

#[test]
fn an_unused_presenter_leaves_no_trace_in_the_file() {
    let text = toml::to_string(&Config::default()).expect("serialize");
    assert!(!text.contains("presenter"));
}

#[test]
fn presenter_keys_apply_in_the_chosen_applications_only() {
    let config = config();
    let keys = |app: Option<&str>| config.presenter_keys(app).collect::<Vec<_>>();

    let [(trigger, action)] = &keys(Some("c:\\office16\\powerpnt.exe"))[..] else {
        panic!("only the rebound button is captured");
    };
    assert_eq!(trigger.keycode, PresenterButton::Down.keycode());
    assert!(trigger.modifiers.is_empty());
    assert_eq!(*action, Action::NextTab);

    assert!(keys(Some("c:\\windows\\notepad.exe")).is_empty());
    assert!(keys(None).is_empty());
}

#[test]
fn volume_buttons_apply_in_every_application() {
    let mut config = config();
    config
        .presenter
        .bindings
        .insert(PresenterButton::VolumeUp, Action::Copy);
    for app in [None, Some("c:\\windows\\notepad.exe")] {
        let keys: Vec<_> = config.presenter_keys(app).map(|(key, _)| key).collect();
        assert_eq!(keys.len(), 1);
        assert_eq!(keys[0].keycode, PresenterButton::VolumeUp.keycode());
    }
}

/// The two share the agent's map of keys.
#[test]
fn no_presenter_key_is_on_the_function_row() {
    for button in PresenterButton::ALL {
        assert_eq!(FunctionKey::from_keycode(button.keycode()), None);
    }
}
