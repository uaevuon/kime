use kime_engine_core::{
    Config, EngineConfig, InputCategory, InputEngine, InputResult, ModifierState,
};
use pretty_assertions::assert_eq;

// X11 hardware keycodes (evdev + 8).
// R key, which is `ㄱ` in dubeolsik (the default hangul layout).
const KEY_R: u16 = 27;
// Keypad `+` (KP_Add), which has no entry in the keycode table.
const KP_ADD: u16 = 86;

/// A key missing from the keycode table commits the preedit and is passed on,
/// so the client receives the syllable before the key. Every frontend relies
/// on `press_key_code` for this.
#[test]
fn unknown_key_commits_preedit_and_bypasses() {
    let config = Config::new(EngineConfig::default());
    let mut engine = InputEngine::new(&config);
    engine.set_input_category(InputCategory::Hangul);

    engine.press_key_code(KEY_R, ModifierState::empty(), false, &config);
    assert_eq!(engine.preedit_str(), "ㄱ");

    let ret = engine.press_key_code(KP_ADD, ModifierState::empty(), false, &config);
    assert!(ret.contains(InputResult::HAS_COMMIT));
    assert!(!ret.contains(InputResult::CONSUMED));
    assert!(!ret.contains(InputResult::HAS_PREEDIT));
    assert_eq!(engine.commit_str(), "ㄱ");
    assert_eq!(engine.preedit_str(), "");
}
